//! What there is in the cluster.

use std::collections::BTreeMap;

use kubatlas_dock::sum;

pub type Labels = BTreeMap<String, String>;

/// How the pods of a Deployment are to be.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Template {
    /// The name of the container.
    pub container: String,
    pub image: String,
    pub labels: Labels,
    pub cmd: Vec<String>,
    /// In thousandths of a processor.
    pub cpu: u32,
    /// The most memory it may take, in MiB.
    pub memory: Option<u32>,
    /// The ConfigMaps and Secrets it takes its variables from.
    pub needs: Vec<String>,
    /// The page the readiness probe asks for, and the port.
    pub probe: Option<(String, u16)>,
    /// Counts `rollout restart`.
    pub turn: u32,
}

impl Template {
    /// Two pods with the same mark are of the same version.
    #[must_use]
    pub fn mark(&self) -> u32 {
        sum(&format!("{self:?}"))
    }
}

/// How a program behaves, which stands in its image.
pub(crate) struct Program {
    /// The port on which it listens.
    pub listens: Option<u16>,
    /// In MiB.
    pub takes: u32,
    /// What it answers to a visitor.
    pub says: String,
    pub logs: Vec<&'static str>,
    /// It ends at once, with this number.
    pub ends: Option<u8>,
}

/// What lies in the registry. Nothing if there is no such image.
pub(crate) fn program(of: &Template) -> Option<Program> {
    let (name, tag) = of.image.split_once(':').unwrap_or((&of.image, "latest"));
    let known: &[&str] = match name {
        "nginx" => &["latest", "alpine", "1.27", "1.28", "1.29"],
        "httpd" => &["latest", "2.4"],
        "redis" => &["latest", "8", "8.2"],
        "busybox" => &["latest", "1.37"],
        "curlimages/curl" => &["latest", "8.16.0"],
        "shop" => &["1.0", "2.0", "2.1"],
        _ => &[],
    };
    if !known.contains(&tag) {
        return None;
    }
    let stays = of.cmd.iter().any(|w| w.contains("sleep"));
    let mut it = Program {
        listens: None,
        takes: 20,
        says: String::new(),
        logs: Vec::new(),
        ends: None,
    };
    match name {
        "nginx" => {
            it.listens = Some(80);
            it.says = "<h1>Welcome to nginx!</h1>".into();
            it.logs = vec!["start worker processes"];
        }
        "httpd" => {
            it.listens = Some(80);
            it.says = "<h1>It works!</h1>".into();
            it.logs = vec!["resuming normal operations"];
        }
        "redis" => {
            it.listens = Some(6379);
            it.logs = vec!["Ready to accept connections tcp"];
        }
        "shop" => {
            it.listens = Some(8080);
            it.takes = 60;
            it.says = format!("shop {tag}: open for business");
            it.logs = vec!["reading the menu", "open for business on port 8080"];
            // The newest one wants to be told where its menu is.
            if tag == "2.1" && of.needs.is_empty() {
                it.logs = vec![
                    "reading the menu",
                    "error: MENU is not set, nothing to sell",
                ];
                it.ends = Some(1);
            }
        }
        // Without a command there is nothing for it to do.
        _ if !stays => it.ends = Some(0),
        _ => {}
    }
    if stays {
        it.listens = None;
        it.logs = Vec::new();
    }
    Some(it)
}

/// Why a pod does not come up.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// There is no such image.
    Image,
    /// A ConfigMap or Secret with this name is missing.
    Config(String),
    /// The program ends, with this number.
    Crash(u8),
    /// It took more memory than it may.
    Memory,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// No node has taken it yet.
    Waiting,
    /// Its image is fetched and its container is made.
    Coming,
    Running,
    /// It has just failed, and it will be tried again.
    Failed(Fault),
    /// The pauses between two tries get longer.
    Backing(Fault),
    /// It is asked to go.
    Leaving,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pod {
    pub name: String,
    /// The Deployment it belongs to.
    pub owner: Option<String>,
    pub mark: u32,
    pub template: Template,
    pub labels: Labels,
    pub node: Option<String>,
    /// Its cell in the hive of the node, which it keeps as long as it lives.
    pub place: usize,
    pub phase: Phase,
    pub ready: bool,
    pub restarts: u32,
    /// The number of its birth.
    pub number: u32,
    pub born: u32,
}

impl Pod {
    #[must_use]
    pub fn leaves(&self) -> bool {
        self.phase == Phase::Leaving
    }

    /// The five signs at the end of its name.
    #[must_use]
    pub fn short(&self) -> &str {
        match &self.owner {
            Some(_) => self.name.rsplit('-').next().unwrap_or(&self.name),
            None => &self.name,
        }
    }

    pub(crate) fn address(&self) -> String {
        let node = self.node.as_deref().unwrap_or_default();
        format!("10.42.{}.{}", sum(node) % 7, 5 + self.number % 240)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deploy {
    pub name: String,
    pub replicas: usize,
    pub selector: Labels,
    pub template: Template,
    /// The versions so far, the newest last, with their numbers.
    pub past: Vec<(u32, Template)>,
    pub born: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    pub selector: Labels,
    pub port: u16,
    pub target: u16,
    pub born: u32,
}

/// A ConfigMap or a Secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub secret: bool,
    pub data: BTreeMap<String, String>,
    pub born: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    /// It takes no new pods.
    pub closed: bool,
    /// Its kubelet reports.
    pub alive: bool,
    /// In thousandths of a processor.
    pub cpu: u32,
}

/// What can be pressed and carried.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot {
    Pod(String),
    Deploy(String),
    Service(String),
    Node(String),
    Config(String),
    /// A file beside us.
    Paper(String),
    /// Where the pods without a node wait.
    Queue,
    /// The whole cluster.
    Field,
    /// Where things are taken away.
    Scrap,
}

/// What is worth a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Made {
        name: String,
        count: usize,
    },
    Scaled {
        name: String,
        count: usize,
    },
    /// A pod was taken away, and its Deployment makes another one.
    Replaced(String),
    /// Nobody makes this pod again.
    Alone(String),
    Rolling(String),
    Back(String),
    /// The update is through.
    Through(String),
    /// The update stands still.
    Stuck(String),
    Service {
        name: String,
        count: usize,
    },
    Settings(String),
    Closed(String),
    Open(String),
    Drained(String),
    Removed(String),
    Answers(String),
    /// The name of a Service is not known.
    Stranger(String),
    /// No pod is behind the Service.
    Nobody(String),
    /// The Service leads to a port where nobody listens.
    Wrong {
        name: String,
        target: u16,
    },
    Same(String),
    Wrote(String),
    Missing(String),
    Unknown(String),
}

/// What a line has led to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    pub ok: bool,
    pub lines: Vec<String>,
    pub note: Option<Note>,
}

impl Said {
    pub(crate) fn good(lines: Vec<String>, note: Option<Note>) -> Self {
        Self {
            ok: true,
            lines,
            note,
        }
    }

    pub(crate) fn line(line: impl Into<String>, note: impl Into<Option<Note>>) -> Self {
        Self::good(vec![line.into()], note.into())
    }

    pub(crate) fn bad(line: impl Into<String>, note: impl Into<Option<Note>>) -> Self {
        Self {
            ok: false,
            lines: vec![line.into()],
            note: note.into(),
        }
    }
}

/// Everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cluster {
    pub nodes: Vec<Node>,
    pub deploys: Vec<Deploy>,
    pub pods: Vec<Pod>,
    pub services: Vec<Service>,
    pub configs: BTreeMap<String, Config>,
    /// The files beside us.
    pub papers: BTreeMap<String, String>,
    /// How many pods there have been.
    pub(crate) count: u32,
    /// How many small steps were made.
    pub(crate) clock: u32,
    /// The lines that changed something.
    pub(crate) journal: Vec<String>,
    /// What was asked last, in one form for all spellings.
    pub(crate) asked: String,
}

/// A name as Kubernetes makes them: without vowels, so that no word comes out.
pub(crate) fn signs(mut of: u32, long: usize) -> String {
    let all = b"bcdfghjklmnpqrstvwxz2456789";
    let mut name = String::new();
    for _ in 0..long {
        name.push(char::from(all[(of >> 5) as usize % all.len()]));
        of = sum(&of.to_string());
    }
    name
}

/// Whether all the labels that are looked for are there.
pub(crate) fn fits(selector: &Labels, labels: &Labels) -> bool {
    !selector.is_empty() && selector.iter().all(|(k, v)| labels.get(k) == Some(v))
}

impl Cluster {
    /// With what was done before. `@node name cpu` adds a node, `@file name text` writes a file.
    ///
    /// # Errors
    /// Where one of the lines fails.
    pub fn begin<'a>(lines: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let mut it = Self::default();
        it.meanwhile(lines)?;
        Ok(it)
    }

    /// What others do.
    ///
    /// # Errors
    /// Where one of the lines fails.
    pub fn meanwhile<'a>(
        &mut self,
        lines: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), String> {
        for line in lines {
            if let Some(rest) = line.strip_prefix("@file ") {
                let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
                self.papers.insert(name.into(), text.replace("\\n", "\n"));
            } else if let Some(rest) = line.strip_prefix("@node ") {
                let (name, cpu) = rest.split_once(' ').unwrap_or((rest, "2000"));
                self.nodes.push(Node {
                    name: name.into(),
                    closed: false,
                    alive: true,
                    cpu: cpu.parse().map_err(|_| line.to_owned())?,
                });
            } else {
                let said = self.run(line);
                if !said.ok {
                    return Err(format!("{line}: {}", said.lines.join("\n")));
                }
            }
            self.settle();
        }
        self.asked.clear();
        self.journal.clear();
        Ok(())
    }

    /// Whether every Deployment of the goal is there, as large and with all its pods ready.
    #[must_use]
    pub fn serves(&self, goal: &Self) -> bool {
        let there = |want: &Deploy| {
            let own = self
                .pods
                .iter()
                .filter(|p| p.owner.as_ref() == Some(&want.name));
            let own: Vec<_> = own.collect();
            let deploy = self.deploys.iter().find(|d| d.name == want.name);
            deploy.is_some_and(|d| d.replicas >= want.replicas)
                && own.len() >= want.replicas
                && own.iter().all(|p| p.ready)
        };
        goal.deploys.iter().all(there)
    }

    /// Whether the same things stand in the same places, whatever the pods are called.
    #[must_use]
    pub fn like(&self, other: &Self) -> bool {
        let deploys = |c: &Self| {
            let mut all: Vec<_> = c
                .deploys
                .iter()
                .map(|d| (d.name.clone(), d.replicas, format!("{:?}", d.template)))
                .collect();
            all.sort();
            all
        };
        let pods = |c: &Self| {
            let closed = |p: &Pod| {
                c.nodes
                    .iter()
                    .any(|n| n.closed && Some(&n.name) == p.node.as_ref())
            };
            let mut all: Vec<_> = c
                .pods
                .iter()
                .map(|p| {
                    let name = p.owner.clone().unwrap_or_else(|| p.name.clone());
                    (
                        name,
                        p.mark,
                        p.phase.clone(),
                        p.ready,
                        p.labels.clone(),
                        closed(p),
                    )
                })
                .collect();
            all.sort();
            all
        };
        let services = |c: &Self| {
            let mut all: Vec<_> = c
                .services
                .iter()
                .map(|s| (s.name.clone(), s.selector.clone(), s.port, s.target))
                .collect();
            all.sort();
            all
        };
        let configs = |c: &Self| -> Vec<_> {
            let all = c.configs.iter();
            all.map(|(n, c)| (n.clone(), c.secret, c.data.clone()))
                .collect()
        };
        deploys(self) == deploys(other)
            && pods(self) == pods(other)
            && services(self) == services(other)
            && configs(self) == configs(other)
            && self.nodes == other.nodes
            && self.papers == other.papers
    }

    /// Whether the same was asked last.
    #[must_use]
    pub fn says_like(&self, other: &Self) -> bool {
        self.asked == other.asked
    }

    /// Whether nothing has happened between the two, not even to a single pod.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        let names = |c: &Self| c.pods.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        self.like(other) && names(self) == names(other)
    }

    #[must_use]
    pub fn pod(&self, name: &str) -> Option<&Pod> {
        self.pods.iter().find(|p| p.name == name)
    }

    #[must_use]
    pub fn deploy(&self, name: &str) -> Option<&Deploy> {
        self.deploys.iter().find(|d| d.name == name)
    }

    #[must_use]
    pub fn service(&self, name: &str) -> Option<&Service> {
        self.services.iter().find(|s| s.name == name)
    }

    #[must_use]
    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.name == name)
    }

    /// The pods a Service leads to. `ready` are those that get visitors.
    pub fn behind<'a>(&'a self, service: &'a Service) -> impl Iterator<Item = &'a Pod> {
        let all = self.pods.iter().filter(|p| !p.leaves());
        all.filter(|p| fits(&service.selector, &p.labels))
    }

    /// Those of a Deployment that are ready.
    #[must_use]
    pub fn ready(&self, deploy: &str) -> usize {
        let own = |p: &&Pod| p.owner.as_deref() == Some(deploy);
        self.pods.iter().filter(own).filter(|p| p.ready).count()
    }

    /// Whether the port of a Service is one where its pods listen.
    #[must_use]
    pub fn hears(&self, service: &Service) -> bool {
        self.behind(service).all(|p| {
            let port = program(&p.template).and_then(|it| it.listens);
            port == Some(service.target)
        })
    }
}
