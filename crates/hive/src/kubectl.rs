//! The commands: `kubectl`, and the few others one needs beside it.

use std::collections::BTreeMap;

use kubatlas_dock::words::{Line, commands};

use crate::model::{
    Cluster, Config, Deploy, Labels, Note, Phase, Pod, Said, Service, Template, fits, program,
};
use crate::yaml::{Sheet, sheets};

/// The words of a command, sorted.
#[derive(Debug, Default)]
pub(crate) struct Words {
    /// What is no flag.
    pub plain: Vec<String>,
    pub flags: BTreeMap<String, Vec<String>>,
    /// What stands behind `--`.
    pub inner: Vec<String>,
}

/// Flags whose value may stand behind a space.
const VALUED: [&str; 22] = [
    "n",
    "namespace",
    "l",
    "selector",
    "o",
    "output",
    "f",
    "filename",
    "p",
    "patch",
    "c",
    "container",
    "image",
    "replicas",
    "port",
    "target-port",
    "name",
    "requests",
    "limits",
    "from",
    "to-revision",
    "timeout",
];

impl Words {
    fn of(all: &[String]) -> Self {
        let mut it = Self::default();
        let mut rest = all.iter();
        while let Some(word) = rest.next() {
            if word == "--" {
                it.inner = rest.cloned().collect();
                break;
            }
            let Some(flag) = word.strip_prefix('-').filter(|f| !f.is_empty()) else {
                it.plain.push(word.clone());
                continue;
            };
            let flag = flag.trim_start_matches('-');
            let (name, value) = match flag.split_once('=') {
                Some((name, value)) => (name, value.to_owned()),
                // `logs -p` asks for the one before, `patch -p` has the change behind it.
                None if VALUED.contains(&flag) && !(flag == "p" && all[0] == "logs") => {
                    (flag, rest.next().cloned().unwrap_or_default())
                }
                None => (flag, String::new()),
            };
            let name = match name {
                "namespace" => "n",
                "selector" => "l",
                "output" => "o",
                "filename" => "f",
                "patch" => "p",
                "labels" => "labels",
                other => other,
            };
            it.flags.entry(name.to_owned()).or_default().push(value);
        }
        it
    }

    pub fn flag(&self, name: &str) -> Option<&str> {
        self.flags.get(name)?.last().map(String::as_str)
    }

    pub fn has(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }

    /// `deployment shop`, `deployment/shop` or `deploy/shop shirt`: the kind and the names.
    pub fn things(&self, from: usize) -> (String, Vec<String>) {
        let mut all = self.plain.iter().skip(from);
        let Some(first) = all.next() else {
            return (String::new(), Vec::new());
        };
        match first.split_once('/') {
            Some((kind, name)) => {
                let more = all.map(|w| w.rsplit('/').next().unwrap_or(w).to_owned());
                (
                    kind_of(kind),
                    std::iter::once(name.to_owned()).chain(more).collect(),
                )
            }
            None => (kind_of(first), all.cloned().collect()),
        }
    }
}

/// One name for all spellings.
pub(crate) fn kind_of(word: &str) -> String {
    match word {
        "po" | "pod" | "pods" => "pods",
        "deploy" | "deployment" | "deployments" | "deployment.apps" | "deployments.apps" => {
            "deployments"
        }
        "svc" | "service" | "services" => "services",
        "no" | "node" | "nodes" => "nodes",
        "cm" | "configmap" | "configmaps" => "configmaps",
        "secret" | "secrets" => "secrets",
        "rs" | "replicaset" | "replicasets" | "replicaset.apps" => "replicasets",
        "ep" | "endpoints" => "endpoints",
        "endpointslice" | "endpointslices" => "endpointslices",
        "ev" | "event" | "events" => "events",
        other => other,
    }
    .to_owned()
}

/// `app=shop,tier=front`.
pub(crate) fn labels_of(text: &str) -> Labels {
    let all = text.split(',').filter_map(|one| one.split_once('='));
    all.map(|(k, v)| {
        (
            k.trim_matches('=').to_owned(),
            v.trim_matches('=').to_owned(),
        )
    })
    .collect()
}

/// `100m`, `2` or `0.5` in thousandths.
fn cpu_of(text: &str) -> Option<u32> {
    match text.strip_suffix('m') {
        Some(small) => small.parse().ok(),
        None => text.parse::<f32>().ok().map(|n| (n * 1000.0) as u32),
    }
}

/// `96Mi` or `1Gi` in MiB.
fn memory_of(text: &str) -> Option<u32> {
    match text.strip_suffix("Gi") {
        Some(large) => large.parse::<u32>().ok().map(|n| n * 1024),
        None => text.strip_suffix("Mi")?.parse().ok(),
    }
}

/// The word for one thing of this kind.
fn one_of(kind: &str) -> &str {
    match kind {
        "deployments" => "deployment.apps",
        "replicasets" => "replicaset.apps",
        "nodes" => "node",
        _ => kind.trim_end_matches('s'),
    }
}

pub(crate) fn not_found(kind: &str, name: &str) -> Said {
    let kind = match kind {
        "deployments" => "deployments.apps",
        other => other,
    };
    Said::bad(
        format!("Error from server (NotFound): {kind} \"{name}\" not found"),
        Note::Missing(name.to_owned()),
    )
}

fn unknown(line: &str) -> Said {
    Said::bad(
        format!("this small cluster does not know: {line}"),
        Note::Unknown(line.to_owned()),
    )
}

fn required(what: &str) -> Said {
    Said::bad(format!("error: required flag(s) \"{what}\" not set"), None)
}

impl Cluster {
    /// Does what the line says.
    pub fn run(&mut self, line: &str) -> Said {
        let Some(all) = commands(line) else {
            return Said::bad("a quote is open", None);
        };
        let before = self.clone();
        let mut whole = Said::good(Vec::new(), None);
        self.asked.clear();
        for one in &all {
            let said = self.carry_out(one, line);
            whole.lines.extend(said.lines);
            whole.note = said.note.or(whole.note);
            whole.ok = said.ok;
            if !said.ok {
                break;
            }
        }
        if whole.ok && !self.same(&before) {
            self.journal.push(line.to_owned());
        }
        whole
    }

    /// Remembers what was asked for, in one form for all spellings.
    fn ask(&mut self, what: &str) {
        self.asked.push_str(what);
        self.asked.push(';');
    }

    fn carry_out(&mut self, line: &Line, whole: &str) -> Said {
        let Some((first, rest)) = line.words.split_first() else {
            return Said::good(Vec::new(), None);
        };
        match first.as_str() {
            "kubectl" | "k" if !rest.is_empty() => self.kubectl(rest, whole),
            "cat" => {
                let Some(name) = rest.first() else {
                    return unknown(whole);
                };
                self.ask(&format!("cat {name}"));
                match self.papers.get(name) {
                    Some(text) => Said::good(text.lines().map(str::to_owned).collect(), None),
                    None => Said::bad(
                        format!("cat: {name}: No such file or directory"),
                        Note::Missing(name.clone()),
                    ),
                }
            }
            "ls" => {
                self.ask("ls");
                Said::good(self.papers.keys().cloned().collect(), None)
            }
            "sed" => self.sed(rest, whole),
            _ => unknown(whole),
        }
    }

    /// `sed -i 's/a/b/' file`.
    fn sed(&mut self, rest: &[String], whole: &str) -> Said {
        let (Some(what), Some(name)) = (rest.iter().find(|w| w.starts_with('s')), rest.last())
        else {
            return unknown(whole);
        };
        let mark = what.chars().nth(1).unwrap_or('/');
        let parts: Vec<&str> = what.split(mark).collect();
        let (Some(old), Some(new)) = (parts.get(1), parts.get(2)) else {
            return unknown(whole);
        };
        let Some(text) = self.papers.get_mut(name) else {
            return Said::bad(
                format!("sed: can't read {name}: No such file or directory"),
                Note::Missing(name.clone()),
            );
        };
        if old.is_empty() || !rest.iter().any(|w| w == "-i") {
            return unknown(whole);
        }
        let lines = text.split('\n').map(|l| l.replacen(old, new, 1));
        *text = lines.collect::<Vec<_>>().join("\n");
        Said::good(Vec::new(), Some(Note::Wrote(name.clone())))
    }

    fn kubectl(&mut self, all: &[String], whole: &str) -> Said {
        let words = Words::of(all);
        if let Some(space) = words.flag("n").filter(|n| *n != "default") {
            return not_found("namespaces", space);
        }
        let verb = words.plain.first().map_or("", String::as_str);
        match verb {
            "get" => {
                self.ask(&Self::asks(&words));
                self.get(&words)
            }
            "describe" => {
                let said = self.describe(&words);
                let (kind, names) = words.things(1);
                let who = self.known_as(&kind, &names, words.flag("l"));
                self.ask(&format!("describe {kind} {who}"));
                said
            }
            "logs" => {
                let (kind, names) = self.whose(&words);
                let who = self.known_as("pods", &names, words.flag("l"));
                let before = words.has("previous") || words.has("p");
                self.ask(&format!("logs {who} {before}"));
                self.logs(&kind, &names, before)
            }
            "exec" => self.exec(&words, whole),
            "delete" => self.delete(&words),
            "create" | "run" | "expose" => self.create(verb, &words, whole),
            "apply" => self.apply(&words, whole),
            "scale" => self.scale(&words),
            "set" => self.set(&words, whole),
            "rollout" => self.rollout(&words, whole),
            "label" => self.label(&words, whole),
            "patch" => self.patch(&words, whole),
            "cordon" | "uncordon" | "drain" => self.care_for(verb, &words),
            _ => unknown(whole),
        }
    }

    fn asks(words: &Words) -> String {
        let (kind, names) = words.things(1);
        let wide = words.flag("o").unwrap_or_default();
        let labels = words.has("show-labels");
        let by = words.flag("l").unwrap_or_default();
        format!("get {kind} {names:?} {wide} {labels} {by}")
    }

    /// The pods that are meant, by the Deployments they belong to: their own names are chance.
    fn known_as(&self, kind: &str, names: &[String], by: Option<&str>) -> String {
        let mut all: Vec<String> = match by {
            Some(by) => {
                let by = labels_of(by);
                let pods = self.pods.iter().filter(|p| fits(&by, &p.labels));
                pods.map(|p| p.owner.clone().unwrap_or_else(|| p.name.clone()))
                    .collect()
            }
            None => names
                .iter()
                .map(|name| match self.pod(name).filter(|_| kind == "pods") {
                    Some(pod) => pod.owner.clone().unwrap_or_else(|| pod.name.clone()),
                    None => name.clone(),
                })
                .collect(),
        };
        all.sort();
        all.dedup();
        all.join(",")
    }

    /// `logs shop-1`, `logs pod/shop-1`, `logs deploy/shop`, `logs -l app=shop`.
    fn whose(&self, words: &Words) -> (String, Vec<String>) {
        if let Some(by) = words.flag("l") {
            let by = labels_of(by);
            let mut found = self.pods.iter().filter(|p| fits(&by, &p.labels));
            return (
                "pods".into(),
                found.next().map(|p| p.name.clone()).into_iter().collect(),
            );
        }
        let Some(word) = words.plain.get(1) else {
            return (String::new(), Vec::new());
        };
        match word.split_once('/') {
            Some((kind, name)) => (kind_of(kind), vec![name.to_owned()]),
            None => ("pods".into(), vec![word.clone()]),
        }
    }

    /// The pod that is meant by a name of a pod or of a Deployment.
    pub(crate) fn meant(&self, kind: &str, name: &str) -> Result<&Pod, Said> {
        if kind == "deployments" {
            if self.deploy(name).is_none() {
                return Err(not_found(kind, name));
            }
            let own = self
                .pods
                .iter()
                .filter(|p| p.owner.as_deref() == Some(name));
            // One that works says more than one that waits.
            let best = own
                .filter(|p| !p.leaves())
                .max_by_key(|p| (p.ready, p.restarts));
            return best.ok_or_else(|| not_found("pods", name));
        }
        self.pod(name).ok_or_else(|| not_found("pods", name))
    }

    fn exec(&mut self, words: &Words, whole: &str) -> Said {
        let (kind, names) = self.whose(words);
        let Some(name) = names.first() else {
            return unknown(whole);
        };
        let pod = match self.meant(&kind, name) {
            Ok(pod) => pod.clone(),
            Err(said) => return said,
        };
        if pod.phase != Phase::Running {
            return Said::bad(
                format!(
                    "error: Internal error occurred: container not found (\"{}\")",
                    pod.template.container
                ),
                Note::Missing(pod.name),
            );
        }
        let inner: Vec<&str> = words.inner.iter().map(String::as_str).collect();
        let from = pod.owner.as_deref().unwrap_or(&pod.name).to_owned();
        self.ask(&format!("exec {from} {}", inner.last().unwrap_or(&"")));
        match inner.split_first() {
            Some((&("curl" | "wget"), rest)) => {
                let url = rest.iter().rev().find(|w| !w.starts_with('-'));
                url.map_or_else(|| unknown(whole), |url| self.visit(&pod, url))
            }
            Some((&"env", _)) => {
                let mut lines = vec![format!("HOSTNAME={}", pod.name)];
                for name in &pod.template.needs {
                    let data = self.configs.get(name).map(|c| &c.data);
                    lines.extend(data.into_iter().flatten().map(|(k, v)| format!("{k}={v}")));
                }
                Said::good(lines, None)
            }
            _ => unknown(whole),
        }
    }

    /// A visitor asks for a page.
    fn visit(&self, from: &Pod, url: &str) -> Said {
        let bare = url.trim_start_matches("http://");
        let host = bare.split('/').next().unwrap_or(bare);
        let page = bare
            .strip_prefix(host)
            .filter(|p| !p.is_empty())
            .unwrap_or("/");
        let (host, port) = match host.split_once(':') {
            Some((host, port)) => (host, port.parse().unwrap_or(80)),
            None => (host, 80),
        };
        let refused = |note| {
            Said::good(Vec::new(), None).fails(
                format!(
                    "curl: (7) Failed to connect to {host} port {port}: Could not connect to server"
                ),
                note,
            )
        };
        if ["localhost", "127.0.0.1"].contains(&host) {
            let it = program(&from.template);
            return match it.filter(|p| p.listens == Some(port)) {
                Some(it) if page == "/" => Said::line(it.says, Note::Answers(from.name.clone())),
                Some(_) => Said::line("<h1>404 Not Found</h1>", None),
                None => refused(Note::Wrong {
                    name: from.name.clone(),
                    target: port,
                }),
            };
        }
        let short = host.split('.').next().unwrap_or(host);
        let Some(service) = self.service(short) else {
            return Said::good(Vec::new(), None).fails(
                format!("curl: (6) Could not resolve host: {host}"),
                Note::Stranger(host.to_owned()),
            );
        };
        let Some(pod) = self.behind(service).find(|p| p.ready) else {
            return refused(Note::Nobody(service.name.clone()));
        };
        let it = program(&pod.template);
        match it.filter(|p| p.listens == Some(service.target) && port == service.port) {
            Some(it) => Said::line(it.says, Note::Answers(service.name.clone())),
            None => refused(Note::Wrong {
                name: service.name.clone(),
                target: if port == service.port {
                    service.target
                } else {
                    port
                },
            }),
        }
    }

    fn delete(&mut self, words: &Words) -> Said {
        if let Some(name) = words.flag("f") {
            let Some(text) = self.papers.get(name) else {
                return Said::bad(
                    format!("error: the path \"{name}\" does not exist"),
                    Note::Missing(name.to_owned()),
                );
            };
            let all: Vec<(String, String)> = sheets(text)
                .iter()
                .filter_map(|s| {
                    let kind = kind_of(&s.get("kind")?.to_lowercase());
                    Some((kind, s.get("metadata.name")?.to_owned()))
                })
                .collect();
            let mut lines = Vec::new();
            for (kind, name) in all {
                let said = self.remove(&kind, &name);
                if !said.ok {
                    return said;
                }
                lines.extend(said.lines);
            }
            return Said::good(lines, Some(Note::Removed(name.to_owned())));
        }
        let (kind, mut names) = words.things(1);
        let who = self.known_as(&kind, &names, words.flag("l"));
        self.ask(&format!("delete {kind} {who}"));
        if let Some(by) = words.flag("l") {
            let by = labels_of(by);
            let pods = self
                .pods
                .iter()
                .filter(|p| !p.leaves() && fits(&by, &p.labels));
            names = pods.map(|p| p.name.clone()).collect();
        }
        if words.has("all") && kind == "pods" {
            names = self.pods.iter().map(|p| p.name.clone()).collect();
        }
        if names.is_empty() {
            return Said::bad(
                "error: resource(s) were provided, but no name was specified",
                None,
            );
        }
        let mut whole = Said::good(Vec::new(), None);
        for name in names {
            let said = self.remove(&kind, &name);
            if !said.ok {
                return said;
            }
            whole.lines.extend(said.lines);
            whole.note = said.note;
        }
        whole
    }

    fn remove(&mut self, kind: &str, name: &str) -> Said {
        let note = match kind {
            "pods" => {
                let Some(pod) = self.pod(name).filter(|p| !p.leaves()) else {
                    return not_found(kind, name);
                };
                let owner = pod.owner.clone();
                self.dismiss(name);
                match owner {
                    Some(owner) => Note::Replaced(owner),
                    None => Note::Alone(name.to_owned()),
                }
            }
            "deployments" if self.deploy(name).is_some() => {
                self.deploys.retain(|d| d.name != name);
                let own = |p: &&Pod| p.owner.as_deref() == Some(name);
                let names: Vec<String> = self
                    .pods
                    .iter()
                    .filter(own)
                    .map(|p| p.name.clone())
                    .collect();
                for one in names {
                    self.dismiss(&one);
                }
                Note::Removed(name.to_owned())
            }
            "services" if self.service(name).is_some() => {
                self.services.retain(|s| s.name != name);
                Note::Removed(name.to_owned())
            }
            "configmaps" | "secrets" if self.configs.remove(name).is_some() => {
                Note::Removed(name.to_owned())
            }
            _ => return not_found(kind, name),
        };
        let what = one_of(kind);
        Said::line(
            format!("{what} \"{name}\" deleted from default namespace"),
            note,
        )
    }

    fn create(&mut self, verb: &str, words: &Words, whole: &str) -> Said {
        if verb == "create" && words.has("f") {
            return self.apply(words, whole);
        }
        let born = self.clock;
        let taken = |kind: &str, name: &str| {
            Said::bad(
                format!("Error from server (AlreadyExists): {kind} \"{name}\" already exists"),
                Note::Same(name.to_owned()),
            )
        };
        if verb == "run" {
            let (Some(name), Some(image)) = (words.plain.get(1), words.flag("image")) else {
                return required("image");
            };
            if self.pod(name).is_some() {
                return taken("pods", name);
            }
            let labels = words.flag("labels").map(labels_of);
            let template = Template {
                container: name.clone(),
                image: image.to_owned(),
                labels: labels.unwrap_or_else(|| labels_of(&format!("run={name}"))),
                cmd: words.inner.clone(),
                ..Template::default()
            };
            self.bear(None, &template);
            return Said::line(
                format!("pod/{name} created"),
                Note::Made {
                    name: name.clone(),
                    count: 1,
                },
            );
        }
        if verb == "expose" {
            let (kind, names) = words.things(1);
            let Some(deploy) = names.first().and_then(|n| self.deploy(n)) else {
                return not_found(&kind, names.first().map_or("", String::as_str));
            };
            let Some(port) = words.flag("port").and_then(|p| p.parse().ok()) else {
                return Said::bad(
                    "error: couldn't find port via --port flag or introspection",
                    None,
                );
            };
            let target = words.flag("target-port").and_then(|p| p.parse().ok());
            let service = Service {
                name: words.flag("name").unwrap_or(&deploy.name).to_owned(),
                selector: deploy.selector.clone(),
                port,
                target: target.unwrap_or(port),
                born,
            };
            if self.service(&service.name).is_some() {
                return taken("services", &service.name);
            }
            let line = format!("service/{} exposed", service.name);
            return Said::line(line, self.found(service));
        }
        let kind = kind_of(words.plain.get(1).map_or("", String::as_str));
        let secret = kind == "secrets";
        let Some(name) = words.plain.get(if secret { 3 } else { 2 }).cloned() else {
            return unknown(whole);
        };
        match kind.as_str() {
            "deployments" => {
                let Some(image) = words.flag("image") else {
                    return required("image");
                };
                if self.deploy(&name).is_some() {
                    return taken("deployments.apps", &name);
                }
                let container = image.split(':').next().unwrap_or(image);
                let labels = labels_of(&format!("app={name}"));
                let template = Template {
                    container: container.rsplit('/').next().unwrap_or(container).to_owned(),
                    image: image.to_owned(),
                    labels: labels.clone(),
                    cmd: words.inner.clone(),
                    ..Template::default()
                };
                let count = words
                    .flag("replicas")
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(1);
                self.deploys.push(Deploy {
                    name: name.clone(),
                    replicas: count,
                    selector: labels,
                    past: vec![(1, template.clone())],
                    template,
                    born,
                });
                Said::line(
                    format!("deployment.apps/{name} created"),
                    Note::Made { name, count },
                )
            }
            "configmaps" | "secrets" => {
                let all = words.flags.get("from-literal").into_iter().flatten();
                let data = all.filter_map(|one| one.split_once('='));
                let data = data.map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
                if self.configs.contains_key(&name) {
                    return taken(&kind, &name);
                }
                let what = one_of(&kind);
                self.configs
                    .insert(name.clone(), Config { secret, data, born });
                Said::line(format!("{what}/{name} created"), Note::Settings(name))
            }
            _ => unknown(whole),
        }
    }

    /// Puts a Service up and says how many pods it has found.
    fn found(&mut self, service: Service) -> Note {
        let count = self.behind(&service).count();
        let name = service.name.clone();
        self.services.retain(|s| s.name != name);
        self.services.push(service);
        Note::Service { name, count }
    }

    fn apply(&mut self, words: &Words, whole: &str) -> Said {
        let Some(name) = words.flag("f") else {
            return unknown(whole);
        };
        let Some(text) = self.papers.get(name) else {
            return Said::bad(
                format!("error: the path \"{name}\" does not exist"),
                Note::Missing(name.to_owned()),
            );
        };
        let mut said = Said::good(Vec::new(), None);
        for sheet in sheets(text) {
            let one = self.lay(&sheet);
            said.lines.extend(one.lines);
            said.ok &= one.ok;
            said.note = one.note.or(said.note);
        }
        said
    }

    /// Makes the cluster as one sheet says.
    fn lay(&mut self, sheet: &Sheet) -> Said {
        let get = |path: &str| sheet.get(path);
        let kind = kind_of(&get("kind").unwrap_or_default().to_lowercase());
        let Some(name) = get("metadata.name").map(str::to_owned) else {
            return Said::bad(
                "error: error validating data: metadata.name is missing",
                None,
            );
        };
        let born = self.clock;
        let verdict = |old: bool, same: bool| match (old, same) {
            (_, true) => "unchanged",
            (true, _) => "configured",
            _ => "created",
        };
        let what = one_of(&kind).to_owned();
        match kind.as_str() {
            "deployments" => {
                let template = template_of(sheet, "spec.template.");
                let count = get("spec.replicas")
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(1);
                let old = self.deploy(&name).cloned();
                let same = old
                    .as_ref()
                    .is_some_and(|d| d.template == template && d.replicas == count);
                let note = if old.is_some() {
                    self.revise(&name, |d| {
                        d.replicas = count;
                        d.template = template;
                    });
                    Note::Rolling(name.clone())
                } else {
                    self.deploys.push(Deploy {
                        name: name.clone(),
                        replicas: count,
                        selector: sheet.below("spec.selector.matchLabels"),
                        past: vec![(1, template.clone())],
                        template,
                        born,
                    });
                    Note::Made {
                        name: name.clone(),
                        count,
                    }
                };
                let note = if same { Note::Same(name.clone()) } else { note };
                Said::line(
                    format!("{what}/{name} {}", verdict(old.is_some(), same)),
                    note,
                )
            }
            "services" => {
                let port = get("spec.ports.0.port")
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(80);
                let target = get("spec.ports.0.targetPort").and_then(|p| p.parse().ok());
                let old = self.service(&name).cloned();
                let service = Service {
                    name: name.clone(),
                    selector: sheet.below("spec.selector"),
                    port,
                    target: target.unwrap_or(port),
                    born: old.as_ref().map_or(born, |s| s.born),
                };
                let same = old.as_ref() == Some(&service);
                let note = self.found(service);
                Said::line(
                    format!("{what}/{name} {}", verdict(old.is_some(), same)),
                    note,
                )
            }
            "configmaps" | "secrets" => {
                let config = Config {
                    secret: kind == "secrets",
                    data: sheet.below("data"),
                    born,
                };
                let old = self.configs.insert(name.clone(), config.clone());
                let same = old.as_ref().is_some_and(|o| o.data == config.data);
                let line = format!("{what}/{name} {}", verdict(old.is_some(), same));
                Said::line(line, Note::Settings(name))
            }
            _ => unknown(&kind),
        }
    }

    /// Changes a Deployment and writes down the new version, if it is one.
    fn revise(&mut self, name: &str, change: impl FnOnce(&mut Deploy)) -> bool {
        let Some(deploy) = self.deploys.iter_mut().find(|d| d.name == name) else {
            return false;
        };
        let before = deploy.clone();
        change(deploy);
        if deploy.template != before.template {
            let next = deploy.past.last().map_or(0, |(n, _)| *n) + 1;
            let template = deploy.template.clone();
            deploy.past.retain(|(_, t)| *t != template);
            deploy.past.push((next, template));
        }
        *deploy != before
    }

    fn scale(&mut self, words: &Words) -> Said {
        let (kind, names) = words.things(1);
        let Some(count) = words.flag("replicas").and_then(|n| n.parse().ok()) else {
            return required("replicas");
        };
        let Some(name) = names.first().filter(|n| self.deploy(n).is_some()).cloned() else {
            return not_found(&kind, names.first().map_or("", String::as_str));
        };
        self.revise(&name, |d| d.replicas = count);
        Said::line(
            format!("deployment.apps/{name} scaled"),
            Note::Scaled { name, count },
        )
    }

    fn set(&mut self, words: &Words, whole: &str) -> Said {
        let what = words.plain.get(1).map_or("", String::as_str);
        let (kind, names) = words.things(2);
        let Some((name, rest)) = names.split_first() else {
            return unknown(whole);
        };
        if what == "selector" {
            let Some(old) = self.service(name).cloned() else {
                return not_found("services", name);
            };
            let selector = rest.first().map(|l| labels_of(l)).unwrap_or_default();
            let note = self.found(Service { selector, ..old });
            return Said::line(format!("service/{name} selector updated"), note);
        }
        let Some(deploy) = self.deploy(name).cloned() else {
            return not_found(&kind, name);
        };
        let mut template = deploy.template;
        let done = match what {
            "image" => {
                for (container, image) in rest.iter().filter_map(|w| w.split_once('=')) {
                    if container != template.container && container != "*" {
                        return Said::bad(
                            format!("error: unable to find container named \"{container}\""),
                            Note::Missing(container.to_owned()),
                        );
                    }
                    template.image = image.to_owned();
                }
                "image updated"
            }
            "resources" => {
                for (key, value) in labels_of(words.flag("requests").unwrap_or_default()) {
                    if key == "cpu" {
                        template.cpu = cpu_of(&value).unwrap_or(template.cpu);
                    }
                }
                for (key, value) in labels_of(words.flag("limits").unwrap_or_default()) {
                    if key == "memory" {
                        template.memory = memory_of(&value).or(template.memory);
                    }
                }
                "resource requirements updated"
            }
            "env" => {
                let Some(from) = words.flag("from").and_then(|f| f.split_once('/')) else {
                    return unknown(whole);
                };
                if !self.configs.contains_key(from.1) {
                    return not_found(&kind_of(from.0), from.1);
                }
                if !template.needs.iter().any(|n| n == from.1) {
                    template.needs.push(from.1.to_owned());
                }
                "env updated"
            }
            _ => return unknown(whole),
        };
        if self.revise(name, |d| d.template = template) {
            Said::line(
                format!("deployment.apps/{name} {done}"),
                Note::Rolling(name.clone()),
            )
        } else {
            Said::good(Vec::new(), Some(Note::Same(name.clone())))
        }
    }

    fn rollout(&mut self, words: &Words, whole: &str) -> Said {
        let what = words.plain.get(1).cloned().unwrap_or_default();
        let (kind, names) = words.things(2);
        let name = names.first().cloned().unwrap_or_default();
        let Some(deploy) = self.deploy(&name).cloned() else {
            return not_found(&kind, &name);
        };
        match what.as_str() {
            "status" => {
                self.ask(&format!("rollout status {name}"));
                self.status(&deploy)
            }
            "history" => {
                self.ask(&format!("rollout history {name}"));
                let mut lines = vec![
                    format!("deployment.apps/{name} "),
                    "REVISION  CHANGE-CAUSE".into(),
                ];
                lines.extend(deploy.past.iter().map(|(n, _)| format!("{n:<10}<none>")));
                Said::good(lines, None)
            }
            "undo" => {
                let wanted = words
                    .flag("to-revision")
                    .and_then(|n| n.parse::<u32>().ok());
                let before = match wanted {
                    Some(n) => deploy.past.iter().find(|(m, _)| *m == n),
                    None => deploy.past.iter().rev().nth(1),
                };
                let Some((_, template)) = before.cloned() else {
                    return Said::bad("error: no rollout history found for deployment", None);
                };
                self.revise(&name, |d| d.template = template);
                Said::line(
                    format!("deployment.apps/{name} rolled back"),
                    Note::Back(name),
                )
            }
            "restart" => {
                self.revise(&name, |d| d.template.turn += 1);
                Said::line(
                    format!("deployment.apps/{name} restarted"),
                    Note::Rolling(name),
                )
            }
            _ => unknown(whole),
        }
    }

    /// `rollout status` waits until the update is through, so it tells the whole story at once.
    fn status(&self, deploy: &Deploy) -> Said {
        let name = &deploy.name;
        let mark = deploy.template.mark();
        let done = |c: &Self| {
            let own = c.pods.iter().filter(|p| p.owner.as_deref() == Some(name));
            let own = own.filter(|p| p.mark == mark && p.ready);
            own.count()
        };
        let mut then = self.clone();
        let mut lines = Vec::new();
        loop {
            let up = done(&then);
            if up < deploy.replicas {
                lines.push(format!(
                    "Waiting for deployment \"{name}\" rollout to finish: {up} of {} updated replicas are available...",
                    deploy.replicas
                ));
                lines.dedup();
            }
            if !then.tick() {
                break;
            }
        }
        if done(&then) >= deploy.replicas {
            lines.push(format!("deployment \"{name}\" successfully rolled out"));
            Said::good(lines, Some(Note::Through(name.clone())))
        } else {
            lines.push(format!(
                "error: deployment \"{name}\" exceeded its progress deadline"
            ));
            Said {
                ok: false,
                lines,
                note: Some(Note::Stuck(name.clone())),
            }
        }
    }

    fn label(&mut self, words: &Words, whole: &str) -> Said {
        let (kind, names) = words.things(1);
        if kind != "pods" {
            return unknown(whole);
        }
        let Some((name, rest)) = names.split_first() else {
            return unknown(whole);
        };
        let Some(pod) = self.pods.iter_mut().find(|p| p.name == *name) else {
            return not_found(&kind, name);
        };
        for one in rest {
            if let Some(key) = one.strip_suffix('-') {
                pod.labels.remove(key);
            } else if let Some((key, value)) = one.split_once('=') {
                if pod.labels.get(key).is_some_and(|v| v != value) && !words.has("overwrite") {
                    return Said::bad(
                        format!("error: '{key}' already has a value, and --overwrite is false"),
                        None,
                    );
                }
                pod.labels.insert(key.to_owned(), value.to_owned());
            }
        }
        // Without the labels of its Deployment nobody cares for it any more, and another one comes.
        let labels = pod.labels.clone();
        let owner = pod.owner.clone();
        let own = owner.as_ref().and_then(|o| self.deploy(o));
        let lost = own.is_some_and(|d| !fits(&d.selector, &labels));
        if lost && let Some(pod) = self.pods.iter_mut().find(|p| p.name == *name) {
            pod.owner = None;
        }
        let note = owner.filter(|_| lost).map(Note::Replaced);
        Said::line(format!("pod/{name} labeled"), note)
    }

    /// The one change of a Service that has no command of its own.
    fn patch(&mut self, words: &Words, whole: &str) -> Said {
        let (kind, names) = words.things(1);
        let name = names.first().cloned().unwrap_or_default();
        let change = words.flag("p").unwrap_or_default();
        let number = |key: &str| {
            let rest = change.split(&format!("\"{key}\"")).nth(1)?;
            let digits = rest.trim_start_matches([':', ' ']);
            let end = digits
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(digits.len());
            digits[..end].parse::<u16>().ok()
        };
        if kind != "services" || (number("port"), number("targetPort")) == (None, None) {
            return unknown(whole);
        }
        let Some(old) = self.service(&name).cloned() else {
            return not_found(&kind, &name);
        };
        let new = Service {
            port: number("port").unwrap_or(old.port),
            target: number("targetPort").unwrap_or(old.target),
            ..old
        };
        let note = self.found(new);
        Said::line(format!("service/{name} patched"), note)
    }

    fn care_for(&mut self, verb: &str, words: &Words) -> Said {
        let name = words.plain.get(1).cloned().unwrap_or_default();
        let name = name.rsplit('/').next().unwrap_or_default().to_owned();
        let Some(node) = self.nodes.iter_mut().find(|n| n.name == name) else {
            return not_found("nodes", &name);
        };
        node.closed = verb != "uncordon";
        let mut lines = vec![format!(
            "node/{name} {}",
            if verb == "uncordon" {
                "uncordoned"
            } else {
                "cordoned"
            }
        )];
        if verb != "drain" {
            let note = if verb == "cordon" {
                Note::Closed(name)
            } else {
                Note::Open(name)
            };
            return Said::good(lines, Some(note));
        }
        let here = |p: &&Pod| p.node.as_deref() == Some(&name) && !p.leaves();
        // A pod that nobody would make again is not thrown away without being told to.
        let alone = self.pods.iter().filter(here).find(|p| p.owner.is_none());
        if let Some(pod) = alone.filter(|_| !words.has("force")) {
            lines.push(format!(
                "error: cannot delete Pods that declare no controller (use --force to override): default/{}",
                pod.name
            ));
            let note = Some(Note::Alone(pod.name.clone()));
            return Said {
                ok: false,
                lines,
                note,
            };
        }
        let names: Vec<String> = self
            .pods
            .iter()
            .filter(here)
            .map(|p| p.name.clone())
            .collect();
        for one in names {
            lines.push(format!("evicting pod default/{one}"));
            self.dismiss(&one);
        }
        lines.push(format!("node/{name} drained"));
        Said::good(lines, Some(Note::Drained(name)))
    }
}

impl Said {
    /// What a program inside of a pod could not do.
    fn fails(mut self, line: String, note: Note) -> Self {
        let code = line
            .chars()
            .filter(char::is_ascii_digit)
            .take(1)
            .collect::<String>();
        self.lines.push(line);
        self.lines
            .push(format!("command terminated with exit code {code}"));
        self.ok = false;
        self.note = Some(note);
        self
    }
}

/// The pods a sheet asks for.
fn template_of(sheet: &Sheet, at: &str) -> Template {
    let get = |path: &str| sheet.get(&format!("{at}spec.containers.0.{path}"));
    let mut needs: Vec<String> = Vec::new();
    for end in [
        "configMapRef.name",
        "secretRef.name",
        "configMapKeyRef.name",
        "secretKeyRef.name",
    ] {
        needs.extend(sheet.ending(end));
    }
    needs.sort();
    needs.dedup();
    let probe = get("readinessProbe.httpGet.path").zip(get("readinessProbe.httpGet.port"));
    let cmd = sheet.below(&format!("{at}spec.containers.0.command"));
    Template {
        container: get("name").unwrap_or_default().to_owned(),
        image: get("image").unwrap_or_default().to_owned(),
        labels: sheet.below(&format!("{at}metadata.labels")),
        cmd: cmd.into_values().collect(),
        cpu: get("resources.requests.cpu").and_then(cpu_of).unwrap_or(0),
        memory: get("resources.limits.memory").and_then(memory_of),
        needs,
        probe: probe.and_then(|(path, port)| Some((path.to_owned(), port.parse().ok()?))),
        turn: 0,
    }
}
