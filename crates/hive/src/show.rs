//! What `kubectl` prints.

use kubatlas_dock::sum;
use kubatlas_dock::words::table;

use crate::kubectl::{Words, labels_of, not_found};
use crate::model::{
    Cluster, Deploy, Fault, Labels, Node, Note, Phase, Pod, Said, Service, fits, program, signs,
};

const VERSION: &str = "v1.37.4";

/// `app=shop,tier=front`, or `<none>`.
pub(crate) fn written(labels: &Labels) -> String {
    if labels.is_empty() {
        return "<none>".into();
    }
    let all = labels.iter().map(|(k, v)| format!("{k}={v}"));
    all.collect::<Vec<_>>().join(",")
}

impl Pod {
    /// The word under STATUS.
    #[must_use]
    pub fn status(&self) -> String {
        let word = match &self.phase {
            Phase::Waiting => "Pending",
            Phase::Coming => "ContainerCreating",
            Phase::Running => "Running",
            Phase::Leaving => "Terminating",
            Phase::Failed(Fault::Image) => "ErrImagePull",
            Phase::Backing(Fault::Image) => "ImagePullBackOff",
            Phase::Failed(Fault::Config(_)) | Phase::Backing(Fault::Config(_)) => {
                "CreateContainerConfigError"
            }
            Phase::Failed(Fault::Memory) => "OOMKilled",
            Phase::Failed(Fault::Crash(0)) => "Completed",
            Phase::Failed(Fault::Crash(_)) => "Error",
            Phase::Backing(_) => "CrashLoopBackOff",
        };
        word.into()
    }
}

impl Service {
    fn address(&self) -> String {
        let mark = sum(&self.name);
        format!("10.43.{}.{}", mark % 250, mark / 250 % 250)
    }
}

impl Cluster {
    fn age(&self, born: u32) -> String {
        let seconds = (self.clock.saturating_sub(born) + 1) * 4;
        if seconds < 120 {
            format!("{seconds}s")
        } else {
            format!("{}m", seconds / 60)
        }
    }

    pub(crate) fn get(&self, words: &Words) -> Said {
        let (kinds, names) = words.things(1);
        if kinds == "all" {
            let mut lines = Vec::new();
            for (kind, short) in [
                ("pods", "pod/"),
                ("services", "service/"),
                ("deployments", "deployment.apps/"),
                ("replicasets", "replicaset.apps/"),
            ] {
                let rows = self.rows(kind, &[], words, short);
                if rows.len() > 1 {
                    if !lines.is_empty() {
                        lines.push(String::new());
                    }
                    lines.extend(table(&rows));
                }
            }
            return Said::good(lines, None);
        }
        let mut lines = Vec::new();
        for kind in kinds.split(',') {
            let kind = crate::kubectl::kind_of(kind);
            let rows = self.rows(&kind, &names, words, "");
            if rows.is_empty() {
                return Said::bad(
                    format!("error: the server doesn't have a resource type \"{kind}\""),
                    Note::Unknown(kind),
                );
            }
            if rows.len() == 1 {
                if let Some(name) = names.first() {
                    return not_found(&kind, name);
                }
                lines.push("No resources found in default namespace.".into());
                continue;
            }
            lines.extend(table(&rows));
        }
        Said::good(lines, None)
    }

    /// The table with its head. No head: this kind is not known.
    fn rows(&self, kind: &str, names: &[String], words: &Words, before: &str) -> Vec<Vec<String>> {
        let wide = words.flag("o") == Some("wide");
        let by = words.flag("l").map(labels_of);
        let wanted = |name: &str| names.is_empty() || names.iter().any(|n| n == name);
        let chosen = |labels: &Labels| by.as_ref().is_none_or(|by| fits(by, labels));
        let head = |all: &str| all.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let named = |name: &str| format!("{before}{name}");
        let mut rows = Vec::new();
        match kind {
            "pods" => {
                let mut top = head("NAME READY STATUS RESTARTS AGE");
                if wide {
                    top.extend(head("IP NODE"));
                }
                if words.has("show-labels") {
                    top.push("LABELS".into());
                }
                rows.push(top);
                for pod in self
                    .pods
                    .iter()
                    .filter(|p| wanted(&p.name) && chosen(&p.labels))
                {
                    let mut row = vec![
                        named(&pod.name),
                        format!("{}/1", u8::from(pod.ready)),
                        pod.status(),
                        pod.restarts.to_string(),
                        self.age(pod.born),
                    ];
                    if wide {
                        let node = pod.node.clone();
                        let address = node.as_ref().map(|_| pod.address());
                        row.push(address.unwrap_or_else(|| "<none>".into()));
                        row.push(node.unwrap_or_else(|| "<none>".into()));
                    }
                    if words.has("show-labels") {
                        let mut labels = pod.labels.clone();
                        if pod.owner.is_some() {
                            labels.insert("pod-template-hash".into(), signs(pod.mark, 10));
                        }
                        row.push(written(&labels));
                    }
                    rows.push(row);
                }
            }
            "deployments" => {
                let mut top = head("NAME READY UP-TO-DATE AVAILABLE AGE");
                if wide {
                    top.extend(head("CONTAINERS IMAGES SELECTOR"));
                }
                rows.push(top);
                for deploy in self.deploys.iter().filter(|d| wanted(&d.name)) {
                    if !chosen(&deploy.selector) {
                        continue;
                    }
                    let ready = self.ready(&deploy.name);
                    let new = self.of(deploy, deploy.template.mark()).count();
                    let mut row = vec![
                        named(&deploy.name),
                        format!("{ready}/{}", deploy.replicas),
                        new.to_string(),
                        ready.to_string(),
                        self.age(deploy.born),
                    ];
                    if wide {
                        row.push(deploy.template.container.clone());
                        row.push(deploy.template.image.clone());
                        row.push(written(&deploy.selector));
                    }
                    rows.push(row);
                }
            }
            "replicasets" => {
                rows.push(head("NAME DESIRED CURRENT READY AGE"));
                for deploy in &self.deploys {
                    for (_, template) in &deploy.past {
                        let mark = template.mark();
                        let own: Vec<&Pod> = self.of(deploy, mark).collect();
                        let count = own.len();
                        let ready = own.iter().filter(|p| p.ready).count();
                        rows.push(vec![
                            named(&format!("{}-{}", deploy.name, signs(mark, 10))),
                            count.to_string(),
                            count.to_string(),
                            ready.to_string(),
                            self.age(deploy.born),
                        ]);
                    }
                }
            }
            "services" => {
                let mut top = head("NAME TYPE CLUSTER-IP EXTERNAL-IP PORT(S) AGE");
                if wide {
                    top.push("SELECTOR".into());
                }
                rows.push(top);
                for service in self.services.iter().filter(|s| wanted(&s.name)) {
                    let mut row = vec![
                        named(&service.name),
                        "ClusterIP".into(),
                        service.address(),
                        "<none>".into(),
                        format!("{}/TCP", service.port),
                        self.age(service.born),
                    ];
                    if wide {
                        row.push(written(&service.selector));
                    }
                    rows.push(row);
                }
            }
            "endpoints" => {
                rows.push(head("NAME ENDPOINTS AGE"));
                for service in self.services.iter().filter(|s| wanted(&s.name)) {
                    let port = service.target;
                    let all = self.behind(service).filter(|p| p.ready);
                    let all: Vec<_> = all.map(|p| format!("{}:{port}", p.address())).collect();
                    rows.push(vec![
                        service.name.clone(),
                        list(&all, "<none>"),
                        self.age(service.born),
                    ]);
                }
            }
            "endpointslices" => {
                rows.push(head("NAME ADDRESSTYPE PORTS ENDPOINTS AGE"));
                let of = by
                    .as_ref()
                    .and_then(|b| b.get("kubernetes.io/service-name"));
                for service in &self.services {
                    if of.is_some_and(|name| *name != service.name) {
                        continue;
                    }
                    let all: Vec<_> = self
                        .behind(service)
                        .filter(|p| p.ready)
                        .map(Pod::address)
                        .collect();
                    let port = if all.is_empty() {
                        "<unset>".into()
                    } else {
                        service.target.to_string()
                    };
                    rows.push(vec![
                        format!("{}-{}", service.name, signs(sum(&service.name), 5)),
                        "IPv4".into(),
                        port,
                        list(&all, "<unset>"),
                        self.age(service.born),
                    ]);
                }
            }
            "nodes" => {
                rows.push(head("NAME STATUS ROLES AGE VERSION"));
                for node in self.nodes.iter().filter(|n| wanted(&n.name)) {
                    rows.push(vec![
                        node.name.clone(),
                        standing(node),
                        "<none>".into(),
                        "41d".into(),
                        VERSION.into(),
                    ]);
                }
            }
            "configmaps" | "secrets" => {
                let secret = kind == "secrets";
                rows.push(head(if secret {
                    "NAME TYPE DATA AGE"
                } else {
                    "NAME DATA AGE"
                }));
                for (name, config) in &self.configs {
                    if config.secret != secret || !wanted(name) {
                        continue;
                    }
                    let mut row = vec![name.clone()];
                    if secret {
                        row.push("Opaque".into());
                    }
                    row.push(config.data.len().to_string());
                    row.push(self.age(config.born));
                    rows.push(row);
                }
            }
            "events" => {
                rows.push(head("TYPE REASON OBJECT MESSAGE"));
                for pod in &self.pods {
                    for (sort, reason, words) in self.story(pod) {
                        rows.push(vec![
                            sort.into(),
                            reason.into(),
                            format!("pod/{}", pod.name),
                            words,
                        ]);
                    }
                }
            }
            _ => {}
        }
        rows
    }

    /// The pods of one version of a Deployment.
    fn of<'a>(&'a self, deploy: &'a Deploy, mark: u32) -> impl Iterator<Item = &'a Pod> {
        let own = move |p: &&Pod| p.owner.as_deref() == Some(&deploy.name) && p.mark == mark;
        self.pods.iter().filter(own).filter(|p| !p.leaves())
    }

    /// Why no node takes it.
    fn refusal(&self, pod: &Pod) -> String {
        let all = self.nodes.len();
        let count = |sort: &dyn Fn(&Node) -> bool| self.nodes.iter().filter(|n| sort(n)).count();
        let closed = count(&|n| n.closed);
        let silent = count(&|n| !n.closed && !n.alive);
        let full =
            count(&|n| !n.closed && n.alive && self.promised(&n.name) + pod.template.cpu > n.cpu);
        let mut why = Vec::new();
        if full > 0 {
            why.push(format!("{full} Insufficient cpu"));
        }
        if silent > 0 {
            why.push(format!(
                "{silent} node(s) had untolerated taint {{node.kubernetes.io/unreachable: }}"
            ));
        }
        if closed > 0 {
            why.push(format!("{closed} node(s) were unschedulable"));
        }
        format!("0/{all} nodes are available: {}.", why.join(", "))
    }

    /// What has happened to a pod: the sort, the reason, and the words.
    fn story(&self, pod: &Pod) -> Vec<(&'static str, &'static str, String)> {
        let mut all = Vec::new();
        let image = &pod.template.image;
        let name = &pod.template.container;
        let Some(node) = &pod.node else {
            return vec![("Warning", "FailedScheduling", self.refusal(pod))];
        };
        all.push((
            "Normal",
            "Scheduled",
            format!("Successfully assigned default/{} to {node}", pod.name),
        ));
        all.push(("Normal", "Pulling", format!("Pulling image \"{image}\"")));
        let fault = match &pod.phase {
            Phase::Failed(fault) | Phase::Backing(fault) => Some(fault),
            _ => None,
        };
        match fault {
            Some(Fault::Image) => {
                all.push((
                    "Warning",
                    "Failed",
                    format!("Failed to pull image \"{image}\": {image}: not found"),
                ));
                all.push((
                    "Normal",
                    "BackOff",
                    format!("Back-off pulling image \"{image}\""),
                ));
                return all;
            }
            Some(Fault::Config(missing)) => {
                all.push((
                    "Normal",
                    "Pulled",
                    format!("Successfully pulled image \"{image}\""),
                ));
                let sort = if self.configs.get(missing).is_some_and(|c| c.secret) {
                    "secret"
                } else {
                    "configmap"
                };
                all.push((
                    "Warning",
                    "Failed",
                    format!("Error: {sort} \"{missing}\" not found"),
                ));
                return all;
            }
            _ => {}
        }
        if pod.phase == Phase::Coming {
            return all;
        }
        all.push((
            "Normal",
            "Pulled",
            format!("Successfully pulled image \"{image}\""),
        ));
        all.push(("Normal", "Started", format!("Container started: {name}")));
        if matches!(fault, Some(Fault::Crash(_) | Fault::Memory)) {
            all.push((
                "Warning",
                "BackOff",
                format!(
                    "Back-off restarting failed container {name} in pod {}",
                    pod.name
                ),
            ));
        }
        if pod.phase == Phase::Running
            && !pod.ready
            && let Some((path, port)) = &pod.template.probe
        {
            let listens = program(&pod.template).and_then(|p| p.listens);
            let words = if listens == Some(*port) {
                "HTTP probe failed with statuscode: 404".to_owned()
            } else {
                format!(
                    "Get \"http://{}:{port}{path}\": connect: connection refused",
                    pod.address()
                )
            };
            all.push((
                "Warning",
                "Unhealthy",
                format!("Readiness probe failed: {words}"),
            ));
        }
        all
    }

    pub(crate) fn describe(&self, words: &Words) -> Said {
        let (kind, names) = words.things(1);
        if kind == "pods" {
            let by = words.flag("l").map(labels_of);
            let found = self.pods.iter().filter(|p| match &by {
                Some(by) => fits(by, &p.labels),
                None => names.is_empty() || names.contains(&p.name),
            });
            let mut lines = Vec::new();
            for pod in found {
                if !lines.is_empty() {
                    lines.push(String::new());
                }
                lines.extend(self.about_pod(pod));
            }
            if lines.is_empty() {
                return not_found(&kind, names.first().map_or("", String::as_str));
            }
            return Said::good(lines, None);
        }
        let name = names.first().map_or("", String::as_str);
        let said = match kind.as_str() {
            "nodes" => {
                let mut all = self
                    .nodes
                    .iter()
                    .filter(|n| name.is_empty() || n.name == name);
                all.next().map(|n| self.about_node(n))
            }
            "services" => self.service(name).map(|s| {
                let port = s.target;
                let all = self.behind(s).filter(|p| p.ready);
                let all: Vec<_> = all.map(|p| format!("{}:{port}", p.address())).collect();
                vec![
                    format!("Name:         {}", s.name),
                    format!("Selector:     {}", written(&s.selector)),
                    "Type:         ClusterIP".into(),
                    format!("IP:           {}", s.address()),
                    format!("Port:         {}/TCP", s.port),
                    format!("TargetPort:   {port}/TCP"),
                    format!("Endpoints:    {}", all.join(",")),
                ]
            }),
            "deployments" => self.deploy(name).map(|d| {
                let new = self.of(d, d.template.mark()).count();
                let ready = self.ready(name);
                let mut lines = vec![
                    format!("Name:         {}", d.name),
                    format!("Selector:     {}", written(&d.selector)),
                    format!(
                        "Replicas:     {} desired | {new} updated | {ready} available",
                        d.replicas
                    ),
                    "Strategy:     RollingUpdate (25% max unavailable, 25% max surge)".into(),
                    format!("Image:        {}", d.template.image),
                ];
                lines.extend(
                    d.template
                        .needs
                        .iter()
                        .map(|n| format!("Env from:     {n}")),
                );
                lines
            }),
            "configmaps" | "secrets" => self.configs.get(name).map(|config| {
                let mut lines = vec![format!("Name:  {name}"), "Data".into(), "====".into()];
                for (key, value) in &config.data {
                    lines.push(if config.secret {
                        format!("{key}:  {} bytes", value.len())
                    } else {
                        format!("{key}: {value}")
                    });
                }
                lines
            }),
            _ => None,
        };
        match said {
            Some(lines) => Said::good(lines, None),
            None => not_found(&kind, name),
        }
    }

    fn about_pod(&self, pod: &Pod) -> Vec<String> {
        let node = pod.node.clone().unwrap_or_else(|| "<none>".into());
        let mut lines = vec![
            format!("Name:         {}", pod.name),
            format!("Node:         {node}"),
            format!("Labels:       {}", written(&pod.labels)),
            format!("Status:       {}", pod.status()),
            format!("Image:        {}", pod.template.image),
        ];
        if pod.template.cpu > 0 {
            lines.push(format!("Requests:     cpu {}m", pod.template.cpu));
        }
        if let Some(most) = pod.template.memory {
            lines.push(format!("Limits:       memory {most}Mi"));
        }
        let last = match &pod.phase {
            Phase::Failed(Fault::Crash(0)) | Phase::Backing(Fault::Crash(0)) => {
                Some(("Completed", 0))
            }
            Phase::Failed(Fault::Crash(code)) | Phase::Backing(Fault::Crash(code)) => {
                Some(("Error", *code))
            }
            Phase::Failed(Fault::Memory) | Phase::Backing(Fault::Memory) => {
                Some(("OOMKilled", 137))
            }
            _ => None,
        };
        if let Some((reason, code)) = last {
            lines.push(format!(
                "Last State:   Terminated, Reason: {reason}, Exit Code: {code}"
            ));
        }
        lines.push("Events:".into());
        let rows: Vec<Vec<String>> = self
            .story(pod)
            .into_iter()
            .map(|(sort, reason, words)| vec![format!("  {sort}"), reason.into(), words])
            .collect();
        lines.extend(table(&rows));
        lines
    }

    fn about_node(&self, node: &Node) -> Vec<String> {
        let here = self
            .pods
            .iter()
            .filter(|p| p.node.as_deref() == Some(&node.name));
        let promised = self.promised(&node.name);
        let mut lines = vec![
            format!("Name:              {}", node.name),
            format!("Unschedulable:     {}", node.closed),
            "Conditions:".into(),
            "  MemoryPressure   False   KubeletHasSufficientMemory".into(),
            "  DiskPressure     False   KubeletHasNoDiskPressure".into(),
            if node.alive {
                "  Ready            True    KubeletReady".into()
            } else {
                "  Ready            Unknown NodeStatusUnknown".into()
            },
            format!("Non-terminated Pods: ({} in total)", here.count()),
            "Allocated resources:".into(),
        ];
        let share = promised * 100 / node.cpu.max(1);
        lines.push(format!("  cpu  {promised}m ({share}%) of {}m", node.cpu));
        lines
    }

    pub(crate) fn logs(&self, kind: &str, names: &[String], before: bool) -> Said {
        let name = names.first().map_or("", String::as_str);
        let pod = match self.meant(kind, name) {
            Ok(pod) => pod,
            Err(said) => return said,
        };
        let waits = |why: &str| {
            Said::bad(
                format!(
                    "Error from server (BadRequest): container \"{}\" in pod \"{}\" is waiting to start: {why}",
                    pod.template.container, pod.name
                ),
                None,
            )
        };
        match &pod.phase {
            Phase::Waiting => return waits("no node has taken the pod"),
            Phase::Coming => return waits("ContainerCreating"),
            Phase::Failed(Fault::Image) | Phase::Backing(Fault::Image) => {
                return waits("trying and failing to pull image");
            }
            Phase::Failed(Fault::Config(_)) | Phase::Backing(Fault::Config(_)) => {
                return waits("CreateContainerConfigError");
            }
            _ => {}
        }
        if before && pod.restarts == 0 {
            return Said::bad(
                format!(
                    "Error from server (BadRequest): previous terminated container \"{}\" in pod \"{}\" not found",
                    pod.template.container, pod.name
                ),
                None,
            );
        }
        let mut lines = program(&pod.template).map(|p| p.logs).unwrap_or_default();
        if matches!(
            pod.phase,
            Phase::Failed(Fault::Memory) | Phase::Backing(Fault::Memory)
        ) {
            // It had no time for last words.
            lines.truncate(1);
        }
        Said::good(lines.into_iter().map(str::to_owned).collect(), None)
    }
}

fn standing(node: &Node) -> String {
    let word = if node.alive { "Ready" } else { "NotReady" };
    if node.closed {
        format!("{word},SchedulingDisabled")
    } else {
        word.into()
    }
}

/// A few of them, and how many more there are.
fn list(all: &[String], none: &str) -> String {
    match all.len() {
        0 => none.into(),
        1..=3 => all.join(","),
        many => format!("{} + {} more...", all[..3].join(","), many - 3),
    }
}
