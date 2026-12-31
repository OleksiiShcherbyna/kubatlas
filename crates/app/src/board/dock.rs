//! The small Docker as a harbor. Images lie as stacks of sheets in the warehouse, containers stand
//! on piers, a pier is a network, a volume is a barrel, and far out lies the registry.

use kubatlas_dock::{Freight, Harbor, Image, Note, Spot, State as Pulse};

use super::ice::Pose;
use super::*;
use crate::smooth::Between;

/// The sky above the water, with the registry on it.
const SKY: f32 = 78.0;
/// The warehouse: how wide it is, what lies in it side by side, and its roof with the name.
const HOUSE: f32 = 236.0;
const STACK: Size = Size::new(106.0, 78.0);
const ROOF: f32 = 38.0;
const PAGE: Size = Size::new(106.0, 58.0);
/// A container on its pier.
const BOX: Size = Size::new(158.0, 92.0);
const BOXES: f32 = 14.0;
/// So many stand side by side.
const ABREAST: usize = 3;
/// The name of a network on its pier, and the edge of the planks above the water.
const HEAD: f32 = 28.0;
const THICK: f32 = 9.0;
const APART: f32 = 30.0;
/// The way from the warehouse to the piers.
const WATER: f32 = 40.0;
const BARREL: Size = Size::new(118.0, 74.0);
const SCRAP: Size = Size::new(96.0, 74.0);
/// Between two parts of the warehouse.
const FLOOR: f32 = 26.0;

/// What a thing of the harbor looks like.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Pier {
        name: String,
        note: String,
        size: Size,
        /// Nobody comes in from outside.
        inner: bool,
        /// What is said where nobody stands on it.
        empty: String,
    },
    House {
        name: String,
        size: Size,
    },
    Stack {
        name: String,
        text: String,
        /// The colour of each sheet, the lowest first.
        sheets: Vec<usize>,
        /// So many of them came out of the cache.
        cached: usize,
        /// It has lost its name.
        lost: bool,
    },
    Box {
        name: String,
        image: String,
        state: String,
        doors: String,
        pulse: Pulse,
        /// Its door leads to a port where nobody listens.
        wrong: bool,
    },
    Barrel {
        name: String,
        text: String,
        full: bool,
    },
    Page {
        name: String,
        text: String,
    },
    /// The registry, with what was brought there.
    Shore {
        name: String,
        text: String,
    },
    Scrap(String),
}

/// How the harbor lies.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    /// Where the land ends and the water begins.
    coast: f32,
}

impl Shape {
    pub fn area(&self, at: Point) -> Rectangle {
        let size = match self {
            Self::Pier { size, .. } | Self::House { size, .. } => *size,
            Self::Stack { .. } => STACK,
            Self::Box { .. } => BOX,
            Self::Barrel { .. } => BARREL,
            Self::Page { .. } => PAGE,
            Self::Shore { .. } => Size::new(220.0, 58.0),
            Self::Scrap(_) => SCRAP,
        };
        Rectangle::new(at - Vector::new(size.width / 2.0, size.height / 2.0), size)
    }

    pub fn layer(&self) -> u8 {
        match self {
            Self::Pier { .. } | Self::House { .. } => 0,
            _ => 1,
        }
    }

    pub fn bears(&self) -> bool {
        self.layer() == 0
    }

    /// How high it swings on a way of this length: a crane lifts it.
    pub fn bow(&self, far: f32) -> f32 {
        match self {
            Self::Box { .. } | Self::Stack { .. } => (far * 0.35).min(70.0),
            Self::Page { .. } => (far * 0.3).min(44.0),
            _ => 0.0,
        }
    }
}

/// The colours of the harbor.
#[derive(Clone, Copy)]
struct Tones {
    night: bool,
    sky: Color,
    sea: Color,
    deep: Color,
    land: Color,
    stone: Color,
    plank: Color,
    beam: Color,
    wall: Color,
    roof: Color,
    far: Color,
    glow: Color,
    steel: Color,
}

impl Tones {
    fn of(c: Colors) -> Self {
        let night = c.ground.r < 0.5;
        let rgb = Color::from_rgb8;
        if night {
            Self {
                night,
                sky: c.side,
                sea: c.side.between(rgb(0x2c, 0x5c, 0x6b), 0.42),
                deep: c.side.between(rgb(0x44, 0x7c, 0x8b), 0.5),
                land: rgb(0x3a, 0x3f, 0x3e),
                stone: rgb(0x2c, 0x31, 0x32),
                plank: rgb(0x57, 0x4c, 0x42),
                beam: rgb(0x39, 0x32, 0x2c),
                wall: rgb(0x3d, 0x3a, 0x3a),
                roof: rgb(0x8c, 0x5f, 0x55),
                far: c.side.between(rgb(0x7c, 0x93, 0x9d), 0.3),
                glow: rgb(0xe9, 0xdc, 0xb4),
                steel: rgb(0x9b, 0xa7, 0xad),
            }
        } else {
            Self {
                night,
                sky: rgb(0xec, 0xf1, 0xee),
                sea: rgb(0xb7, 0xd8, 0xdb),
                deep: rgb(0x96, 0xc2, 0xc8),
                land: rgb(0xe4, 0xdf, 0xd0),
                stone: rgb(0xb9, 0xb2, 0xa1),
                plank: rgb(0xe3, 0xc9, 0xa4),
                beam: rgb(0xb0, 0x8d, 0x66),
                wall: rgb(0xfa, 0xf4, 0xe8),
                roof: rgb(0xd8, 0x92, 0x7d),
                far: rgb(0xcf, 0xdf, 0xdd),
                glow: rgb(0xf7, 0xdd, 0x95),
                steel: rgb(0x7c, 0x8b, 0x92),
            }
        }
    }
}

fn chance(nth: usize) -> f32 {
    let x = (nth as f32 * 78.233 + 4.1).sin() * 43_758.547;
    x - x.floor()
}

fn tone(mark: u32) -> usize {
    (mark % 7) as usize
}

/// The network on whose pier a container stands: the first one that somebody has made.
fn home(one: &Freight) -> Option<&String> {
    let own = one.nets.iter().find(|n| *n != "bridge");
    own.or_else(|| one.nets.iter().next())
}

fn crew<'a>(harbor: &'a Harbor, net: &'a str) -> Vec<&'a Freight> {
    let all = harbor.freight.iter();
    all.filter(|f| home(f).is_some_and(|n| n == net)).collect()
}

fn rows(count: usize, abreast: usize) -> f32 {
    count.div_ceil(abreast).max(1) as f32
}

/// The size of the pier for so many containers.
fn pier(count: usize) -> Size {
    let wide = count.clamp(1, ABREAST) as f32;
    Size::new(
        wide * (BOX.width + BOXES) + BOXES,
        HEAD + rows(count, ABREAST) * (BOX.height + BOXES),
    )
}

/// How tall the warehouse is: images above, papers below.
fn house(harbor: &Harbor) -> [f32; 2] {
    let papers = harbor.papers.len();
    let images = ROOF + rows(harbor.images.len(), 2) * STACK.height + NEAR;
    let below = if papers == 0 {
        0.0
    } else {
        FLOOR + rows(papers, 2) * PAGE.height + NEAR
    };
    [images, below]
}

/// Two small piers find room beside each other.
fn lay(harbor: &Harbor, wide: f32) -> (Vec<(Point, Size)>, f32) {
    let (mut all, mut at, mut tall): (Vec<(Point, Size)>, _, f32) =
        (Vec::new(), Point::ORIGIN, 0.0);
    for net in &harbor.nets {
        let size = pier(crew(harbor, &net.name).len());
        if at.x > 0.0 && at.x + size.width > wide {
            at = Point::new(0.0, at.y + tall + APART);
            tall = 0.0;
        }
        all.push((at, size));
        at.x += size.width + APART;
        tall = tall.max(size.height);
    }
    (all, at.y + tall)
}

/// The width the piers ask for.
fn piers(harbor: &Harbor) -> f32 {
    let most = harbor
        .nets
        .iter()
        .map(|n| pier(crew(harbor, &n.name).len()).width);
    let barrels = harbor.volumes.len() as f32 * (BARREL.width + GAP) + SCRAP.width;
    most.fold(barrels, f32::max)
        .max(2.0 * (BOX.width + 2.0 * BOXES) + APART)
}

/// The room everything needs.
pub fn needs(harbor: &Harbor) -> Size {
    let wide = piers(harbor);
    let [above, below] = house(harbor);
    let water = lay(harbor, wide).1 + THICK + ROOM + BARREL.height;
    Size::new(
        HOUSE + WATER + wide + 2.0 * ROOM,
        SKY + ROOM + (above + below).max(water) + ROOM,
    )
}

/// Everything in its place.
pub fn scene(harbor: &Harbor, c: Colors, language: Language, room: Size, place: Size) -> Scene {
    let own = needs(harbor);
    let least = Size::new(own.width.max(room.width), own.height.max(room.height));
    let scale = (place.width / least.width).min(place.height / least.height);
    let scale = scale.clamp(SMALLEST, LARGEST);
    let size = Size::new(
        (place.width / scale).max(least.width),
        (place.height / scale).max(least.height),
    );
    let coast = ROOM + HOUSE + WATER * 0.4;
    let mut scene = Scene {
        size,
        ..Scene::default()
    };
    let mut build = Build {
        harbor,
        c,
        t: Tones::of(c),
        language,
        scene: &mut scene,
    };
    build.shore();
    build.house();
    let left = ROOM + HOUSE + WATER;
    let wide = size.width - left - ROOM;
    build.piers(left, wide);
    build.cellar(left, size);
    // Wherever something is put down on the water, it is meant for the quay.
    let water = Rectangle::new(
        Point::new(coast, SKY),
        Size::new(size.width - coast, size.height - SKY),
    );
    scene.rooms.push(Room {
        area: water,
        name: String::new(),
        note: String::new(),
        is: Some(Who::Dock(Spot::Quay)),
        kind: Kind::Land(0.0),
    });
    scene.port = Some(Ground { coast });
    scene
}

struct Build<'a> {
    harbor: &'a Harbor,
    c: Colors,
    t: Tones,
    language: Language,
    scene: &'a mut Scene,
}

impl Build<'_> {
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
            shape: super::Shape::Dock(shape),
            edge: paint[0],
            area: paint[1],
            who: Who::Dock(who),
            note: String::new(),
        });
    }

    fn shore(&mut self) {
        let at = Point::new(self.scene.size.width - ROOM - 110.0, SKY - 31.0);
        let count = self.harbor.shore.len();
        let text = match self.harbor.shore.keys().next_back() {
            Some(name) if count == 1 => name.clone(),
            Some(name) => format!("{name} +{}", count - 1),
            None => pick(
                self.language,
                ["ready images", "готові образи", "готовые образы"],
            )
            .into(),
        };
        let shape = Shape::Shore {
            name: pick(self.language, ["Registry", "Реєстр", "Реестр"]).into(),
            text,
        };
        let same = format!("=shore{:?}", self.harbor.shore);
        let paint = [self.t.steel, self.t.wall];
        self.put("shore".into(), vec![same], at, shape, paint, Spot::Shore);
    }

    fn house(&mut self) {
        let [above, below] = house(self.harbor);
        let left = ROOM;
        let top = SKY + ROOM * 0.6;
        // The house reaches down to the ground, whatever lies in it.
        let tall = (self.scene.size.height - top - ROOM * 0.8).max(above + below);
        let shape = Shape::House {
            name: pick(self.language, ["Images", "Образи", "Образы"]).into(),
            size: Size::new(HOUSE, tall),
        };
        let at = Point::new(left + HOUSE / 2.0, top + tall / 2.0);
        let paint = [self.t.beam, self.t.wall];
        let same = vec!["=house".into()];
        self.put("house".into(), same, at, shape, paint, Spot::Shelf);
        let slot = |nth: usize, size: Size, top: f32| {
            let x = left + HOUSE * (0.27 + 0.46 * (nth % 2) as f32);
            Point::new(x, top + size.height * ((nth / 2) as f32 + 0.5))
        };
        for (nth, image) in self.harbor.images.iter().enumerate() {
            self.stack(image, slot(nth, STACK, top + ROOF));
        }
        let floor = top + tall - below + FLOOR;
        let papers = self.harbor.papers.clone();
        for (nth, (name, text)) in papers.iter().enumerate() {
            let same = format!("={name}{text}");
            let line = text.lines().next().unwrap_or("").to_owned();
            let shape = Shape::Page {
                name: name.clone(),
                text: line,
            };
            let (edge, area) = (self.c.mark, self.c.ground);
            self.put(
                format!("p{name}"),
                vec![same],
                slot(nth, PAGE, floor),
                shape,
                [edge, area],
                Spot::Paper(name.clone()),
            );
        }
    }

    fn stack(&mut self, image: &Image, at: Point) {
        let mark = image.mark();
        // What it was made from shows in its colours: the lower sheets are the same ones.
        let solid = image.sheets.iter().filter(|s| s.size > 0);
        let sheets: Vec<usize> = solid.map(|s| tone(s.mark)).collect();
        let cached = image.sheets.iter().take(image.cached);
        let cached = cached.filter(|s| s.size > 0).count();
        let name = Harbor::called(image);
        let own = image.names.is_empty();
        let shape = Shape::Stack {
            name: if own {
                "<none>".into()
            } else {
                name.trim_end_matches(":latest").to_owned()
            },
            text: match image.names.len() {
                0 | 1 => format!("{} MB", image.size()),
                // The same image under one more name.
                more => format!("{} MB  +{}", image.size(), more - 1),
            },
            sheets,
            cached,
            lost: own,
        };
        let same = format!("={:?}{mark}", image.names);
        // A built one grows out of the Dockerfile, a fetched one comes from far away.
        let bought = image.cached == 0
            && image
                .sheets
                .first()
                .is_some_and(|s| s.line.starts_with("ADD rootfs"));
        let origin = if bought && image.sheets.len() <= 3 {
            "shore"
        } else {
            "pDockerfile"
        };
        let paint = [self.c.track(tone(mark)), self.c.area(tone(mark))];
        self.put(
            format!("i{mark}"),
            vec![origin.into(), "shore".into(), same],
            at,
            shape,
            paint,
            Spot::Image(name),
        );
    }

    fn piers(&mut self, left: f32, wide: f32) {
        let (places, tall) = lay(self.harbor, wide);
        let need = BARREL.height + ROOM + THICK;
        let free = self.scene.size.height - SKY - ROOM - need - tall - ROOM * 0.5;
        let top = SKY + ROOM * 0.6 + (free * 0.35).clamp(0.0, 40.0);
        let nets = self.harbor.nets.clone();
        for (net, (corner, size)) in nets.iter().zip(places) {
            // A pier alone in its row is as long as the harbor allows.
            let corner = Point::new(left + corner.x, top + corner.y);
            let half = Vector::new(size.width / 2.0, size.height / 2.0);
            let crew = crew(self.harbor, &net.name);
            let note = match net.name.as_str() {
                "bridge" => pick(self.language, ["no names here", "без імен", "без имён"]),
                _ if net.inner => pick(self.language, ["no way out", "без виходу", "без выхода"]),
                _ => "",
            };
            let shape = Shape::Pier {
                name: net.name.clone(),
                note: note.into(),
                size,
                inner: net.inner,
                empty: if crew.is_empty() {
                    pick(self.language, ["empty", "порожньо", "пусто"]).into()
                } else {
                    String::new()
                },
            };
            let same = format!("={}{}", net.name, net.inner);
            let paint = [self.t.beam, self.t.plank];
            self.put(
                format!("n{}", net.name),
                vec![same],
                corner + half,
                shape,
                paint,
                Spot::Net(net.name.clone()),
            );
            for (nth, one) in crew.into_iter().enumerate() {
                let (column, row) = ((nth % ABREAST) as f32, (nth / ABREAST) as f32);
                let at = corner
                    + Vector::new(
                        BOXES + BOX.width / 2.0 + column * (BOX.width + BOXES),
                        HEAD + BOX.height / 2.0 + row * (BOX.height + BOXES),
                    );
                self.freight(one, at);
                // A gangway to every other network it is in.
                for other in one.nets.iter().filter(|n| **n != net.name) {
                    self.scene.ways.push(Way {
                        from: format!("c{}", one.id),
                        to: format!("n{other}"),
                        lost: false,
                    });
                }
            }
        }
    }

    fn freight(&mut self, one: &Freight, at: Point) {
        let state = match one.state {
            Pulse::Created => pick(self.language, ["created", "створено", "создан"]).to_owned(),
            Pulse::Running => pick(self.language, ["running", "працює", "работает"]).to_owned(),
            Pulse::Paused => pick(self.language, ["paused", "на паузі", "на паузе"]).to_owned(),
            Pulse::Exited(code) => {
                let word = pick(self.language, ["exited", "завершився", "завершился"]);
                format!("{word} ({code})")
            }
        };
        let doors: Vec<String> = one
            .ports
            .iter()
            .map(|(o, i)| format!("{o} → {i}"))
            .collect();
        let wrong = one.runs() && one.ports.iter().any(|(_, i)| one.listens != Some(*i));
        let mounts: Vec<String> = one
            .mounts
            .iter()
            .map(|m| format!("{}:{}", m.from, m.to))
            .collect();
        let same = format!(
            "={}{}{:?}{doors:?}{mounts:?}{:?}{:?}",
            if one.name.contains('_') {
                ""
            } else {
                &one.name
            },
            one.image,
            one.state,
            one.nets,
            one.env
        );
        let nth = tone(one.mark);
        let paint = [self.c.track(nth), self.c.area(nth)];
        let shape = Shape::Box {
            name: one.name.clone(),
            image: one.image.trim_end_matches(":latest").to_owned(),
            state,
            doors: doors.join("  "),
            pulse: one.state,
            wrong,
        };
        self.put(
            format!("c{}", one.id),
            vec![format!("i{}", one.mark), "shore".into(), same],
            at,
            shape,
            paint,
            Spot::Freight(one.name.clone()),
        );
        for mount in one.mounts.iter() {
            let to = if mount.is_volume() {
                format!("v{}", mount.from)
            } else {
                let path = mount.from.trim_start_matches("./").trim_start_matches('.');
                let known =
                    self.harbor.papers.keys().find(|p| {
                        path.is_empty() || *p == path || p.starts_with(&format!("{path}/"))
                    });
                match known {
                    Some(paper) => format!("p{paper}"),
                    None => continue,
                }
            };
            self.scene.ways.push(Way {
                from: format!("c{}", one.id),
                to,
                lost: true,
            });
        }
    }

    /// The barrels at the lower edge, and the place where things are taken apart.
    fn cellar(&mut self, left: f32, size: Size) {
        let y = size.height - ROOM * 0.6 - BARREL.height / 2.0;
        for (nth, (name, files)) in self.harbor.volumes.iter().enumerate() {
            let at = Point::new(
                left + BARREL.width / 2.0 + nth as f32 * (BARREL.width + GAP),
                y,
            );
            let text = match files.keys().next() {
                Some(file) if files.len() == 1 => {
                    file.rsplit('/').next().unwrap_or(file).to_owned()
                }
                Some(_) => format!(
                    "{} {}",
                    files.len(),
                    pick(self.language, ["files", "файли", "файла"])
                ),
                None => pick(self.language, ["empty", "порожньо", "пусто"]).into(),
            };
            let shape = Shape::Barrel {
                name: name.clone(),
                text,
                full: !files.is_empty(),
            };
            let same = format!("={name}{files:?}");
            let paint = [self.t.beam, self.t.plank];
            self.put(
                format!("v{name}"),
                vec![same],
                at,
                shape,
                paint,
                Spot::Volume(name.clone()),
            );
        }
        let at = Point::new(size.width - ROOM - SCRAP.width / 2.0, y);
        let words = pick(self.language, ["Clear away", "Прибрати", "Убрать"]);
        let paint = [self.t.steel, self.t.stone];
        self.put(
            "scrap".into(),
            vec!["=scrap".into()],
            at,
            Shape::Scrap(words.into()),
            paint,
            Spot::Scrap,
        );
    }
}

fn mono(words: &str, at: Point, size: f32, color: Color) -> Text {
    Text {
        font: theme::CODE,
        size: size.into(),
        ..middle(words, at, false, color)
    }
}

/// Words that get smaller, and then shorter, instead of running over the edge.
pub(super) fn fitting(
    words: &str,
    at: Point,
    room: f32,
    size: f32,
    bold: bool,
    color: Color,
) -> Text {
    let font = if bold { theme::STRONG } else { theme::CODE };
    let mut words = words.to_owned();
    let mut needs = width_in(&words, size, font);
    let least = 0.82;
    if needs * least > room {
        while needs * least > room && words.chars().count() > 4 {
            words.pop();
            needs = width_in(&format!("{words}…"), size, font);
        }
        words.push('…');
    }
    Text {
        font,
        size: (size * (room / needs.max(1.0)).min(1.0)).into(),
        ..middle(&words, at, bold, color)
    }
}

/// Sky, a coast far away, the water, and the land with its wall.
pub fn scenery(frame: &mut Frame, size: Size, ground: &Ground, c: Colors) {
    let t = Tones::of(c);
    let wide = size.width;
    let coast = ground.coast;
    frame.fill_rectangle(Point::ORIGIN, Size::new(wide, SKY), t.sky);
    if t.night {
        for nth in 0..18 {
            let at = Point::new(wide * chance(nth), SKY * 0.7 * chance(nth + 40));
            let dot = Path::circle(at, 0.7 + chance(nth + 9));
            frame.fill(&dot, t.glow.scale_alpha(0.5));
        }
        let moon = Point::new(wide * 0.42, SKY * 0.36);
        frame.fill(&Path::circle(moon, 11.0), t.glow.scale_alpha(0.85));
        frame.fill(&Path::circle(moon + Vector::new(5.0, -3.0), 9.5), t.sky);
    } else {
        frame.fill(
            &Path::circle(Point::new(wide * 0.42, SKY * 0.42), 13.0),
            t.glow,
        );
        for (x, y, large) in [(0.13, 0.36, 1.0), (0.55, 0.24, 0.8)] {
            let at = Point::new(wide * x, SKY * y);
            let cloud = Path::new(|p| {
                for (dx, r) in [(-15.0, 6.5), (-5.0, 10.0), (7.0, 8.5), (17.0, 5.5)] {
                    p.circle(at + Vector::new(dx * large, -r * 0.35 * large), r * large);
                }
            });
            frame.fill(&cloud, Color::WHITE.scale_alpha(0.75));
        }
    }
    // Hills on the other side, and two cranes in front of them.
    let hills = Path::new(|p| {
        p.move_to(Point::new(coast, SKY));
        for nth in 0..6 {
            let x = |k: f32| coast + (wide - coast) * (nth as f32 + k) / 6.0;
            let high = 8.0 + 16.0 * chance(nth + 70);
            p.quadratic_curve_to(
                Point::new(x(0.5), SKY - 2.0 * high),
                Point::new(x(1.0), SKY),
            );
        }
        p.close();
    });
    frame.fill(&hills, t.far);
    for (x, large) in [(0.3, 1.0), (0.42, 0.75)] {
        let foot = Point::new(coast + (wide - coast) * x, SKY);
        let on = |x: f32, y: f32| foot + Vector::new(x, y) * large;
        let crane = Path::new(|p| {
            for (a, b) in [
                (on(-9.0, 0.0), on(-5.0, -30.0)),
                (on(9.0, 0.0), on(5.0, -30.0)),
                (on(-8.0, -9.0), on(8.0, -9.0)),
                (on(-13.0, -30.0), on(34.0, -30.0)),
                (on(0.0, -43.0), on(34.0, -30.0)),
                (on(0.0, -43.0), on(-13.0, -30.0)),
                (on(0.0, -43.0), on(0.0, -30.0)),
                (on(24.0, -30.0), on(24.0, -17.0)),
            ] {
                p.move_to(a);
                p.line_to(b);
            }
        });
        frame.stroke(&crane, line(t.steel.scale_alpha(0.55), 1.7 * large));
    }
    let water = Size::new(wide, size.height - SKY);
    frame.fill_rectangle(Point::new(0.0, SKY), water, t.sea);
    let ripples = Path::new(|p| {
        for nth in 0..(water.height * wide / 9000.0) as usize {
            let x = coast + (wide - coast) * chance(nth * 3 + 5);
            let y = SKY + 10.0 + (water.height - 14.0) * chance(nth * 7 + 1);
            let long = 9.0 + 16.0 * chance(nth + 2);
            p.move_to(Point::new(x, y));
            p.quadratic_curve_to(Point::new(x + long / 2.0, y - 3.5), Point::new(x + long, y));
        }
    });
    frame.stroke(&ripples, line(t.deep, 1.6));
    // The land, and the wall that holds it.
    frame.fill_rectangle(
        Point::new(0.0, SKY - 6.0),
        Size::new(coast, water.height + 6.0),
        t.land,
    );
    frame.fill_rectangle(
        Point::new(coast, SKY - 6.0),
        Size::new(8.0, water.height + 6.0),
        t.stone,
    );
    let joints = Path::new(|p| {
        let mut y = SKY + 12.0;
        while y < size.height {
            p.move_to(Point::new(coast, y));
            p.line_to(Point::new(coast + 8.0, y));
            y += 22.0;
        }
    });
    frame.stroke(&joints, line(t.land, 1.4));
    // Bollards to tie ships to.
    for nth in 0..3 {
        let y = SKY + water.height * (0.24 + 0.27 * nth as f32);
        let at = Point::new(coast - 8.0, y);
        frame.fill(&Path::circle(at, 4.6), t.steel);
        frame.fill(&Path::circle(at - Vector::new(1.2, 1.4), 1.5), t.wall);
    }
}

/// A gangway to another network, or the hose to a barrel.
pub fn way(frame: &mut Frame, from: &Moving, to: &Moving, hose: bool, share: f32, c: Colors) {
    let t = Tones::of(c);
    let (super::Shape::Dock(a), super::Shape::Dock(b)) = (&from.thing.shape, &to.thing.shape)
    else {
        return;
    };
    let (a, b) = (a.area(from.at()), b.area(to.at()));
    if hose {
        // It leaves at the foot of the box and ends in the lid of the barrel.
        let below = b.y > a.y + a.height;
        let start = Point::new(a.x + 26.0, a.y + a.height - 2.0);
        let end = if below {
            Point::new(b.center_x(), b.y + 5.0)
        } else {
            Point::new(b.x + b.width - 4.0, b.center_y())
        };
        let deep = ((end.y - start.y) * 0.5).max(24.0);
        let path = Path::new(|p| {
            p.move_to(start);
            let last = if below {
                end - Vector::new(0.0, deep)
            } else {
                end + Vector::new(40.0, 0.0)
            };
            p.bezier_curve_to(start + Vector::new(0.0, deep), last, end);
        });
        let dark = t.beam.between(Color::BLACK, 0.15).scale_alpha(share);
        frame.stroke(&path, line(dark, 6.0));
        frame.stroke(
            &path,
            line(t.glow.between(t.plank, 0.4).scale_alpha(share), 3.0),
        );
        for at in [start, end] {
            frame.fill(&Path::circle(at, 5.0), t.steel.scale_alpha(share));
        }
        return;
    }
    // To the nearest edge of the other pier.
    let x = |of: Rectangle| of.x + 24.0..=of.x + of.width - 24.0;
    let start = a.center();
    let to_x = start.x.clamp(*x(b).start(), *x(b).end());
    let below = b.center_y() > start.y;
    let start = Point::new(start.x + 46.0, if below { a.y + a.height } else { a.y });
    let end = if to_x == a.center_x() || !(b.y..b.y + b.height).contains(&start.y) {
        Point::new(to_x + 46.0, if below { b.y } else { b.y + b.height })
    } else if b.x > a.x {
        Point::new(b.x, a.center_y())
    } else {
        Point::new(b.x + b.width, a.center_y())
    };
    let end = start + (end - start) * share;
    let along = end - start;
    let long = along.x.hypot(along.y).max(1.0);
    let aside = Vector::new(-along.y / long, along.x / long);
    let steps = (long / 7.5).max(2.0) as usize;
    let planks = Path::new(|p| {
        for nth in 0..=steps {
            let at = start + along * (nth as f32 / steps as f32);
            p.move_to(at - aside * 6.0);
            p.line_to(at + aside * 6.0);
        }
    });
    frame.stroke(&planks, line(t.plank.scale_alpha(share), 4.6));
    for side in [-6.5, 6.5] {
        let rail = Path::line(start + aside * side, end + aside * side);
        frame.stroke(&rail, line(t.beam.scale_alpha(share), 1.6));
    }
}

/// Thin sheets on top of each other, seen from the side and a little from above.
fn stack(
    frame: &mut Frame,
    at: Point,
    sheets: &[usize],
    cached: usize,
    lift: f32,
    c: Colors,
    [share, pale]: [f32; 2],
) {
    let many = sheets.len().clamp(1, 7);
    let step = (30.0 / many as f32).min(7.0) + 2.4 * lift;
    let (half, slant) = (32.0, 9.0);
    let low = at + Vector::new(0.0, 15.0);
    for (nth, tone) in sheets.iter().rev().take(7).rev().enumerate() {
        // Each new one comes down from above.
        let falls = (1.0 - share) * 26.0 * (nth as f32 + 1.0);
        let y = low.y - nth as f32 * step - falls;
        let on = |x: f32, dy: f32| Point::new(low.x + x, y + dy);
        let edge = c.track(*tone).scale_alpha(share * pale);
        let side = Path::new(|p| {
            p.move_to(on(-half, 0.0));
            p.line_to(on(half - slant, 0.0));
            p.line_to(on(half, -slant));
            p.line_to(on(half, -slant + step * 0.72));
            p.line_to(on(half - slant, step * 0.72));
            p.line_to(on(-half, step * 0.72));
            p.close();
        });
        frame.fill(&side, edge);
        let top = Path::new(|p| {
            p.move_to(on(-half, 0.0));
            p.line_to(on(-half + slant, -slant));
            p.line_to(on(half, -slant));
            p.line_to(on(half - slant, 0.0));
            p.close();
        });
        frame.fill(&top, c.area(*tone).scale_alpha(share * pale));
        frame.stroke(&top, line(edge, 1.1));
        if nth < cached {
            // It was there already: a small tick at its side.
            let tick = Path::new(|p| {
                let at = on(half + 6.0, -slant * 0.5);
                p.move_to(at + Vector::new(-3.0, 0.0));
                p.line_to(at + Vector::new(-0.6, 2.6));
                p.line_to(at + Vector::new(4.0, -3.0));
            });
            frame.stroke(&tick, line(c.good.scale_alpha(share * pale), 1.7));
        }
    }
}

/// A plate at the side of a container, with a lamp or words on it.
pub(super) fn plate(frame: &mut Frame, center: Point, size: Size, back: Color, edge: Color) {
    let corner = center - Vector::new(size.width / 2.0, size.height / 2.0);
    let body = Path::rounded_rectangle(corner, size, 3.0.into());
    frame.fill(&body, back);
    frame.stroke(&body, line(edge, 1.0));
}

pub fn draw(frame: &mut Frame, shape: &Shape, at: Point, paint: [Color; 2], pose: Pose, c: Colors) {
    let t = Tones::of(c);
    let Pose {
        gone, lift, share, ..
    } = pose;
    let fade = |color: Color| color.scale_alpha(share);
    let [edge, area] = paint;
    let place = shape.area(at);
    let corner = place.position();
    match shape {
        Shape::Pier {
            name,
            note,
            inner,
            empty,
            ..
        } => {
            let more = 2.0 * lift;
            let place = place.expand(more);
            let (left, right) = (place.x, place.x + place.width);
            let foot = place.y + place.height;
            // Piles in the water, then the side of the planks.
            let mut x = left + 16.0;
            while x < right - 8.0 {
                let pile = Rectangle::new(Point::new(x, foot), Size::new(7.0, THICK + 8.0));
                frame.fill_rectangle(
                    pile.position(),
                    pile.size(),
                    fade(t.beam.between(Color::BLACK, 0.2)),
                );
                x += 44.0;
            }
            let ring = Rectangle::new(
                Point::new(left - 2.0, foot + THICK + 4.0),
                Size::new(place.width + 4.0, 4.0),
            );
            frame.fill(
                &Path::rounded_rectangle(ring.position(), ring.size(), 2.0.into()),
                fade(t.deep),
            );
            let side = Path::rounded_rectangle(
                Point::new(left, foot - 6.0),
                Size::new(place.width, THICK + 6.0),
                4.0.into(),
            );
            frame.fill(&side, fade(t.beam));
            let body = Path::rounded_rectangle(place.position(), place.size(), 5.0.into());
            frame.fill(&body, area);
            let seams = Path::new(|p| {
                let mut y = place.y + HEAD - 2.0;
                while y < foot - 6.0 {
                    p.move_to(Point::new(left + 3.0, y));
                    p.line_to(Point::new(right - 3.0, y));
                    y += 21.0;
                }
            });
            frame.stroke(&seams, line(fade(t.beam.scale_alpha(0.35)), 1.0));
            frame.stroke(&body, line(edge, 1.5));
            if *inner {
                // A fence around it.
                let fence = Path::rounded_rectangle(
                    place.position() + Vector::new(4.0, 4.0),
                    Size::new(place.width - 8.0, place.height - 8.0),
                    4.0.into(),
                );
                let mut stroke = line(fade(t.steel), 1.6);
                stroke.line_dash = LineDash {
                    segments: &[2.0, 5.0],
                    offset: 0,
                };
                frame.stroke(&fence, stroke);
            }
            if !empty.is_empty() {
                let at = place.center() + Vector::new(0.0, 10.0);
                frame.fill_text(middle(empty, at, false, fade(c.text)));
            }
            // Two nodes and a line: a network.
            let sign = place.position() + Vector::new(15.0, 14.0);
            let ink = fade(c.text);
            frame.stroke(
                &Path::line(sign, sign + Vector::new(12.0, 0.0)),
                line(ink, 1.6),
            );
            for x in [0.0, 12.0] {
                frame.fill(&Path::circle(sign + Vector::new(x, 0.0), 3.6), ink);
            }
            frame.fill_text(said(
                name.clone(),
                sign + Vector::new(21.0, 0.0),
                BODY,
                true,
                ink,
            ));
            let used = 40.0 + width_in(name, BODY, theme::STRONG);
            let wide = width_in(note, SMALL - 2.0, theme::TEXT);
            if used + wide + 14.0 < place.width {
                let at = Point::new(right - 12.0 - wide, sign.y);
                frame.fill_text(said(note.clone(), at, SMALL - 2.0, false, fade(c.soft)));
            }
        }
        Shape::House { name, size } => {
            let wall = Rectangle::new(
                corner + Vector::new(0.0, 16.0),
                Size::new(size.width, size.height - 16.0),
            );
            frame.fill_rectangle(wall.position(), wall.size(), area);
            let boards = Path::new(|p| {
                let mut x = wall.x + 26.0;
                while x < wall.x + wall.width {
                    p.move_to(Point::new(x, wall.y));
                    p.line_to(Point::new(x, wall.y + wall.height));
                    x += 26.0;
                }
            });
            frame.stroke(&boards, line(fade(t.beam.scale_alpha(0.16)), 1.0));
            frame.stroke(
                &Path::rectangle(wall.position(), wall.size()),
                line(edge, 1.5),
            );
            let roof = Path::new(|p| {
                p.move_to(corner + Vector::new(-8.0, 32.0));
                p.line_to(corner + Vector::new(12.0, 4.0));
                p.line_to(corner + Vector::new(size.width - 12.0, 4.0));
                p.line_to(corner + Vector::new(size.width + 8.0, 32.0));
                p.close();
            });
            frame.fill(&roof, fade(t.roof));
            frame.stroke(&roof, line(fade(t.roof.between(Color::BLACK, 0.25)), 1.5));
            let ink = if t.night {
                c.text
            } else {
                Color::from_rgb8(0x3a, 0x24, 0x1e)
            };
            frame.fill_text(middle(
                name,
                corner + Vector::new(size.width / 2.0, 19.0),
                true,
                fade(ink),
            ));
        }
        Shape::Stack {
            name,
            text,
            sheets,
            cached,
            lost,
        } => {
            let pale = if *lost { 0.5 } else { 1.0 };
            stack(
                frame,
                at - Vector::new(0.0, 16.0),
                sheets,
                *cached,
                lift,
                c,
                [share, pale],
            );
            let ink = fade(if *lost { c.soft } else { c.text });
            let below = at + Vector::new(0.0, 18.0);
            frame.fill_text(fitting(
                name,
                below,
                STACK.width - 6.0,
                SMALL - 1.0,
                true,
                ink,
            ));
            frame.fill_text(mono(
                text,
                below + Vector::new(0.0, 14.0),
                SMALL - 3.0,
                fade(c.soft),
            ));
        }
        Shape::Box {
            name,
            image,
            state,
            doors,
            pulse,
            wrong,
        } => {
            let more = 2.5 * lift + 6.0 * (garden::pop(share) - 1.0).min(0.0);
            let place = place.expand(more);
            // On its way it hangs on a crane.
            if gone < 1.0 {
                let hook = Point::new(at.x, place.y - 26.0);
                let ropes = Path::new(|p| {
                    p.move_to(Point::new(place.x + 12.0, place.y));
                    p.line_to(hook);
                    p.line_to(Point::new(place.x + place.width - 12.0, place.y));
                    p.move_to(hook);
                    p.line_to(hook - Vector::new(0.0, 22.0));
                });
                frame.stroke(&ropes, line(fade(t.steel), 1.7));
            }
            // By night both colours are one, and nobody would see the steel.
            let area = if t.night {
                area.between(c.ground, 0.3)
            } else {
                area
            };
            let still = !matches!(pulse, Pulse::Running);
            let (edge, area) = if still {
                (edge.between(c.mark, 0.6), area.between(c.raised, 0.7))
            } else {
                (edge, area)
            };
            frame.fill_rectangle(
                place.position() + Vector::new(3.0, 5.0),
                place.size(),
                fade(Color::BLACK.scale_alpha(if t.night { 0.3 } else { 0.13 })),
            );
            let body = Path::rounded_rectangle(place.position(), place.size(), 4.0.into());
            frame.fill(&body, fade(area));
            // The ribs of the steel.
            let ribs = Path::new(|p| {
                let mut x = place.x + 11.0;
                while x < place.x + place.width - 6.0 {
                    p.move_to(Point::new(x, place.y + 7.0));
                    p.line_to(Point::new(x, place.y + place.height - 7.0));
                    x += 9.0;
                }
            });
            frame.stroke(
                &ribs,
                line(
                    fade(edge.scale_alpha(if t.night { 0.5 } else { 0.28 })),
                    2.2,
                ),
            );
            frame.stroke(&body, line(fade(edge), 2.2));
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let at = Point::new(
                    place.x + x * (place.width - 9.0),
                    place.y + y * (place.height - 7.0),
                );
                frame.fill_rectangle(at, Size::new(9.0, 7.0), fade(edge));
            }
            let room = place.width - 24.0;
            let line_at = |y: f32| Point::new(place.center_x(), place.y + y);
            plate(
                frame,
                line_at(28.0),
                Size::new(room, 38.0),
                fade(c.ground),
                fade(edge),
            );
            frame.fill_text(fitting(
                name,
                line_at(20.0),
                room - 10.0,
                SMALL,
                true,
                fade(c.text),
            ));
            frame.fill_text(fitting(
                image,
                line_at(36.0),
                room - 10.0,
                SMALL - 2.0,
                false,
                fade(c.soft),
            ));
            let lamp = match pulse {
                Pulse::Running => c.good,
                Pulse::Paused => c.warn,
                Pulse::Exited(0) | Pulse::Created => c.mark,
                Pulse::Exited(_) => c.signs[2].bar,
            };
            let wide = width_in(state, SMALL - 2.0, theme::STRONG) + 26.0;
            let state_at = line_at(59.0);
            plate(
                frame,
                state_at,
                Size::new(wide, 17.0),
                fade(c.ground),
                fade(lamp),
            );
            let dot = state_at - Vector::new(wide / 2.0 - 9.0, 0.0);
            if *pulse == Pulse::Running {
                frame.fill(&Path::circle(dot, 6.0), fade(lamp.scale_alpha(0.3)));
            }
            frame.fill(&Path::circle(dot, 3.6), fade(lamp));
            frame.fill_text(Text {
                size: (SMALL - 2.0).into(),
                ..middle(state, state_at + Vector::new(6.0, 0.0), true, fade(c.text))
            });
            if !doors.is_empty() {
                // The door to the outside.
                let (tone, at) = (if *wrong { c.signs[2].bar } else { t.steel }, line_at(79.0));
                let size = SMALL - 2.0;
                let wide = (width_in(doors, size, theme::CODE) + 26.0).min(place.width - 20.0);
                plate(
                    frame,
                    at,
                    Size::new(wide, 17.0),
                    fade(t.glow.between(c.ground, 0.35)),
                    fade(tone),
                );
                let ink = if t.night {
                    Color::from_rgb8(0x2a, 0x26, 0x1c)
                } else {
                    c.text
                };
                frame.fill_text(fitting(doors, at, wide - 10.0, size, false, fade(ink)));
                if *wrong {
                    let at = at + Vector::new(wide / 2.0, -8.0);
                    frame.fill(&Path::circle(at, 7.0), fade(tone));
                    frame.fill_text(middle("!", at, true, fade(c.on_accent)));
                }
            }
        }
        Shape::Barrel { name, text, full } => {
            let top = at - Vector::new(0.0, 15.0);
            let large = 1.0 + 0.08 * lift;
            let (wide, tall, flat) = (24.0 * large, 17.0 * large, 6.0 * large);
            let on = |x: f32, y: f32| top + Vector::new(x, y);
            let body = Path::new(|p| {
                p.move_to(on(-wide, -tall));
                p.bezier_curve_to(on(-wide - 5.0, -5.0), on(-wide - 5.0, 5.0), on(-wide, tall));
                p.bezier_curve_to(
                    on(-wide, tall + flat),
                    on(wide, tall + flat),
                    on(wide, tall),
                );
                p.bezier_curve_to(on(wide + 5.0, 5.0), on(wide + 5.0, -5.0), on(wide, -tall));
                p.close();
            });
            frame.fill(&body, fade(area));
            let staves = Path::new(|p| {
                for x in [-13.0, 0.0, 13.0] {
                    p.move_to(on(x, -tall));
                    p.quadratic_curve_to(on(x * 1.2, 0.0), on(x, tall + 3.0));
                }
            });
            frame.stroke(&staves, line(fade(edge.scale_alpha(0.5)), 1.1));
            for y in [-7.0, 10.0] {
                let hoop = Path::new(|p| {
                    p.move_to(on(-wide - 3.0, y));
                    p.quadratic_curve_to(on(0.0, y + 2.0 * flat - 3.0), on(wide + 3.0, y));
                });
                frame.stroke(&hoop, line(fade(t.steel), 3.0));
            }
            frame.stroke(&body, line(edge, 1.5));
            let lid = Path::new(|p| {
                p.ellipse(iced::widget::canvas::path::arc::Elliptical {
                    center: on(0.0, -tall),
                    radii: Vector::new(wide, flat),
                    rotation: iced::Radians(0.0),
                    start_angle: iced::Radians(0.0),
                    end_angle: iced::Radians(std::f32::consts::TAU),
                });
            });
            frame.fill(
                &lid,
                if *full {
                    c.good.scale_alpha(0.75 * share)
                } else {
                    fade(t.beam)
                },
            );
            frame.stroke(&lid, line(edge, 1.5));
            let below = at + Vector::new(0.0, 17.0);
            frame.fill_text(fitting(
                name,
                below,
                BARREL.width - 4.0,
                SMALL - 1.0,
                true,
                fade(c.text),
            ));
            frame.fill_text(fitting(
                text,
                below + Vector::new(0.0, 14.0),
                BARREL.width - 4.0,
                SMALL - 3.0,
                false,
                fade(c.text),
            ));
        }
        Shape::Page { name, text } => {
            let sheet = Rectangle::new(
                corner + Vector::new(5.0, 3.0),
                Size::new(PAGE.width - 10.0, PAGE.height - 8.0),
            );
            let sheet = sheet.expand(2.0 * lift);
            let fold = 11.0;
            let (right, low) = (sheet.x + sheet.width, sheet.y + sheet.height);
            let body = Path::new(|p| {
                p.move_to(sheet.position());
                p.line_to(Point::new(right - fold, sheet.y));
                p.line_to(Point::new(right, sheet.y + fold));
                p.line_to(Point::new(right, low));
                p.line_to(Point::new(sheet.x, low));
                p.close();
            });
            frame.fill(&body, fade(area));
            frame.stroke(&body, line(fade(edge), 1.3));
            let turned = Path::new(|p| {
                p.move_to(Point::new(right - fold, sheet.y));
                p.line_to(Point::new(right - fold, sheet.y + fold));
                p.line_to(Point::new(right, sheet.y + fold));
            });
            frame.stroke(&turned, line(fade(edge), 1.3));
            let last = name.rsplit('/').next().unwrap_or(name);
            let room = sheet.width - 14.0;
            let mid = sheet.center();
            frame.fill_text(fitting(
                last,
                mid - Vector::new(3.0, 8.0),
                room - 8.0,
                SMALL - 1.0,
                true,
                fade(c.text),
            ));
            frame.fill_text(fitting(
                text,
                mid + Vector::new(0.0, 11.0),
                room,
                SMALL - 3.0,
                false,
                fade(c.soft),
            ));
        }
        Shape::Shore { name, text } => {
            // Halls on an island far out.
            let foot = Point::new(place.x + 40.0, place.y + place.height + 2.0);
            let on = |x: f32, y: f32| foot + Vector::new(x, y);
            let island = Path::new(|p| {
                p.move_to(on(-44.0, 0.0));
                p.bezier_curve_to(on(-30.0, -10.0), on(30.0, -10.0), on(44.0, 0.0));
                p.close();
            });
            frame.fill(&island, fade(t.land));
            for (x, tall, nth) in [(-26.0, 20.0, 0), (-4.0, 30.0, 3), (18.0, 17.0, 5)] {
                let hall = Path::new(|p| {
                    p.move_to(on(x - 10.0, -5.0));
                    p.line_to(on(x - 10.0, -tall));
                    p.line_to(on(x, -tall - 8.0));
                    p.line_to(on(x + 10.0, -tall));
                    p.line_to(on(x + 10.0, -5.0));
                    p.close();
                });
                frame.fill(&hall, fade(c.area(nth)));
                frame.stroke(&hall, line(fade(c.track(nth)), 1.4));
                let window = Rectangle::new(on(x - 3.0, -tall + 3.0), Size::new(6.0, 6.0));
                frame.fill_rectangle(window.position(), window.size(), fade(t.glow));
            }
            let at = Point::new(place.x + 92.0, place.y + 21.0);
            frame.fill_text(said(name.clone(), at, SMALL, true, fade(c.text)));
            let room = place.width - 92.0;
            let half = at + Vector::new(room / 2.0, 17.0);
            let mut words = fitting(text, half, room, SMALL - 3.0, false, fade(c.soft));
            words.align_x = iced::advanced::text::Alignment::Left;
            words.position = Point::new(at.x, half.y);
            frame.fill_text(words);
        }
        Shape::Scrap(name) => {
            let top = at - Vector::new(0.0, 10.0);
            let large = 1.0 + 0.1 * lift;
            let on = |x: f32, y: f32| top + Vector::new(x, y) * large;
            // A barge with an open hold.
            let hull = Path::new(|p| {
                p.move_to(on(-40.0, -6.0));
                p.line_to(on(40.0, -6.0));
                p.line_to(on(31.0, 16.0));
                p.line_to(on(-31.0, 16.0));
                p.close();
            });
            for (x, turn, nth) in [(-18.0, -0.3, 1), (2.0, 0.2, 4), (19.0, -0.12, 6)] {
                frame.with_save(|frame| {
                    frame.translate(on(x, -11.0) - Point::ORIGIN);
                    frame.rotate(turn);
                    let bit = Size::new(17.0, 12.0);
                    let at = Point::new(-bit.width / 2.0, -bit.height / 2.0);
                    frame.fill_rectangle(at, bit, fade(c.area(nth)));
                    frame.stroke(&Path::rectangle(at, bit), line(fade(c.track(nth)), 1.2));
                });
            }
            frame.fill(&hull, fade(area.between(t.steel, 0.35)));
            frame.stroke(&hull, line(fade(edge), 1.6));
            let mark = Path::line(on(-35.0, 4.0), on(35.0, 4.0));
            frame.stroke(&mark, line(fade(t.roof), 3.0));
            frame.fill_text(middle(
                name,
                at + Vector::new(0.0, 25.0),
                true,
                fade(c.text),
            ));
        }
    }
}

/// How the card of a thing is called.
pub fn name_of(harbor: &Harbor, what: &Spot, language: Language) -> String {
    let say = |all| pick(language, all).to_owned();
    match what {
        Spot::Image(name) => {
            let sheets = harbor.image(name).map_or(0, |i| i.sheets.len());
            let word = say(["sheets", "аркушів", "листов"]);
            format!("{} ({word}: {sheets})", name.trim_end_matches(":latest"))
        }
        Spot::Freight(name) | Spot::Net(name) | Spot::Volume(name) | Spot::Paper(name) => {
            name.clone()
        }
        Spot::Shore => say(["The registry", "Реєстр", "Реестр"]),
        Spot::Shelf => say(["The images here", "Образи тут", "Образы здесь"]),
        Spot::Quay => say(["The quay", "Причал", "Причал"]),
        Spot::Scrap => say(["Clear away", "Прибрати зайве", "Убрать лишнее"]),
    }
}

/// What just happened, in one sentence.
pub fn noted(note: &Note, language: Language) -> String {
    let say = |all: [&'static str; 3], a: &str, b: &str| {
        pick(language, all).replace("{a}", a).replace("{b}", b)
    };
    let short = |name: &str| name.trim_end_matches(":latest").to_owned();
    match note {
        Note::Pulled(name) => say(
            [
                "{a} lies in your warehouse now, sheet by sheet.",
                "{a} тепер у вашому сховищі, аркуш за аркушем.",
                "{a} теперь на вашем складе, лист за листом.",
            ],
            &short(name),
            "",
        ),
        Note::Started {
            name,
            fetched: true,
        } => say(
            [
                "There was no such image here, so Docker fetched it. Then {a} began to run.",
                "Такого образу тут не було, тож Docker його привіз. Потім запрацював {a}.",
                "Такого образа здесь не было, и Docker его привёз. Потом заработал {a}.",
            ],
            name,
            "",
        ),
        Note::Started { name, .. } => say(
            ["{a} is running.", "{a} працює.", "{a} работает."],
            name,
            "",
        ),
        Note::Ended { name, code: 0 } => say(
            [
                "{a} has done its work and ended. A container lives as long as its program.",
                "{a} зробив свою роботу й завершився. Контейнер живе, поки живе його програма.",
                "{a} сделал свою работу и завершился. Контейнер живёт, пока живёт его программа.",
            ],
            name,
            "",
        ),
        Note::Ended { name, code: 127 } => say(
            [
                "There is no such program in the image of {a}: 127 means not found.",
                "В образі {a} немає такої програми: 127 означає «не знайдено».",
                "В образе {a} нет такой программы: 127 значит «не найдено».",
            ],
            name,
            "",
        ),
        Note::Ended { name, code } => say(
            [
                "{a} fell over with number {b}. Its last words are in docker logs.",
                "{a} впав із номером {b}. Його останні слова в docker logs.",
                "{a} упал с номером {b}. Его последние слова в docker logs.",
            ],
            name,
            &code.to_string(),
        ),
        Note::Stopped(name) => say(
            [
                "{a} stands still. It is not gone: docker start wakes it.",
                "{a} зупинився. Він не зник: docker start його розбудить.",
                "{a} остановился. Он не пропал: docker start его разбудит.",
            ],
            name,
            "",
        ),
        Note::Removed(name) => say(
            ["{a} is gone.", "{a} більше немає.", "{a} больше нет."],
            &short(name),
            "",
        ),
        Note::Built {
            name, cached: 0, ..
        } => say(
            [
                "{a} is built. Each line of the Dockerfile became a sheet.",
                "{a} зібрано. Кожен рядок Dockerfile став аркушем.",
                "{a} собран. Каждая строка Dockerfile стала листом.",
            ],
            &short(name),
            "",
        ),
        Note::Built { name, cached, all } => say(
            [
                "{a} is built. Lines taken from the cache: {b}.",
                "{a} зібрано. Рядків узято з кешу: {b}.",
                "{a} собран. Строк взято из кеша: {b}.",
            ],
            &short(name),
            &format!("{cached}/{all}"),
        ),
        Note::Nets(name) => say(
            [
                "A new pier: {a}. Containers on it hear each other by name.",
                "Новий причал: {a}. Контейнери на ньому чують одне одного за іменем.",
                "Новый причал: {a}. Контейнеры на нём слышат друг друга по имени.",
            ],
            name,
            "",
        ),
        Note::Joined { name, net } => say(
            [
                "{a} is in {b} now too.",
                "{a} тепер і в {b}.",
                "{a} теперь и в {b}.",
            ],
            name,
            net,
        ),
        Note::Left { name, net } => say(
            [
                "{a} has left {b}.",
                "{a} вийшов із {b}.",
                "{a} вышел из {b}.",
            ],
            name,
            net,
        ),
        Note::Volumes(name) => say(
            [
                "An empty barrel: {a}. What is in it outlives every container.",
                "Порожня бочка: {a}. Те, що в ній, переживе будь-який контейнер.",
                "Пустая бочка: {a}. То, что в ней, переживёт любой контейнер.",
            ],
            name,
            "",
        ),
        Note::Tagged(name) => say(
            [
                "One more name for the same image: {a}. Nothing was copied.",
                "Ще одне ім’я того самого образу: {a}. Нічого не копіювалося.",
                "Ещё одно имя того же образа: {a}. Ничего не копировалось.",
            ],
            &short(name),
            "",
        ),
        Note::Pushed(name) => say(
            [
                "{a} lies in the registry. Others can fetch it.",
                "{a} лежить у реєстрі. Його можуть узяти інші.",
                "{a} лежит в реестре. Его могут забрать другие.",
            ],
            &short(name),
            "",
        ),
        Note::Wrote(name) => say(
            ["Written: {a}.", "Записано: {a}.", "Записано: {a}."],
            name,
            "",
        ),
        Note::Cleaned => say(
            [
                "Cleared away what nobody uses.",
                "Прибрано те, чим ніхто не користується.",
                "Убрано то, чем никто не пользуется.",
            ],
            "",
            "",
        ),
        Note::Up(count) => say(
            [
                "Everything in the file is there. Running: {a}.",
                "Усе, що у файлі, на місці. Працює: {a}.",
                "Всё, что в файле, на месте. Работает: {a}.",
            ],
            &count.to_string(),
            "",
        ),
        Note::Down => say(
            [
                "Containers and networks are gone. The volumes stay unless you say -v.",
                "Контейнерів і мереж немає. Томи лишаються, якщо не сказати -v.",
                "Контейнеров и сетей нет. Тома остаются, если не сказать -v.",
            ],
            "",
            "",
        ),
        Note::Taken(port) => say(
            [
                "Port {a} of your computer is taken by another container. Take a different one, or stop the other.",
                "Порт {a} вашого комп’ютера вже зайняв інший контейнер. Візьміть інший порт або зупиніть того.",
                "Порт {a} вашего компьютера уже занял другой контейнер. Возьмите другой порт или остановите того.",
            ],
            &port.to_string(),
            "",
        ),
        Note::Named(name) => say(
            [
                "The name {a} is taken. A stopped container keeps its name until docker rm.",
                "Ім’я {a} зайняте. Зупинений контейнер тримає ім’я до docker rm.",
                "Имя {a} занято. Остановленный контейнер держит имя до docker rm.",
            ],
            name,
            "",
        ),
        Note::Closed(port) => say(
            [
                "No door leads in at {a}. A container needs -p for that.",
                "На {a} немає дверей. Для цього контейнеру потрібен -p.",
                "На {a} нет двери. Для этого контейнеру нужен -p.",
            ],
            &port.to_string(),
            "",
        ),
        Note::Wrong {
            name,
            inside,
            listens: 0,
        } => say(
            [
                "{a} does not listen on {b}, or on any port at all.",
                "{a} не слухає {b}, як і жодного іншого порту.",
                "{a} не слушает {b}, как и любой другой порт.",
            ],
            name,
            &inside.to_string(),
        ),
        Note::Wrong {
            name,
            inside,
            listens,
        } => say(
            [
                "The door leads to {b}, but {a} listens elsewhere.",
                "Двері ведуть на {b}, а {a} слухає інший порт.",
                "Дверь ведёт на {b}, а {a} слушает другой порт.",
            ],
            name,
            &format!("{inside} (≠ {listens})"),
        ),
        Note::Stranger(name) => say(
            [
                "The name {a} is not known here. Names work only in a network that you have made yourself.",
                "Ім’я {a} тут невідоме. Імена працюють лише в мережі, яку ви створили самі.",
                "Имя {a} здесь неизвестно. Имена работают только в сети, которую вы создали сами.",
            ],
            &short(name),
            "",
        ),
        Note::Used(name) => say(
            [
                "{a} still uses it, also when it stands still. First that one has to go.",
                "Цим ще користується {a}, навіть якщо стоїть. Спершу приберіть його.",
                "Этим ещё пользуется {a}, даже если стоит. Сначала уберите его.",
            ],
            name,
            "",
        ),
        Note::Alive(name) => say(
            [
                "{a} is still running. Stop it first, or say -f.",
                "{a} ще працює. Спершу зупиніть його або додайте -f.",
                "{a} ещё работает. Сначала остановите его или добавьте -f.",
            ],
            name,
            "",
        ),
        Note::Missing(name) => say(
            [
                "There is no {a} here. Look at the name.",
                "{a} тут немає. Перевірте назву.",
                "{a} здесь нет. Проверьте имя.",
            ],
            &short(name),
            "",
        ),
        Note::Unknown(name) => say(
            [
                "This small Docker does not know {a}. The real one in the terminal may.",
                "Цей маленький Docker не знає {a}. Справжній у терміналі може знати.",
                "Этот маленький Docker не знает {a}. Настоящий в терминале может знать.",
            ],
            name,
            "",
        ),
    }
}

/// What a command does, in a few words.
pub fn about(line: &str, language: Language) -> &'static str {
    let has = |part: &str| line.contains(part);
    let all = if let Some(rest) = line.strip_prefix("docker ") {
        match rest.split(' ').next().unwrap_or_default() {
            "run" if has(" -v ") || has(" --mount ") => [
                "starts one with a barrel for its data",
                "запускає з томом для даних",
                "запускает с томом для данных",
            ],
            "run" if has(" --network ") => [
                "starts one on this pier",
                "запускає в цій мережі",
                "запускает в этой сети",
            ],
            "run" if has(" -p ") => [
                "starts one with a door outside",
                "запускає з дверима назовні",
                "запускает с дверью наружу",
            ],
            "run" => [
                "makes a container and starts it",
                "створює контейнер і запускає",
                "создаёт контейнер и запускает",
            ],
            "create" => [
                "makes it without starting",
                "створює, не запускаючи",
                "создаёт, не запуская",
            ],
            "start" => ["starts it again", "запускає знову", "запускает снова"],
            "stop" => [
                "asks it to end",
                "просить завершитися",
                "просит завершиться",
            ],
            "restart" => [
                "stops it and starts it",
                "зупиняє й запускає",
                "останавливает и запускает",
            ],
            "kill" => ["ends it at once", "вбиває одразу", "убивает сразу"],
            "pause" => ["freezes it", "заморожує", "замораживает"],
            "unpause" => ["lets it go on", "відпускає далі", "отпускает дальше"],
            "rm" if has(" -f") => [
                "stops it and takes it away",
                "зупиняє й прибирає",
                "останавливает и убирает",
            ],
            "rm" => [
                "takes a stopped one away",
                "прибирає зупинений",
                "убирает остановленный",
            ],
            "rmi" => ["takes the image away", "прибирає образ", "убирает образ"],
            "ps" if has(" -a") => [
                "all containers, also stopped ones",
                "усі контейнери, і зупинені",
                "все контейнеры, и остановленные",
            ],
            "ps" => ["what is running", "що працює", "что работает"],
            "images" => [
                "which images are here",
                "які образи тут є",
                "какие образы здесь есть",
            ],
            "logs" => ["what it has said", "що він казав", "что он говорил"],
            "exec" => ["a command inside it", "команда всередині", "команда внутри"],
            "inspect" => ["everything about it", "усе про нього", "всё о нём"],
            "diff" => [
                "what was written into it",
                "що в нього записано",
                "что в него записано",
            ],
            "history" => [
                "its sheets, one by one",
                "його аркуші по одному",
                "его листы по одному",
            ],
            "pull" => [
                "fetches it from the registry",
                "привозить із реєстру",
                "привозит из реестра",
            ],
            "push" => [
                "brings it to the registry",
                "відвозить у реєстр",
                "отвозит в реестр",
            ],
            "tag" => ["one more name for it", "ще одне ім’я", "ещё одно имя"],
            "build" => [
                "makes an image from the Dockerfile",
                "збирає образ із Dockerfile",
                "собирает образ из Dockerfile",
            ],
            "cp" => [
                "copies a file into it or out of it",
                "копіює файл туди або звідти",
                "копирует файл туда или оттуда",
            ],
            "compose" if has(" up") => [
                "brings up everything in the file",
                "піднімає все, що у файлі",
                "поднимает всё, что в файле",
            ],
            "compose" if has(" down") => [
                "takes it all away again",
                "прибирає все назад",
                "убирает всё обратно",
            ],
            "compose" if has(" ps") => [
                "what of it is running",
                "що з цього працює",
                "что из этого работает",
            ],
            "compose" if has(" logs") => {
                ["what they all said", "що вони казали", "что они говорили"]
            }
            "network" if has(" create") => ["builds a pier", "будує причал", "строит причал"],
            "network" if has(" disconnect") => [
                "takes it off this pier",
                "виводить із мережі",
                "выводит из сети",
            ],
            "network" if has(" connect") => [
                "a gangway to this pier",
                "місток до цієї мережі",
                "мостик в эту сеть",
            ],
            "network" if has(" rm") => ["takes the pier away", "прибирає мережу", "убирает сеть"],
            "network" if has(" inspect") => ["who is in it", "хто в ній", "кто в ней"],
            "network" => ["all networks", "усі мережі", "все сети"],
            "volume" if has(" create") => [
                "a new barrel",
                "нова бочка для даних",
                "новая бочка для данных",
            ],
            "volume" if has(" rm") => [
                "takes it away with its data",
                "прибирає разом із даними",
                "убирает вместе с данными",
            ],
            "volume" if has(" prune") => [
                "volumes nobody uses",
                "томи, якими не користуються",
                "тома, которыми не пользуются",
            ],
            "volume" => ["all volumes", "усі томи", "все тома"],
            "container" if has(" prune") => [
                "all stopped containers",
                "усі зупинені контейнери",
                "все остановленные контейнеры",
            ],
            "image" if has(" prune") => [
                "images without a name",
                "образи без імені",
                "образы без имени",
            ],
            "system" if has(" df") => [
                "how much room it all takes",
                "скільки місця все займає",
                "сколько места всё занимает",
            ],
            "system" => ["everything nobody uses", "усе зайве", "всё лишнее"],
            _ => [""; 3],
        }
    } else {
        match line.split(' ').next().unwrap_or_default() {
            "curl" => [
                "knocks at the door from outside",
                "стукає у двері ззовні",
                "стучит в дверь снаружи",
            ],
            "cat" => [
                "shows what stands in the file",
                "показує, що у файлі",
                "показывает, что в файле",
            ],
            "ls" => ["the files beside you", "файли поруч", "файлы рядом"],
            "sed" => [
                "changes a word in the file",
                "міняє слово у файлі",
                "меняет слово в файле",
            ],
            "echo" => ["writes a line", "пише рядок", "пишет строку"],
            _ => [""; 3],
        }
    };
    pick(language, all)
}
