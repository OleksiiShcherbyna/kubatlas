//! What there is in the harbor.

use std::collections::{BTreeMap, BTreeSet};

/// Paths and what stands in them.
pub type Files = BTreeMap<String, String>;

/// One sheet of an image: what a line of the Dockerfile has added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    /// The line that made it.
    pub line: String,
    /// Two sheets with the same mark are the same sheet.
    pub mark: u32,
    /// In megabytes.
    pub size: u32,
}

/// An image: sheets on top of each other, and what is started from it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Image {
    /// `nginx:1.29`. None are left when a newer one has taken the name.
    pub names: Vec<String>,
    pub sheets: Vec<Sheet>,
    /// How many of its sheets came out of the cache when it was built last.
    pub cached: usize,
    /// The port on which its program listens.
    pub port: Option<u16>,
    pub env: BTreeMap<String, String>,
    pub cmd: Vec<String>,
    pub user: String,
    pub files: Files,
}

impl Image {
    /// What tells it from all others.
    #[must_use]
    pub fn mark(&self) -> u32 {
        self.sheets.last().map_or(0, |s| s.mark)
    }

    #[must_use]
    pub fn size(&self) -> u32 {
        self.sheets.iter().map(|s| s.size).sum()
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.names.first().map_or("<none>", String::as_str)
    }
}

/// How a container is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Created,
    Running,
    Paused,
    /// With this number.
    Exited(u8),
}

/// A volume or a folder of the computer that is hung into a container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    /// The name of a volume, or a path that begins with `/` or `.`.
    pub from: String,
    pub to: String,
    pub fixed: bool,
}

impl Mount {
    #[must_use]
    pub fn is_volume(&self) -> bool {
        !self.from.starts_with(['/', '.'])
    }
}

/// A container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Freight {
    pub name: String,
    pub id: String,
    pub image: String,
    pub mark: u32,
    pub state: State,
    /// Outside and inside.
    pub ports: Vec<(u16, u16)>,
    /// Where its program listens.
    pub listens: Option<u16>,
    pub nets: BTreeSet<String>,
    pub mounts: Vec<Mount>,
    pub env: BTreeMap<String, String>,
    pub cmd: Vec<String>,
    pub user: String,
    pub logs: Vec<String>,
    /// What was written into it, and is gone with it.
    pub files: Files,
    pub memory: Option<String>,
    pub restart: Option<String>,
    pub remove: bool,
    /// The file of Compose it comes from.
    pub project: Option<String>,
    /// The line that made it.
    pub origin: String,
}

impl Freight {
    #[must_use]
    pub fn runs(&self) -> bool {
        self.state == State::Running
    }
}

/// A network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Net {
    pub name: String,
    pub inner: bool,
}

/// What can be pressed and carried.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot {
    /// By its name, or `#` and its mark where it has none.
    Image(String),
    Freight(String),
    Net(String),
    Volume(String),
    /// A file beside us: a Dockerfile, a page.
    Paper(String),
    /// The registry.
    Shore,
    /// Where the images lie.
    Shelf,
    /// Where the containers stand.
    Quay,
    /// Where things are broken up.
    Scrap,
}

/// What is worth a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Pulled(String),
    Started {
        name: String,
        fetched: bool,
    },
    /// It ended by itself, with this number.
    Ended {
        name: String,
        code: u8,
    },
    Stopped(String),
    Removed(String),
    Built {
        name: String,
        cached: usize,
        all: usize,
    },
    Nets(String),
    Joined {
        name: String,
        net: String,
    },
    Left {
        name: String,
        net: String,
    },
    Volumes(String),
    Tagged(String),
    Pushed(String),
    Wrote(String),
    Cleaned,
    Up(usize),
    Down,
    /// The door outside is taken.
    Taken(u16),
    /// The name is taken.
    Named(String),
    /// Nobody is behind this door.
    Closed(u16),
    /// The door leads to a port where nobody listens.
    Wrong {
        name: String,
        inside: u16,
        listens: u16,
    },
    /// The name is not known in this network.
    Stranger(String),
    /// Something still uses it.
    Used(String),
    /// Only with `-f`.
    Alive(String),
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

    pub(crate) fn line(line: impl Into<String>, note: Option<Note>) -> Self {
        Self::good(vec![line.into()], note)
    }

    pub(crate) fn bad(line: impl Into<String>, note: Option<Note>) -> Self {
        Self {
            ok: false,
            lines: vec![line.into()],
            note,
        }
    }
}

/// Everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Harbor {
    pub images: Vec<Image>,
    pub freight: Vec<Freight>,
    pub nets: Vec<Net>,
    pub volumes: BTreeMap<String, Files>,
    /// What we have pushed.
    pub shore: BTreeMap<String, u32>,
    /// The folder we stand in.
    pub papers: Files,
    /// Sheets that are kept from earlier builds.
    pub kept: BTreeSet<u32>,
    pub(crate) count: u32,
    printed: String,
}

/// A number out of a text: always the same one.
pub fn sum(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}

impl Harbor {
    /// With what was done before.
    ///
    /// # Errors
    /// Where one of the lines fails.
    pub fn begin<'a>(lines: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let bridge = Net {
            name: "bridge".into(),
            inner: false,
        };
        let mut harbor = Self {
            nets: vec![bridge],
            ..Self::default()
        };
        harbor.meanwhile(lines)?;
        Ok(harbor)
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
            // `@file name text` writes a file, `@fails line` is allowed to go wrong.
            if let Some(rest) = line.strip_prefix("@file ") {
                let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
                self.papers.insert(name.into(), text.replace("\\n", "\n"));
                continue;
            }
            let (line, may) = match line.strip_prefix("@fails ") {
                Some(rest) => (rest, true),
                None => (line, false),
            };
            let said = self.run(line);
            if !said.ok && !may {
                return Err(format!("{line}: {}", said.lines.join("\n")));
            }
        }
        self.printed.clear();
        Ok(())
    }

    /// Does what the line says.
    pub fn run(&mut self, line: &str) -> Said {
        let said = self.carry_out(line);
        self.printed = said.lines.join("\n");
        said
    }

    /// Whether the same things stand in the same places, whatever their numbers.
    #[must_use]
    pub fn like(&self, other: &Self) -> bool {
        let images = |h: &Self| {
            let all = h.images.iter().filter(|i| !i.names.is_empty());
            let mut all: Vec<_> = all.map(|i| (i.names.clone(), i.mark())).collect();
            for (names, _) in &mut all {
                names.sort();
            }
            all.sort();
            all
        };
        let freight = |h: &Self| {
            let mut all: Vec<Freight> = h.freight.clone();
            for one in &mut all {
                one.id.clear();
                one.logs.clear();
                one.origin.clear();
                one.ports.sort_unstable();
                // A name that nobody has chosen does not matter.
                if one.name.contains('_') {
                    one.name.clear();
                }
            }
            all.sort_by(|a, b| (&a.name, &a.image).cmp(&(&b.name, &b.image)));
            all
        };
        let nets = |h: &Self| {
            let mut all: Vec<_> = h.nets.iter().map(|n| n.name.clone()).collect();
            all.sort();
            all
        };
        let loose = |h: &Self| h.images.iter().filter(|i| i.names.is_empty()).count();
        images(self) == images(other)
            && loose(self) == loose(other)
            && freight(self) == freight(other)
            && nets(self) == nets(other)
            && self.volumes == other.volumes
            && self.shore == other.shore
            && self.papers == other.papers
    }

    /// Whether the terminal shows the same.
    #[must_use]
    pub fn says_like(&self, other: &Self) -> bool {
        self.printed == other.printed
    }

    #[must_use]
    pub fn image(&self, name: &str) -> Option<&Image> {
        if let Some(mark) = name.strip_prefix('#') {
            return self.images.iter().find(|i| short(i.mark()) == mark);
        }
        let full = full(name);
        let by_name = self.images.iter().find(|i| i.names.contains(&full));
        by_name.or_else(|| {
            let long = name.len() >= 4;
            let mut all = self.images.iter();
            all.find(|i| long && short(i.mark()).starts_with(name))
        })
    }

    #[must_use]
    pub fn at(&self, name: &str) -> Option<&Freight> {
        let long = name.len() >= 3;
        let mut all = self.freight.iter();
        all.find(|f| f.name == name || long && f.id.starts_with(name))
    }

    pub(crate) fn at_mut(&mut self, name: &str) -> Option<&mut Freight> {
        let name = self.at(name)?.name.clone();
        self.freight.iter_mut().find(|f| f.name == name)
    }

    /// Those who use a volume.
    pub fn users<'a>(&'a self, volume: &'a str) -> impl Iterator<Item = &'a Freight> {
        let uses = move |f: &&Freight| f.mounts.iter().any(|m| m.from == volume);
        self.freight.iter().filter(uses)
    }

    /// Those in a network.
    pub fn in_net<'a>(&'a self, net: &'a str) -> impl Iterator<Item = &'a Freight> {
        self.freight.iter().filter(move |f| f.nets.contains(net))
    }

    pub(crate) fn new_id(&mut self) -> String {
        self.count += 1;
        let one = sum(&format!("container {}", self.count));
        let two = sum(&format!("{one}"));
        format!("{one:08x}{two:08x}")[..12].to_owned()
    }
}

/// The twelve signs by which an image is shown.
#[must_use]
pub fn short(mark: u32) -> String {
    let two = sum(&mark.to_string());
    format!("{mark:08x}{two:08x}")[..12].to_owned()
}

/// `nginx` is short for `nginx:latest`.
#[must_use]
pub fn full(name: &str) -> String {
    let last = name.rsplit('/').next().unwrap_or(name);
    if last.contains(':') {
        name.to_owned()
    } else {
        format!("{name}:latest")
    }
}
