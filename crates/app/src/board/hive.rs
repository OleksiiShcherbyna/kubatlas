//! The small Kubernetes as an apiary. A node is a hive, a pod is a cell of its comb, a Deployment is
//! a board with an order on it, a Service is a signpost whose paths lead to the hives with its pods.

use kubatlas_hive::{Cluster, Deploy, Fault, Note, Phase, Pod, Spot};

use super::dock::{fitting, plate};
use super::ice::Pose;
use super::*;
use crate::smooth::Between;

/// A cell of the comb: from its middle to a corner.
const CELL: f32 = 45.0;
const WIDE: f32 = CELL * 1.732;
const DOWN: f32 = CELL * 1.5;
/// So many cells lie side by side in a hive.
const ABREAST: usize = 3;
const ROOF: f32 = 40.0;
const FLOOR: f32 = 34.0;
const WALL: f32 = 14.0;
/// The hive with its half cell at the side.
const HIVE: f32 = WIDE * (ABREAST as f32 + 0.5) + 2.0 * WALL;
const APART: f32 = 30.0;
/// The orders and the cloud above, the signposts at the side, the jars below.
const ABOVE: f32 = 130.0;
const BOARD: Size = Size::new(196.0, 92.0);
/// Without a line for its jar.
const BOARD_LOW: f32 = 70.0;
const POST: Size = Size::new(150.0, 98.0);
const JAR: Size = Size::new(112.0, 82.0);
const CLOUD: f32 = 236.0;
/// The meadow between the hives and the jars, where the paths run.
const GRASS: f32 = 46.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// It waits for a node.
    Waits,
    Sleeps,
    Works,
    /// It runs, but it does not answer.
    Doubts,
    Falls,
    Goes,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Hive {
        name: String,
        size: Size,
        closed: String,
        /// What is promised of its processors, and all it has.
        cpu: [u32; 2],
    },
    Cell {
        name: String,
        face: Face,
        /// What is wrong with it.
        word: String,
        /// The colour of the Service that leads here.
        found: Option<usize>,
    },
    Board {
        name: String,
        image: String,
        /// The colours of those that are ready.
        ready: Vec<usize>,
        want: usize,
        /// The jars it takes its settings from, and whether each is there.
        jars: Vec<(String, bool)>,
    },
    Post {
        name: String,
        ports: String,
        /// So many pods are behind it.
        count: usize,
        wrong: bool,
        tone: usize,
    },
    Jar {
        name: String,
        text: String,
        secret: bool,
    },
    Page {
        name: String,
        text: String,
    },
    Cloud {
        name: String,
        busy: bool,
    },
    Scrap(String),
}

/// How the apiary lies: where the hives stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    foot: f32,
}

impl Shape {
    pub fn area(&self, at: Point) -> Rectangle {
        let size = match self {
            Self::Hive { size, .. } => *size,
            Self::Cell { .. } => Size::new(WIDE, 2.0 * CELL),
            Self::Board { jars, .. } if jars.is_empty() => Size::new(BOARD.width, BOARD_LOW),
            Self::Board { .. } => BOARD,
            Self::Post { .. } => POST,
            Self::Jar { .. } | Self::Page { .. } | Self::Scrap(_) => JAR,
            Self::Cloud { .. } => Size::new(CLOUD, 104.0),
        };
        Rectangle::new(at - Vector::new(size.width / 2.0, size.height / 2.0), size)
    }

    pub fn layer(&self) -> u8 {
        match self {
            Self::Hive { .. } | Self::Cloud { .. } => 0,
            Self::Cell { .. } => 2,
            _ => 1,
        }
    }

    pub fn bears(&self) -> bool {
        matches!(self, Self::Hive { .. } | Self::Cloud { .. })
    }

    /// A bee carries a pod, and it flies in a bow.
    pub fn bow(&self, far: f32) -> f32 {
        match self {
            Self::Cell { .. } => (far * 0.3).min(60.0),
            Self::Page { .. } | Self::Jar { .. } => (far * 0.25).min(40.0),
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy)]
struct Tones {
    night: bool,
    sky: Color,
    far: Color,
    grass: Color,
    blade: Color,
    earth: Color,
    wood: Color,
    beam: Color,
    comb: Color,
    wax: Color,
    honey: Color,
    amber: Color,
    cloud: Color,
    ink: Color,
}

impl Tones {
    fn of(c: Colors) -> Self {
        let night = c.ground.r < 0.5;
        let rgb = Color::from_rgb8;
        if night {
            Self {
                night,
                sky: c.side,
                far: c.side.between(rgb(0x5d, 0x7a, 0x6c), 0.28),
                grass: c.side.between(rgb(0x4c, 0x6b, 0x50), 0.5),
                blade: c.side.between(rgb(0x7d, 0x9d, 0x78), 0.55),
                earth: rgb(0x77, 0x6b, 0x55),
                wood: rgb(0x5a, 0x4d, 0x40),
                beam: rgb(0x8a, 0x74, 0x5a),
                comb: rgb(0x41, 0x39, 0x2d),
                wax: rgb(0x6b, 0x5b, 0x3d),
                honey: rgb(0xd2, 0xa2, 0x4c),
                amber: rgb(0xf0, 0xcc, 0x82),
                cloud: rgb(0x55, 0x5f, 0x69),
                ink: rgb(0x2a, 0x23, 0x18),
            }
        } else {
            Self {
                night,
                sky: rgb(0xe9, 0xf1, 0xee),
                far: rgb(0xcb, 0xdd, 0xcb),
                grass: rgb(0xc3, 0xd9, 0xb2),
                blade: rgb(0x92, 0xb5, 0x84),
                earth: rgb(0xe9, 0xdb, 0xba),
                wood: rgb(0xec, 0xd8, 0xb6),
                beam: rgb(0xb0, 0x8b, 0x5e),
                comb: rgb(0xf8, 0xe8, 0xbf),
                wax: rgb(0xe3, 0xc4, 0x84),
                honey: rgb(0xe5, 0xb0, 0x4d),
                amber: rgb(0xc0, 0x86, 0x2c),
                cloud: Color::WHITE,
                ink: rgb(0x3b, 0x2e, 0x1c),
            }
        }
    }
}

fn chance(nth: usize) -> f32 {
    let x = (nth as f32 * 51.317 + 2.7).sin() * 43_758.547;
    x - x.floor()
}

/// One version, one colour.
fn tone(mark: u32) -> usize {
    ((mark >> 3) % 7) as usize
}

fn rows(cluster: &Cluster) -> usize {
    let last = cluster.pods.iter().filter(|p| p.node.is_some());
    let last = last.map(|p| p.place / ABREAST + 1).max();
    last.unwrap_or(0).max(2)
}

fn hive(cluster: &Cluster) -> Size {
    let comb = 2.0 * CELL + DOWN * (rows(cluster) - 1) as f32;
    Size::new(HIVE, ROOF + comb + FLOOR + 8.0)
}

fn row_of(count: usize, one: f32) -> f32 {
    count as f32 * (one + GAP)
}

/// The jars, the papers and the place for what goes.
fn below(cluster: &Cluster) -> f32 {
    row_of(cluster.configs.len() + cluster.papers.len() + 1, JAR.width)
}

fn posts(cluster: &Cluster) -> f32 {
    if cluster.services.is_empty() {
        0.0
    } else {
        POST.width + GAP
    }
}

fn hives(cluster: &Cluster) -> f32 {
    let many = cluster.nodes.len().max(1) as f32;
    many * HIVE + (many - 1.0) * APART
}

pub fn needs(cluster: &Cluster) -> Size {
    let above = row_of(cluster.deploys.len(), BOARD.width) + CLOUD;
    let middle = posts(cluster) + hives(cluster);
    let tall = hive(cluster)
        .height
        .max(cluster.services.len() as f32 * (POST.height + NEAR));
    Size::new(
        above.max(middle).max(below(cluster)) + 2.0 * ROOM,
        ABOVE + GAP + tall + GRASS + JAR.height + GAP,
    )
}

pub fn scene(cluster: &Cluster, c: Colors, language: Language, room: Size, place: Size) -> Scene {
    let own = needs(cluster);
    let least = Size::new(own.width.max(room.width), own.height.max(room.height));
    let scale = (place.width / least.width).min(place.height / least.height);
    let scale = scale.clamp(SMALLEST, LARGEST);
    let size = Size::new(
        (place.width / scale).max(least.width),
        (place.height / scale).max(least.height),
    );
    // What is left over goes half above the hives and half below.
    let foot = size.height - JAR.height - GAP - GRASS;
    let foot = foot - (size.height - least.height) * 0.3;
    let mut scene = Scene {
        size,
        comb: Some(Ground { foot }),
        ..Scene::default()
    };
    let mut build = Build {
        cluster,
        c,
        t: Tones::of(c),
        language,
        scene: &mut scene,
        foot,
    };
    build.above();
    build.hives();
    build.posts();
    build.below();
    scene.rooms.push(Room {
        area: Rectangle::new(Point::ORIGIN, size),
        name: String::new(),
        note: String::new(),
        is: Some(Who::Hive(Spot::Field)),
        kind: Kind::Land(0.0),
    });
    scene
}

struct Build<'a> {
    cluster: &'a Cluster,
    c: Colors,
    t: Tones,
    language: Language,
    scene: &'a mut Scene,
    foot: f32,
}

/// What a thing looks like, and the words under the pointer.
struct Sight {
    shape: Shape,
    paint: [Color; 2],
    note: String,
}

impl Build<'_> {
    fn say(&self, all: [&'static str; 3]) -> String {
        pick(self.language, all).to_owned()
    }

    fn put(&mut self, key: String, from: Vec<String>, at: Point, look: Sight, who: Spot) {
        self.scene.things.push(Thing {
            key,
            from,
            at,
            shape: super::Shape::Hive(look.shape),
            edge: look.paint[0],
            area: look.paint[1],
            who: Who::Hive(who),
            note: look.note,
        });
    }

    fn above(&mut self) {
        let wide = self.scene.size.width;
        let y = ABOVE / 2.0 + 10.0;
        for (nth, one) in self.cluster.deploys.iter().enumerate() {
            let at = Point::new(
                ROOM + BOARD.width / 2.0 + row_of(nth, BOARD.width),
                if one.template.needs.is_empty() {
                    BOARD_LOW
                } else {
                    BOARD.height
                } / 2.0
                    + 12.0,
            );
            self.board(one, at);
        }
        let waits = |p: &&Pod| p.node.is_none();
        let busy = self.cluster.pods.iter().any(|p| waits(&p));
        let middle = Point::new(wide - ROOM - CLOUD / 2.0, y);
        let cloud = Sight {
            shape: Shape::Cloud {
                name: self.say(["No node yet", "Ще без вузла", "Пока без узла"]),
                busy,
            },
            paint: [self.t.far, self.t.cloud],
            note: String::new(),
        };
        let same = vec![format!("=cloud{busy}")];
        self.put("cloud".into(), same, middle, cloud, Spot::Queue);
        let waiting: Vec<Pod> = self.cluster.pods.iter().filter(waits).cloned().collect();
        let many = waiting.len() as f32;
        let step = ((CLOUD - WIDE) / (many - 1.0).max(1.0)).min(WIDE + 2.0);
        for (nth, pod) in waiting.iter().enumerate() {
            let x = middle.x + (nth as f32 - (many - 1.0) / 2.0) * step;
            self.cell(pod, Point::new(x, y));
        }
    }

    fn board(&mut self, one: &Deploy, at: Point) {
        let own = self.cluster.pods.iter();
        let own = own.filter(|p| p.ready && p.owner.as_ref() == Some(&one.name));
        let mut ready: Vec<usize> = own.map(|p| tone(p.mark)).collect();
        ready.sort_unstable();
        let nth = tone(one.template.mark());
        let known = |name: &String| self.cluster.configs.contains_key(name);
        let jars: Vec<(String, bool)> = one
            .template
            .needs
            .iter()
            .map(|n| (n.clone(), known(n)))
            .collect();
        let same = format!(
            "={}{}{ready:?}{:?}{jars:?}",
            one.name, one.replicas, one.template
        );
        let look = Sight {
            shape: Shape::Board {
                name: one.name.clone(),
                image: one.template.image.clone(),
                ready,
                want: one.replicas,
                jars,
            },
            paint: [self.c.track(nth), self.t.wood],
            note: String::new(),
        };
        let who = Spot::Deploy(one.name.clone());
        self.put(format!("d{}", one.name), vec![same], at, look, who);
    }

    fn hives(&mut self) {
        let size = hive(self.cluster);
        let wide = hives(self.cluster);
        let left = ROOM + posts(self.cluster);
        let rest = (self.scene.size.width - ROOM - left - wide).max(0.0);
        for (nth, node) in self.cluster.nodes.clone().iter().enumerate() {
            let corner = Point::new(
                left + rest * 0.5 + nth as f32 * (HIVE + APART),
                self.foot - size.height,
            );
            let promised = self.cluster.promised(&node.name);
            let closed = if !node.alive {
                self.say(["silent", "мовчить", "молчит"])
            } else if node.closed {
                self.say(["closed", "закрито", "закрыт"])
            } else {
                String::new()
            };
            let same = format!("={node:?}{promised}");
            let look = Sight {
                shape: Shape::Hive {
                    name: node.name.clone(),
                    size,
                    closed,
                    cpu: [promised, node.cpu],
                },
                paint: [self.t.beam, self.t.wood],
                note: String::new(),
            };
            let half = Vector::new(size.width / 2.0, size.height / 2.0);
            let who = Spot::Node(node.name.clone());
            self.put(
                format!("n{}", node.name),
                vec![same],
                corner + half,
                look,
                who,
            );
            let here = |p: &&Pod| p.node.as_deref() == Some(&node.name);
            let here: Vec<Pod> = self.cluster.pods.iter().filter(here).cloned().collect();
            for pod in &here {
                let at = corner + Vector::new(0.0, ROOF + 4.0) + cell_at(pod.place);
                self.cell(pod, at);
            }
        }
    }

    fn cell(&mut self, pod: &Pod, at: Point) {
        let face = match pod.phase {
            Phase::Waiting => Face::Waits,
            Phase::Coming => Face::Sleeps,
            Phase::Running if pod.ready => Face::Works,
            Phase::Running => Face::Doubts,
            Phase::Failed(_) | Phase::Backing(_) => Face::Falls,
            Phase::Leaving => Face::Goes,
        };
        let word = match face {
            Face::Works | Face::Sleeps | Face::Goes => String::new(),
            Face::Doubts => "0/1".into(),
            _ => match &pod.phase {
                Phase::Failed(Fault::Config(_)) | Phase::Backing(Fault::Config(_)) => {
                    "ConfigError".into()
                }
                // It shows why, and not only that it starts again and again.
                Phase::Backing(Fault::Memory) => "OOMKilled".into(),
                _ => pod.status(),
            },
        };
        let services = self.cluster.services.iter().enumerate();
        let mut found = services
            .filter(|(_, s)| pod.ready && self.cluster.behind(s).any(|p| p.name == pod.name));
        let found = found.next().map(|(nth, _)| nth);
        let owner = pod.owner.clone().unwrap_or_default();
        let alike = format!(
            "={owner}{}{word}{face:?}{found:?}{:?}",
            pod.mark, pod.labels
        );
        let before = |t: &&Thing| t.from.last().is_some_and(|l| l.starts_with(&alike));
        let nth = self.scene.things.iter().filter(before).count();
        let paint = if pod.owner.is_some() {
            let nth = tone(pod.mark);
            [self.c.track(nth), self.c.area(nth)]
        } else {
            [self.c.mark, self.c.raised]
        };
        let look = Sight {
            shape: Shape::Cell {
                name: pod.short().to_owned(),
                face,
                word,
                found,
            },
            paint,
            note: format!("{}  {}/1  {}", pod.name, u8::from(pod.ready), pod.status()),
        };
        let from = vec![
            format!("d{owner}"),
            "cloud".into(),
            format!("{alike}#{nth}"),
        ];
        let who = Spot::Pod(pod.name.clone());
        self.put(format!("p{}", pod.name), from, at, look, who);
    }

    fn posts(&mut self) {
        let all = self.cluster.services.clone();
        for (nth, one) in all.iter().enumerate() {
            let up = (all.len() - 1 - nth) as f32 * (POST.height + NEAR);
            let at = Point::new(
                ROOM + POST.width / 2.0,
                self.foot - POST.height / 2.0 + 6.0 - up,
            );
            let ready: Vec<&Pod> = self.cluster.behind(one).filter(|p| p.ready).collect();
            let wrong = !ready.is_empty() && !self.cluster.hears(one);
            let ports = format!("{} → {}", one.port, one.target);
            let labels = one.selector.iter().map(|(k, v)| format!("{k}={v}"));
            let look = Sight {
                shape: Shape::Post {
                    name: one.name.clone(),
                    ports,
                    count: ready.len(),
                    wrong,
                    tone: nth,
                },
                paint: [self.c.signs[nth % 2].bar, self.t.wood],
                note: labels.collect::<Vec<_>>().join(", "),
            };
            let same = format!("={one:?}{}{wrong}", ready.len());
            // Its birth is of no matter.
            let same = same.replace(&format!("born: {}", one.born), "");
            let who = Spot::Service(one.name.clone());
            self.put(format!("s{}", one.name), vec![same], at, look, who);
            for node in &self.cluster.nodes {
                if ready.iter().any(|p| p.node.as_ref() == Some(&node.name)) {
                    self.scene.ways.push(Way {
                        from: format!("s{}", one.name),
                        to: format!("n{}", node.name),
                        lost: wrong,
                    });
                }
            }
        }
    }

    fn below(&mut self) {
        let size = self.scene.size;
        let y = size.height - GAP * 0.5 - JAR.height / 2.0;
        let slot = |nth: usize| Point::new(ROOM + JAR.width / 2.0 + row_of(nth, JAR.width), y);
        let papers = self.cluster.papers.clone();
        for (nth, (name, text)) in papers.iter().enumerate() {
            let kinds = text.lines().filter_map(|l| l.strip_prefix("kind: "));
            let look = Sight {
                shape: Shape::Page {
                    name: name.clone(),
                    text: kinds.collect::<Vec<_>>().join(", "),
                },
                paint: [self.c.mark, self.c.ground],
                note: String::new(),
            };
            let who = Spot::Paper(name.clone());
            let same = format!("={name}{text}");
            self.put(format!("f{name}"), vec![same], slot(nth), look, who);
        }
        for (nth, (name, config)) in self.cluster.configs.iter().enumerate() {
            let keys: Vec<&str> = config.data.keys().map(String::as_str).collect();
            let look = Sight {
                shape: Shape::Jar {
                    name: name.clone(),
                    text: keys.join(", "),
                    secret: config.secret,
                },
                paint: [self.t.beam, self.t.honey],
                note: if config.secret { "Secret" } else { "ConfigMap" }.into(),
            };
            let who = Spot::Config(name.clone());
            let same = format!("={name}{:?}", config.data);
            let at = slot(papers.len() + nth);
            self.put(format!("j{name}"), vec![same], at, look, who);
        }
        let look = Sight {
            shape: Shape::Scrap(self.say(["Take away", "Прибрати", "Убрать"])),
            paint: [self.t.beam, self.t.wood],
            note: String::new(),
        };
        let at = Point::new(size.width - ROOM - JAR.width / 2.0, y);
        self.put("scrap".into(), vec!["=scrap".into()], at, look, Spot::Scrap);
    }
}

/// The middle of a cell, from the upper left corner of the comb.
fn cell_at(nth: usize) -> Vector {
    let (row, column) = (nth / ABREAST, (nth % ABREAST) as f32);
    let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
    Vector::new(
        WALL + WIDE * (column + shift + 0.5),
        CELL + DOWN * row as f32,
    )
}

fn six(at: Point, round: f32) -> Path {
    Path::new(|p| {
        for nth in 0..6 {
            let turn = std::f32::consts::FRAC_PI_3 * nth as f32 + std::f32::consts::FRAC_PI_6;
            let to = at + Vector::new(turn.cos(), turn.sin()) * round;
            if nth == 0 {
                p.move_to(to);
            } else {
                p.line_to(to);
            }
        }
        p.close();
    })
}

/// A bee seen from the side.
fn bee(frame: &mut Frame, at: Point, large: f32, flap: f32, share: f32, t: &Tones) {
    let on = |x: f32, y: f32| at + Vector::new(x, y) * large;
    let fade = |color: Color| color.scale_alpha(share);
    let ink = Color::from_rgb8(0x4a, 0x38, 0x22);
    for (x, turn) in [(-1.0, -0.5), (3.0, 0.35)] {
        frame.with_save(|frame| {
            let root = on(x, -5.0);
            frame.translate(root - Point::ORIGIN);
            frame.rotate(turn + 0.5 * flap);
            let wing = Path::new(|p| {
                p.move_to(Point::ORIGIN);
                p.bezier_curve_to(
                    Point::new(-7.0 * large, -7.0 * large),
                    Point::new(-3.0 * large, -15.0 * large),
                    Point::new(2.0 * large, -13.0 * large),
                );
                p.bezier_curve_to(
                    Point::new(6.0 * large, -11.0 * large),
                    Point::new(4.0 * large, -4.0 * large),
                    Point::ORIGIN,
                );
            });
            frame.fill(&wing, fade(Color::WHITE.scale_alpha(0.85)));
            frame.stroke(&wing, line(fade(ink.scale_alpha(0.5)), 0.9));
        });
    }
    let body = Path::new(|p| {
        p.move_to(on(-12.0, 0.0));
        p.bezier_curve_to(on(-10.0, -8.0), on(6.0, -9.0), on(9.0, -1.0));
        p.bezier_curve_to(on(8.0, 7.0), on(-8.0, 7.0), on(-12.0, 0.0));
    });
    frame.fill(&body, fade(t.honey));
    let bands = Path::new(|p| {
        for x in [-6.0, -1.0] {
            p.move_to(on(x, -5.4));
            p.quadratic_curve_to(on(x + 2.0, 0.0), on(x, 5.0));
        }
    });
    frame.stroke(&bands, line(fade(ink), 2.4 * large));
    frame.stroke(&body, line(fade(ink), 1.1));
    frame.fill(&Path::circle(on(9.5, -1.5), 4.6 * large), fade(ink));
    frame.fill(
        &Path::circle(on(11.0, -2.5), 1.2 * large),
        fade(Color::WHITE),
    );
}

pub fn scenery(frame: &mut Frame, size: Size, ground: &Ground, c: Colors) {
    let t = Tones::of(c);
    let wide = size.width;
    frame.fill_rectangle(Point::ORIGIN, size, t.sky);
    let edge = ground.foot - 96.0;
    if t.night {
        for nth in 0..26 {
            let at = Point::new(wide * chance(nth), edge * 0.8 * chance(nth + 40));
            let dot = Path::circle(at, 0.7 + chance(nth + 9));
            frame.fill(&dot, t.amber.scale_alpha(0.45));
        }
    }
    // Hills far away.
    for (nth, (high, color)) in [(54.0, t.far), (26.0, t.far.between(t.grass, 0.5))]
        .into_iter()
        .enumerate()
    {
        let hills = Path::new(|p| {
            p.move_to(Point::new(0.0, edge + 30.0));
            p.line_to(Point::new(0.0, edge - high * 0.4));
            let many = 3 + nth;
            for one in 0..many {
                let x = |k: f32| wide * (one as f32 + k) / many as f32;
                let up = high * (0.7 + 0.6 * chance(one + nth * 9));
                let end = edge - high * 0.4 * chance(one + 20 + nth);
                p.quadratic_curve_to(Point::new(x(0.5), edge - up), Point::new(x(1.0), end));
            }
            p.line_to(Point::new(wide, edge + 30.0));
            p.close();
        });
        frame.fill(&hills, color);
    }
    frame.fill_rectangle(
        Point::new(0.0, edge + 12.0),
        Size::new(wide, size.height - edge),
        t.grass,
    );
    let blades = Path::new(|p| {
        for nth in 0..(wide / 9.0) as usize {
            let x = wide * chance(nth * 5 + 3);
            let y = edge + 26.0 + (size.height - edge - 30.0) * chance(nth * 3 + 1);
            for lean in [-3.0, 0.5, 4.0] {
                p.move_to(Point::new(x, y));
                p.quadratic_curve_to(
                    Point::new(x + lean * 0.3, y - 5.0),
                    Point::new(x + lean, y - 8.0),
                );
            }
        }
    });
    frame.stroke(&blades, line(t.blade, 1.2));
    for nth in 0..(wide / 60.0) as usize {
        let at = Point::new(
            wide * chance(nth * 11 + 2),
            ground.foot + 8.0 + (size.height - ground.foot - JAR.height) * chance(nth * 7 + 5),
        );
        let leaf = [c.track(nth % 7), Color::WHITE][nth % 2].scale_alpha(0.8);
        for turn in 0..5 {
            let turn = std::f32::consts::TAU * turn as f32 / 5.0;
            let at = at + Vector::new(turn.cos(), turn.sin()) * 3.0;
            frame.fill(&Path::circle(at, 2.1), leaf);
        }
        frame.fill(&Path::circle(at, 1.7), t.honey);
    }
}

/// A trodden path from the signpost to the doorstep of a hive.
pub fn way(frame: &mut Frame, from: &Moving, to: &Moving, wrong: bool, share: f32, c: Colors) {
    let t = Tones::of(c);
    let (super::Shape::Hive(a), super::Shape::Hive(b)) = (&from.thing.shape, &to.thing.shape)
    else {
        return;
    };
    let (a, b) = (a.area(from.at()), b.area(to.at()));
    let start = Point::new(a.center_x(), a.y + a.height - 4.0);
    let end = Point::new(b.center_x(), b.y + b.height - 2.0);
    // The further it goes, the lower it runs, so that two do not lie on each other.
    let deep = 22.0 + ((end.x - start.x) / 40.0).min(16.0);
    let low = start.y.max(end.y) + deep;
    let bow = [
        start,
        Point::new(start.x + 30.0, low + 6.0),
        Point::new(end.x - 30.0, low + 6.0),
        end,
    ];
    let along = |k: f32| {
        let [a, b, d, e] = bow;
        let u = 1.0 - k;
        let of = |a: f32, b: f32, d: f32, e: f32| {
            u * u * u * a + 3.0 * u * u * k * b + 3.0 * u * k * k * d + k * k * k * e
        };
        Point::new(of(a.x, b.x, d.x, e.x), of(a.y, b.y, d.y, e.y))
    };
    let path = Path::new(|p| {
        p.move_to(start);
        for nth in 1..=24 {
            p.line_to(along(share * nth as f32 / 24.0));
        }
    });
    let edge = if wrong { c.signs[2].bar } else { t.beam };
    frame.stroke(&path, line(edge.scale_alpha(0.55 * share), 13.0));
    frame.stroke(&path, line(t.earth.scale_alpha(share), 10.0));
    if wrong {
        // The door at its end does not open.
        let at = along(0.8);
        frame.fill(&Path::circle(at, 9.0), c.signs[2].bar.scale_alpha(share));
        frame.fill_text(middle("×", at, true, c.on_accent.scale_alpha(share)));
        return;
    }
    for nth in 1..5 {
        let at = along(share * nth as f32 / 5.0);
        let ahead = along((share * nth as f32 / 5.0 + 0.02).min(1.0));
        let step = ahead - at;
        let long = step.x.hypot(step.y).max(0.01);
        let (x, y) = (step.x / long, step.y / long);
        let arrow = Path::new(|p| {
            p.move_to(at + Vector::new(-3.0 * x + 3.2 * y, -3.0 * y - 3.2 * x));
            p.line_to(at + Vector::new(2.0 * x, 2.0 * y));
            p.line_to(at + Vector::new(-3.0 * x - 3.2 * y, -3.0 * y + 3.2 * x));
        });
        frame.stroke(&arrow, line(t.amber.scale_alpha(share), 1.9));
    }
}

/// Eyes and mouth say how it feels.
fn face(frame: &mut Frame, at: Point, of: Face, ink: Color, c: Colors) {
    let on = |x: f32, y: f32| at + Vector::new(x, y);
    let eyes = [-10.0, 10.0];
    let pen = line(ink, 2.0);
    match of {
        Face::Works | Face::Doubts | Face::Waits => {
            for x in eyes {
                frame.fill(&Path::circle(on(x, -4.0), 3.0), ink);
                frame.fill(&Path::circle(on(x + 1.0, -5.0), 1.0), Color::WHITE);
            }
        }
        Face::Sleeps | Face::Goes => {
            let lids = Path::new(|p| {
                for x in eyes {
                    p.move_to(on(x - 4.0, -5.0));
                    p.quadratic_curve_to(on(x, -1.0), on(x + 4.0, -5.0));
                }
            });
            frame.stroke(&lids, pen);
        }
        Face::Falls => {
            let cross = Path::new(|p| {
                for x in eyes {
                    p.move_to(on(x - 3.0, -7.0));
                    p.line_to(on(x + 3.0, -1.0));
                    p.move_to(on(x + 3.0, -7.0));
                    p.line_to(on(x - 3.0, -1.0));
                }
            });
            frame.stroke(&cross, pen);
        }
    }
    let mouth = Path::new(|p| match of {
        Face::Works => {
            p.move_to(on(-6.0, 4.0));
            p.quadratic_curve_to(on(0.0, 11.0), on(6.0, 4.0));
        }
        Face::Doubts | Face::Goes => {
            p.move_to(on(-4.0, 7.0));
            p.line_to(on(4.0, 6.0));
        }
        Face::Sleeps => p.circle(on(0.0, 6.0), 1.6),
        Face::Waits => {
            p.move_to(on(-5.0, 8.0));
            p.quadratic_curve_to(on(0.0, 4.0), on(5.0, 8.0));
        }
        Face::Falls => {
            p.move_to(on(-6.0, 8.0));
            p.quadratic_curve_to(on(-3.0, 4.0), on(0.0, 7.0));
            p.quadratic_curve_to(on(3.0, 10.0), on(6.0, 6.0));
        }
    });
    frame.stroke(&mouth, pen);
    if of == Face::Works {
        for x in [-17.0, 17.0] {
            let cheek = Path::circle(on(x, 3.0), 3.4);
            frame.fill(&cheek, c.signs[2].bar.scale_alpha(0.22 * ink.a));
        }
    }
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
    let small = SMALL - 2.0;
    match shape {
        Shape::Hive {
            name,
            size,
            closed,
            cpu,
        } => {
            let body = Rectangle::new(
                corner + Vector::new(0.0, ROOF - 6.0),
                Size::new(size.width, size.height - ROOF - 2.0),
            );
            for x in [22.0, size.width - 34.0] {
                let leg = corner + Vector::new(x, size.height - 12.0);
                frame.fill_rectangle(leg, Size::new(12.0, 14.0), fade(t.beam));
            }
            let shade = Rectangle::new(
                corner + Vector::new(6.0, size.height - 1.0),
                Size::new(size.width - 12.0, 5.0),
            );
            frame.fill(
                &Path::rounded_rectangle(shade.position(), shade.size(), 3.0.into()),
                fade(t.blade.scale_alpha(0.8)),
            );
            let wood = Path::rounded_rectangle(body.position(), body.size(), 6.0.into());
            frame.fill(&wood, area);
            // The comb behind a pane.
            let comb = Rectangle::new(
                corner + Vector::new(7.0, ROOF),
                Size::new(size.width - 14.0, size.height - ROOF - FLOOR),
            );
            let pane = Path::rounded_rectangle(comb.position(), comb.size(), 6.0.into());
            frame.fill(&pane, fade(t.comb));
            let rows = ((comb.height - 2.0 * CELL) / DOWN).round() as usize + 1;
            for nth in 0..rows * ABREAST {
                let at = corner + Vector::new(0.0, ROOF + 4.0) + cell_at(nth);
                frame.fill(&six(at, CELL - 3.0), fade(t.wax.scale_alpha(0.3)));
                frame.stroke(&six(at, CELL - 1.0), line(fade(t.wax), 1.6));
            }
            frame.stroke(&pane, line(fade(edge.scale_alpha(0.6)), 1.2));
            frame.stroke(&wood, line(edge, 1.8));
            let roof = Path::new(|p| {
                p.move_to(corner + Vector::new(-7.0, ROOF - 5.0));
                p.line_to(corner + Vector::new(5.0, 5.0));
                p.line_to(corner + Vector::new(size.width - 5.0, 5.0));
                p.line_to(corner + Vector::new(size.width + 7.0, ROOF - 5.0));
                p.close();
            });
            frame.fill(&roof, fade(t.honey.between(t.wood, 0.25)));
            frame.stroke(&roof, line(edge, 1.8));
            let sign = corner + Vector::new(size.width / 2.0, ROOF / 2.0);
            let ink = fade(t.ink);
            frame.fill_text(Text {
                size: BODY.into(),
                ..middle(name, sign, true, ink)
            });
            // How much of the processors is promised already.
            let floor = corner + Vector::new(14.0, size.height - FLOOR / 2.0 - 6.0);
            let [used, whole] = *cpu;
            let words = format!("cpu {used}m / {whole}m");
            frame.fill_text(said(words.clone(), floor, small, false, fade(c.text)));
            let bar = floor + Vector::new(width_in(&words, small, theme::TEXT) + 10.0, -4.0);
            let long = 52.0;
            let rail = Path::rounded_rectangle(bar, Size::new(long, 8.0), 4.0.into());
            frame.fill(&rail, fade(t.comb));
            let full = long * (used as f32 / whole.max(1) as f32).min(1.0);
            if full > 1.0 {
                let round = (full / 2.0).min(4.0).into();
                let honey = Path::rounded_rectangle(bar, Size::new(full, 8.0), round);
                frame.fill(&honey, fade(t.honey));
            }
            frame.stroke(&rail, line(edge, 1.0));
            // The way in, or a bolt before it.
            let door = corner + Vector::new(size.width - 62.0, size.height - FLOOR / 2.0 - 6.0);
            if closed.is_empty() {
                let hole = Size::new(64.0, 10.0);
                let hole = Path::rounded_rectangle(door - Vector::new(24.0, 5.0), hole, 5.0.into());
                frame.fill(&hole, fade(t.ink.between(t.beam, 0.25)));
            } else {
                let wide = width_in(closed, small, theme::STRONG) + 18.0;
                let warn = c.signs[2].bar;
                plate(
                    frame,
                    door + Vector::new(4.0, 0.0),
                    Size::new(wide, 19.0),
                    fade(c.ground),
                    fade(warn),
                );
                frame.fill_text(Text {
                    size: small.into(),
                    ..middle(closed, door + Vector::new(4.0, 0.0), true, fade(warn))
                });
                // Laths across the comb say it from afar.
                let laths = Path::new(|p| {
                    p.move_to(comb.position() + Vector::new(4.0, 8.0));
                    p.line_to(comb.position() + Vector::new(comb.width - 4.0, comb.height - 8.0));
                    p.move_to(comb.position() + Vector::new(comb.width - 4.0, 8.0));
                    p.line_to(comb.position() + Vector::new(4.0, comb.height - 8.0));
                });
                frame.stroke(&laths, line(fade(edge.scale_alpha(0.55)), 7.0));
            }
        }
        Shape::Cell {
            name,
            face: feels,
            word,
            found,
        } => {
            let falls = *feels == Face::Falls;
            let pale = match feels {
                Face::Goes => 0.45,
                Face::Sleeps => 0.8,
                _ => 1.0,
            };
            let round = (CELL - 3.5) * garden::pop(share).max(0.05) + 3.0 * lift;
            let dim = |color: Color| color.scale_alpha(share * pale);
            frame.with_save(|frame| {
                frame.translate(at - Point::ORIGIN);
                if falls {
                    frame.rotate(-0.09);
                }
                let at = Point::ORIGIN;
                let body = six(at, round);
                let fill = if falls {
                    area.between(c.signs[2].fill, 0.6)
                } else if *feels == Face::Sleeps {
                    area.between(t.comb, 0.45)
                } else {
                    area
                };
                // By night the cells are light, and the words on them dark.
                let ink = if fill.r + fill.g + fill.b > 1.5 && t.night {
                    t.ink
                } else {
                    c.text
                };
                // A solid ground first: by night the areas let through what lies below.
                frame.fill(&body, dim(c.ground));
                frame.fill(&body, dim(fill));
                let tint = if falls { c.signs[2].bar } else { edge };
                let mut stroke = line(dim(tint), 3.0);
                if matches!(feels, Face::Sleeps | Face::Waits) {
                    stroke.line_dash = LineDash {
                        segments: &[6.0, 4.0],
                        offset: 0,
                    };
                }
                frame.stroke(&body, stroke);
                let high = if word.is_empty() { 7.0 } else { 14.0 };
                face(frame, at - Vector::new(0.0, high), *feels, dim(ink), c);
                let low = if word.is_empty() { 19.0 } else { 9.0 };
                frame.fill_text(fitting(
                    name,
                    at + Vector::new(0.0, low),
                    WIDE - 14.0,
                    small,
                    false,
                    dim(ink),
                ));
            });
            if !word.is_empty() {
                let tint = if falls { c.signs[2].bar } else { c.warn };
                let room = 96.0;
                let wide = (width_in(word, small - 1.0, theme::STRONG) + 12.0).min(room);
                let at = at + Vector::new(0.0, 27.0);
                plate(frame, at, Size::new(wide, 17.0), fade(c.ground), fade(tint));
                frame.fill_text(fitting(
                    word,
                    at,
                    wide - 8.0,
                    small - 1.0,
                    true,
                    fade(c.text),
                ));
            }
            if let Some(nth) = found {
                // The flag of the Service that sends visitors here.
                let foot = at + Vector::new(CELL * 0.48, -CELL * 0.42);
                let tint = c.signs[nth % 2].bar;
                let flag = Path::new(|p| {
                    p.move_to(foot - Vector::new(0.0, 15.0));
                    p.line_to(foot + Vector::new(12.0, -10.5));
                    p.line_to(foot - Vector::new(0.0, 6.0));
                    p.close();
                });
                frame.stroke(
                    &Path::line(foot, foot - Vector::new(0.0, 16.0)),
                    line(fade(c.text), 1.6),
                );
                frame.fill(&flag, fade(tint));
            }
            if gone < 1.0 {
                let flap = (gone * 40.0).sin();
                bee(
                    frame,
                    at - Vector::new(0.0, CELL + 6.0),
                    1.5,
                    flap,
                    share,
                    &t,
                );
            }
        }
        Shape::Board {
            name,
            image,
            ready,
            want,
            jars,
        } => {
            let more = 2.0 * lift;
            let ropes = Path::new(|p| {
                for x in [26.0, place.width - 26.0] {
                    p.move_to(corner + Vector::new(x, -20.0));
                    p.line_to(corner + Vector::new(x, 4.0));
                }
            });
            frame.stroke(&ropes, line(fade(t.beam), 2.0));
            let place = place.expand(more);
            let body = Path::rounded_rectangle(place.position(), place.size(), 6.0.into());
            frame.fill(&body, fade(area));
            // Its colour is the colour of the pods it wants.
            let side = Path::rounded_rectangle(
                place.position() + Vector::new(6.0, 7.0),
                Size::new(6.0, place.height - 14.0),
                3.0.into(),
            );
            frame.fill(&side, edge);
            frame.stroke(&body, line(fade(t.beam), 1.8));
            let left = corner + Vector::new(20.0, 0.0);
            let ink = fade(c.text);
            let count = format!("{}/{want}", ready.len());
            let wide = width_in(&count, BODY, theme::STRONG);
            let room = place.width - 38.0 - wide;
            let mut title = fitting(name, left, room, BODY, true, ink);
            title.align_x = iced::advanced::text::Alignment::Left;
            title.position = left + Vector::new(0.0, 17.0);
            frame.fill_text(title);
            let tint = if ready.len() >= *want { c.good } else { c.warn };
            let at = corner + Vector::new(BOARD.width - 11.0 - wide, 17.0);
            frame.fill_text(said(count, at, BODY, true, fade(tint)));
            let mut words = fitting(image, left, BOARD.width - 34.0, small, false, fade(c.text));
            words.align_x = iced::advanced::text::Alignment::Left;
            words.position = left + Vector::new(0.0, 35.0);
            frame.fill_text(words);
            // One small cell for every pod that is wanted.
            let step = (BOARD.width - 44.0) / (*want).max(1) as f32;
            for nth in 0..*want {
                let at = left + Vector::new(8.0 + nth as f32 * step.min(17.0), 54.0);
                let cell = six(at, 7.5);
                let tint = ready.get(nth).map(|tone| fade(c.track(*tone)));
                if let Some(tint) = tint {
                    frame.fill(&cell, tint);
                }
                frame.stroke(&cell, line(tint.unwrap_or(edge), 1.4));
            }
            if let Some((name, there)) = jars.first() {
                let tint = if *there { t.honey } else { c.signs[2].bar };
                let at = left + Vector::new(7.0, 77.0);
                jar(frame, at, 0.42, fade(tint), fade(c.text), *there);
                let mut words = fitting(name, at, BOARD.width - 58.0, small, false, ink);
                words.align_x = iced::advanced::text::Alignment::Left;
                words.position = at + Vector::new(14.0, 0.0);
                frame.fill_text(words);
            }
        }
        Shape::Post {
            name,
            ports,
            count,
            wrong,
            ..
        } => {
            let more = 2.0 * lift;
            let pole = Rectangle::new(
                Point::new(at.x - 5.0, corner.y + 10.0),
                Size::new(10.0, POST.height - 12.0),
            );
            frame.fill_rectangle(pole.position(), pole.size(), fade(t.beam));
            let top = corner.y + 6.0 - more;
            let (left, right) = (corner.x + 2.0 - more, corner.x + POST.width - 2.0 + more);
            let tall = 50.0 + 2.0 * more;
            let plank = Path::new(|p| {
                p.move_to(Point::new(left, top));
                p.line_to(Point::new(right - 18.0, top));
                p.line_to(Point::new(right, top + tall / 2.0));
                p.line_to(Point::new(right - 18.0, top + tall));
                p.line_to(Point::new(left, top + tall));
                p.close();
            });
            frame.fill(&plank, fade(area));
            frame.stroke(&plank, line(edge, 2.4));
            let middle_at = Point::new(corner.x + POST.width / 2.0 - 6.0, corner.y + 21.0);
            let room = POST.width - 30.0;
            frame.fill_text(fitting(name, middle_at, room, BODY, true, fade(c.text)));
            let tint = if *wrong { c.signs[2].bar } else { c.text };
            frame.fill_text(fitting(
                ports,
                middle_at + Vector::new(0.0, 20.0),
                room,
                small + 0.5,
                false,
                fade(tint),
            ));
            let words = format!("{count}");
            let dot = Point::new(at.x, corner.y + 72.0);
            let empty = *count == 0;
            let back = if empty { c.signs[2].bar } else { edge };
            frame.fill(&Path::circle(dot, 11.0), fade(back));
            frame.fill_text(middle(&words, dot, true, fade(c.on_accent)));
        }
        Shape::Jar { name, text, secret } => {
            let mid = at - Vector::new(0.0, 14.0);
            jar(
                frame,
                mid,
                1.0 + 0.08 * lift,
                fade(area),
                fade(t.beam),
                true,
            );
            if *secret {
                let lock = Path::rounded_rectangle(
                    mid + Vector::new(-6.0, -1.0),
                    Size::new(12.0, 10.0),
                    2.0.into(),
                );
                frame.fill(&lock, fade(t.ink));
                let bow = Path::new(|p| {
                    p.move_to(mid + Vector::new(-3.5, -1.0));
                    p.bezier_curve_to(
                        mid + Vector::new(-4.0, -9.0),
                        mid + Vector::new(4.0, -9.0),
                        mid + Vector::new(3.5, -1.0),
                    );
                });
                frame.stroke(&bow, line(fade(t.ink), 1.8));
            }
            labels(frame, at, name, text, share, c);
        }
        Shape::Page { name, text } => {
            let mid = at - Vector::new(0.0, 14.0);
            let half = Size::new(17.0 + lift, 21.0 + lift);
            let on = |x: f32, y: f32| mid + Vector::new(x * half.width, y * half.height);
            let body = Path::new(|p| {
                p.move_to(on(-1.0, -1.0));
                p.line_to(on(0.4, -1.0));
                p.line_to(on(1.0, -0.5));
                p.line_to(on(1.0, 1.0));
                p.line_to(on(-1.0, 1.0));
                p.close();
            });
            frame.fill(&body, fade(area));
            frame.stroke(&body, line(edge, 1.5));
            // Lines moved in, as YAML has them.
            let script = Path::new(|p| {
                for (nth, (from, to)) in [
                    (-0.7, 0.1),
                    (-0.4, 0.5),
                    (-0.4, 0.3),
                    (-0.1, 0.7),
                    (-0.1, 0.5),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = -0.55 + 0.31 * nth as f32;
                    p.move_to(on(from, y));
                    p.line_to(on(to, y));
                }
            });
            frame.stroke(&script, line(fade(t.amber), 2.0));
            labels(frame, at, name, text, share, c);
        }
        Shape::Cloud { name, busy } => {
            let t2 = area.scale_alpha(share * if *busy { 0.95 } else { 0.6 });
            let on = |x: f32, y: f32| at + Vector::new(x, y);
            let cloud = Path::new(|p| {
                p.move_to(on(-92.0, 40.0));
                p.bezier_curve_to(on(-128.0, 38.0), on(-124.0, -4.0), on(-92.0, -4.0));
                p.bezier_curve_to(on(-88.0, -44.0), on(-40.0, -54.0), on(-22.0, -30.0));
                p.bezier_curve_to(on(0.0, -62.0), on(62.0, -54.0), on(66.0, -18.0));
                p.bezier_curve_to(on(120.0, -24.0), on(128.0, 38.0), on(92.0, 40.0));
                p.close();
            });
            frame.fill(&cloud, t2);
            frame.stroke(&cloud, line(edge.scale_alpha(0.9), 1.6));
            if !busy {
                frame.fill_text(middle(name, on(0.0, 4.0), false, fade(c.soft)));
            }
        }
        Shape::Scrap(name) => {
            // A basket.
            let mid = at - Vector::new(0.0, 12.0);
            let large = 1.0 + 0.08 * lift;
            let on = |x: f32, y: f32| mid + Vector::new(x, y) * large;
            let body = Path::new(|p| {
                p.move_to(on(-25.0, -9.0));
                p.line_to(on(25.0, -9.0));
                p.quadratic_curve_to(on(24.0, 18.0), on(15.0, 19.0));
                p.line_to(on(-15.0, 19.0));
                p.quadratic_curve_to(on(-24.0, 18.0), on(-25.0, -9.0));
            });
            let handle = Path::new(|p| {
                p.move_to(on(-21.0, -9.0));
                p.bezier_curve_to(on(-18.0, -32.0), on(18.0, -32.0), on(21.0, -9.0));
            });
            frame.stroke(&handle, line(edge, 3.0));
            frame.fill(&body, fade(area));
            let weave = Path::new(|p| {
                for y in [-1.0, 6.0, 13.0] {
                    p.move_to(on(-23.0 + y * 0.25, y));
                    p.line_to(on(23.0 - y * 0.25, y));
                }
                for x in [-14.0, -5.0, 5.0, 14.0] {
                    p.move_to(on(x, -9.0));
                    p.line_to(on(x * 0.8, 19.0));
                }
            });
            frame.stroke(&weave, line(edge.scale_alpha(0.55), 1.3));
            frame.stroke(&body, line(edge, 1.8));
            let words = at + Vector::new(0.0, 24.0);
            frame.fill_text(middle(name, words, true, fade(c.text)));
        }
    }
}

/// The name of a thing on the grass, and a line below it.
fn labels(frame: &mut Frame, at: Point, name: &str, text: &str, share: f32, c: Colors) {
    let room = JAR.width - 4.0;
    let low = at + Vector::new(0.0, 19.0);
    let ink = c.text.scale_alpha(share);
    frame.fill_text(fitting(name, low, room, SMALL - 1.0, true, ink));
    let low = low + Vector::new(0.0, 14.0);
    frame.fill_text(fitting(text, low, room, SMALL - 3.0, false, ink));
}

fn jar(frame: &mut Frame, at: Point, large: f32, honey: Color, edge: Color, full: bool) {
    let on = |x: f32, y: f32| at + Vector::new(x, y) * large;
    let glass = Path::new(|p| {
        p.move_to(on(-13.0, -13.0));
        p.bezier_curve_to(on(-21.0, -8.0), on(-20.0, 10.0), on(-17.0, 20.0));
        p.line_to(on(17.0, 20.0));
        p.bezier_curve_to(on(20.0, 10.0), on(21.0, -8.0), on(13.0, -13.0));
        p.close();
    });
    if full {
        frame.fill(&glass, honey);
    }
    frame.stroke(
        &glass,
        line(if full { edge } else { honey }, 1.8 * large.max(0.7)),
    );
    let lid = Path::rounded_rectangle(
        on(-15.0, -21.0),
        Size::new(30.0 * large, 8.0 * large),
        (2.0 * large).into(),
    );
    frame.fill(&lid, if full { edge } else { honey });
}

pub fn name_of(_: &Cluster, what: &Spot, language: Language) -> String {
    let say = |all| pick(language, all).to_owned();
    match what {
        Spot::Pod(name) => format!("Pod {name}"),
        Spot::Deploy(name) => format!("Deployment {name}"),
        Spot::Service(name) => format!("Service {name}"),
        Spot::Node(name) => format!("{} {name}", say(["Node", "Вузол", "Узел"])),
        Spot::Config(name) | Spot::Paper(name) => name.clone(),
        Spot::Queue => say(["Without a node", "Без вузла", "Без узла"]),
        Spot::Field => say(["The cluster", "Кластер", "Кластер"]),
        Spot::Scrap => say(["Take away", "Прибрати", "Убрать"]),
    }
}

/// What just happened, in one sentence.
pub fn noted(note: &Note, language: Language) -> String {
    let say = |all: [&'static str; 3], a: &str, b: &str| {
        pick(language, all).replace("{a}", a).replace("{b}", b)
    };
    match note {
        Note::Made { name, count } => say(
            [
                "The order {a} is taken. Pods wanted: {b}. The scheduler looks for a node for each.",
                "Замовлення {a} прийнято. Потрібно подів: {b}. Планувальник шукає вузол для кожного.",
                "Заказ {a} принят. Нужно подов: {b}. Планировщик ищет узел для каждого.",
            ],
            name,
            &count.to_string(),
        ),
        Note::Scaled { name, count } => say(
            [
                "{a} wants another number of pods now: {b}. The rest happens by itself.",
                "Тепер {a} хоче подів: {b}. Решта станеться сама.",
                "Теперь {a} хочет подов: {b}. Остальное произойдёт само.",
            ],
            name,
            &count.to_string(),
        ),
        Note::Replaced(name) => say(
            [
                "That pod goes, and {a} notices at once that one is missing.",
                "Цей под іде, і {a} одразу помічає, що одного бракує.",
                "Этот под уходит, и {a} сразу замечает, что одного не хватает.",
            ],
            name,
            "",
        ),
        Note::Alone(name) => say(
            [
                "{a} belongs to no Deployment. Once it is gone, nobody makes it again.",
                "{a} не належить жодному Deployment. Якщо зникне, ніхто його не відновить.",
                "{a} не принадлежит ни одному Deployment. Если пропадёт, никто его не восстановит.",
            ],
            name,
            "",
        ),
        Note::Rolling(name) => say(
            [
                "{a} is being updated: a new pod first, then an old one goes.",
                "{a} оновлюється: спершу новий под, потім іде старий.",
                "{a} обновляется: сначала новый под, потом уходит старый.",
            ],
            name,
            "",
        ),
        Note::Back(name) => say(
            [
                "{a} goes back to the version before.",
                "{a} повертається до попередньої версії.",
                "{a} возвращается к прошлой версии.",
            ],
            name,
            "",
        ),
        Note::Through(name) => say(
            [
                "The update of {a} is through.",
                "Оновлення {a} завершено.",
                "Обновление {a} завершено.",
            ],
            name,
            "",
        ),
        Note::Stuck(name) => say(
            [
                "The update of {a} does not get on: the new pod never becomes ready.",
                "Оновлення {a} не рухається: новий под так і не стає готовим.",
                "Обновление {a} не движется: новый под так и не становится готовым.",
            ],
            name,
            "",
        ),
        Note::Service { name, count: 0 } => say(
            [
                "The signpost {a} stands, but no pod has the labels it looks for.",
                "Указівник {a} стоїть, але жоден под не має міток, які він шукає.",
                "Указатель {a} стоит, но ни у одного пода нет меток, которые он ищет.",
            ],
            name,
            "",
        ),
        Note::Service { name, count } => say(
            [
                "The signpost {a} has found pods by their labels: {b}.",
                "Указівник {a} знайшов поди за мітками: {b}.",
                "Указатель {a} нашёл поды по меткам: {b}.",
            ],
            name,
            &count.to_string(),
        ),
        Note::Settings(name) => say(
            [
                "Settings are in the jar {a}. A program sees them only if its Deployment asks for them.",
                "Налаштування в баночці {a}. Програма побачить їх, лише якщо Deployment їх попросить.",
                "Настройки в баночке {a}. Программа увидит их, только если Deployment их попросит.",
            ],
            name,
            "",
        ),
        Note::Closed(name) => say(
            [
                "{a} takes no new pods. Those inside stay.",
                "{a} не бере нових подів. Ті, що всередині, лишаються.",
                "{a} не берёт новые поды. Те, что внутри, остаются.",
            ],
            name,
            "",
        ),
        Note::Open(name) => say(
            [
                "{a} takes pods again.",
                "{a} знову бере поди.",
                "{a} снова берёт поды.",
            ],
            name,
            "",
        ),
        Note::Drained(name) => say(
            [
                "{a} is empty. Its pods come up elsewhere.",
                "{a} порожній. Його поди з’являться деінде.",
                "{a} пуст. Его поды поднимутся в другом месте.",
            ],
            name,
            "",
        ),
        Note::Removed(name) => say(
            ["{a} is gone.", "{a} більше немає.", "{a} больше нет."],
            name,
            "",
        ),
        Note::Answers(name) => say(
            [
                "{a} answers: the visitor got in.",
                "{a} відповідає: відвідувач потрапив усередину.",
                "{a} отвечает: посетитель вошёл.",
            ],
            name,
            "",
        ),
        Note::Stranger(name) => say(
            [
                "Nobody here is called {a}. A name comes with a Service.",
                "Тут нікого не звуть {a}. Ім’я з’являється разом із Service.",
                "Здесь никого не зовут {a}. Имя появляется вместе с Service.",
            ],
            name,
            "",
        ),
        Note::Nobody(name) => say(
            [
                "The signpost {a} is there, but no ready pod is behind it.",
                "Указівник {a} є, але за ним немає жодного готового пода.",
                "Указатель {a} есть, но за ним нет ни одного готового пода.",
            ],
            name,
            "",
        ),
        Note::Wrong { name, target } => say(
            [
                "{a} leads to door {b}, and nobody listens there.",
                "{a} веде до дверей {b}, а там ніхто не слухає.",
                "{a} ведёт к двери {b}, а там никто не слушает.",
            ],
            name,
            &target.to_string(),
        ),
        Note::Same(name) => say(
            [
                "Nothing has changed: {a} was so already.",
                "Нічого не змінилося: {a} уже був таким.",
                "Ничего не изменилось: {a} уже был таким.",
            ],
            name,
            "",
        ),
        Note::Wrote(name) => say(
            [
                "{a} is changed. The cluster does not know it yet.",
                "{a} змінено. Кластер про це ще не знає.",
                "{a} изменён. Кластер об этом ещё не знает.",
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
            name,
            "",
        ),
        Note::Unknown(name) => say(
            [
                "This small cluster does not know {a}. The real one in the terminal may.",
                "Цей маленький кластер не знає {a}. Справжній у терміналі може знати.",
                "Этот маленький кластер не знает {a}. Настоящий в терминале может знать.",
            ],
            name,
            "",
        ),
    }
}

/// What a command does, in a few words.
pub fn about(line: &str, language: Language) -> &'static str {
    let has = |part: &str| line.contains(part);
    let line = line.strip_prefix("kubectl ").unwrap_or(line);
    let all = match line.split(' ').next().unwrap_or_default() {
        "get" if has("endpointslices") => [
            "the addresses behind it",
            "адреси, що за ним стоять",
            "адреса, что за ним стоят",
        ],
        "get" if has(" -o wide") => [
            "a table with more columns",
            "таблиця з усіма стовпцями",
            "таблица со всеми столбцами",
        ],
        "get" => ["a short table", "коротка таблиця", "короткая таблица"],
        "describe" => [
            "everything about it, with events",
            "усе про нього, з подіями",
            "всё о нём, с событиями",
        ],
        "logs" if has("--previous") => [
            "the last words of the one before",
            "останні слова попереднього",
            "последние слова прошлого",
        ],
        "logs" => [
            "what the program says",
            "що каже програма",
            "что говорит программа",
        ],
        "exec" => ["a command inside it", "команда всередині", "команда внутри"],
        "delete" if has(" pod ") => [
            "takes this pod away",
            "прибирає цей под",
            "убирает этот под",
        ],
        "delete" => ["takes it away", "прибирає його", "убирает его"],
        "create" if has("deployment") => {
            ["an order for pods", "замовлення на поди", "заказ на поды"]
        }
        "create" => [
            "a jar with settings",
            "баночка з налаштуваннями",
            "баночка с настройками",
        ],
        "run" => ["a single pod", "один окремий под", "один отдельный под"],
        "expose" => [
            "puts up a signpost",
            "ставить указівник",
            "ставит указатель",
        ],
        "scale" => [
            "another number of pods",
            "інша кількість подів",
            "другое число подов",
        ],
        "set" if has(" image ") => ["another version", "інша версія", "другая версия"],
        "set" if has(" selector ") => [
            "looks for other labels",
            "шукає інші мітки",
            "ищет другие метки",
        ],
        "set" if has(" resources ") => [
            "how much it may take",
            "скільки йому можна",
            "сколько ему можно",
        ],
        "set" => [
            "gives it the settings",
            "дає йому налаштування",
            "даёт ему настройки",
        ],
        "rollout" if has(" undo ") => [
            "back to the version before",
            "назад до попередньої версії",
            "назад к прошлой версии",
        ],
        "rollout" if has(" status ") => [
            "how the update is getting on",
            "як іде оновлення",
            "как идёт обновление",
        ],
        "rollout" if has(" history ") => ["the versions so far", "минулі версії", "прошлые версии"],
        "rollout" => [
            "makes all pods anew",
            "створює всі поди заново",
            "создаёт все поды заново",
        ],
        "patch" => [
            "changes one place in it",
            "міняє одне місце",
            "меняет одно место",
        ],
        "apply" => [
            "makes it as the file says",
            "робить так, як у файлі",
            "делает так, как в файле",
        ],
        "cordon" => [
            "no new pods here",
            "нових подів не брати",
            "новых подов не брать",
        ],
        "uncordon" => ["opens it again", "знову відкриває", "снова открывает"],
        "drain" => [
            "sends all pods away from here",
            "відправляє звідси всі поди",
            "отправляет отсюда все поды",
        ],
        "cat" => [
            "shows what stands in the file",
            "показує, що у файлі",
            "показывает, что в файле",
        ],
        "sed" => ["changes the file", "міняє файл", "меняет файл"],
        _ => [""; 3],
    };
    pick(language, all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever watches an update tells the versions apart by their colours.
    #[test]
    fn two_versions_never_have_one_colour() {
        for lesson in kubatlas_content::Lesson::built_in() {
            let Some(tree) = lesson.tree.filter(|t| t.hive) else {
                continue;
            };
            let mut it = Cluster::begin(lines(&tree.start)).unwrap();
            for step in &tree.steps {
                it.meanwhile(lines(&step.meanwhile)).unwrap();
                for line in &step.way {
                    it.run(line);
                    while it.tick() {
                        for a in &it.pods {
                            for b in &it.pods {
                                let two = a.owner.is_some() && a.owner == b.owner;
                                let two = two && a.mark != b.mark;
                                assert!(!two || tone(a.mark) != tone(b.mark), "{}", lesson.id);
                            }
                        }
                    }
                }
            }
        }
    }
}
