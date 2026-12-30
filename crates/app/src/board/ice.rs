//! The small Linux as a station in the ice. Folders are floes with bridges between them, files are
//! fish, a process is a seal, a service is a lighthouse, and the penguin is whoever types.

use kubatlas_ice::{Kind as Lies, Linux, Node, Note, Spot, State as Pulse, human, last};

use super::*;
use crate::smooth::Between;

/// The place of one file on a floe, and with its rights below.
const CELL: f32 = 60.0;
const RIGHTS: f32 = 16.0;
/// So many files lie side by side, and so many are shown at all.
const ABREAST: usize = 3;
const MOST: usize = 9;
/// The name of a folder on its floe, and the room for the penguin beside it.
const HEAD: f32 = 30.0;
const GUEST: f32 = 112.0;
/// The side of the ice above the water.
const THICK: f32 = 9.0;
/// Between two floes, across and down. The penguin looks over the edge of its own.
const BRIDGE: f32 = 44.0;
const APART: f32 = 30.0;
const SEAL: f32 = 84.0;
const SEALS: f32 = 148.0;
const TOWER: f32 = 104.0;
const TOWERS: f32 = 132.0;
const LOW_SKY: f32 = 50.0;

/// What a thing of the station looks like.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Floe {
        name: String,
        size: Size,
        /// I stand on it.
        here: bool,
        /// I may not go there.
        shut: bool,
        rights: String,
    },
    Fish {
        name: String,
        /// What stands in it, or how large it is.
        text: String,
        wide: f32,
        rights: String,
        shut: bool,
        sort: Sort,
    },
    /// So many files more that find no room.
    More(usize),
    Me {
        name: String,
        crown: bool,
    },
    Seal {
        name: String,
        text: String,
        pulse: Pulse,
        busy: bool,
    },
    Tower {
        name: String,
        text: String,
        light: Light,
        flag: bool,
    },
    /// The disk: how full it is, from nought to one.
    Barrel(f32, String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sort {
    Plain,
    Heavy,
    Link,
    /// Leads nowhere.
    Broken,
    Pack,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    On,
    Off,
    Red,
}

/// How a thing stands just now.
#[derive(Clone, Copy)]
pub struct Pose {
    pub gone: f32,
    pub lift: f32,
    pub left: bool,
    pub share: f32,
}

impl Shape {
    pub fn area(&self, at: Point) -> Rectangle {
        let around = |wide: f32, tall: f32| {
            Rectangle::new(
                at - Vector::new(wide / 2.0, tall / 2.0),
                Size::new(wide, tall),
            )
        };
        match self {
            Self::Floe { size, .. } => around(size.width, size.height),
            Self::Fish { wide, rights, .. } => around(
                *wide,
                CELL - 6.0 + if rights.is_empty() { 0.0 } else { RIGHTS },
            ),
            Self::More(_) => around(40.0, 26.0),
            // Its feet are at the point, and its name hangs beside it.
            Self::Me { name, .. } => {
                let wide = width_in(name, SMALL - 1.0, theme::STRONG) + 14.0;
                Rectangle::new(
                    at - Vector::new(20.0 + wide, 48.0),
                    Size::new(wide + 40.0, 50.0),
                )
            }
            Self::Seal { .. } => around(SEALS - 12.0, SEAL - 6.0),
            Self::Tower { .. } => around(TOWERS - 10.0, TOWER),
            Self::Barrel(..) => around(236.0, 34.0),
        }
    }

    pub fn layer(&self) -> u8 {
        match self {
            Self::Floe { .. } => 0,
            Self::Me { .. } => 2,
            _ => 1,
        }
    }

    /// How high it jumps on a way of this length.
    pub fn bow(&self, far: f32) -> f32 {
        match self {
            Self::Me { .. } => (far * 0.4).min(64.0),
            Self::Fish { .. } => (far * 0.3).min(52.0),
            _ => 0.0,
        }
    }
}

/// The colours of the ice.
#[derive(Clone, Copy)]
struct Tones {
    night: bool,
    sky: Color,
    sea: Color,
    deep: Color,
    ice: Color,
    here: Color,
    side: Color,
    edge: Color,
    far: Color,
    glow: Color,
    wood: Color,
}

impl Tones {
    fn of(c: Colors) -> Self {
        let night = c.ground.r < 0.5;
        let rgb = Color::from_rgb8;
        if night {
            Self {
                night,
                sky: c.side,
                sea: c.side.between(rgb(0x2f, 0x5a, 0x74), 0.4),
                deep: c.side.between(rgb(0x3d, 0x74, 0x92), 0.5),
                ice: rgb(0x33, 0x44, 0x52),
                here: rgb(0x40, 0x55, 0x65),
                side: rgb(0x24, 0x36, 0x45),
                edge: rgb(0x6b, 0x8b, 0x9d),
                far: c.side.between(rgb(0x6b, 0x8b, 0x9d), 0.3),
                glow: rgb(0xe9, 0xe2, 0xc8),
                wood: rgb(0x9a, 0x7b, 0x62),
            }
        } else {
            Self {
                night,
                sky: rgb(0xe6, 0xf0, 0xf6),
                sea: rgb(0xb9, 0xd6, 0xe3),
                deep: rgb(0x9c, 0xc3, 0xd5),
                ice: rgb(0xf4, 0xf9, 0xfb),
                here: rgb(0xff, 0xff, 0xff),
                side: rgb(0x86, 0xb4, 0xc9),
                edge: rgb(0x7d, 0xa9, 0xbe),
                far: rgb(0xd3, 0xe4, 0xec),
                glow: rgb(0xf6, 0xd9, 0x8c),
                wood: rgb(0xa9, 0x82, 0x5f),
            }
        }
    }
}

/// A number between nought and one, the same for the same place.
fn chance(nth: usize) -> f32 {
    let x = (nth as f32 * 78.233 + 2.7).sin() * 43_758.547;
    x - x.floor()
}

/// The same text has the same colour everywhere.
fn tone(text: &str) -> usize {
    let sum = text
        .bytes()
        .fold(7_u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()));
    (sum % 7) as usize
}

/// A folder with what is drawn of it.
struct Floe {
    path: String,
    name: String,
    files: Vec<String>,
    more: usize,
    wide: f32,
    size: Size,
    inner: Vec<Floe>,
}

fn cell(linux: &Linux) -> f32 {
    CELL + if linux.rights { RIGHTS } else { 0.0 }
}

/// What stands below the name of a file.
fn below(linux: &Linux, path: &str, node: &Node) -> String {
    match &node.kind {
        Lies::Link(to) => format!("→ {to}"),
        _ if node.bulk > 0 => human(node.size()),
        Lies::Pack(all) => format!("{} ↧", all.keys().filter(|n| !n.ends_with('/')).count()),
        Lies::File(text) => {
            if !linux.way_to(path) || !linux.may(node, 4) {
                return "• • •".into();
            }
            let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
            let mut short: String = line.chars().take(15).collect();
            if short.len() < line.len() || text.lines().count() > 1 {
                short.push('…');
            }
            short
        }
        Lies::Folder => String::new(),
    }
}

impl Floe {
    fn of(linux: &Linux, path: &str, before: &str) -> Self {
        let mut path = path.to_owned();
        let mut name = if path == "/" {
            "/".to_owned()
        } else {
            format!("{before}{}", last(&path))
        };
        // A folder that only leads on to the next one shares its floe with it.
        while path != linux.at {
            let mut all = linux.inside(&path);
            let (Some((only, node)), None) = (all.next(), all.next()) else {
                break;
            };
            if !node.is_folder() {
                break;
            }
            name = format!("{}/{}", name.trim_end_matches('/'), last(only));
            path = only.clone();
        }
        let mut files = Vec::new();
        let mut inner = Vec::new();
        let shut = linux.nodes.get(&path).is_some_and(|n| !linux.may(n, 4));
        for (one, node) in linux.inside(&path).filter(|_| !shut) {
            if node.is_folder() {
                inner.push(Self::of(linux, one, ""));
            } else {
                files.push(one.clone());
            }
        }
        let more = files.len().saturating_sub(MOST);
        files.truncate(MOST);
        let wide = files.iter().map(|one| {
            let node = linux.nodes.get(one);
            let text = node.map_or(String::new(), |n| below(linux, one, n));
            let text = width_in(&text, SMALL - 2.0, theme::CODE);
            let rights = if linux.rights { 128.0 } else { 0.0 };
            width_in(last(one), SMALL, theme::STRONG)
                .max(text)
                .max(rights)
                + 14.0
        });
        let wide = wide.fold(84.0, f32::max).min(170.0);
        let across = files.len().min(ABREAST) as f32;
        let down = files.len().div_ceil(ABREAST) as f32;
        let mut title = width_in(&name, BODY, theme::STRONG) + 52.0;
        if linux.rights {
            title = title.max(170.0);
        }
        let head = HEAD + if linux.rights { RIGHTS } else { 0.0 };
        let size = Size::new(
            (title + GUEST).max(across * wide + 24.0),
            head + down * cell(linux) + if files.is_empty() { 14.0 } else { 8.0 },
        );
        Self {
            path,
            name,
            files,
            more,
            wide,
            size,
            inner,
        }
    }

    fn tall(&self) -> f32 {
        let inner = self.inner.iter().map(|f| f.tall()).sum::<f32>();
        let gaps = APART * self.inner.len().saturating_sub(1) as f32;
        (inner + gaps).max(self.size.height)
    }

    /// The width of each column.
    fn columns(&self, depth: usize, all: &mut Vec<f32>) {
        if all.len() <= depth {
            all.push(0.0);
        }
        all[depth] = all[depth].max(self.size.width);
        for one in &self.inner {
            one.columns(depth + 1, all);
        }
    }
}

/// What is above the sea: only a strip of sky, or towers too.
fn sky(linux: &Linux) -> f32 {
    if !linux.services().is_empty() {
        TOWER + 18.0
    } else if linux.disk.is_some() {
        LOW_SKY + 8.0
    } else {
        LOW_SKY
    }
}

/// The room everything needs.
pub fn needs(linux: &Linux) -> Size {
    let root = Floe::of(linux, "/", "");
    let mut columns = Vec::new();
    root.columns(0, &mut columns);
    let wide = columns.iter().sum::<f32>() + BRIDGE * (columns.len() - 1) as f32;
    let towers = TOWERS * linux.services().len() as f32;
    let seals = SEALS * linux.processes.len() as f32;
    let disk = if linux.disk.is_some() { 260.0 } else { 0.0 };
    let low = if linux.processes.is_empty() {
        0.0
    } else {
        SEAL + GAP
    };
    Size::new(
        wide.max(towers + disk).max(seals) + 2.0 * ROOM,
        sky(linux) + APART + root.tall() + THICK + GAP + low,
    )
}

/// Everything in its place.
pub fn scene(linux: &Linux, c: Colors, language: Language, room: Size, place: Size) -> Scene {
    let own = needs(linux);
    let least = Size::new(own.width.max(room.width), own.height.max(room.height));
    let scale = (place.width / least.width).min(place.height / least.height);
    let scale = scale.clamp(SMALLEST, LARGEST);
    let size = Size::new(
        (place.width / scale).max(least.width),
        (place.height / scale).max(least.height),
    );
    let sea = sky(linux);
    let mut scene = Scene {
        size,
        sea: Some(sea),
        ..Scene::default()
    };
    let t = Tones::of(c);
    let root = Floe::of(linux, "/", "");
    let mut columns = Vec::new();
    root.columns(0, &mut columns);
    let wide = columns.iter().sum::<f32>() + BRIDGE * (columns.len() - 1) as f32;
    // A wide place gets longer bridges.
    let low = if linux.processes.is_empty() {
        0.0
    } else {
        SEAL + GAP
    };
    let spare = (size.width - 2.0 * ROOM - wide).max(0.0);
    let gaps = (columns.len() - 1).max(1) as f32;
    let bridge = BRIDGE + (spare / gaps * 0.5).min(56.0);
    let whole = wide + (bridge - BRIDGE) * (columns.len() - 1) as f32;
    let mut lefts = Vec::new();
    let mut x = (size.width - whole) / 2.0;
    for column in &columns {
        lefts.push(x);
        x += column + bridge;
    }
    let free = size.height - sea - APART - THICK - GAP - low;
    let top = sea + APART + ((free - root.tall()) / 2.0).max(0.0);
    let mut build = Build {
        linux,
        c,
        t,
        lefts,
        scene: &mut scene,
    };
    build.floe(&root, 0, top);
    build.ropes();
    build.beings(size, sea, language);
    scene
}

struct Build<'a> {
    linux: &'a Linux,
    c: Colors,
    t: Tones,
    lefts: Vec<f32>,
    scene: &'a mut Scene,
}

fn key(node: &Node) -> String {
    format!("n{}", node.id)
}

impl Build<'_> {
    fn rights(&self, node: &Node) -> String {
        if self.linux.rights {
            format!("{} {}:{}", &node.bits()[1..], node.owner, node.group)
        } else {
            String::new()
        }
    }

    fn put(
        &mut self,
        key: String,
        from: Vec<String>,
        at: Point,
        shape: Shape,
        paint: [Color; 2],
        who: Spot,
    ) {
        self.scene.things.push(Thing {
            key,
            from,
            at,
            shape: super::Shape::Ice(shape),
            edge: paint[0],
            area: paint[1],
            who: Who::Ice(who),
            note: String::new(),
        });
    }

    fn floe(&mut self, floe: &Floe, depth: usize, top: f32) {
        let tall = floe.tall();
        let left = self.lefts[depth];
        let corner = Point::new(left, top + (tall - floe.size.height) / 2.0);
        let Some(node) = self.linux.nodes.get(&floe.path) else {
            return;
        };
        let (c, t) = (self.c, self.t);
        let here = floe.path == self.linux.at;
        let shut = !self.linux.may(node, 1);
        let rights = self.rights(node);
        let own = key(node);
        let half = Vector::new(floe.size.width / 2.0, floe.size.height / 2.0);
        // The last one is for comparing with the goal only.
        let same = format!("={}{rights}", floe.path);
        self.put(
            own.clone(),
            vec!["me".into(), same],
            corner + half,
            Shape::Floe {
                name: floe.name.clone(),
                size: floe.size,
                here,
                shut,
                rights,
            },
            [
                if here { c.hue.bar } else { t.edge },
                if here { t.here } else { t.ice },
            ],
            Spot::Folder(floe.path.clone()),
        );
        let head = HEAD + if self.linux.rights { RIGHTS } else { 0.0 };
        // Few files stand in the middle, many begin at the left.
        let row = floe.wide * floe.files.len().min(ABREAST) as f32;
        let aside = ((floe.size.width - row) / 2.0).clamp(12.0, 46.0);
        for (nth, path) in floe.files.iter().enumerate() {
            let Some(node) = self.linux.nodes.get(path) else {
                continue;
            };
            let at = corner
                + Vector::new(
                    aside + floe.wide * ((nth % ABREAST) as f32 + 0.5),
                    head + cell(self.linux) * ((nth / ABREAST) as f32 + 0.5),
                );
            self.fish(path, node, at, floe.wide);
        }
        if floe.more > 0 {
            let at = corner + Vector::new(floe.size.width - 26.0, floe.size.height - 18.0);
            let paint = [t.edge, t.ice];
            let who = Spot::Folder(floe.path.clone());
            self.put(
                format!("more{own}"),
                Vec::new(),
                at,
                Shape::More(floe.more),
                paint,
                who,
            );
        }
        if here {
            let at = corner + Vector::new(floe.size.width - 28.0, 24.0);
            let name = self.linux.me.clone();
            let shape = Shape::Me {
                crown: name == "root",
                name,
            };
            let same = format!("=me {}{}", self.linux.me, self.linux.at);
            self.put(
                "me".into(),
                vec![same],
                at,
                shape,
                [c.text, c.ground],
                Spot::Me,
            );
        }
        let all: f32 = floe.inner.iter().map(|f| f.tall()).sum::<f32>()
            + APART * floe.inner.len().saturating_sub(1) as f32;
        let mut y = top + (tall - all) / 2.0;
        for one in &floe.inner {
            self.floe(one, depth + 1, y);
            if let Some(node) = self.linux.nodes.get(&one.path) {
                self.scene.ways.push(Way {
                    from: own.clone(),
                    to: key(node),
                    lost: false,
                });
            }
            y += one.tall() + APART;
        }
    }

    fn fish(&mut self, path: &str, node: &Node, at: Point, wide: f32) {
        let c = self.c;
        let text = below(self.linux, path, node);
        let rights = self.rights(node);
        let shut = !self.linux.may(node, 4) || !self.linux.way_to(path);
        let sort = match &node.kind {
            Lies::Link(_) if self.linux.node(path).is_none() => Sort::Broken,
            Lies::Link(_) => Sort::Link,
            Lies::Pack(_) => Sort::Pack,
            _ if node.bulk > 0 => Sort::Heavy,
            _ => Sort::Plain,
        };
        let nth = match &node.kind {
            Lies::File(text) => tone(text),
            _ => 0,
        };
        let content = format!("={path}{rights}{:?}{}", node.kind, node.bulk);
        let mut from = vec![key(node)];
        if let Some(twin) = node.twin {
            from.push(format!("n{twin}"));
        }
        from.extend(["me".into(), content]);
        let shape = Shape::Fish {
            name: last(path).to_owned(),
            text,
            wide: wide - 6.0,
            rights,
            shut,
            sort,
        };
        let paint = [c.track(nth), c.area(nth)];
        self.put(
            key(node),
            from,
            at,
            shape,
            paint,
            Spot::File(path.to_owned()),
        );
    }

    /// A signpost is tied to where it leads.
    fn ropes(&mut self) {
        for (path, node) in &self.linux.nodes {
            if !matches!(node.kind, Lies::Link(_)) {
                continue;
            }
            if let Some(to) = self.linux.node(path) {
                self.scene.ways.push(Way {
                    from: key(node),
                    to: key(to),
                    lost: true,
                });
            }
        }
    }

    /// The seals below, and the towers and the barrel above.
    fn beings(&mut self, size: Size, sea: f32, language: Language) {
        let (linux, c) = (self.linux, self.c);
        let many = linux.processes.len() as f32;
        let step = ((size.width - 2.0 * ROOM) / many.max(1.0)).min(SEALS + 40.0);
        let left = (size.width - step * many) / 2.0;
        for (nth, one) in linux.processes.iter().enumerate() {
            let at = Point::new(
                left + step * (nth as f32 + 0.5),
                size.height - GAP - SEAL / 2.0,
            );
            let mut text = format!("{} · {}", one.pid, one.user);
            if one.cpu > 0 && one.state != Pulse::Stopped {
                text += &format!(" · {}%", one.cpu);
            }
            if let Some(port) = one.port {
                text += &format!(" :{port}");
            }
            let same = format!("={}{}{:?}{:?}", one.name, one.user, one.state, one.port);
            let mut from = vec!["me".to_owned()];
            from.extend(one.unit.as_ref().map(|u| format!("u{u}")));
            from.reverse();
            from.push(same);
            let shape = Shape::Seal {
                name: one.name.clone(),
                text,
                pulse: one.state,
                busy: one.cpu > 50 && one.state != Pulse::Stopped,
            };
            let paint = [self.t.edge, self.t.ice];
            self.put(
                format!("p{}", one.pid),
                from,
                at,
                shape,
                paint,
                Spot::Process(one.pid),
            );
        }
        let mut x = size.width - ROOM - TOWERS / 2.0;
        for name in linux.services().into_iter().rev() {
            let unit = linux.units.get(&name);
            let runs = linux.of_unit(&name).is_some();
            let failed = unit.is_some_and(|u| u.failed);
            let (light, words) = if runs {
                (Light::On, ["running", "працює", "работает"])
            } else if failed {
                (Light::Red, ["failed", "впав", "упал"])
            } else {
                (Light::Off, ["stopped", "зупинений", "остановлен"])
            };
            let flag = unit.is_some_and(|u| u.enabled);
            // What systemd knows is not what stands in the file.
            let old = linux.stale(&name);
            let words = if old {
                ["old file", "старий файл", "старый файл"]
            } else {
                words
            };
            let text = pick(language, words).to_owned();
            let same = format!("={name}{light:?}{flag}{old}");
            let at = Point::new(x, sea + 10.0 - TOWER / 2.0);
            let paint = [self.t.edge, c.signs[2].bar];
            let shape = Shape::Tower {
                name: name.clone(),
                text,
                light,
                flag,
            };
            self.put(
                format!("u{name}"),
                vec![same],
                at,
                shape,
                paint,
                Spot::Unit(name),
            );
            x -= TOWERS;
        }
        if let Some(whole) = linux.disk {
            let share = (linux.taken() as f64 / whole.max(1) as f64).min(1.0) as f32;
            let of = pick(language, ["of", "із", "из"]);
            let words = format!("{} {of} {}", human(linux.taken().min(whole)), human(whole));
            let same = format!("=disk{:.0}", share * 100.0);
            let tone = if share > 0.85 {
                c.signs[2].bar
            } else {
                c.hue.bar
            };
            let at = Point::new(ROOM + 118.0, sea / 2.0);
            let paint = [self.t.edge, tone];
            self.put(
                "disk".into(),
                vec![same],
                at,
                Shape::Barrel(share, words),
                paint,
                Spot::Disk,
            );
        }
    }
}

/// Sky with stars or a low sun, mountains of ice far away, and the water.
pub fn scenery(frame: &mut Frame, size: Size, sea: f32, c: Colors) {
    let t = Tones::of(c);
    let wide = size.width;
    frame.fill_rectangle(Point::ORIGIN, Size::new(wide, sea), t.sky);
    if t.night {
        for nth in 0..16 {
            let at = Point::new(wide * chance(nth), sea * 0.75 * chance(nth + 40));
            frame.fill(
                &Path::circle(at, 0.7 + chance(nth + 9)),
                t.glow.scale_alpha(0.45),
            );
        }
        // Northern lights.
        for (nth, tint) in [
            (0.0, Color::from_rgb8(0x5f, 0xc0, 0x9d)),
            (1.0, Color::from_rgb8(0x6f, 0x9f, 0xd8)),
        ] {
            let y = sea * (0.3 + 0.16 * nth);
            let veil = Path::new(|p| {
                p.move_to(Point::new(0.0, y));
                p.bezier_curve_to(
                    Point::new(wide * 0.3, y - sea * 0.5),
                    Point::new(wide * 0.6, y + sea * 0.6),
                    Point::new(wide, y - sea * 0.1),
                );
                p.line_to(Point::new(wide, y + sea * 0.2));
                p.bezier_curve_to(
                    Point::new(wide * 0.6, y + sea * 0.95),
                    Point::new(wide * 0.3, y - sea * 0.1),
                    Point::new(0.0, y + sea * 0.35),
                );
                p.close();
            });
            frame.fill(&veil, tint.scale_alpha(0.16));
        }
    } else {
        frame.fill(
            &Path::circle(Point::new(wide * 0.56, sea - 9.0), 18.0),
            t.glow,
        );
    }
    // Mountains of ice, each with a side in the shade.
    for nth in 0..7 {
        let foot = wide * (nth as f32 + 0.15 + 0.6 * chance(nth + 3)) / 7.0;
        let high = 14.0 + 20.0 * chance(nth + 20);
        let half = high * (1.3 + chance(nth + 11));
        let top = Point::new(foot - half * 0.2, sea - high);
        let mountain = Path::new(|p| {
            p.move_to(Point::new(foot - half, sea));
            p.line_to(Point::new(foot - half * 0.55, sea - high * 0.55));
            p.line_to(top);
            p.line_to(Point::new(foot + half * 0.45, sea - high * 0.6));
            p.line_to(Point::new(foot + half, sea));
            p.close();
        });
        frame.fill(&mountain, t.far);
        let shade = Path::new(|p| {
            p.move_to(top);
            p.line_to(Point::new(foot + half * 0.45, sea - high * 0.6));
            p.line_to(Point::new(foot + half, sea));
            p.line_to(Point::new(foot + half * 0.1, sea));
            p.close();
        });
        frame.fill(&shade, t.side.scale_alpha(0.28));
    }
    frame.fill_rectangle(
        Point::new(0.0, sea),
        Size::new(wide, size.height - sea),
        t.sea,
    );
    let ripples = Path::new(|p| {
        for nth in 0..(size.height * wide / 9000.0) as usize {
            let x = wide * chance(nth * 3 + 5);
            let y = sea + 8.0 + (size.height - sea - 12.0) * chance(nth * 7 + 1);
            let long = 9.0 + 16.0 * chance(nth + 2);
            p.move_to(Point::new(x, y));
            p.quadratic_curve_to(Point::new(x + long / 2.0, y - 3.5), Point::new(x + long, y));
        }
    });
    frame.stroke(&ripples, line(t.deep, 1.6));
}

/// A bridge of planks between two floes, or the rope of a signpost.
pub fn way(frame: &mut Frame, from: &Moving, to: &Moving, rope: bool, share: f32, c: Colors) {
    let t = Tones::of(c);
    let (a, b) = (from.thing.shape.clone(), to.thing.shape.clone());
    let (start, end) = (from.at(), to.at());
    if rope {
        let a = start - Vector::new(0.0, 14.0);
        // To the edge of what it means, not into its words.
        let area = match &b {
            super::Shape::Ice(shape) => shape.area(end),
            _ => return,
        };
        let floe = matches!(b, super::Shape::Ice(Shape::Floe { .. }));
        let to = if floe {
            Point::new(
                a.x.clamp(area.x + 16.0, area.x + area.width - 16.0),
                if a.y < area.y {
                    area.y
                } else {
                    area.y + area.height
                },
            )
        } else {
            Point::new(end.x, area.y + 4.0)
        };
        let path = Path::new(|p| {
            p.move_to(a);
            let lift = if floe { 0.0 } else { 34.0 };
            p.quadratic_curve_to(
                Point::new(f32::midpoint(a.x, to.x), a.y.min(to.y) - lift),
                to,
            );
        });
        let mut stroke = line(t.wood.scale_alpha(share), 2.0);
        stroke.line_dash = LineDash {
            segments: &[5.0, 4.0],
            offset: 0,
        };
        frame.stroke(&path, stroke);
        return;
    }
    let half = |shape: &super::Shape| match shape {
        super::Shape::Ice(Shape::Floe { size, .. }) => size.width / 2.0,
        _ => 0.0,
    };
    let a = Point::new(start.x + half(&a) - 5.0, start.y);
    let b = Point::new(end.x - half(&b) + 5.0, end.y);
    let b = Point::new(a.x + (b.x - a.x) * share, a.y + (b.y - a.y) * share);
    // It hangs a little, and the planks lie across it.
    let on = |k: f32| {
        let ease = k * k * (3.0 - 2.0 * k);
        Point::new(
            a.x + (b.x - a.x) * k,
            a.y + (b.y - a.y) * ease + 5.0 * 4.0 * k * (1.0 - k),
        )
    };
    let steps = (a.distance(b) / 7.5).max(3.0) as usize;
    let planks = Path::new(|p| {
        for nth in 0..=steps {
            let at = on(nth as f32 / steps as f32);
            p.move_to(at - Vector::new(0.0, 7.0));
            p.line_to(at + Vector::new(0.0, 7.0));
        }
    });
    frame.stroke(&planks, line(t.wood, 4.4));
    for side in [-6.5, 6.5] {
        let rail = Path::new(|p| {
            p.move_to(on(0.0) + Vector::new(0.0, side));
            for nth in 1..=12 {
                p.line_to(on(nth as f32 / 12.0) + Vector::new(0.0, side));
            }
        });
        frame.stroke(&rail, line(t.wood.between(Color::BLACK, 0.25), 1.4));
    }
}

/// The outline of a floe: a rectangle that the sea has gnawed at.
fn outline(area: Rectangle, more: f32) -> Path {
    let area = area.expand(more);
    let (w, h) = (area.width, area.height);
    let cut = 13.0;
    let seed = (w * 3.0 + h) as usize;
    let nib = |nth: usize| 3.0 + 3.5 * chance(seed + nth);
    let on = |x: f32, y: f32| Point::new(area.x + x, area.y + y);
    Path::new(|p| {
        p.move_to(on(cut, nib(1) * 0.3));
        p.line_to(on(w * 0.34, 0.0));
        p.line_to(on(w * 0.62, nib(2) * 0.4));
        p.line_to(on(w - cut, 0.0));
        p.line_to(on(w - nib(3) * 0.4, cut * 0.8));
        p.line_to(on(w, h * 0.5));
        p.line_to(on(w - nib(4) * 0.5, h - cut));
        p.line_to(on(w - cut, h));
        p.line_to(on(w * 0.66, h - nib(5) * 0.5));
        p.line_to(on(w * 0.3, h));
        p.line_to(on(cut, h - nib(6) * 0.4));
        p.line_to(on(0.0, h - cut));
        p.line_to(on(nib(7) * 0.4, h * 0.45));
        p.line_to(on(0.0, cut));
        p.close();
    })
}

fn lock(frame: &mut Frame, at: Point, c: Colors, share: f32) {
    let bow = Path::new(|p| {
        p.move_to(at + Vector::new(-3.6, 0.0));
        p.line_to(at + Vector::new(-3.6, -4.0));
        p.bezier_curve_to(
            at + Vector::new(-3.6, -9.0),
            at + Vector::new(3.6, -9.0),
            at + Vector::new(3.6, -4.0),
        );
        p.line_to(at + Vector::new(3.6, 0.0));
    });
    let tone = c.signs[2].bar.scale_alpha(share);
    frame.stroke(&bow, line(tone, 2.0));
    let body = Path::rounded_rectangle(
        at - Vector::new(6.5, 1.0),
        Size::new(13.0, 10.0),
        2.0.into(),
    );
    frame.fill(&body, tone);
    frame.fill(
        &Path::circle(at + Vector::new(0.0, 4.0), 1.5),
        c.ground.scale_alpha(share),
    );
}

fn mono(words: &str, at: Point, size: f32, color: Color) -> Text {
    Text {
        font: theme::CODE,
        size: size.into(),
        ..middle(words, at, false, color)
    }
}

/// The rights: what is given in ink, what is missing pale. My own three are underlined nowhere,
/// the colour of the owner says enough.
fn rights(frame: &mut Frame, words: &str, at: Point, c: Colors, share: f32) {
    let size = SMALL - 2.5;
    frame.fill_text(Text {
        align_x: iced::advanced::text::Alignment::Center,
        ..mono(words, at, size, c.text.scale_alpha(share * 0.82))
    });
}

fn fish(frame: &mut Frame, at: Point, large: f32, [edge, area]: [Color; 2]) {
    let on = |x: f32, y: f32| at + Vector::new(x * large, y * large);
    let tail = Path::new(|p| {
        p.move_to(on(-13.0, 0.0));
        p.line_to(on(-24.0, -8.5));
        p.quadratic_curve_to(on(-20.0, 0.0), on(-24.0, 8.5));
        p.close();
    });
    frame.fill(&tail, edge);
    let fin = Path::new(|p| {
        p.move_to(on(-6.0, -8.0));
        p.quadratic_curve_to(on(0.0, -15.0), on(7.0, -8.5));
        p.close();
    });
    frame.fill(&fin, edge);
    let body = Path::new(|p| {
        p.move_to(on(-15.0, 0.0));
        p.bezier_curve_to(on(-7.0, -13.0), on(13.0, -13.0), on(21.0, 0.0));
        p.bezier_curve_to(on(13.0, 13.0), on(-7.0, 13.0), on(-15.0, 0.0));
        p.close();
    });
    frame.fill(&body, area);
    frame.stroke(&body, line(edge, 1.5));
    let gills = Path::new(|p| {
        p.move_to(on(8.0, -6.5));
        p.quadratic_curve_to(on(4.5, 0.0), on(8.0, 6.5));
        p.move_to(on(-4.0, -3.0));
        p.quadratic_curve_to(on(-6.5, 0.0), on(-4.0, 3.0));
        p.move_to(on(1.5, -3.0));
        p.quadratic_curve_to(on(-1.0, 0.0), on(1.5, 3.0));
    });
    frame.stroke(&gills, line(edge, 1.3));
    let ink = Color::from_rgb8(0x22, 0x26, 0x2c).scale_alpha(area.a);
    frame.fill(&Path::circle(on(13.0, -2.6), 1.8 * large), ink);
}

/// `at` is where it stands.
pub fn penguin(frame: &mut Frame, at: Point, large: f32, left: bool, flap: f32, crown: bool) {
    let side = if left { -1.0 } else { 1.0 };
    let on = |x: f32, y: f32| at + Vector::new(x * side * large, y * large);
    let rgb = Color::from_rgb8;
    let (coat, white, beak) = (
        rgb(0x37, 0x45, 0x55),
        rgb(0xfb, 0xfa, 0xf4),
        rgb(0xe9, 0xa2, 0x4c),
    );
    for x in [-5.5, 5.5] {
        let foot = Path::new(|p| {
            p.move_to(on(x - 5.0, 1.0));
            p.quadratic_curve_to(on(x + 1.0, -6.0), on(x + 7.0, 1.0));
            p.close();
        });
        frame.fill(&foot, beak);
    }
    let body = Path::new(|p| {
        p.move_to(on(-12.5, -5.0));
        p.bezier_curve_to(on(-15.5, -22.0), on(-11.0, -29.0), on(-9.5, -33.0));
        p.bezier_curve_to(on(-8.0, -46.0), on(9.0, -46.0), on(10.0, -33.0));
        p.bezier_curve_to(on(11.5, -28.0), on(15.5, -21.0), on(12.5, -5.0));
        p.bezier_curve_to(on(9.0, 0.5), on(-9.0, 0.5), on(-12.5, -5.0));
        p.close();
    });
    frame.fill(&body, coat);
    // By night the coat would melt into the ice.
    frame.stroke(
        &body,
        line(rgb(0x1f, 0x2a, 0x36).between(Color::WHITE, 0.22), 1.0),
    );
    let belly = Path::new(|p| {
        p.move_to(on(-6.5, -4.0));
        p.bezier_curve_to(on(-10.0, -17.0), on(-5.0, -27.0), on(1.5, -28.0));
        p.bezier_curve_to(on(9.5, -27.0), on(12.5, -17.0), on(10.0, -4.5));
        p.bezier_curve_to(on(6.0, -1.0), on(-3.0, -1.0), on(-6.5, -4.0));
        p.close();
    });
    frame.fill(&belly, white);
    let face = Path::new(|p| {
        p.move_to(on(2.5, -27.0));
        p.bezier_curve_to(on(-4.0, -31.0), on(-2.0, -39.0), on(3.0, -37.5));
        p.bezier_curve_to(on(9.0, -40.0), on(11.0, -30.0), on(6.5, -27.5));
        p.close();
    });
    frame.fill(&face, white);
    let ink = rgb(0x1b, 0x21, 0x28);
    frame.fill(&Path::circle(on(1.6, -34.0), 1.7 * large), ink);
    frame.fill(&Path::circle(on(7.6, -34.0), 1.6 * large), ink);
    let bill = Path::new(|p| {
        p.move_to(on(3.0, -31.5));
        p.line_to(on(13.0, -29.8));
        p.line_to(on(4.0, -27.6));
        p.close();
    });
    frame.fill(&bill, beak);
    for (x, turn) in [(-12.0, 1.0), (12.0, -1.0)] {
        let lift = flap * 13.0;
        let wing = Path::new(|p| {
            p.move_to(on(x, -25.0));
            p.quadratic_curve_to(
                on(x - turn * (7.0 + lift * 0.5), -17.0 - lift),
                on(x - turn * (4.0 + lift), -9.0 - lift),
            );
            p.quadratic_curve_to(on(x + turn * 1.0, -12.0), on(x, -25.0));
            p.close();
        });
        frame.fill(&wing, rgb(0x29, 0x35, 0x43));
    }
    if crown {
        let gold = Path::new(|p| {
            p.move_to(on(-7.0, -41.0));
            p.line_to(on(-8.5, -51.0));
            p.line_to(on(-3.0, -46.5));
            p.line_to(on(0.5, -53.0));
            p.line_to(on(4.0, -46.5));
            p.line_to(on(9.5, -51.0));
            p.line_to(on(8.0, -41.0));
            p.close();
        });
        frame.fill(&gold, rgb(0xec, 0xbd, 0x4f));
        frame.stroke(&gold, line(rgb(0xb8, 0x85, 0x2a), 1.0));
    }
}

fn seal(frame: &mut Frame, at: Point, pulse: Pulse, busy: bool, t: &Tones, c: Colors, share: f32) {
    let on = |x: f32, y: f32| at + Vector::new(x, y);
    let rgb = Color::from_rgb8;
    let coat = if busy {
        rgb(0xb9, 0x8c, 0x84)
    } else {
        rgb(0x8d, 0x9d, 0xa9)
    }
    .scale_alpha(share);
    let dark = coat.between(Color::BLACK, 0.3);
    let asleep = pulse == Pulse::Stopped;
    let up = if asleep { 8.0 } else { 0.0 };
    let body = Path::new(|p| {
        p.move_to(on(-34.0, -6.0));
        p.quadratic_curve_to(on(-29.0, -1.0), on(-24.0, -3.0));
        p.bezier_curve_to(on(-8.0, -22.0), on(4.0, -20.0 + up), on(11.0, -28.0 + up));
        p.bezier_curve_to(
            on(15.0, -37.0 + up),
            on(31.0, -35.0 + up),
            on(31.0, -23.0 + up),
        );
        p.bezier_curve_to(on(31.0, -15.0 + up), on(25.0, -14.0), on(24.0, -2.0));
        p.bezier_curve_to(on(10.0, 3.0), on(-12.0, 3.0), on(-25.0, 1.0));
        p.quadratic_curve_to(on(-31.0, 5.0), on(-36.0, 2.0));
        p.quadratic_curve_to(on(-32.0, -1.0), on(-34.0, -6.0));
        p.close();
    });
    frame.fill(&body, coat);
    frame.stroke(&body, line(dark, 1.3));
    let arm = Path::new(|p| {
        p.move_to(on(9.0, -9.0));
        p.quadratic_curve_to(on(4.0, -1.0), on(12.0, 3.0));
        p.quadratic_curve_to(on(18.0, 0.0), on(15.0, -8.0));
        p.close();
    });
    frame.fill(&arm, dark);
    let ink = rgb(0x1b, 0x21, 0x28).scale_alpha(share);
    if asleep {
        let eye = Path::new(|p| {
            p.move_to(on(19.0, -25.0 + up));
            p.quadratic_curve_to(on(21.5, -22.5 + up), on(24.0, -25.0 + up));
        });
        frame.stroke(&eye, line(ink, 1.6));
        for (nth, x) in [30.0, 37.0, 45.0].into_iter().enumerate() {
            let size = 10.0 + 2.5 * nth as f32;
            let at = on(x, -27.0 - 7.0 * nth as f32 + up);
            frame.fill_text(Text {
                size: size.into(),
                ..middle("z", at, true, c.soft.scale_alpha(share))
            });
        }
    } else {
        frame.fill(&Path::circle(on(22.0, -26.0), 2.0), ink);
    }
    frame.fill(&Path::circle(on(31.0, -22.5 + up), 2.3), ink);
    let beard = Path::new(|p| {
        for y in [-1.5, 2.0] {
            p.move_to(on(27.0, -19.0 + up));
            p.line_to(on(33.5, -18.0 + y + up));
        }
    });
    frame.stroke(&beard, line(dark, 1.0));
    if busy {
        // It sweats.
        for (x, y) in [(4.0, -30.0), (12.0, -38.0), (35.0, -36.0)] {
            let drop = Path::new(|p| {
                p.move_to(on(x, y - 5.0));
                p.quadratic_curve_to(on(x + 5.0, y + 2.0), on(x, y + 3.0));
                p.quadratic_curve_to(on(x - 5.0, y + 2.0), on(x, y - 5.0));
                p.close();
            });
            frame.fill(&drop, t.edge.between(c.hue.bar, 0.4).scale_alpha(share));
        }
    }
}

fn tower(
    frame: &mut Frame,
    foot: Point,
    light: Light,
    flag: bool,
    [_, red]: [Color; 2],
    t: &Tones,
    c: Colors,
) {
    let on = |x: f32, y: f32| foot + Vector::new(x, y);
    if light == Light::On {
        for side in [-1.0, 1.0] {
            let beam = Path::new(|p| {
                p.move_to(on(side * 5.0, -57.0));
                p.line_to(on(side * 62.0, -72.0));
                p.line_to(on(side * 62.0, -46.0));
                p.close();
            });
            frame.fill(&beam, t.glow.scale_alpha(if t.night { 0.26 } else { 0.6 }));
        }
    }
    let wall = Path::new(|p| {
        p.move_to(on(-12.0, 0.0));
        p.line_to(on(-7.5, -48.0));
        p.line_to(on(7.5, -48.0));
        p.line_to(on(12.0, 0.0));
        p.close();
    });
    let white = Color::from_rgb8(0xf6, 0xf4, 0xee);
    frame.fill(&wall, white);
    for (low, high) in [(-10.0, -21.0), (-32.0, -42.0)] {
        let half = |y: f32| 12.0 + y * 4.5 / 48.0;
        let stripe = Path::new(|p| {
            p.move_to(on(-half(low), low));
            p.line_to(on(-half(high), high));
            p.line_to(on(half(high), high));
            p.line_to(on(half(low), low));
            p.close();
        });
        frame.fill(&stripe, red);
    }
    frame.stroke(&wall, line(t.edge, 1.2));
    let dark = Color::from_rgb8(0x45, 0x53, 0x60);
    frame.fill_rectangle(on(-10.5, -50.5), Size::new(21.0, 3.2), dark);
    let lamp = match light {
        Light::On => Color::from_rgb8(0xf7, 0xcf, 0x5e),
        Light::Off => Color::from_rgb8(0x8b, 0x98, 0xa3),
        Light::Red => Color::from_rgb8(0xd9, 0x4b, 0x43),
    };
    frame.fill_rectangle(on(-6.0, -63.0), Size::new(12.0, 12.5), lamp);
    let roof = Path::new(|p| {
        p.move_to(on(-9.0, -63.0));
        p.line_to(on(0.0, -72.0));
        p.line_to(on(9.0, -63.0));
        p.close();
    });
    frame.fill(&roof, dark);
    if flag {
        // It starts by itself with the machine.
        frame.stroke(&Path::line(on(0.0, -72.0), on(0.0, -86.0)), line(dark, 1.5));
        let cloth = Path::new(|p| {
            p.move_to(on(0.5, -86.0));
            p.line_to(on(15.0, -82.0));
            p.line_to(on(0.5, -78.0));
            p.close();
        });
        frame.fill(&cloth, c.good);
    }
}

pub fn draw(frame: &mut Frame, shape: &Shape, at: Point, paint: [Color; 2], pose: Pose, c: Colors) {
    let t = Tones::of(c);
    let Pose {
        gone,
        lift,
        left,
        share,
    } = pose;
    let fade = |color: Color| color.scale_alpha(share);
    let [edge, area] = paint;
    match shape {
        Shape::Floe {
            name,
            shut,
            here,
            rights: words,
            ..
        } => {
            let place = shape.area(at);
            let more = 2.5 * lift + 5.0 * (garden::pop(share) - 1.0).min(0.0);
            // The side of the ice, and its foot in the water.
            for (down, color) in [(THICK + 3.0, t.deep), (THICK, t.side)] {
                let mut low = place;
                low.y += down;
                frame.fill(&outline(low, more), fade(color));
            }
            let body = outline(place, more);
            frame.fill(&body, area);
            frame.stroke(&body, line(edge, if *here { 2.4 } else { 1.3 }));
            let corner = place.position();
            let sign = corner + Vector::new(14.0, 11.0);
            let folder = Path::new(|p| {
                p.move_to(sign);
                p.line_to(sign + Vector::new(7.0, 0.0));
                p.line_to(sign + Vector::new(9.0, 2.6));
                p.line_to(sign + Vector::new(18.0, 2.6));
                p.line_to(sign + Vector::new(18.0, 14.0));
                p.line_to(sign + Vector::new(0.0, 14.0));
                p.close();
            });
            frame.fill(&folder, fade(t.glow.between(t.wood, 0.25)));
            frame.stroke(&folder, line(fade(t.wood), 1.2));
            let ink = fade(if *shut { c.soft } else { c.text });
            frame.fill_text(said(
                name.clone(),
                corner + Vector::new(39.0, 19.0),
                BODY,
                true,
                ink,
            ));
            if !words.is_empty() {
                let wide = width_in(words, SMALL - 2.5, theme::CODE);
                let at = corner + Vector::new(14.0 + wide / 2.0, 38.0);
                rights(frame, words, at, c, share);
            }
            if *shut {
                lock(frame, corner + Vector::new(24.0, 19.0), c, share);
            }
        }
        Shape::Fish {
            name,
            text,
            wide,
            rights: words,
            shut,
            sort,
        } => {
            let tall = shape.area(at).height;
            let top = at - Vector::new(0.0, tall / 2.0);
            let swim = top + Vector::new(0.0, 12.0);
            let hidden = name.starts_with('.');
            let pale = if hidden { 0.45 } else { 1.0 };
            let (edge, area) = (edge.scale_alpha(pale), area.scale_alpha(pale));
            let large = 1.0 + 0.14 * lift;
            match sort {
                Sort::Plain => fish(frame, swim, 0.86 * large, [edge, area]),
                Sort::Heavy => fish(frame, swim, 1.18 * large, [edge, area]),
                Sort::Link | Sort::Broken => {
                    let bad = *sort == Sort::Broken;
                    let tone = if bad { c.signs[2].bar } else { t.wood };
                    let post = Path::line(
                        swim + Vector::new(-4.0, -9.0),
                        swim + Vector::new(-4.0, 12.0),
                    );
                    frame.stroke(&post, line(fade(t.wood.between(Color::BLACK, 0.2)), 3.0));
                    let board = Path::new(|p| {
                        p.move_to(swim + Vector::new(-17.0, -9.0) * large);
                        p.line_to(swim + Vector::new(12.0, -9.0) * large);
                        p.line_to(swim + Vector::new(20.0, -2.5) * large);
                        p.line_to(swim + Vector::new(12.0, 4.0) * large);
                        p.line_to(swim + Vector::new(-17.0, 4.0) * large);
                        p.close();
                    });
                    frame.fill(&board, fade(tone));
                    let sign = if bad { "×" } else { "→" };
                    let at = swim + Vector::new(-1.0, -2.5);
                    frame.fill_text(middle(sign, at, true, fade(Color::WHITE)));
                }
                Sort::Pack => {
                    let size = Size::new(34.0, 24.0) * large;
                    let corner = swim - Vector::new(size.width / 2.0, size.height / 2.0);
                    let body = Path::rounded_rectangle(corner, size, 3.0.into());
                    frame.fill(&body, fade(t.glow.between(t.wood, 0.45)));
                    frame.stroke(&body, line(fade(t.wood.between(Color::BLACK, 0.15)), 1.5));
                    let ropes = Path::new(|p| {
                        p.move_to(Point::new(swim.x, corner.y));
                        p.line_to(Point::new(swim.x, corner.y + size.height));
                        p.move_to(Point::new(corner.x, swim.y));
                        p.line_to(Point::new(corner.x + size.width, swim.y));
                    });
                    frame.stroke(&ropes, line(fade(t.wood.between(Color::BLACK, 0.3)), 1.6));
                }
            }
            if *shut {
                lock(frame, swim + Vector::new(22.0, -1.0), c, share);
            }
            let fit = |words: &str, size: f32, font| {
                size * ((wide - 2.0) / width_in(words, size, font).max(1.0)).min(1.0)
            };
            let ink = fade(if hidden { c.soft } else { c.text });
            let size = fit(name, SMALL, theme::STRONG);
            let at = top + Vector::new(0.0, 33.0);
            frame.fill_text(Text {
                size: size.into(),
                ..middle(name, at, true, ink)
            });
            let size = fit(text, SMALL - 2.0, theme::CODE);
            frame.fill_text(mono(text, top + Vector::new(0.0, 48.0), size, fade(c.soft)));
            if !words.is_empty() {
                rights(frame, words, top + Vector::new(0.0, 63.0), c, share);
            }
        }
        Shape::More(many) => {
            frame.fill_text(middle(&format!("+{many}"), at, true, fade(c.soft)));
        }
        Shape::Me { name, crown } => {
            let wide = width_in(name, SMALL - 1.0, theme::STRONG) + 14.0;
            let plate = Rectangle::new(at - Vector::new(18.0 + wide, 24.0), Size::new(wide, 20.0));
            let body =
                Path::rounded_rectangle(plate.position(), plate.size(), theme::RADIUS.into());
            frame.fill(&body, edge);
            let words = Text {
                size: (SMALL - 1.0).into(),
                ..middle(name, plate.center(), true, fade(c.ground))
            };
            frame.fill_text(words);
            let flap = if gone < 1.0 {
                0.6 + (gone * 24.0).sin() * 0.5
            } else {
                0.5 * lift
            };
            penguin(
                frame,
                at - Vector::new(0.0, 4.0 * lift),
                0.92,
                left,
                flap,
                *crown,
            );
        }
        Shape::Seal {
            name,
            text,
            pulse,
            busy,
        } => {
            let place = Rectangle::new(
                at + Vector::new(-(SEALS - 14.0) / 2.0, -5.0),
                Size::new(SEALS - 14.0, 43.0),
            );
            let more = 2.0 * lift;
            let mut low = place;
            low.y += 6.0;
            frame.fill(&outline(low, more), fade(t.side));
            let body = outline(place, more);
            frame.fill(&body, area);
            frame.stroke(&body, line(edge, 1.3));
            seal(
                frame,
                at + Vector::new(-4.0, 1.0),
                *pulse,
                *busy,
                &t,
                c,
                share,
            );
            frame.fill_text(middle(
                name,
                at + Vector::new(0.0, 12.0),
                true,
                fade(c.text),
            ));
            let wide = width_in(text, SMALL - 2.5, theme::CODE);
            let size = (SMALL - 2.5) * ((SEALS - 32.0) / wide.max(1.0)).min(1.0);
            frame.fill_text(mono(text, at + Vector::new(0.0, 26.0), size, fade(c.soft)));
        }
        Shape::Tower {
            name,
            text,
            light,
            flag,
        } => {
            let foot = at + Vector::new(-32.0, TOWER / 2.0 - 12.0);
            let rock = Path::new(|p| {
                p.move_to(foot + Vector::new(-26.0, 12.0));
                p.line_to(foot + Vector::new(-18.0, -2.0));
                p.line_to(foot + Vector::new(16.0, -4.0));
                p.line_to(foot + Vector::new(28.0, 12.0));
                p.close();
            });
            frame.fill(&rock, fade(t.side));
            let foot = foot - Vector::new(0.0, 2.0 + 2.0 * lift);
            tower(frame, foot, *light, *flag, [edge, area], &t, c);
            let words = at + Vector::new(-10.0, 12.0);
            // Behind the words the beam would make them hard to read.
            frame.fill_text(said(name.clone(), words, SMALL, true, fade(c.text)));
            let ink = match light {
                Light::Red => c.signs[2].ink,
                Light::On => c.signs[0].ink,
                Light::Off => c.soft,
            };
            let words = words + Vector::new(0.0, 16.0);
            frame.fill_text(said(text.clone(), words, SMALL - 1.0, false, fade(ink)));
        }
        Shape::Barrel(full, words) => {
            let place = shape.area(at);
            let size = Size::new(118.0, 20.0);
            let corner = place.position() + Vector::new(0.0, 7.0);
            let body = Path::rounded_rectangle(corner, size, 4.0.into());
            frame.fill(&body, fade(c.ground));
            let part = Size::new((size.width - 4.0) * full, size.height - 4.0);
            if part.width > 1.0 {
                let level =
                    Path::rounded_rectangle(corner + Vector::new(2.0, 2.0), part, 3.0.into());
                frame.fill(&level, area);
            }
            frame.stroke(&body, line(edge, 1.4 + lift));
            let at = corner + Vector::new(size.width + 9.0, 10.0);
            frame.fill_text(said(words.clone(), at, SMALL, true, fade(c.text)));
        }
    }
}

pub fn name_of(linux: &Linux, what: &Spot, language: Language) -> String {
    match what {
        Spot::Me => linux.me.clone(),
        Spot::Folder(path) | Spot::File(path) => path.clone(),
        Spot::Process(pid) => {
            let one = linux.processes.iter().find(|p| p.pid == *pid);
            one.map_or(String::new(), |p| format!("{} ({pid})", p.name))
        }
        Spot::Unit(name) => format!("{name}.service"),
        Spot::Disk => pick(language, ["The disk", "Диск", "Диск"]).into(),
    }
}

/// What just happened, in one sentence.
pub fn noted(linux: &Linux, note: &Note, language: Language) -> String {
    let say = |all, name: &str| pick(language, all).replace("{a}", name).replace('`', "");
    match note {
        Note::Denied(path, what) => {
            let node = linux.nodes.get(path);
            let owner = node.map_or("", |n| n.owner.as_str());
            let words = match what {
                1 => [
                    "The way through {a} is shut for you. It belongs to {b}.",
                    "Шлях через {a} для вас закритий. Власник {b}.",
                    "Путь через {a} для вас закрыт. Владелец {b}.",
                ],
                2 => [
                    "You may not write to {a}. It belongs to {b}.",
                    "Писати в {a} вам не можна. Власник {b}.",
                    "Писать в {a} вам нельзя. Владелец {b}.",
                ],
                _ => [
                    "You may not read {a}. It belongs to {b}.",
                    "Читати {a} вам не можна. Власник {b}.",
                    "Читать {a} вам нельзя. Владелец {b}.",
                ],
            };
            say(words, path).replace("{b}", owner)
        }
        Note::NeedsRoot => say(
            [
                "Only root may do that. With sudo in front you ask in its name.",
                "Це може лише root. Із sudo попереду ви робите це від його імені.",
                "Это может только root. С sudo впереди вы делаете это от его имени.",
            ],
            "",
        ),
        Note::Taken(port) => say(
            [
                "Port {a} is taken: somebody else is listening there.",
                "Порт {a} зайнятий: там уже хтось слухає.",
                "Порт {a} занят: там уже кто-то слушает.",
            ],
            &port.to_string(),
        ),
        Note::Unknown(name) => say(
            [
                "This small Linux does not know `{a}`. The real terminal does.",
                "Цей маленький Linux не знає `{a}`. Справжній термінал знає.",
                "Этот маленький Linux не знает `{a}`. Настоящий терминал знает.",
            ],
            name,
        ),
        Note::Missing(name) => say(
            [
                "There is no {a}. Look at the name, and where you stand.",
                "{a} тут немає. Перевірте назву й те, де ви стоїте.",
                "{a} здесь нет. Проверьте имя и то, где вы стоите.",
            ],
            name,
        ),
        Note::Folder(name) => say(
            [
                "{a} is a folder, or has the wrong kind for this command.",
                "{a} це тека, або не той вид, що потрібен команді.",
                "{a} это папка, или не тот вид, что нужен команде.",
            ],
            name,
        ),
        Note::Went(name) => say(
            [
                "You stand in {a} now.",
                "Тепер ви стоїте в {a}.",
                "Теперь вы стоите в {a}.",
            ],
            name,
        ),
        Note::Made(name) => say(["{a} is new.", "З’явилося {a}.", "Появилось {a}."], name),
        Note::Changed(name) => say(
            [
                "{a} is changed. The other lines stayed as they were.",
                "{a} змінено. Решта рядків лишилася як була.",
                "{a} изменён. Остальные строки остались как были.",
            ],
            name,
        ),
        Note::Wrote(name) => say(
            [
                "{a} was written anew. What stood there before is gone.",
                "{a} записано наново. Того, що там було, вже немає.",
                "{a} записан заново. Того, что там было, уже нет.",
            ],
            name,
        ),
        Note::Added(name) => say(
            [
                "One more line at the end of {a}. The old ones stay.",
                "У кінці {a} додався рядок. Старі лишилися.",
                "В конец {a} добавилась строка. Старые остались.",
            ],
            name,
        ),
        Note::Copied(name) => say(
            [
                "{a} is a copy with a life of its own.",
                "{a} це копія, далі вона живе сама.",
                "{a} это копия, дальше она живёт сама.",
            ],
            name,
        ),
        Note::Moved(name) => say(
            [
                "{a}: the same file in another place or with another name.",
                "{a}: той самий файл, тільки в іншому місці або з іншою назвою.",
                "{a}: тот же файл, только в другом месте или с другим именем.",
            ],
            name,
        ),
        Note::Gone(name) => say(
            [
                "{a}: gone. There is no bin here.",
                "{a}: видалено. Кошика тут немає.",
                "{a}: удалено. Корзины здесь нет.",
            ],
            name,
        ),
        Note::Linked(name) => say(
            [
                "{a} is a signpost. The files themselves lie where it points.",
                "{a} це дороговказ. Самі файли лежать там, куди він веде.",
                "{a} это указатель. Сами файлы лежат там, куда он ведёт.",
            ],
            name,
        ),
        Note::Rights(name) => say(
            [
                "{a} has other rights now.",
                "У {a} тепер інші права.",
                "У {a} теперь другие права.",
            ],
            name,
        ),
        Note::Owner(name) => say(
            [
                "{a} belongs to somebody else now.",
                "{a} тепер належить іншому.",
                "{a} теперь принадлежит другому.",
            ],
            name,
        ),
        Note::Ended(name) => say(
            ["{a} has ended.", "{a} завершився.", "{a} завершился."],
            name,
        ),
        Note::Stubborn(name) => say(
            [
                "{a} heard the request and stays. A request can be ignored, `-9` cannot.",
                "{a} почув прохання й лишився. Прохання можна не слухати, а `-9` ні.",
                "{a} услышал просьбу и остался. Просьбу можно не слушать, а `-9` нельзя.",
            ],
            name,
        ),
        Note::Again(name) => say(
            [
                "{a} is back at once: its service has `Restart`. Stop the service, not the process.",
                "{a} одразу повернувся: у його служби є `Restart`. Зупиняйте службу, а не процес.",
                "{a} сразу вернулся: у его службы есть `Restart`. Останавливайте службу, а не процесс.",
            ],
            name,
        ),
        Note::Paused(name) => say(
            [
                "{a} sleeps and takes no time of the processor. `-CONT` wakes it.",
                "{a} спить і не займає процесор. `-CONT` його розбудить.",
                "{a} спит и не занимает процессор. `-CONT` его разбудит.",
            ],
            name,
        ),
        Note::Started(name) => say(["{a} is running.", "{a} працює.", "{a} работает."], name),
        Note::Failed(name) => say(
            [
                "{a} did not come up. The journal says why.",
                "{a} не запустився. Журнал скаже чому.",
                "{a} не запустился. Журнал скажет почему.",
            ],
            name,
        ),
        Note::Enabled(name) => say(
            [
                "{a} will start with the machine. It does not start it now.",
                "{a} запускатиметься разом із машиною. Зараз це його не запускає.",
                "{a} будет запускаться вместе с машиной. Сейчас это его не запускает.",
            ],
            name,
        ),
        Note::NotRead(name) => say(
            [
                "The file of {a} has changed, but systemd still knows the old one. `daemon-reload` reads it anew.",
                "Файл {a} змінився, але systemd знає ще старий. `daemon-reload` перечитає його.",
                "Файл {a} изменился, но systemd знает ещё старый. `daemon-reload` перечитает его.",
            ],
            name,
        ),
        Note::Packed(name) => say(
            [
                "{a}: everything in one file. What was packed is still there too.",
                "{a}: усе в одному файлі. Те, що пакували, теж лишилося.",
                "{a}: всё в одном файле. То, что упаковывали, тоже осталось.",
            ],
            name,
        ),
        Note::Unpacked(name) => say(
            [
                "{a} is unpacked, and stays as it was.",
                "{a} розпаковано, сам він лишився як був.",
                "{a} распакован, сам он остался как был.",
            ],
            name,
        ),
        Note::Became(name) => say(
            ["You are {a} now.", "Тепер ви {a}.", "Теперь вы {a}."],
            name,
        ),
        Note::Person(name) => say(
            [
                "Done for {a}. Groups count from the next login.",
                "Готово для {a}. Групи діють від наступного входу.",
                "Готово для {a}. Группы действуют со следующего входа.",
            ],
            name,
        ),
    }
}

/// What a command does, in a few words.
pub fn about(line: &str, language: Language) -> &'static str {
    let line = line.strip_prefix("sudo ").unwrap_or(line);
    let has = |part: &str| line.contains(part);
    let all = match line.split(' ').next().unwrap_or_default() {
        "kill" if has("-STOP") => ["puts it to sleep", "присипляє", "усыпляет"],
        "kill" if has("-CONT") => ["wakes it", "будить", "будит"],
        "kill" if has("-9") => [
            "ends it at once, without asking",
            "вбиває одразу, без питань",
            "убивает сразу, без вопросов",
        ],
        "kill" => [
            "asks it to end",
            "просить завершитися",
            "просит завершиться",
        ],
        "systemctl" if has(" status") => [
            "how it is, with its last words",
            "як вона, з останніми словами",
            "как она, с последними словами",
        ],
        "systemctl" if has("daemon-reload") => [
            "systemd reads its files anew",
            "systemd перечитує свої файли",
            "systemd перечитывает свои файлы",
        ],
        "systemctl" if has(" restart") => [
            "stops it and starts it",
            "зупиняє й запускає",
            "останавливает и запускает",
        ],
        "systemctl" if has(" start") => ["starts it now", "запускає зараз", "запускает сейчас"],
        "systemctl" if has(" stop") => ["stops it now", "зупиняє зараз", "останавливает сейчас"],
        "systemctl" if has(" enable") => [
            "starts it with the machine from now on",
            "запускатиме разом із машиною",
            "будет запускать вместе с машиной",
        ],
        "systemctl" if has(" disable") => [
            "no longer starts it with the machine",
            "більше не запускає разом із машиною",
            "больше не запускает вместе с машиной",
        ],
        "echo" if has(">>") || has("tee -a") => [
            "adds a line at the end",
            "додає рядок у кінець",
            "добавляет строку в конец",
        ],
        "pwd" => [
            "says where you stand",
            "каже, де ви стоїте",
            "говорит, где вы стоите",
        ],
        "ls" => [
            "shows what lies in a folder",
            "показує, що лежить у теці",
            "показывает, что лежит в папке",
        ],
        "cd" => [
            "goes into a folder",
            "переходить у теку",
            "переходит в папку",
        ],
        "cat" => [
            "shows what stands in the file",
            "показує, що записано у файлі",
            "показывает, что записано в файле",
        ],
        "head" => ["the first lines", "перші рядки", "первые строки"],
        "tail" => ["the last lines", "останні рядки", "последние строки"],
        "wc" => ["counts the lines", "рахує рядки", "считает строки"],
        "echo" => [
            "writes a line into the file",
            "записує рядок у файл",
            "пишет строку в файл",
        ],
        "touch" => [
            "makes an empty file",
            "створює порожній файл",
            "создаёт пустой файл",
        ],
        "mkdir" => ["makes a folder", "створює теку", "создаёт папку"],
        "rmdir" => [
            "deletes an empty folder",
            "видаляє порожню теку",
            "удаляет пустую папку",
        ],
        "rm" => [
            "deletes for good, there is no bin",
            "видаляє назавжди, кошика немає",
            "удаляет навсегда, корзины нет",
        ],
        "cp" => ["makes a copy", "робить копію", "делает копию"],
        "mv" => [
            "moves or renames",
            "переносить або перейменовує",
            "переносит или переименовывает",
        ],
        "ln" => [
            "puts up a signpost to it",
            "ставить дороговказ на нього",
            "ставит указатель на него",
        ],
        "readlink" => [
            "says where the signpost leads",
            "каже, куди веде дороговказ",
            "говорит, куда ведёт указатель",
        ],
        "chmod" => [
            "changes who may do what",
            "змінює, кому що можна",
            "меняет, кому что можно",
        ],
        "chown" => [
            "gives it to another owner or group",
            "віддає іншому власнику чи групі",
            "отдаёт другому владельцу или группе",
        ],
        "tar" => [
            "packs, unpacks or lists an archive",
            "пакує, розпаковує або показує архів",
            "упаковывает, распаковывает или показывает архив",
        ],
        "id" => [
            "who you are, and in which groups",
            "хто ви і в яких групах",
            "кто вы и в каких группах",
        ],
        "exit" => [
            "back to your own name",
            "назад до свого імені",
            "назад к своему имени",
        ],
        "su" => [
            "becomes another user",
            "стає іншим користувачем",
            "становится другим пользователем",
        ],
        "ps" => [
            "all processes with their numbers",
            "усі процеси з номерами",
            "все процессы с номерами",
        ],
        "ss" => [
            "who listens on which port",
            "хто слухає який порт",
            "кто слушает какой порт",
        ],
        "df" => [
            "how full the disk is",
            "наскільки повний диск",
            "насколько полон диск",
        ],
        "du" => [
            "how much each folder takes",
            "скільки займає кожна тека",
            "сколько занимает каждая папка",
        ],
        "lsof" => [
            "which files are held open, deleted ones too",
            "які файли відкриті, навіть видалені",
            "какие файлы открыты, даже удалённые",
        ],
        "journalctl" => [
            "what the service has written",
            "що записала служба",
            "что записала служба",
        ],
        "groupadd" => [
            "makes a new group",
            "створює нову групу",
            "создаёт новую группу",
        ],
        "useradd" => [
            "makes a new user with a home",
            "створює користувача з домашньою текою",
            "создаёт пользователя с домашней папкой",
        ],
        "usermod" => [
            "adds the user to a group",
            "додає користувача до групи",
            "добавляет пользователя в группу",
        ],
        _ => ["", "", ""],
    };
    pick(language, all)
}
