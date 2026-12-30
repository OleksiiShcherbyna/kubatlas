//! What the machine is made of.

use std::collections::{BTreeMap, BTreeSet};

/// What lies at a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    File(String),
    Folder,
    /// Points somewhere else: `ln -s`.
    Link(String),
    /// Files packed into one: the names inside and what stands in them.
    Pack(BTreeMap<String, String>),
    /// A disk in `/dev`: how large it is, whether it has a file system, and what lies on it while
    /// it is not mounted.
    Disk {
        size: u64,
        ready: bool,
        inside: BTreeMap<String, Node>,
    },
}

/// A disk that is hung into a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub disk: String,
    /// What lay in the folder before. It is covered, not gone.
    pub under: BTreeMap<String, Node>,
}

/// A parcel of `apt`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Package {
    /// What the warehouse has.
    pub(crate) version: String,
    /// What the catalogue on this machine says of it.
    pub(crate) known: Option<String>,
    pub installed: Option<String>,
    pub held: bool,
    pub(crate) files: BTreeMap<String, String>,
}

/// A timer of systemd.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Timer {
    pub enabled: bool,
    pub runs: bool,
}

/// Another computer in the network.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Host {
    /// What its web server answers.
    pub page: String,
    /// The computer itself, where one can log in.
    pub inner: Option<Box<Linux>>,
}

/// An open `vim` or `nano`. While it is open, every line that is typed goes into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    pub path: String,
    pub nano: bool,
    /// Whether letters are letters, or commands.
    pub writes: bool,
    pub changed: bool,
    pub(crate) who: String,
    pub(crate) lines: Vec<String>,
    pub(crate) row: usize,
    pub(crate) asks: bool,
    pub(crate) was: Vec<Vec<String>>,
}

/// What `set` has switched on in a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Strict {
    pub stop: bool,
    pub unset: bool,
    pub pipe: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: Kind,
    pub mode: u16,
    pub owner: String,
    pub group: String,
    /// Bytes that nobody wants to see, for files that fill a disk.
    pub bulk: u64,
    /// How many days ago it was changed.
    pub age: u32,
    /// Its number on the disk. It stays the same when the file is moved.
    pub id: u32,
    /// The number of the file it was copied from.
    pub twin: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Runs,
    Sleeps,
    Stopped,
}

impl State {
    #[must_use]
    pub fn letter(self) -> char {
        match self {
            Self::Runs => 'R',
            Self::Sleeps => 'S',
            Self::Stopped => 'T',
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub user: String,
    pub cpu: u32,
    pub state: State,
    pub port: Option<u16>,
    /// A file it has open. Its room is free only once the process is gone.
    pub holds: Option<String>,
    /// Does not listen to a polite request.
    pub stubborn: bool,
    /// The service that keeps it.
    pub unit: Option<String>,
}

/// A service of systemd.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Unit {
    pub enabled: bool,
    pub failed: bool,
    /// The unit file as systemd has read it. Changes count only after `daemon-reload`.
    pub read: String,
    pub log: Vec<String>,
}

/// The whole machine, and who sits at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linux {
    /// By their whole path. `/` is always there.
    pub nodes: BTreeMap<String, Node>,
    pub at: String,
    /// Where `cd -` leads.
    pub(crate) before: Option<String>,
    pub me: String,
    /// Each with the groups they belong to, the own one first.
    pub users: BTreeMap<String, Vec<String>>,
    pub groups: BTreeSet<String>,
    pub processes: Vec<Process>,
    pub units: BTreeMap<String, Unit>,
    /// How large the disk is, where a lesson is about that.
    pub disk: Option<u64>,
    /// Whether rights are worth being shown.
    pub rights: bool,
    /// The name of this computer, where there are several.
    pub host: String,
    /// Who has logged in here.
    pub login: String,
    pub mounts: BTreeMap<String, Mount>,
    pub packages: BTreeMap<String, Package>,
    pub timers: BTreeMap<String, Timer>,
    pub editor: Option<Editor>,
    /// The other computers by their address, and what the big phone book says.
    pub hosts: BTreeMap<String, Host>,
    pub(crate) dns: BTreeMap<String, String>,
    /// The computer from which I came here, and the address I took.
    pub outer: Option<(String, Box<Linux>)>,
    pub(crate) vars: BTreeMap<String, String>,
    /// The number the last command left behind.
    pub(crate) code: u8,
    pub(crate) strict: Strict,
    pub(crate) deep: u8,
    /// Cron looks for programs in fewer places.
    pub(crate) cron: bool,
    pub(crate) next: u32,
    pub(crate) made: u32,
    /// What the last command printed, for questions that only want an answer.
    pub(crate) printed: String,
}

/// Something on the picture that can be pressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    Me,
    Folder(String),
    File(String),
    Process(u32),
    Unit(String),
    /// Another computer, by its address.
    Host(String),
    Disk,
}

/// The folder in which a path lies.
#[must_use]
pub fn above(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(at) => &path[..at],
    }
}

#[must_use]
pub fn last(path: &str) -> &str {
    path.rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("/")
}

/// `of` below `path`, or that path itself.
#[must_use]
pub fn within(of: &str, path: &str) -> bool {
    of == path || path == "/" || of.strip_prefix(path).is_some_and(|r| r.starts_with('/'))
}

impl Node {
    pub(crate) fn new(kind: Kind, owner: &str, group: &str) -> Self {
        let mode = match kind {
            Kind::Folder => 0o755,
            Kind::Link(_) => 0o777,
            _ => 0o644,
        };
        Self {
            kind,
            mode,
            owner: owner.to_owned(),
            group: group.to_owned(),
            bulk: 0,
            age: 0,
            id: 0,
            twin: None,
        }
    }

    #[must_use]
    pub fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.bulk
            + match &self.kind {
                Kind::File(text) => text.len() as u64,
                Kind::Folder | Kind::Disk { .. } => 0,
                Kind::Link(to) => to.len() as u64,
                // Packed things are smaller.
                Kind::Pack(all) => 60 + all.values().map(|t| t.len() as u64 / 4).sum::<u64>(),
            }
    }

    /// `-rw-r--r--`
    #[must_use]
    pub fn bits(&self) -> String {
        let mut out = String::from(match self.kind {
            Kind::Folder => "d",
            Kind::Link(_) => "l",
            Kind::Disk { .. } => "b",
            _ => "-",
        });
        for shift in [6, 3, 0] {
            for (bit, letter) in [(4, 'r'), (2, 'w'), (1, 'x')] {
                let set = self.mode >> shift & bit != 0;
                out.push(if set { letter } else { '-' });
            }
        }
        out
    }
}

/// `2.1G`, as `ls -h` and `du -h` write it.
#[must_use]
pub fn human(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["", "K", "M", "G"] {
        if value < 1024.0 {
            return if unit.is_empty() {
                format!("{bytes}")
            } else if value < 10.0 {
                format!("{value:.1}{unit}")
            } else {
                format!("{value:.0}{unit}")
            };
        }
        value /= 1024.0;
    }
    format!("{value:.1}T")
}

pub(crate) fn bytes(word: &str) -> Option<u64> {
    let digits = word.trim_end_matches(|c: char| !c.is_ascii_digit());
    let factor = match &word[digits.len()..] {
        "" | "c" => 1,
        "K" | "k" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        _ => return None,
    };
    digits.parse::<u64>().ok().map(|n| n * factor)
}

impl Default for Linux {
    fn default() -> Self {
        let nodes = [("/", "root"), ("/home", "root"), ("/home/anna", "anna")];
        let nodes = nodes.map(|(p, o)| {
            let id = p.len() as u32;
            let node = Node::new(Kind::Folder, o, o);
            (p.to_owned(), Node { id, ..node })
        });
        Self {
            nodes: BTreeMap::from(nodes),
            at: "/home/anna".into(),
            before: None,
            me: "anna".into(),
            users: BTreeMap::from([
                ("anna".into(), vec!["anna".into(), "sudo".into()]),
                ("root".into(), vec!["root".into()]),
            ]),
            groups: ["anna", "root", "sudo"].map(String::from).into(),
            processes: Vec::new(),
            units: BTreeMap::new(),
            disk: None,
            rights: false,
            host: String::new(),
            login: "anna".into(),
            mounts: BTreeMap::new(),
            packages: BTreeMap::new(),
            timers: BTreeMap::new(),
            editor: None,
            hosts: BTreeMap::new(),
            dns: BTreeMap::new(),
            outer: None,
            vars: BTreeMap::new(),
            code: 0,
            strict: Strict::default(),
            deep: 0,
            cron: false,
            next: 400,
            made: 10,
            printed: String::new(),
        }
    }
}

impl Linux {
    #[must_use]
    pub fn home(&self) -> String {
        if self.me == "root" {
            "/root".into()
        } else {
            format!("/home/{}", self.me)
        }
    }

    /// A word of a command as a whole path, without `.` and `..`.
    #[must_use]
    pub fn path(&self, word: &str) -> String {
        let whole = match word.strip_prefix('~') {
            Some(rest) => format!("{}{rest}", self.home()),
            None if word.starts_with('/') => word.to_owned(),
            None => format!("{}/{word}", self.at),
        };
        let mut parts: Vec<&str> = Vec::new();
        for part in whole.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                _ => parts.push(part),
            }
        }
        format!("/{}", parts.join("/"))
    }

    /// The other way round: as somebody would write it who stands here.
    #[must_use]
    pub fn word(&self, path: &str) -> String {
        if path == self.at {
            return ".".into();
        }
        if path == above(&self.at) {
            return "..".into();
        }
        let below = if self.at == "/" {
            path.strip_prefix('/')
        } else {
            path.strip_prefix(&self.at)
                .and_then(|r| r.strip_prefix('/'))
        };
        below.unwrap_or(path).to_owned()
    }

    /// What lies directly in a folder.
    pub fn inside(&self, folder: &str) -> impl Iterator<Item = (&String, &Node)> + use<'_> {
        let all = self.nodes.iter();
        let folder = folder.to_owned();
        all.filter(move |(path, _)| *path != "/" && above(path) == folder)
    }

    /// Follows links to the end.
    #[must_use]
    pub fn real(&self, path: &str) -> String {
        let mut at = path.to_owned();
        for _ in 0..8 {
            // A link in the middle of the way counts too.
            let mut whole = String::new();
            let mut turned = false;
            for part in at.split('/').filter(|p| !p.is_empty()) {
                let here = format!("{whole}/{part}");
                if !turned && let Some(Kind::Link(to)) = self.nodes.get(&here).map(|n| &n.kind) {
                    whole = if to.starts_with('/') {
                        to.clone()
                    } else {
                        format!("{whole}/{to}")
                    };
                    turned = true;
                } else {
                    whole = here;
                }
            }
            at = if whole.is_empty() { "/".into() } else { whole };
            if !turned {
                break;
            }
            let from_root = Self {
                at: "/".into(),
                ..Self::default()
            };
            at = from_root.path(&at);
        }
        at
    }

    #[must_use]
    pub fn node(&self, path: &str) -> Option<&Node> {
        self.nodes.get(&self.real(path))
    }

    /// Whether I may do that: 4 reads, 2 writes, 1 goes through.
    #[must_use]
    pub fn may(&self, node: &Node, what: u16) -> bool {
        if self.me == "root" {
            return true;
        }
        let groups = self.users.get(&self.me);
        let shift = if node.owner == self.me {
            6
        } else if groups.is_some_and(|g| g.contains(&node.group)) {
            3
        } else {
            0
        };
        node.mode >> shift & what == what
    }

    /// Whether the way to a path is open: each folder before it lets me through.
    #[must_use]
    pub fn way_to(&self, path: &str) -> bool {
        let mut at = above(path);
        loop {
            if self.nodes.get(at).is_some_and(|n| !self.may(n, 1)) {
                return false;
            }
            if at == "/" {
                return true;
            }
            at = above(at);
        }
    }

    /// All the bytes below a path, with what deleted files still hold.
    #[must_use]
    pub fn weight(&self, path: &str) -> u64 {
        let all = self.nodes.iter().filter(|(p, _)| within(p, path));
        all.map(|(_, n)| n.size()).sum()
    }

    /// How much of the disk is taken. A deleted file counts as long as somebody holds it.
    #[must_use]
    pub fn taken(&self) -> u64 {
        let held = self.processes.iter().filter_map(|p| p.holds.as_ref());
        let held = held.filter_map(|h| h.strip_prefix("deleted:"));
        self.weight("/") + held.filter_map(bytes).sum::<u64>()
    }

    /// Whether two machines are in the same state. Where I stand and the numbers of processes do
    /// not count.
    #[must_use]
    pub fn like(&self, other: &Self) -> bool {
        let same = |a: &Node, b: &Node| {
            let texts = match (&a.kind, &b.kind) {
                (Kind::File(a), Kind::File(b)) => a.trim_end() == b.trim_end(),
                (a, b) => a == b,
            };
            let rights = (a.mode, &a.owner, &a.group) == (b.mode, &b.owner, &b.group);
            texts && rights && a.bulk == b.bulk
        };
        let nodes = self.nodes.len() == other.nodes.len()
            && self.nodes.iter().all(|(path, node)| {
                let there = other.nodes.get(path);
                there.is_some_and(|there| same(node, there))
            });
        let processes = |of: &Self| {
            let all = of.processes.iter();
            let mut all: Vec<_> = all
                .map(|p| {
                    (
                        p.name.clone(),
                        p.user.clone(),
                        p.state.letter(),
                        p.holds.clone(),
                        p.port,
                    )
                })
                .collect();
            all.sort();
            all
        };
        let units = |of: &Self| {
            let all = of.units.iter();
            let all = all.map(|(n, u)| (n.clone(), u.enabled, u.failed, of.stale(n)));
            // One that was only looked at is nothing new.
            all.filter(|u| u.1 || u.2 || u.3).collect::<Vec<_>>()
        };
        let packages = |of: &Self| {
            let all = of.packages.values();
            let one = |p: &Package| (p.known.clone(), p.installed.clone(), p.held);
            all.map(one).collect::<Vec<_>>()
        };
        let timers = |of: &Self| {
            let all = of.timers.iter().filter(|(_, t)| t.enabled || t.runs);
            all.map(|(n, t)| (n.clone(), t.clone())).collect::<Vec<_>>()
        };
        let editor = |of: &Self| {
            let one = of.editor.as_ref();
            one.map(|e| (e.path.clone(), e.nano, e.writes, e.lines.clone()))
        };
        let hosts = self.hosts.iter().all(|(address, host)| {
            let there = other.hosts.get(address).and_then(|h| h.inner.as_ref());
            match (&host.inner, there) {
                (Some(a), Some(b)) => a.like(b),
                (a, b) => a.is_some() == b.is_some(),
            }
        });
        let outer = match (&self.outer, &other.outer) {
            (Some((_, a)), Some((_, b))) => a.like(b),
            (a, b) => a.is_none() && b.is_none(),
        };
        nodes
            && hosts
            && outer
            && self.host == other.host
            && self.mounts.keys().eq(other.mounts.keys())
            && packages(self) == packages(other)
            && timers(self) == timers(other)
            && editor(self) == editor(other)
            && self.users == other.users
            && self.groups == other.groups
            && processes(self) == processes(other)
            && units(self) == units(other)
    }

    /// Whether the last command said the same here and there.
    #[must_use]
    pub fn says_like(&self, other: &Self) -> bool {
        // A process has another number here than there, but the same name.
        let word = |of: &Self, word: &str| {
            let one = of.processes.iter().find(|p| p.pid.to_string() == word);
            one.map_or_else(|| word.to_owned(), |p| p.name.clone())
        };
        let words = |of: &Self| -> Vec<Vec<String>> {
            let lines = of.printed.lines();
            lines
                .map(|l| l.split_whitespace().map(|w| word(of, w)).collect())
                .collect()
        };
        !self.printed.trim().is_empty() && words(self) == words(other)
    }
}
