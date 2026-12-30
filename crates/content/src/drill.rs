//! Short commands typed from memory.
//!
//! Nothing has to run for that: a command is read the way its program reads it, and what counts
//! is what it does. The order of the flags, short forms and quotes make no difference.

mod shell;
mod tools;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::Language;

/// What several commands are about.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Topic {
    /// Unique within its subject.
    pub id: String,
    en: String,
    uk: String,
    ru: String,
}

impl Topic {
    /// Its name.
    #[must_use]
    pub fn name(&self, language: Language) -> &str {
        match language {
            Language::English => &self.en,
            Language::Ukrainian => &self.uk,
            Language::Russian => &self.ru,
        }
    }
}

/// A command to be typed.
#[derive(Debug, Clone, Deserialize)]
pub struct Drill {
    /// Unique.
    pub id: String,
    /// The subject it belongs to.
    #[serde(default)]
    pub subject: String,
    /// The topic it belongs to.
    pub topic: String,
    /// Commands that do it. The first one is shown.
    pub answers: Vec<String>,
    en: String,
    uk: String,
    ru: String,
}

#[derive(Deserialize)]
struct Sheet {
    subject: String,
    topic: Vec<Topic>,
    drill: Vec<Drill>,
}

fn sheets() -> Vec<Sheet> {
    // Read by a test on every build.
    crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/drills"))).unwrap_or_default()
}

/// The topics of the commands of each subject, in their order.
#[must_use]
pub fn topics() -> BTreeMap<String, Vec<Topic>> {
    let sheets = sheets().into_iter();
    sheets.map(|s| (s.subject, s.topic)).collect()
}

/// What a typed command lacks, or has too much of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slip {
    /// This is missing.
    Missing(String),
    /// This does not belong there.
    Extra(String),
}

impl Drill {
    /// Those that come with the program.
    #[must_use]
    pub fn built_in() -> Vec<Self> {
        let named = |sheet: Sheet| {
            let subject = sheet.subject;
            sheet.drill.into_iter().map(move |d| Self {
                subject: subject.clone(),
                ..d
            })
        };
        sheets().into_iter().flat_map(named).collect()
    }

    /// The command in a few words, for a key: `get pods`, `compose up`. What is known shows its
    /// flags too, `get pods -A`; before that they would give the answer away.
    #[must_use]
    pub fn key(&self, known: bool) -> String {
        const TWO: [&str; 20] = [
            "get",
            "describe",
            "compose",
            "network",
            "volume",
            "mod",
            "tool",
            "create",
            "rollout",
            "auth",
            "set",
            "config",
            "top",
            "label",
            "stash",
            "remote",
            "bisect",
            "worktree",
            "repo",
            "dependency",
        ];
        let words = split(self.answers.first().map_or("", String::as_str));
        let plain: Vec<&String> = words.iter().take_while(|w| !w.starts_with('-')).collect();
        // Among many programs its name says the most.
        if self.subject == "linux" && !plain.first().is_some_and(|w| *w == "systemctl") {
            let mut key: Vec<&str> = plain.iter().take(1).map(|w| w.as_str()).collect();
            if known {
                key.extend(words.iter().skip(1).map(String::as_str).take(1));
            }
            return key.join(" ");
        }
        let long = plain.get(1).is_some_and(|w| TWO.contains(&w.as_str()));
        let mut key: Vec<&str> = match plain.as_slice() {
            [program] => vec![program],
            [_, rest @ ..] => rest
                .iter()
                .take(1 + usize::from(long))
                .map(|w| w.as_str())
                .collect(),
            [] => Vec::new(),
        };
        if known {
            let flags = words.iter().take_while(|w| *w != "--");
            let flags = flags.filter(|w| w.starts_with('-'));
            key.extend(flags.filter_map(|w| w.split('=').next()).take(2));
        }
        key.join(" ")
    }

    /// What is to be done, as Markdown.
    #[must_use]
    pub fn words(&self, language: Language) -> &str {
        match language {
            Language::English => &self.en,
            Language::Ukrainian => &self.uk,
            Language::Russian => &self.ru,
        }
    }

    /// The question whether the program knows this answer with all its flags. It changes nothing.
    /// Go and the programs of Linux have no such question.
    #[must_use]
    pub fn question(&self, answer: &str) -> Option<String> {
        match self.subject.as_str() {
            "docker" => Some(tools::ask_docker(answer)),
            // Most programs of Linux would do it instead of answering.
            "go" | "linux" => None,
            "git" => Some(shell::ask_git(answer)),
            // What follows a lone `--` is meant for the program in the container.
            _ => Some(match answer.split_once(" -- ") {
                Some((own, _)) => format!("{own} --help"),
                None => format!("{answer} --help"),
            }),
        }
    }

    /// What is wrong with a command. Nothing: it does what was asked for.
    #[must_use]
    pub fn slips(&self, typed: &str) -> Vec<Slip> {
        let typed = Line::read(typed);
        let all = self.answers.iter().map(|a| Line::read(a).beside(&typed));
        // Measured by the answer it comes closest to.
        all.min_by_key(Vec::len).unwrap_or_default()
    }
}

/// A command, taken apart.
#[derive(Debug, PartialEq, Eq)]
struct Line {
    /// What stands without a flag, in its order.
    words: Vec<String>,
    flags: BTreeMap<String, BTreeSet<String>>,
    /// What follows `--`: the command for the container.
    after: Vec<String>,
    /// What this program writes before the name of a flag.
    dashes: &'static str,
}

/// The names a kind goes by, the usual one first.
const KINDS: [&[&str]; 25] = [
    &["pod", "pods", "po"],
    &[
        "deployment",
        "deployments",
        "deploy",
        "deployments.apps",
        "deployment.apps",
    ],
    &["service", "services", "svc"],
    &["namespace", "namespaces", "ns"],
    &["node", "nodes", "no"],
    &["configmap", "configmaps", "cm"],
    &["secret", "secrets"],
    &["serviceaccount", "serviceaccounts", "sa"],
    &["statefulset", "statefulsets", "sts"],
    &["daemonset", "daemonsets", "ds"],
    &["replicaset", "replicasets", "rs"],
    &["job", "jobs"],
    &["cronjob", "cronjobs", "cj"],
    &["ingress", "ingresses", "ing"],
    &["networkpolicy", "networkpolicies", "netpol"],
    &["event", "events", "ev"],
    &["persistentvolume", "persistentvolumes", "pv"],
    &["persistentvolumeclaim", "persistentvolumeclaims", "pvc"],
    &["storageclass", "storageclasses", "sc"],
    &["role", "roles"],
    &["rolebinding", "rolebindings"],
    &["clusterrole", "clusterroles"],
    &["clusterrolebinding", "clusterrolebindings"],
    &["quota", "resourcequota", "resourcequotas"],
    &["horizontalpodautoscaler", "horizontalpodautoscalers", "hpa"],
];

/// Flags that stand alone. All others are followed by a value.
const ALONE: [&str; 20] = [
    "all-namespaces",
    "stdin",
    "tty",
    "watch",
    "previous",
    "follow",
    "force",
    "now",
    "rm",
    "overwrite",
    "show-labels",
    "ignore-daemonsets",
    "delete-emptydir-data",
    "all-containers",
    "current",
    "recursive",
    "no-headers",
    "all",
    "quiet",
    "timestamps",
];

fn kind(word: &str) -> Option<&'static str> {
    let word = word.to_ascii_lowercase();
    let found = KINDS.iter().find(|names| names.contains(&word.as_str()))?;
    found.first().copied()
}

/// Splits a line as a shell does, without the quotes.
fn split(line: &str) -> Vec<String> {
    let (mut out, mut word, mut open, mut within) = (Vec::new(), String::new(), None, false);
    let mut signs = line.chars();
    while let Some(sign) = signs.next() {
        match (sign, open) {
            ('\'' | '"', None) => (open, within) = (Some(sign), true),
            (_, Some(quote)) if sign == quote => open = None,
            ('\\', None | Some('"')) => word.extend(signs.next()),
            (_, None) if sign.is_whitespace() => {
                if within {
                    out.push(std::mem::take(&mut word));
                }
                within = false;
            }
            _ => {
                word.push(sign);
                within = true;
            }
        }
    }
    if within {
        out.push(word);
    }
    out
}

/// The long name of a short flag. Some mean something else with another command.
fn long(short: char, verb: &str) -> Option<&'static str> {
    Some(match short {
        'A' => "all-namespaces",
        'n' => "namespace",
        'l' if verb == "run" => "labels",
        'l' => "selector",
        'o' => "output",
        'f' if verb == "logs" => "follow",
        'f' => "filename",
        'c' => "container",
        'i' => "stdin",
        't' => "tty",
        'w' => "watch",
        'p' if verb == "patch" => "patch",
        'p' => "previous",
        'k' => "kustomize",
        'L' => "label-columns",
        'R' => "recursive",
        'q' => "quiet",
        _ => return None,
    })
}

impl Line {
    fn read(line: &str) -> Self {
        // The first word that sets no variable is the program.
        let program = split(line).into_iter().find(|w| !w.contains('='));
        match program.as_deref() {
            Some("docker" | "docker-compose") => return tools::docker(line).0,
            Some("go" | "gofmt") => return tools::go(line),
            Some(name) if shell::knows(name) => return shell::read(line),
            _ => {}
        }
        let mut all = split(line).into_iter();
        let mut whole = Self {
            words: Vec::new(),
            flags: BTreeMap::new(),
            after: Vec::new(),
            dashes: "--",
        };
        let mut verb = String::new();
        while let Some(word) = all.next() {
            if word == "--" {
                whole.after = all.collect();
                break;
            }
            if let Some(flag) = word.strip_prefix("--") {
                let (name, value) = match flag.split_once('=') {
                    Some((name, value)) => (name.to_owned(), Some(value.to_owned())),
                    None if ALONE.contains(&flag) => (flag.to_owned(), None),
                    None => (flag.to_owned(), all.next()),
                };
                whole.flag(&name, value.as_deref().unwrap_or("true"));
                continue;
            }
            if let Some(flags) = word.strip_prefix('-').filter(|f| !f.is_empty()) {
                let mut signs = flags.chars();
                while let Some(sign) = signs.next() {
                    let Some(name) = long(sign, &verb) else {
                        whole.words.push(word.clone());
                        break;
                    };
                    if ALONE.contains(&name) {
                        whole.flag(name, "true");
                        continue;
                    }
                    // What follows it is its value: `-nshop`, `-n=shop` or `-n shop`.
                    let rest = signs.as_str();
                    let rest = rest.strip_prefix('=').unwrap_or(rest);
                    let value = if rest.is_empty() {
                        all.next().unwrap_or_default()
                    } else {
                        rest.to_owned()
                    };
                    whole.flag(name, &value);
                    break;
                }
                continue;
            }
            if whole.words.len() == 1 {
                verb.clone_from(&word);
            }
            whole.word(&word, &verb);
        }
        whole.tidy(&verb);
        whole
    }

    fn word(&mut self, word: &str, verb: &str) {
        if self.words.is_empty() {
            let word = if word == "k" { "kubectl" } else { word };
            self.words.push(word.into());
            return;
        }
        // What is asked about in `explain` begins with a kind.
        if verb == "explain"
            && let Some((head, rest)) = word.split_once('.')
        {
            let head = kind(head).unwrap_or(head);
            self.words.push(format!("{head}.{rest}"));
            return;
        }
        match word.split_once('/') {
            Some((head, name)) if verb != "cp" && kind(head).is_some() => {
                self.words.extend(kind(head).map(str::to_owned));
                self.words.push(name.into());
            }
            _ => self.words.push(kind(word).map_or(word, |k| k).into()),
        }
    }

    fn flag(&mut self, name: &str, value: &str) {
        // Lists: their order does not matter, and each value may have a flag of its own.
        let list = [
            "verb",
            "resource",
            "selector",
            "labels",
            "hard",
            "resource-name",
        ];
        let values = self.flags.entry(name.into()).or_default();
        if list.contains(&name) {
            let named = |v: &str| match name {
                "resource" => kind(v).unwrap_or(v).to_owned(),
                _ => v.to_owned(),
            };
            values.extend(value.split(',').map(named));
        } else if name == "from" {
            let head = value.split_once('/').and_then(|(k, n)| Some((kind(k)?, n)));
            values.insert(head.map_or(value.into(), |(k, n)| format!("{k}/{n}")));
        } else {
            values.insert(value.into());
        }
    }

    /// What may be left out is left out.
    fn tidy(&mut self, verb: &str) {
        let taken = match verb {
            "logs" | "exec" | "port-forward" | "attach" => "pod",
            "drain" | "cordon" | "uncordon" => "node",
            _ => return,
        };
        if self.words.get(2).is_some_and(|w| w == taken) && self.words.len() > 3 {
            self.words.remove(2);
        }
    }

    /// Everything in it, one after the other, as it would be written.
    fn parts(&self) -> Vec<String> {
        let flags = self.flags.iter().flat_map(|(name, values)| {
            // `GOOS=linux` is no flag but a variable.
            let variable = name.starts_with(|c: char| c.is_ascii_uppercase());
            let dashes = match self.dashes {
                _ if variable && name.len() > 1 => "",
                "--" if name.len() == 1 => "-",
                dashes => dashes,
            };
            values.iter().map(move |value| match value.as_str() {
                "true" => format!("{dashes}{name}"),
                _ => format!("{dashes}{name}={value}"),
            })
        });
        flags.collect()
    }

    /// What another line lacks beside this one, and what it has too much of.
    fn beside(&self, other: &Self) -> Vec<Slip> {
        let mut slips = Vec::new();
        for (mine, theirs) in [(&self.words, &other.words), (&self.after, &other.after)] {
            if mine == theirs {
                continue;
            }
            let lacks = mine.iter().filter(|w| !theirs.contains(w));
            slips.extend(lacks.cloned().map(Slip::Missing));
            let extra = theirs.iter().filter(|w| !mine.contains(w));
            slips.extend(extra.cloned().map(Slip::Extra));
            // All the words are there, in another order or a different number of times.
            if mine.iter().all(|w| theirs.contains(w)) && theirs.iter().all(|w| mine.contains(w)) {
                slips.push(Slip::Missing(mine.join(" ")));
            }
        }
        let (mine, theirs) = (self.parts(), other.parts());
        let lacks = mine.iter().filter(|f| !theirs.contains(f));
        slips.extend(lacks.cloned().map(Slip::Missing));
        let extra = theirs.iter().filter(|f| !mine.contains(f));
        slips.extend(extra.cloned().map(Slip::Extra));
        slips
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        Line::read(a).beside(&Line::read(b)).is_empty()
    }

    #[test]
    fn what_does_the_same_counts_the_same() {
        for (a, b) in [
            ("kubectl get pods -A", "k get po --all-namespaces"),
            (
                "kubectl get pods -n shop -o wide",
                "k  -nshop get pod -owide",
            ),
            (
                "kubectl exec -it web-0 -- sh",
                "k exec pod/web-0 -t -i -- sh",
            ),
            (
                "kubectl get deployment web -o yaml",
                "k get deploy/web --output=yaml",
            ),
            ("kubectl run web --image=nginx", "k run --image nginx web"),
            (
                "kubectl get pods -l a=b,c=d",
                "k get po --selector 'c=d,a=b'",
            ),
            (
                "kubectl create role r --verb=get,list --resource=pods",
                "k create role r --verb=list --verb=get --resource po",
            ),
            ("kubectl logs web-0 -p", "kubectl logs --previous web-0"),
            ("kubectl explain pod.spec", "k explain po.spec"),
            (
                "kubectl drain worker-1 --force",
                "k drain node/worker-1 --force=true",
            ),
            (
                "kubectl create cronjob t --schedule='*/5 * * * *' -- date",
                "k create cj t --schedule=\"*/5 * * * *\" -- date",
            ),
        ] {
            assert!(
                same(a, b),
                "{a} | {b}: {:?} {:?}",
                Line::read(a),
                Line::read(b)
            );
        }
    }

    #[test]
    fn what_does_something_else_does_not_count() {
        for (a, b) in [
            ("kubectl get pods -A", "kubectl get pods"),
            ("kubectl get pods", "get pods"),
            ("kubectl exec -it web-0 -- sh", "kubectl exec web-0 -- sh"),
            ("kubectl logs web-0 -f", "kubectl logs web-0 -p"),
            ("kubectl label node a disk-", "kubectl label node a disk"),
            ("kubectl cp a:/b c", "kubectl cp c a:/b"),
            (
                "kubectl create job a -- echo b",
                "kubectl create job a -- echo",
            ),
        ] {
            assert!(!same(a, b), "{a} | {b}");
        }
        let slips = Line::read("kubectl scale deploy web --replicas=5")
            .beside(&Line::read("k scale deploy web --replicas=3"));
        let is = [
            Slip::Missing("--replicas=5".into()),
            Slip::Extra("--replicas=3".into()),
        ];
        assert_eq!(slips, is);
    }

    #[test]
    fn unfinished_lines_are_no_trouble() {
        for line in [
            "",
            "k",
            "k get -n",
            "k get --",
            "k get 'po",
            "k get -",
            "k \\",
            "k -z x",
        ] {
            let _ = Line::read(line);
        }
    }

    #[test]
    fn the_drills_are_whole() {
        let all = Drill::built_in();
        assert!(all.len() >= 50, "{}", all.len());
        let topics = topics();
        for drill in &all {
            let known = &topics[&drill.subject];
            assert!(known.iter().any(|t| t.id == drill.topic), "{}", drill.id);
            assert!(!drill.key(false).is_empty(), "{}", drill.id);
        }
        for (subject, topics) in &topics {
            let used = |t: &Topic| all.iter().any(|d| &d.subject == subject && d.topic == t.id);
            assert!(topics.iter().all(used), "{subject}");
        }
        let ids: BTreeSet<_> = all.iter().map(|d| &d.id).collect();
        assert_eq!(ids.len(), all.len());
        for drill in &all {
            let programs: &[&str] = match drill.subject.as_str() {
                "kubernetes" => &["kubectl "],
                "docker" => &["docker "],
                "go" => &["go ", "gofmt "],
                "git" => &["git "],
                "helm" => &["helm ", "kubectl "],
                "linux" => {
                    let program = split(&drill.answers[0]).remove(0);
                    assert!(shell::knows(&program), "{program}");
                    continue;
                }
                other => panic!("{other}"),
            };
            for language in Language::ALL {
                let words = drill.words(language);
                assert!(!words.is_empty() && words.matches('`').count() % 2 == 0);
            }
            for answer in &drill.answers {
                assert!(drill.slips(answer).is_empty(), "{answer}");
                let own = split(answer).into_iter().find(|w| !w.contains('='));
                let own = format!("{} ", own.unwrap());
                assert!(programs.contains(&own.as_str()), "{answer}");
            }
            assert!(
                !drill.slips(&format!("{}help", programs[0])).is_empty(),
                "{}",
                drill.id
            );
        }
    }
}
