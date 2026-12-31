//! The pictures of the lessons as scenes. Every course has a world of its own, and somebody lives
//! there who carries things along the ways: a penguin on the ice, a boat in the harbor, a bee
//! between the flowers. Where a way ends, the bridge is broken, and the carrier turns back.
//!
//! Everything is laid out and drawn here as SVG. The program and the pages in a browser only put
//! the pieces on the screen and move the carrier.

use std::fmt::Write as _;

use crate::picture::{Block, Join, Row};

/// How large the words are.
pub const NAME: f32 = 16.0;
pub const NOTE: f32 = 14.0;
/// From one line to the next.
pub const LINE: f32 = 1.3;
/// The widest a scene gets.
pub const WIDEST: f32 = 760.0;
/// The carrier, as large as it is on the page.
pub const HERO: (f32, f32) = (66.0, 59.4);

/// A thing over its words, and a small one beside them in a layer.
const ART: (f32, f32) = (124.0, 93.0);
const SMALL: (f32, f32) = (56.0, 42.0);
/// Inside the edge of a scene.
const EDGE: f32 = 16.0;
/// The widest and the narrowest place of one thing.
const PLACE: f32 = 214.0;
const NARROW: f32 = 92.0;
/// The shortest and the longest way.
const WAY: f32 = 58.0;
const LONGEST: f32 = 120.0;
/// Half as high as what a thing stands on.
const BASE: f32 = 13.0;

/// Where a course plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum World {
    /// Linux: ice floes and rope bridges.
    Ice,
    /// Docker: piers in a harbor.
    Harbor,
    /// Git: hills with trees.
    Garden,
    /// Go: rooms under the ground.
    Burrow,
    /// Kubernetes: a meadow full of flowers.
    Meadow,
    /// Helm: islands in a warm sea.
    Islands,
    /// PostgreSQL: the savanna.
    Savanna,
    /// CI/CD: a railway from station to station.
    Rail,
    /// Terraform: a building site.
    Site,
    /// Observability: hills under the stars, with an observatory.
    Stars,
}

impl World {
    /// The world of a course, by the first word of the name of a lesson.
    #[must_use]
    pub fn of(lesson: &str) -> Self {
        match lesson.split('-').next().unwrap_or_default() {
            "linux" => Self::Ice,
            "docker" => Self::Harbor,
            "git" => Self::Garden,
            "go" => Self::Burrow,
            "helm" => Self::Islands,
            "postgres" => Self::Savanna,
            "cicd" => Self::Rail,
            "terraform" => Self::Site,
            "observe" => Self::Stars,
            _ => Self::Meadow,
        }
    }

    /// Who carries things here. It looks to the right.
    #[must_use]
    pub fn hero(self) -> &'static str {
        match self {
            Self::Ice => include_str!("../art/hero/penguin.svg"),
            Self::Harbor => include_str!("../art/hero/boat.svg"),
            Self::Garden => include_str!("../art/hero/bird.svg"),
            Self::Burrow => include_str!("../art/hero/squirrel.svg"),
            Self::Meadow => include_str!("../art/hero/bee.svg"),
            Self::Islands => include_str!("../art/hero/sail.svg"),
            Self::Savanna => include_str!("../art/hero/elephant.svg"),
            Self::Rail => include_str!("../art/hero/train.svg"),
            Self::Site => include_str!("../art/hero/truck.svg"),
            Self::Stars => include_str!("../art/hero/owl.svg"),
        }
    }

    /// Whether it flies over the things or goes in front of them.
    #[must_use]
    pub fn flies(self) -> bool {
        matches!(self, Self::Garden | Self::Meadow | Self::Stars)
    }

    fn tones(self) -> Tones {
        let t = |sky, far, ground, deep, base, edge, road| Tones {
            sky,
            far,
            ground,
            deep,
            base,
            edge,
            road,
        };
        match self {
            Self::Ice => t(
                Tone("#e4f0f7", "#262d3a"),
                Tone("#c3dcea", "#33425a"),
                Tone("#c4dfec", "#2b3e50"),
                Tone("#a3cadd", "#38526a"),
                Tone("#fbfdfe", "#52708a"),
                Tone("#8fbbd2", "#3b566f"),
                Tone("#a98467", "#a08268"),
            ),
            Self::Harbor => t(
                Tone("#eef2ec", "#272c33"),
                Tone("#cfdfda", "#343d44"),
                Tone("#bfe0de", "#26414a"),
                Tone("#9ccbca", "#355962"),
                Tone("#dcc09a", "#7b6350"),
                Tone("#b8926a", "#594739"),
                Tone("#7fb5b5", "#4d7a82"),
            ),
            Self::Garden => t(
                Tone("#edf3f5", "#272b33"),
                Tone("#dbe8dc", "#333d3f"),
                Tone("#cfe3cf", "#33463c"),
                Tone("#b3d2b6", "#41594a"),
                Tone("#a8cda6", "#557a5d"),
                Tone("#86b389", "#3f5f48"),
                Tone("#a77f5c", "#94765d"),
            ),
            Self::Burrow => t(
                Tone("#e3f0f4", "#262b34"),
                Tone("#b7d7a8", "#48654b"),
                Tone("#dfc6a8", "#3a302a"),
                Tone("#cfb08c", "#4b3e35"),
                Tone("#f9f0e2", "#5a4b40"),
                Tone("#b99368", "#2c2420"),
                Tone("#f4e6d2", "#524439"),
            ),
            Self::Meadow => t(
                Tone("#e9f1f8", "#272b35"),
                Tone("#d5e6d3", "#33403f"),
                Tone("#dcebc9", "#34453a"),
                Tone("#bcd8a6", "#465d47"),
                Tone("#f3cf67", "#b58f3d"),
                Tone("#d6a53c", "#7f642c"),
                Tone("#c99a45", "#b9995a"),
            ),
            Self::Islands => t(
                Tone("#fbeee2", "#2e2933"),
                Tone("#f3cdb7", "#4a3a47"),
                Tone("#bfe3dd", "#244347"),
                Tone("#96cdc6", "#36605f"),
                Tone("#f5dfae", "#8b7752"),
                Tone("#dab878", "#65563c"),
                Tone("#6fb4ac", "#5b9a94"),
            ),
            Self::Savanna => t(
                Tone("#fdf1da", "#2d2a2e"),
                Tone("#f0d3a4", "#453b36"),
                Tone("#f3e0b8", "#40392f"),
                Tone("#dfc38b", "#5a4e3b"),
                Tone("#e6c78f", "#7d6a4b"),
                Tone("#c29d61", "#574a34"),
                Tone("#cda56a", "#8d774f"),
            ),
            Self::Rail => t(
                Tone("#e8f0f4", "#272b34"),
                Tone("#cbd9df", "#36404b"),
                Tone("#d6e2cd", "#36433c"),
                Tone("#b1c6a5", "#4b5d50"),
                Tone("#efe6d8", "#77706a"),
                Tone("#c98b76", "#7d5a50"),
                Tone("#8b7565", "#6d6059"),
            ),
            Self::Site => t(
                Tone("#edf2f4", "#282b32"),
                Tone("#dfd8cc", "#3a3a3f"),
                Tone("#ecdcc0", "#3f3830"),
                Tone("#d2b88f", "#5b4e3f"),
                Tone("#dfe3e4", "#717880"),
                Tone("#aab3b8", "#4c535b"),
                Tone("#c7a97c", "#7d6a52"),
            ),
            Self::Stars => t(
                Tone("#e6e4f3", "#23253a"),
                Tone("#cfcce6", "#323551"),
                Tone("#d3dfe2", "#2d3a48"),
                Tone("#afc3cb", "#465a6b"),
                Tone("#f1eee9", "#6b6f88"),
                Tone("#a9a5c6", "#474a66"),
                Tone("#9d97c4", "#a9a4d4"),
            ),
        }
    }
}

/// A colour by day and by night.
#[derive(Debug, Clone, Copy)]
struct Tone(&'static str, &'static str);

#[derive(Debug, Clone, Copy)]
struct Tones {
    sky: Tone,
    /// Hills or mountains at the horizon.
    far: Tone,
    ground: Tone,
    /// Waves, tufts, stones.
    deep: Tone,
    /// What things stand on, and its side.
    base: Tone,
    edge: Tone,
    road: Tone,
}

const RED: Tone = Tone("#c9584a", "#ee9180");
const BLUE: Tone = Tone("#6f9cc9", "#8cb9e2");
const SUN: Tone = Tone("#f6d67c", "#e8e0c4");
const WHITE: Tone = Tone("#ffffff", "#8f9db0");

/// For whom it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Day,
    Night,
    /// A page in a browser, which asks its visitor.
    Both,
}

/// A thing in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub art: Option<&'static [u8]>,
    /// Its name in `art`, for a page.
    pub file: String,
    /// Left, top, width and height of the drawing.
    pub at: [f32; 4],
    /// So many ways lead to it: the carrier has to come first.
    pub after: usize,
}

/// Words in lines, centred at `x`, or beginning there if they are a heading.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub lines: Vec<String>,
    pub x: f32,
    pub top: f32,
    pub kind: Kind,
    pub after: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Name,
    /// The name of what the lesson is about.
    Marked,
    Note,
}

/// Where the carrier goes, by the middle of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trip {
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// So many ways follow each other.
    pub ways: usize,
    /// The last of them is broken: it turns back there.
    pub broken: bool,
}

/// A whole picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub size: (f32, f32),
    /// The world itself, without things and words.
    pub ground: String,
    pub things: Vec<Thing>,
    pub words: Vec<Words>,
    pub trips: Vec<Trip>,
}

/// Draws SVG.
struct Pen {
    out: String,
    look: Look,
    seed: u32,
}

impl Pen {
    fn chance(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 16) as f32 / 65_536.0
    }

    fn ink(&self, what: &str, tone: Tone) -> String {
        match self.look {
            Look::Day => format!("{what}=\"{}\"", tone.0),
            Look::Night => format!("{what}=\"{}\"", tone.1),
            Look::Both => format!("style=\"{what}:light-dark({},{})\"", tone.0, tone.1),
        }
    }

    fn fill(&mut self, path: &str, tone: Tone) {
        let ink = self.ink("fill", tone);
        let _ = write!(self.out, "<path d=\"{path}\" {ink}/>");
    }

    fn line(&mut self, path: &str, tone: Tone, wide: f32) {
        self.dashed(path, tone, wide, "");
    }

    fn dashed(&mut self, path: &str, tone: Tone, wide: f32, dash: &str) {
        let ink = self.ink("stroke", tone);
        let _ = write!(
            self.out,
            "<path d=\"{path}\" fill=\"none\" stroke-width=\"{wide}\" stroke-linecap=\"round\" stroke-linejoin=\"round\""
        );
        if !dash.is_empty() {
            let _ = write!(self.out, " stroke-dasharray=\"{dash}\"");
        }
        let _ = write!(self.out, " {ink}/>");
    }

    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, tone: Tone) {
        let ink = self.ink("fill", tone);
        let _ = write!(
            self.out,
            "<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" {ink}/>"
        );
    }

    /// Hills from the left to the right edge.
    fn hills(&mut self, wide: f32, horizon: f32, high: f32, tone: Tone) {
        let mut path = format!("M0 {horizon:.1}");
        let mut x = 0.0;
        while x < wide {
            let long = 130.0 + 150.0 * self.chance();
            let up = high * (0.8 + 1.1 * self.chance());
            let _ = write!(path, "q{:.1} {:.1} {long:.1} 0", long / 2.0, -up);
            x += long;
        }
        path.push('z');
        self.fill(&path, tone);
    }
}

/// What a row of things stands on, one or more things beside each other.
struct Stand {
    /// The middle of its top, and half its width.
    x: f32,
    y: f32,
    half: f32,
    marked: bool,
}

/// Lines no longer than there is room.
fn lines_of(words: &str, kind: Kind, room: f32, wide: &impl Fn(&str, Kind) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        if let Some(last) = lines.last_mut() {
            let longer = format!("{last} {word}");
            if wide(&longer, kind) <= room {
                *last = longer;
                continue;
            }
        }
        lines.push(word.to_owned());
    }
    lines
}

/// Whether there are no ways in a row.
fn loose(row: Option<&Row>) -> bool {
    matches!(row, Some(Row::Boxes(all)) if all.iter().all(|b| b.join == Join::Beside))
}

/// A panel: what stands under one heading.
struct Panel<'a> {
    heading: Option<&'a str>,
    rows: Vec<&'a Vec<Block>>,
}

fn panels(rows: &[Row]) -> Vec<Panel<'_>> {
    let mut all: Vec<Panel<'_>> = Vec::new();
    for row in rows {
        match row {
            Row::Heading(words) => all.push(Panel {
                heading: Some(words),
                rows: Vec::new(),
            }),
            Row::Boxes(boxes) => {
                if all.is_empty() {
                    all.push(Panel {
                        heading: None,
                        rows: Vec::new(),
                    });
                }
                if let Some(last) = all.last_mut() {
                    last.rows.push(boxes);
                }
            }
        }
    }
    all
}

impl Scene {
    /// Lays out and draws a picture for a certain width. `wide` measures words.
    #[must_use]
    pub fn of(
        rows: &[Row],
        world: World,
        seed: &str,
        room: f32,
        look: Look,
        wide: impl Fn(&str, Kind) -> f32,
    ) -> Self {
        let size = room.min(WIDEST);
        let begin = seed.bytes().fold(2_166_136_261_u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(16_777_619)
        });
        let mut scene = Self::default();
        let mut pen = Pen {
            out: String::new(),
            look,
            seed: begin,
        };
        let mut top = 0.0;
        for (nth, panel) in panels(rows).iter().enumerate() {
            if nth > 0 {
                top += 12.0;
            }
            top = scene.panel(&mut pen, panel, world, (top, size), &wide);
        }
        scene.size = (size, top);
        scene.ground = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size:.1} {top:.1}\" width=\"{size:.1}\" height=\"{top:.1}\">{}</svg>",
            pen.out
        );
        scene
    }

    /// One panel from `top` on. Gives back where it ends.
    fn panel(
        &mut self,
        pen: &mut Pen,
        panel: &Panel<'_>,
        world: World,
        (top, size): (f32, f32),
        wide: &impl Fn(&str, Kind) -> f32,
    ) -> f32 {
        let told = self.words.len();
        let mut y = top + 14.0;
        if let Some(heading) = panel.heading {
            let lines = lines_of(heading, Kind::Heading, size - 2.0 * EDGE, wide);
            let high = lines.len() as f32 * NAME * LINE;
            self.words.push(Words {
                lines,
                x: EDGE,
                top: y - 2.0,
                kind: Kind::Heading,
                after: 0,
            });
            y += high + 6.0;
        }
        let sky = y;
        let cargo_here = world == World::Harbor
            && panel
                .rows
                .windows(2)
                .any(|two| two.iter().all(|r| r.iter().all(|b| b.join == Join::Beside)));
        y += match world {
            World::Burrow => 32.0,
            _ if cargo_here => 34.0,
            _ => 0.0,
        };
        let trips = self.trips.len();
        let stood = self.things.len();
        let whole: Vec<Row> = panel
            .rows
            .iter()
            .map(|r| Row::Boxes((*r).clone()))
            .collect();
        let mut stands: Vec<Stand> = Vec::new();
        let mut ways: Vec<([f32; 4], bool)> = Vec::new();
        let mut slabs: Vec<([f32; 4], bool)> = Vec::new();
        let mut first = None;
        let mut above: Option<(f32, f32)> = None;
        for (nth, boxes) in panel.rows.iter().enumerate() {
            let alone =
                !loose(nth.checked_sub(1).and_then(|n| whole.get(n))) && !loose(whole.get(nth + 1));
            // Rows without ways right above each other lie on each other.
            let layers = loose(whole.get(nth)) && !alone;
            if layers && world == World::Harbor {
                let ends = self.layer(boxes, (y, size), &mut slabs, wide);
                first.get_or_insert(y + 30.0);
                y = ends + 4.0;
                continue;
            }
            if world == World::Burrow && nth > 0 {
                // The roof of a room must not cover the words above it.
                y += 24.0;
            }
            let from = stands.len();
            y = self.row(boxes, world, (y, size), (&mut stands, &mut ways), wide);
            first.get_or_insert(stands[from].y);
            // One thing, and below it what belongs to it.
            if layers {
                if let Some((x, foot)) = above {
                    // In a pile only the first of them is next to it.
                    let row = &stands[from..];
                    let pile = row.windows(2).all(|two| two[0].x == two[1].x);
                    let many = if pile { 1 } else { row.len() };
                    for stand in row.iter().take(many) {
                        ways.push(([x, foot, stand.x, stand.y - BASE], false));
                    }
                }
                if boxes.len() == 1 {
                    above = Some((stands[from].x, y));
                    y += 26.0;
                }
            }
        }
        let went = self.trips.len();
        let end = y + if slabs.is_empty() { 6.0 } else { 46.0 };
        let horizon = first.unwrap_or(end) - 26.0;
        if went == trips {
            // No way of its own: the carrier only comes by and looks at everything.
            let low = stands.last().map_or(0.0, |s| s.y);
            let pile = |s: &Stand| s.x == stands[0].x && s.half == stands[0].half;
            let upright = stands.len() > 1 && stands.iter().all(pile);
            if !upright {
                stands.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            }
            let row = stands.iter().position(|s| upright || s.y == low);
            let row = &stands[row.unwrap_or(0)..];
            let tall = self.things[stood..]
                .iter()
                .map(|t| t.at[3])
                .fold(0.0, f32::max);
            let lift = if world.flies() { tall - 19.0 } else { 14.0 };
            let line = match (row.first(), row.last()) {
                // One above the other on a phone.
                (Some(a), Some(b)) if upright => {
                    let side = (a.x + a.half + 26.0).min(size - 40.0);
                    self.trips.push(Trip {
                        from: (side, a.y - 24.0),
                        to: (side, b.y - 24.0),
                        ways: 2,
                        broken: false,
                    });
                    (0.0, 0.0, 0.0)
                }
                (Some(a), Some(b)) => (a.x - a.half + 4.0, b.x + b.half - 4.0, a.y - lift),
                _ => (EDGE + 20.0, size - EDGE - 20.0, end - 22.0),
            };
            if line.1 > line.0 {
                self.trips.push(Trip {
                    from: (line.0, line.2),
                    to: (line.1, line.2),
                    ways: 2,
                    broken: false,
                });
            }
        }
        // Nothing grows where there is something to read.
        let mut taken: Vec<[f32; 4]> = Vec::new();
        for words in &self.words[told..] {
            let longest = words
                .lines
                .iter()
                .map(|l| wide(l, words.kind))
                .fold(0.0, f32::max);
            let high = words.lines.len() as f32 * NAME * LINE;
            let left = match words.kind {
                Kind::Heading => words.x,
                _ => words.x - longest / 2.0,
            };
            taken.push([left, words.top, longest, high]);
        }
        taken.extend(self.things[stood..].iter().map(|t| t.at));
        ground(pen, world, [top, horizon, end, size], sky, &taken);
        if let (Some(([x, ..], _)), Some(([_, low, _, high], _))) = (slabs.first(), slabs.last()) {
            let across = slabs.iter().map(|(s, _)| s[0] + s[2]).fold(0.0, f32::max) - x;
            ship(pen, [*x, low + high, across, end]);
        }
        for (way, broken) in &ways {
            road(pen, world, *way, *broken);
        }
        for stand in &stands {
            base(pen, world, stand);
        }
        for (slab, marked) in &slabs {
            cargo(pen, *slab, *marked);
        }
        pen.out.push_str("</g>");
        end
    }

    /// A row of things with ways between them. Gives back where it ends.
    fn row(
        &mut self,
        boxes: &[Block],
        world: World,
        (top, size): (f32, f32),
        (stands, ways): (&mut Vec<Stand>, &mut Vec<([f32; 4], bool)>),
        wide: &impl Fn(&str, Kind) -> f32,
    ) -> f32 {
        let count = boxes.len() as f32;
        let roads = boxes.iter().skip(1).filter(|b| b.join != Join::Beside);
        let roads = roads.count() as f32;
        let room = size - 2.0 * EDGE;
        let each = ((room - roads * WAY) / count).min(PLACE);
        // A long name without a gap in it needs a line of its own.
        let longest = boxes
            .iter()
            .flat_map(|b| b.name.split_whitespace())
            .map(|word| wide(word, Kind::Name))
            .fold(0.0, f32::max);
        let down = boxes.len() > 1 && (each < NARROW || longest > each + 6.0);
        let each = if down { room } else { each };
        let gap = if roads > 0.0 {
            ((room - each * count) / roads).clamp(WAY, LONGEST)
        } else {
            0.0
        };
        let art = if down {
            1.0
        } else {
            ((each - 6.0) / ART.0).min(1.0)
        };
        let (across, tall) = (ART.0 * art, ART.1 * art);
        let mut x = EDGE + (room - each * count - gap * roads) / 2.0;
        if down {
            x = EDGE;
        }
        let mut y = top;
        let mut end = top;
        let mut after = 0;
        let mut whole = true;
        let mut trip: Option<Trip> = None;
        let lift = if world.flies() { tall - 19.0 } else { 14.0 };
        for (nth, b) in boxes.iter().enumerate() {
            let way = nth > 0 && b.join != Join::Beside;
            if down && nth > 0 {
                // A room needs air above its roof, and a sign needs a place to stand.
                let roof = if world == World::Burrow { 24.0 } else { 0.0 };
                let sign = if b.join == Join::Broken { 18.0 } else { 0.0 };
                y = end + roof + if way { 40.0 + sign } else { 6.0 };
            } else if way {
                x += gap;
            }
            let (middle, foot) = (x + each / 2.0, y + tall + 4.0);
            // Who stands beside another one stands on the same ground.
            let before = stands.last().map(|s| (s.x, s.y, s.half));
            let half = (across * 0.56).min(each / 2.0);
            let own = matches!(world, World::Meadow | World::Islands);
            if !way && nth > 0 && !down && !own {
                if let Some(last) = stands.last_mut() {
                    let left = last.x - last.half;
                    let right = middle + half;
                    (last.x, last.half) = ((left + right) / 2.0, (right - left) / 2.0);
                    last.marked |= b.marked;
                }
            } else {
                stands.push(Stand {
                    x: middle,
                    y: foot,
                    half,
                    marked: b.marked,
                });
            }
            if way {
                after += 1;
                let broken = b.join == Join::Broken;
                if let Some((px, py, ph)) = before {
                    let (line, from, to) = if down {
                        let low = broken || world == World::Burrow;
                        let line = [px, end + if low { 16.0 } else { 2.0 }, middle, y + 6.0];
                        let side = middle + (across * 0.5 + 30.0).min(room / 2.0 - 30.0);
                        (line, (side, py - 24.0), (side, foot - 24.0))
                    } else {
                        let line = [px + ph - 5.0, py, middle - half + 5.0, foot];
                        let from = (px + ph - 14.0, py - lift);
                        (line, from, (middle - half + 4.0, foot - lift))
                    };
                    ways.push((line, broken));
                    match &mut trip {
                        Some(all) if whole => {
                            all.to = to;
                            all.ways += 1;
                            all.broken = broken;
                        }
                        Some(_) => {}
                        None => {
                            trip = Some(Trip {
                                from,
                                to,
                                ways: 1,
                                broken,
                            });
                        }
                    }
                    whole &= !broken;
                }
            }
            let file = b.art.clone().unwrap_or_default();
            self.things.push(Thing {
                art: crate::art::file(&file),
                file,
                at: [middle - across / 2.0, foot - tall, across, tall],
                after,
            });
            let mut under = foot + BASE + 7.0;
            let kind = if b.marked { Kind::Marked } else { Kind::Name };
            for (words, kind, high) in [(&b.name, kind, NAME), (&b.note, Kind::Note, NOTE)] {
                let lines = lines_of(words, kind, each - 8.0, wide);
                let long = lines.len() as f32 * high * LINE;
                if !lines.is_empty() {
                    self.words.push(Words {
                        lines,
                        x: middle,
                        top: under,
                        kind,
                        after,
                    });
                }
                under += long;
            }
            end = end.max(under + 6.0);
            if !down {
                x += each;
            }
        }
        self.trips.extend(trip);
        end
    }

    /// A layer: cargo as wide as the ship. Gives back where it ends.
    fn layer(
        &mut self,
        boxes: &[Block],
        (top, size): (f32, f32),
        slabs: &mut Vec<([f32; 4], bool)>,
        wide: &impl Fn(&str, Kind) -> f32,
    ) -> f32 {
        let room = (size - 2.0 * EDGE - 24.0).min(620.0);
        let each = room / boxes.len() as f32;
        let left = (size - room) / 2.0;
        let mut told = Vec::new();
        for b in boxes {
            let art = b.art.is_some() && each > 170.0;
            let taken = if art { SMALL.0 + 14.0 } else { 0.0 };
            let kind = if b.marked { Kind::Marked } else { Kind::Name };
            let inside = each - if each < 134.0 { 10.0 } else { 44.0 } - taken;
            let name = lines_of(&b.name, kind, inside, wide);
            let note = lines_of(&b.note, Kind::Note, inside, wide);
            let high = (name.len() as f32 * NAME + note.len() as f32 * NOTE) * LINE;
            told.push((art, taken, kind, name, note, high));
        }
        let high = told.iter().map(|t| t.5).fold(SMALL.1, f32::max) + 14.0;
        for (nth, (b, (art, taken, kind, name, note, own))) in boxes.iter().zip(told).enumerate() {
            let x = left + each * nth as f32 + 2.0;
            slabs.push(([x, top, each - 4.0, high], b.marked));
            let middle = x + (each - 4.0 + taken) / 2.0;
            if art {
                let file = b.art.clone().unwrap_or_default();
                self.things.push(Thing {
                    art: crate::art::file(&file),
                    file,
                    at: [x + 22.0, top + (high - SMALL.1) / 2.0, SMALL.0, SMALL.1],
                    after: 0,
                });
            }
            let mut under = top + (high - own) / 2.0;
            for (lines, kind, tall) in [(name, kind, NAME), (note, Kind::Note, NOTE)] {
                if lines.is_empty() {
                    continue;
                }
                let long = lines.len() as f32 * tall * LINE;
                self.words.push(Words {
                    lines,
                    x: middle,
                    top: under,
                    kind,
                    after: 0,
                });
                under += long;
            }
        }
        top + high
    }

    /// The whole scene for a page: things, words and the carrier, which CSS moves.
    #[must_use]
    pub fn page(&self, world: World, art: &str) -> String {
        let (wide, high) = self.size;
        let inside = self
            .ground
            .split_once('>')
            .map_or("", |(_, rest)| rest.trim_end_matches("</svg>"));
        let mut out = format!("<svg class=\"scene\" viewBox=\"0 0 {wide:.1} {high:.1}\">{inside}");
        for thing in self.things.iter().filter(|t| t.art.is_some()) {
            let [x, y, w, h] = thing.at;
            let _ = write!(
                out,
                "<image href=\"{art}{}.svg\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\"/>",
                thing.file
            );
        }
        for words in &self.words {
            let (class, size) = match words.kind {
                Kind::Heading => ("head", NAME),
                Kind::Name => ("name", NAME),
                Kind::Marked => ("name on", NAME),
                Kind::Note => ("note", NOTE),
            };
            let _ = write!(out, "<text class=\"{class}\">");
            for (nth, line) in words.lines.iter().enumerate() {
                let y = words.top + size * LINE * (nth as f32 + 0.78);
                let line = line
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                let _ = write!(
                    out,
                    "<tspan x=\"{:.1}\" y=\"{y:.1}\">{line}</tspan>",
                    words.x
                );
            }
            out.push_str("</text>");
        }
        let hero = world.hero();
        let hero = hero
            .split_once('>')
            .map_or("", |(_, rest)| rest.trim_end().trim_end_matches("</svg>"));
        for trip in &self.trips {
            let (dx, dy) = trip.way();
            let class = if trip.broken { "hero back" } else { "hero" };
            let _ = write!(
                out,
                "<g class=\"{class}\" style=\"--x:{:.1}px;--y:{:.1}px;--a:{dx:.1}px;--b:{dy:.1}px;--t:{:.1}s\"><g transform=\"scale(.825) translate(-40 -36)\">{hero}</g></g>",
                trip.from.0,
                trip.from.1,
                trip.round()
            );
        }
        out + "</svg>"
    }
}

/// Seconds for one way, for a look around at the end of it, and for the rest between two rounds.
pub const PACE: f32 = 0.85;
const STAY: f32 = 0.45;
const REST: f32 = 0.7;

/// The carrier at some moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hero {
    /// The middle of it.
    pub at: (f32, f32),
    /// It has turned back.
    pub left: bool,
    /// How well it is seen, from 0 to 1.
    pub seen: f32,
    pub moves: bool,
}

impl Trip {
    /// How long the way there takes.
    fn there(&self) -> f32 {
        let ways = self.ways as f32;
        PACE * if self.broken { ways - 0.4 } else { ways }
    }

    /// How long one round takes.
    #[must_use]
    pub fn round(&self) -> f32 {
        let back = if self.broken { self.there() * 0.8 } else { 0.0 };
        self.there() + STAY + back + REST
    }

    /// Where the carrier is so many seconds after it set out.
    #[must_use]
    pub fn hero(&self, time: f32) -> Hero {
        let time = time.max(0.0) % self.round();
        let (go, back) = (self.there(), self.there() * 0.8);
        let soft = |on: f32| on * on * (3.0 - 2.0 * on);
        let (share, left) = if time < go {
            (soft(time / go), false)
        } else if !self.broken || time < go + STAY {
            (1.0, false)
        } else {
            (1.0 - soft(((time - go - STAY) / back).min(1.0)), true)
        };
        let ends = self.round() - time;
        let seen = if self.broken {
            1.0
        } else {
            (time / 0.15).min(ends / 0.25).clamp(0.0, 1.0)
        };
        let (dx, dy) = self.way();
        Hero {
            at: (self.from.0 + dx * share, self.from.1 + dy * share),
            left: left && share > 0.0,
            seen,
            moves: share > 0.0 && share < 1.0,
        }
    }

    /// How far it goes: to the end, or to where the way is broken.
    #[must_use]
    pub fn way(&self) -> (f32, f32) {
        let all = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        if !self.broken {
            return all;
        }
        let ways = self.ways as f32;
        let share = (ways - 1.0 + if self.ways == 1 { 0.3 } else { 0.62 }) / ways;
        (all.0 * share, all.1 * share)
    }
}

/// The world behind everything. It opens a group that is cut out with round corners.
fn ground(
    pen: &mut Pen,
    world: World,
    [top, horizon, end, wide]: [f32; 4],
    sky: f32,
    taken: &[[f32; 4]],
) {
    let t = world.tones();
    let name = format!("c{}", pen.seed);
    let _ = write!(
        pen.out,
        "<clipPath id=\"{name}\"><rect x=\"0\" y=\"{top:.1}\" width=\"{wide:.1}\" height=\"{:.1}\" rx=\"14\"/></clipPath><g clip-path=\"url(#{name})\">",
        end - top
    );
    let all = |a: f32, b: f32| format!("M0 {a:.1}H{wide:.1}V{b:.1}H0z");
    pen.fill(&all(top, end), t.sky);
    let sun = (wide * (0.62 + 0.3 * pen.chance()), top + 30.0);
    if world != World::Burrow {
        let hides = |[l, t, w, h]: &[f32; 4]| {
            sun.0 + 18.0 > *l && sun.0 - 18.0 < l + w && sun.1 + 15.0 > *t && sun.1 - 15.0 < t + h
        };
        // It may stand behind a thing, but not behind words: those are thin.
        if !taken.iter().any(|at| at[3] < 60.0 && hides(at)) {
            pen.oval(sun.0, sun.1, 15.0, 15.0, SUN);
        }
        // Where the stars are out there are no clouds.
        let clouds = if world == World::Stars {
            0
        } else {
            (wide / 260.0) as usize + 1
        };
        for _ in 0..clouds {
            let (x, y) = (wide * pen.chance(), top + 16.0 + 26.0 * pen.chance());
            let hides = |[l, t, w, h]: &[f32; 4]| {
                x + 26.0 > *l && x - 26.0 < l + w && y + 12.0 > *t && y - 12.0 < t + h
            };
            if taken.iter().any(hides) {
                continue;
            }
            for (dx, r) in [(-15.0, 7.0), (0.0, 11.0), (15.0, 8.0)] {
                pen.oval(x + dx, y, r * 1.5, r, Tone("#ffffff", "#343b48"));
            }
        }
    }
    match world {
        World::Ice => {
            let mut path = format!("M0 {horizon:.1}");
            let mut x = 0.0;
            while x < wide {
                let long = 70.0 + 90.0 * pen.chance();
                let up = 24.0 + 40.0 * pen.chance();
                let _ = write!(
                    path,
                    "l{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}",
                    long * 0.42,
                    -up,
                    long * 0.16,
                    up * 0.3,
                    long * 0.42,
                    up * 0.7
                );
                x += long;
            }
            path.push('z');
            pen.fill(&path, t.far);
            pen.fill(&all(horizon, end), t.ground);
        }
        World::Harbor => {
            pen.hills(wide, horizon, 26.0, t.far);
            for _ in 0..(wide / 330.0) as usize + 1 {
                let x = wide * pen.chance();
                let hides = |[l, t, w, h]: &[f32; 4]| {
                    x + 58.0 > *l && x - 30.0 < l + w && horizon > *t && horizon - 74.0 < t + h
                };
                if taken.iter().any(hides) {
                    continue;
                }
                pen.line(
                    &format!(
                        "M{x:.0} {horizon:.0}v-52M{:.0} {horizon:.0}v-52M{:.0} {:.0}h78M{x:.0} {:.0}l14-18v18",
                        x + 20.0,
                        x - 26.0,
                        horizon - 52.0,
                        horizon - 52.0
                    ),
                    Tone("#b3c3bf", "#4a565e"),
                    2.6,
                );
            }
            pen.fill(&all(horizon, end), t.ground);
        }
        World::Garden | World::Meadow | World::Savanna => {
            pen.hills(wide, horizon + 12.0, 46.0, t.far);
            pen.fill(
                &format!(
                    "M0 {:.1}Q{:.1} {:.1} {:.1} {horizon:.1}T{wide:.1} {:.1}V{end:.1}H0z",
                    horizon + 8.0,
                    wide * 0.25,
                    horizon - 12.0,
                    wide * 0.5,
                    horizon + 6.0
                ),
                t.ground,
            );
        }
        World::Rail => {
            pen.hills(wide, horizon, 34.0, t.far);
            pen.fill(&all(horizon, end), t.ground);
            // Poles with wires along the line.
            let wire = Tone("#a8b6bd", "#4d5964");
            let step = 118.0;
            let mut x = 40.0 + 50.0 * pen.chance();
            while x < wide {
                let hides = |[l, t, w, h]: &[f32; 4]| {
                    x + 12.0 > *l && x - 12.0 < l + w && horizon > *t && horizon - 46.0 < t + h
                };
                if !taken.iter().any(hides) {
                    let top = horizon - 42.0;
                    pen.line(
                        &format!(
                            "M{x:.0} {horizon:.0}V{top:.0}M{:.0} {:.0}h18",
                            x - 9.0,
                            top + 6.0
                        ),
                        wire,
                        2.4,
                    );
                }
                x += step;
            }
        }
        World::Site => {
            pen.hills(wide, horizon, 24.0, t.far);
            pen.fill(&all(horizon, end), t.ground);
            // Cranes, and houses that are not finished yet.
            let steel = Tone("#d9a441", "#a88443");
            for nth in 0..(wide / 300.0) as usize + 1 {
                let x = wide * (0.06 + 0.84 * pen.chance());
                let hides = |[l, t, w, h]: &[f32; 4]| {
                    x + 62.0 > *l && x - 34.0 < l + w && horizon > *t && horizon - 78.0 < t + h
                };
                if taken.iter().any(hides) {
                    continue;
                }
                let top = horizon - 62.0;
                if nth % 2 == 0 {
                    pen.line(
                        &format!(
                            "M{x:.0} {horizon:.0}V{:.0}M{:.0} {top:.0}h82M{x:.0} {:.0}l46 10M{x:.0} {:.0}l-20 10M{:.0} {top:.0}v22",
                            top - 10.0,
                            x - 24.0,
                            top - 10.0,
                            top - 10.0,
                            x + 44.0
                        ),
                        steel,
                        2.6,
                    );
                    pen.fill(
                        &format!("M{:.0} {top:.0}h12v10h-12z", x - 26.0),
                        Tone("#9aa5ac", "#666f78"),
                    );
                    pen.fill(
                        &format!("M{:.0} {:.0}h18v7h-18z", x + 35.0, top + 22.0),
                        t.edge,
                    );
                } else {
                    pen.line(
                        &format!(
                            "M{:.0} {horizon:.0}v-44h48v44M{:.0} {:.0}h48M{:.0} {:.0}h48M{x:.0} {horizon:.0}v-44",
                            x - 24.0,
                            x - 24.0,
                            horizon - 15.0,
                            x - 24.0,
                            horizon - 30.0
                        ),
                        Tone("#bcb3a4", "#5b5a5e"),
                        2.6,
                    );
                }
            }
        }
        World::Stars => {
            // Stars in the sky, also by day: it is evening here.
            let star = Tone("#b9a9dd", "#e9e3c8");
            for nth in 0..(wide / 26.0) as usize {
                let x = wide * pen.chance();
                let y = top + 8.0 + (horizon - top - 40.0).max(1.0) * pen.chance();
                let hides = |[l, t, w, h]: &[f32; 4]| {
                    x + 5.0 > *l && x - 5.0 < l + w && y + 5.0 > *t && y - 5.0 < t + h
                };
                if taken.iter().any(hides) {
                    continue;
                }
                if nth % 5 == 0 {
                    pen.fill(&spark(x, y, 4.6), star);
                } else {
                    pen.oval(x, y, 1.3, 1.3, star);
                }
            }
            pen.hills(wide, horizon, 40.0, t.far);
            pen.fill(&all(horizon, end), t.ground);
            // An observatory: a dome with an open slit and the telescope in it.
            for _ in 0..(wide / 420.0) as usize + 1 {
                let x = wide * (0.06 + 0.84 * pen.chance());
                let hides = |[l, t, w, h]: &[f32; 4]| {
                    x + 34.0 > *l && x - 26.0 < l + w && horizon > *t && horizon - 58.0 < t + h
                };
                if taken.iter().any(hides) {
                    continue;
                }
                let y = horizon - 22.0;
                pen.line(
                    &format!("M{:.0} {:.0}l20-17", x + 6.0, y - 14.0),
                    Tone("#8d88ad", "#8f8cb4"),
                    6.0,
                );
                pen.fill(
                    &format!("M{:.0} {horizon:.0}V{y:.0}h40v22z", x - 20.0),
                    Tone("#f4f1ec", "#6d7190"),
                );
                pen.fill(
                    &format!("M{:.0} {y:.0}a22 22 0 0 1 44 0z", x - 22.0),
                    Tone("#b7b2d8", "#565a7c"),
                );
                pen.fill(
                    &format!("M{:.0} {horizon:.0}v-12h8v12z", x - 4.0),
                    Tone("#8d88ad", "#e8d59a"),
                );
            }
        }
        World::Islands => {
            pen.oval(sun.0, horizon, 44.0, 44.0, Tone("#f7c9a0", "#a8705e"));
            pen.hills(wide, horizon, 22.0, t.far);
            pen.fill(&all(horizon, end), t.ground);
        }
        World::Burrow => {
            let grass = sky + 12.0;
            pen.fill(&all(grass, end), t.ground);
            let mut path = format!("M0 {:.1}V{grass:.1}", grass + 9.0);
            let mut x = 0.0;
            while x < wide {
                path.push_str("l5-9 4 9 6-12 5 12");
                x += 20.0;
            }
            let _ = write!(path, "V{:.1}z", grass + 9.0);
            pen.fill(&path, t.far);
        }
    }
    let from = if world == World::Burrow {
        sky + 18.0
    } else {
        horizon
    };
    props(pen, world, t, [from, end, wide], taken);
}

/// Small things in the ground that make it a place.
fn props(pen: &mut Pen, world: World, t: Tones, [from, end, wide]: [f32; 3], taken: &[[f32; 4]]) {
    let many = ((end - from) * wide / 6_400.0) as usize;
    for nth in 0..many {
        let x = 12.0 + (wide - 24.0) * pen.chance();
        let y = from + 16.0 + (end - from - 24.0) * pen.chance();
        let hides = |[l, t, w, h]: &[f32; 4]| {
            x + 26.0 > *l && x - 10.0 < l + w && y + 7.0 > *t && y - 18.0 < t + h
        };
        if taken.iter().any(hides) {
            continue;
        }
        match world {
            World::Ice | World::Harbor | World::Islands => {
                pen.line(&format!("M{x:.0} {y:.0}q6-5 12 0t12 0"), t.deep, 1.8);
            }
            World::Garden | World::Meadow | World::Savanna | World::Rail | World::Stars => {
                pen.line(
                    &format!("M{x:.0} {y:.0}l-4-8M{x:.0} {y:.0}v-10M{x:.0} {y:.0}l4-8"),
                    t.deep,
                    2.0,
                );
                if matches!(world, World::Garden | World::Meadow) && nth % 3 == 0 {
                    let petals = [
                        Tone("#ecb4cf", "#c98bab"),
                        Tone("#f3a989", "#c9826a"),
                        Tone("#a9c9e8", "#7fa3cb"),
                    ];
                    let petal = petals[nth / 3 % 3];
                    for (dx, dy) in [(-3.4, 0.0), (3.4, 0.0), (0.0, -3.4), (0.0, 3.4)] {
                        pen.oval(x + dx, y - 13.0 + dy, 2.8, 2.8, petal);
                    }
                    pen.oval(x, y - 13.0, 2.2, 2.2, SUN);
                }
            }
            World::Burrow | World::Site => {
                let (a, b) = (pen.chance(), pen.chance());
                pen.oval(x, y, 3.0 + 5.0 * a, 2.0 + 3.0 * b, t.deep);
            }
        }
    }
    // Trees at the horizon.
    let trees = match world {
        World::Garden => (wide / 150.0) as usize,
        World::Savanna => (wide / 240.0) as usize + 1,
        _ => 0,
    };
    for _ in 0..trees {
        let x = wide * pen.chance();
        let y = from + 6.0;
        if world == World::Garden {
            pen.line(&format!("M{x:.0} {y:.0}v-22"), t.road, 5.0);
            pen.oval(x, y - 34.0, 17.0, 19.0, Tone("#9cc79f", "#4d7056"));
            for (dx, dy) in [(-6.0, -30.0), (6.0, -38.0), (3.0, -25.0)] {
                pen.oval(x + dx, y + dy, 3.0, 3.0, Tone("#dd7f6e", "#c77a6b"));
            }
        } else {
            pen.line(
                &format!("M{x:.0} {y:.0}q2-16 0-30m0 14l-12-14m12 8l13-10"),
                Tone("#a98a63", "#6c5b45"),
                4.0,
            );
            let crown = Tone("#b9bf82", "#5f6647");
            pen.oval(x, y - 34.0, 34.0, 8.0, crown);
            pen.oval(x + 6.0, y - 40.0, 22.0, 7.0, crown);
        }
    }
}

/// What a thing stands on.
fn base(pen: &mut Pen, world: World, stand: &Stand) {
    let t = world.tones();
    let &Stand { x, y, half, marked } = stand;
    let (l, r) = (x - half, x + half);
    let h = BASE;
    if marked && world != World::Burrow {
        // The one it is about: a ring of light around its place.
        pen.oval(x, y, half + 9.0, h + 7.0, Tone("#fff3c4", "#8b7a43"));
    }
    match world {
        World::Ice => {
            let shape = |y: f32| {
                format!(
                    "M{l:.1} {y:.1}l{:.1} {:.1}H{:.1}L{r:.1} {:.1}l{:.1} {:.1}H{:.1}z",
                    half * 0.18,
                    -h,
                    r - half * 0.28,
                    y - 2.0,
                    -half * 0.2,
                    h,
                    l + half * 0.12
                )
            };
            pen.fill(&shape(y + 7.0), t.edge);
            pen.fill(&shape(y), t.base);
        }
        World::Harbor => {
            let mut piles = String::new();
            let count = (half / 17.0) as usize + 1;
            for i in 0..=count {
                let at = l + 7.0 + (2.0 * half - 14.0) * i as f32 / count as f32;
                let _ = write!(piles, "M{at:.1} {:.1}v13", y + 5.0);
            }
            pen.line(&piles, t.edge, 5.0);
            pen.fill(
                &format!(
                    "M{:.1} {:.1}H{:.1}L{r:.1} {:.1}H{l:.1}z",
                    l + 9.0,
                    y - h,
                    r - 9.0,
                    y + 4.0
                ),
                t.base,
            );
            pen.fill(&format!("M{l:.1} {:.1}H{r:.1}v6H{l:.1}z", y + 4.0), t.edge);
            pen.line(
                &format!(
                    "M{:.1} {:.1}H{:.1}M{:.1} {:.1}H{:.1}",
                    l + 7.0,
                    y - 7.0,
                    r - 7.0,
                    l + 4.0,
                    y - 1.5,
                    r - 4.0
                ),
                t.edge,
                0.8,
            );
        }
        World::Rail => {
            // A platform: bricks below, a yellow line along its edge, a lamp at its end.
            pen.fill(&format!("M{l:.1} {y:.1}H{r:.1}v15H{l:.1}z"), t.edge);
            let mut bricks = format!("M{l:.1} {:.1}H{r:.1}", y + 9.5);
            for i in 0..=(half / 9.0) as usize {
                let at = l + 6.0 + 18.0 * i as f32;
                if at + 9.0 < r {
                    let _ = write!(
                        bricks,
                        "M{at:.1} {:.1}v5M{:.1} {:.1}v5",
                        y + 4.5,
                        at + 9.0,
                        y + 10.0
                    );
                }
            }
            pen.line(&bricks, t.base, 0.9);
            let slab = format!(
                "M{:.1} {:.1}H{:.1}L{r:.1} {:.1}H{l:.1}z",
                l + 8.0,
                y - h,
                r - 8.0,
                y + 4.0
            );
            pen.fill(&slab, t.base);
            pen.line(
                &format!("M{:.1} {:.1}H{:.1}", l + 4.0, y + 0.5, r - 4.0),
                Tone("#e8bd55", "#cfa850"),
                2.2,
            );
            let p = l + 8.0;
            pen.line(
                &format!("M{p:.1} {:.1}v-30", y - 4.0),
                Tone("#6c7883", "#98a3ad"),
                2.4,
            );
            pen.oval(p, y - 37.0, 5.0, 5.5, SUN);
        }
        World::Garden => {
            pen.oval(x, y + 5.0, half, h, t.edge);
            pen.oval(x, y, half, h, t.base);
        }
        World::Meadow => {
            // A flower as large as a table.
            let petals = (half / 11.0) as usize + 4;
            for back in [true, false] {
                for i in 0..petals {
                    let turn = std::f32::consts::TAU * i as f32 / petals as f32;
                    let (s, c) = turn.sin_cos();
                    if (s < 0.0) == back {
                        let tone = Tone("#f6c3a8", "#a8705e");
                        pen.oval(
                            x + c * half * 0.8,
                            y + 2.0 + s * h * 0.75,
                            half * 0.24,
                            7.0,
                            tone,
                        );
                    }
                }
            }
            pen.oval(x, y + 3.0, half * 0.78, h - 1.0, t.edge);
            pen.oval(x, y, half * 0.78, h - 1.0, t.base);
        }
        World::Islands => {
            pen.oval(x, y + 7.0, half + 6.0, h + 2.0, Tone("#def3ef", "#3c6a6a"));
            pen.oval(x, y + 4.0, half, h, t.edge);
            pen.oval(x, y, half, h, t.base);
            let p = r - 9.0;
            pen.line(
                &format!("M{p:.1} {y:.1}q5-14 1-27"),
                Tone("#a77f5c", "#94765d"),
                4.0,
            );
            pen.line(
                &format!(
                    "M{0:.1} {1:.1}q-9-8-16 1m16-1q9-8 15 2m-15-2q-3-10-12-11m12 11q5-10 13-9",
                    p + 1.0,
                    y - 27.0
                ),
                Tone("#70b08b", "#5f9a78"),
                4.0,
            );
        }
        World::Burrow => {
            // A room under the ground, lit from inside.
            let high = 108.0;
            let glow = if marked {
                Tone("#fff3cf", "#75623c")
            } else {
                t.base
            };
            let room = |grow: f32| {
                let (l, r) = (l - 6.0 - grow, r + 6.0 + grow);
                let (top, low) = (y - high - grow, y + h + 2.0 + grow);
                format!(
                    "M{l:.1} {low:.1}C{:.1} {:.1} {:.1} {top:.1} {x:.1} {top:.1}S{:.1} {:.1} {r:.1} {low:.1}Q{x:.1} {:.1} {l:.1} {low:.1}z",
                    l - 9.0,
                    y - high * 0.62,
                    x - half * 0.75,
                    r + 9.0,
                    y - high * 0.62,
                    low + 7.0
                )
            };
            pen.fill(&room(5.0), t.edge);
            pen.fill(&room(0.0), glow);
        }
        World::Site => {
            // A slab of concrete with irons that wait for the next floor.
            let iron = Tone("#a9745a", "#b98a70");
            let mut irons = String::new();
            for i in 0..3 {
                let at = 7.0 * i as f32 + 7.0;
                let _ = write!(irons, "M{:.1} {:.1}v-13", l + at, y - 2.0);
                let _ = write!(irons, "M{:.1} {:.1}v-13", r - at, y - 2.0);
            }
            pen.line(&irons, iron, 1.8);
            pen.fill(&format!("M{l:.1} {y:.1}H{r:.1}v14H{l:.1}z"), t.edge);
            let slab = format!(
                "M{:.1} {:.1}H{:.1}L{r:.1} {:.1}H{l:.1}z",
                l + 9.0,
                y - h + 2.0,
                r - 9.0,
                y + 3.0
            );
            pen.fill(&slab, t.base);
            // Yellow and black along the edge.
            pen.line(
                &format!("M{:.1} {:.1}H{:.1}", l + 3.0, y + 8.5, r - 3.0),
                Tone("#efc65c", "#cfa850"),
                5.0,
            );
            let mut bars = String::new();
            let mut at = l + 7.0;
            while at < r - 6.0 {
                let _ = write!(bars, "M{at:.1} {:.1}l4-5", y + 11.0);
                at += 12.0;
            }
            pen.line(&bars, Tone("#5b6068", "#33363c"), 2.6);
        }
        World::Stars => {
            // A flat rock on the hill.
            pen.fill(
                &format!(
                    "M{l:.1} {y:.1}l9 14h{:.1}l9-14z",
                    (half * 2.0 - 18.0).max(1.0)
                ),
                t.edge,
            );
            pen.oval(x, y, half, h * 0.8, t.base);
            pen.line(
                &format!(
                    "M{:.1} {:.1}l5 7M{:.1} {:.1}l-4 7",
                    l + 26.0,
                    y + 11.0,
                    r - 30.0,
                    y + 11.0
                ),
                t.base,
                1.2,
            );
        }
        World::Savanna => {
            pen.oval(x, y + 5.0, half, h, t.edge);
            pen.oval(x, y, half, h, t.base);
            pen.line(
                &format!(
                    "M{:.1} {:.1}l9 4 7-3M{:.1} {:.1}l-8 3-9-2",
                    l + 14.0,
                    y + 2.0,
                    r - 12.0,
                    y - 3.0
                ),
                t.edge,
                1.4,
            );
        }
    }
}

/// A star with four points.
fn spark(x: f32, y: f32, r: f32) -> String {
    let c = r * 0.18;
    format!(
        "M{x:.1} {:.1}Q{:.1} {:.1} {:.1} {y:.1}Q{:.1} {:.1} {x:.1} {:.1}Q{:.1} {:.1} {:.1} {y:.1}Q{:.1} {:.1} {x:.1} {:.1}z",
        y - r,
        x + c,
        y - c,
        x + r,
        x + c,
        y + c,
        y + r,
        x - c,
        y + c,
        x - r,
        x - c,
        y - c,
        y - r
    )
}

/// The way from one place to the next, whole or broken.
fn road(pen: &mut Pen, world: World, [x1, y1, x2, y2]: [f32; 4], broken: bool) {
    let t = world.tones();
    let (dx, dy) = (x2 - x1, y2 - y1);
    let long = dx.hypot(dy).max(1.0);
    let (ax, ay) = (dx / long, dy / long);
    let at = |share: f32, side: f32| (x1 + dx * share - ay * side, y1 + dy * share + ax * side);
    // A broken way leaves the middle open.
    let parts: &[(f32, f32)] = if broken {
        &[(0.0, 0.33), (0.72, 1.0)]
    } else {
        &[(0.0, 1.0)]
    };
    let line = |a: f32, b: f32, side: f32, sag: f32| {
        let ((x1, y1), (x2, y2)) = (at(a, side), at(b, side));
        format!(
            "M{x1:.1} {y1:.1}Q{:.1} {:.1} {x2:.1} {y2:.1}",
            (x1 + x2) / 2.0,
            (y1 + y2) / 2.0 + sag
        )
    };
    match world {
        World::Ice => {
            for &(a, b) in parts {
                let sag = if broken || dx.abs() < 1.0 { 0.0 } else { 6.0 };
                for side in [-6.0, 6.0] {
                    pen.line(&line(a, b, side, sag), t.road, 2.4);
                }
                let count = (long * (b - a) / 8.0) as usize;
                let mut planks = String::new();
                for i in 0..=count {
                    let s = i as f32 / count.max(1) as f32;
                    let fall = sag * 2.0 * s * (1.0 - s);
                    let ((x1, y1), (x2, y2)) =
                        (at(a + (b - a) * s, -7.0), at(a + (b - a) * s, 7.0));
                    let _ = write!(planks, "M{x1:.1} {:.1}L{x2:.1} {:.1}", y1 + fall, y2 + fall);
                }
                pen.line(&planks, t.road, 4.2);
            }
        }
        World::Harbor | World::Islands => {
            let mut route = String::new();
            for &(a, b) in parts {
                route += &line(a + 0.06, b - 0.06, 5.0, 0.0);
            }
            pen.dashed(&route, t.road, 3.4, "1 9");
        }
        World::Garden | World::Meadow => {
            for &(a, b) in parts {
                let up = if dx.abs() < 1.0 { 0.0 } else { -18.0 * (b - a) };
                pen.dashed(&line(a, b, 0.0, up), t.road, 3.4, "1 9");
            }
        }
        World::Burrow => {
            for (tone, wide) in [(t.edge, 34.0), (t.road, 25.0)] {
                for &(a, b) in parts {
                    let (from, to) = (at(a - 0.12, -8.0), at(b + 0.12, -8.0));
                    pen.line(
                        &format!("M{:.1} {:.1}L{:.1} {:.1}", from.0, from.1, to.0, to.1),
                        tone,
                        wide,
                    );
                }
            }
        }
        World::Rail => {
            for &(a, b) in parts {
                let count = ((long * (b - a) / 9.0) as usize).max(1);
                let mut sleepers = String::new();
                for i in 0..=count {
                    let s = a + (b - a) * i as f32 / count as f32;
                    let ((x1, y1), (x2, y2)) = (at(s, -1.0), at(s, 15.0));
                    let _ = write!(sleepers, "M{x1:.1} {y1:.1}L{x2:.1} {y2:.1}");
                }
                pen.line(&sleepers, t.road, 3.6);
                for side in [2.0, 12.0] {
                    pen.line(&line(a, b, side, 0.0), Tone("#76838d", "#a3adb6"), 2.2);
                }
            }
        }
        World::Site => {
            for &(a, b) in parts {
                pen.line(&line(a, b, 2.0, 3.0), t.road, 15.0);
                // What the wheels leave behind.
                for side in [-2.0, 6.0] {
                    pen.dashed(&line(a, b, side, 3.0), t.deep, 2.4, "5 4");
                }
            }
        }
        World::Stars => {
            // A constellation: stars, and the lines one draws between them.
            for &(a, b) in parts {
                pen.dashed(&line(a, b, 0.0, 0.0), t.road, 1.8, "2 5");
                let count = ((long * (b - a) / 26.0) as usize).max(1);
                for i in 0..=count {
                    let s = a + (b - a) * i as f32 / count as f32;
                    let (x, y) = at(s, 0.0);
                    let size = if i % 2 == 0 { 6.5 } else { 4.2 };
                    pen.fill(&spark(x, y, size), Tone("#e0a93f", "#f2dd93"));
                }
            }
        }
        World::Savanna => {
            for &(a, b) in parts {
                pen.line(&line(a, b, 0.0, 4.0), t.road, 13.0);
                pen.dashed(&line(a, b, 0.0, 4.0), t.base, 2.0, "3 9");
            }
        }
    }
    if broken {
        let (x, y) = at(0.525, 0.0);
        match world {
            World::Burrow => {
                for (dx, dy, r) in [
                    (-9.0, 4.0, 10.0),
                    (7.0, 5.0, 11.0),
                    (-1.0, -9.0, 10.0),
                    (0.0, -21.0, 7.0),
                ] {
                    pen.oval(
                        x + dx,
                        y + dy - 6.0,
                        r,
                        r * 0.86,
                        Tone("#a08d78", "#7b6c5d"),
                    );
                }
            }
            World::Harbor | World::Islands => {
                pen.fill(
                    &format!("M{:.1} {:.1}l9-19 8 9 5-6 9 16z", x - 15.0, y + 6.0),
                    Tone("#93a0a8", "#6d7a86"),
                );
            }
            _ => {}
        }
        // A sign everybody knows.
        let y = y - 34.0;
        pen.line(
            &format!("M{x:.1} {:.1}v26", y + 6.0),
            Tone("#8a7663", "#a18d79"),
            3.0,
        );
        pen.oval(x, y, 11.0, 11.0, RED);
        pen.line(
            &format!("M{:.1} {:.1}l8 8m0-8l-8 8", x - 4.0, y - 4.0),
            Tone("#ffffff", "#2a2420"),
            3.0,
        );
    }
}

/// The ship under a stack of cargo.
fn ship(pen: &mut Pen, [x, y, wide, end]: [f32; 4]) {
    let (l, r) = (x - 26.0, x + wide + 30.0);
    pen.fill(
        &format!("M{l:.1} {y:.1}H{r:.1}l-20 40H{:.1}z", l + 18.0),
        Tone("#d9776a", "#a35f58"),
    );
    pen.fill(
        &format!("M{l:.1} {y:.1}H{r:.1}l-3 7H{:.1}z", l + 3.0),
        Tone("#fdfbf6", "#d8d2c6"),
    );
    let mut waves = format!("M0 {:.1}", end - 14.0);
    for _ in 0..((r + 60.0) / 40.0) as usize {
        waves.push_str("q10-8 20 0t20 0");
    }
    let _ = write!(waves, "V{end:.1}H0z");
    pen.fill(&waves, Tone("#9ccbca", "#355962"));
}

/// A container in a stack, seen from its long side.
fn cargo(pen: &mut Pen, [x, y, wide, high]: [f32; 4], marked: bool) {
    let (body, edge) = if marked {
        (Tone("#c5dcf1", "#3c5f80"), BLUE)
    } else {
        (Tone("#f0dcc3", "#4d463f"), Tone("#cfa77c", "#8b765f"))
    };
    pen.fill(
        &format!("M{x:.1} {y:.1}h{wide:.1}v{high:.1}h-{wide:.1}z"),
        edge,
    );
    pen.fill(
        &format!(
            "M{x:.1} {:.1}h{wide:.1}v{:.1}h-{wide:.1}z",
            y + 4.0,
            high - 8.0
        ),
        body,
    );
    let mut ribs = String::new();
    let places = if wide < 130.0 {
        vec![]
    } else {
        vec![6.0, 12.0, wide - 12.0, wide - 6.0]
    };
    for at in places {
        let _ = write!(ribs, "M{:.1} {:.1}v{:.1}", x + at, y + 9.0, high - 18.0);
    }
    pen.line(&ribs, edge, 2.4);
    let mut corners = String::new();
    for (cx, cy) in [
        (x, y),
        (x + wide - 7.0, y),
        (x, y + high - 6.0),
        (x + wide - 7.0, y + high - 6.0),
    ] {
        let _ = write!(corners, "M{cx:.1} {cy:.1}h7v6h-7z");
    }
    pen.fill(&corners, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, Lesson};

    fn rough(words: &str, kind: Kind) -> f32 {
        let size = if kind == Kind::Note { NOTE } else { NAME };
        words.chars().count() as f32 * size * 0.52
    }

    #[test]
    fn the_carrier_turns_back_where_the_way_is_broken() {
        let trip = |broken| Trip {
            from: (10.0, 50.0),
            to: (110.0, 50.0),
            ways: 1,
            broken,
        };
        assert_eq!(trip(false).hero(PACE).at, (110.0, 50.0));
        let far = trip(true).hero(PACE * 0.6);
        assert!(far.at.0 < 60.0 && !far.left);
        let home = trip(true).hero(trip(true).round() - 0.1);
        assert!((home.at.0 - 10.0).abs() < 0.01, "{home:?}");
    }

    #[test]
    fn everything_stays_inside_at_every_width() {
        for lesson in Lesson::built_in() {
            let world = World::of(&lesson.id);
            for picture in lesson.pieces().filter_map(|p| p.picture.as_ref()) {
                let rows = picture.rows(Language::Russian);
                for room in [240.0, 340.0, 520.0, 900.0] {
                    let s = Scene::of(&rows, world, &lesson.id, room, Look::Day, rough);
                    let (wide, high) = s.size;
                    assert!(!s.things.is_empty() || !s.words.is_empty(), "{}", lesson.id);
                    for t in &s.things {
                        let [x, y, w, h] = t.at;
                        let inside = x >= 0.0 && y >= 0.0 && x + w <= wide && y + h <= high;
                        assert!(inside, "{} at {room}: {t:?}", lesson.id);
                    }
                    for w in &s.words {
                        assert!(w.x > 0.0 && w.x < wide && w.top < high, "{}", lesson.id);
                    }
                }
            }
        }
    }

    /// `SCENES=<folder>` gets every picture as a page would show it.
    #[test]
    #[ignore = "writes files; run by hand"]
    fn draw_them_all() {
        let out = std::path::PathBuf::from(std::env::var("SCENES").unwrap());
        for lesson in Lesson::built_in() {
            let world = World::of(&lesson.id);
            for (nth, part) in lesson.pieces().enumerate() {
                let Some(picture) = &part.picture else {
                    continue;
                };
                let seed = format!("{}{nth}", lesson.id);
                for (look, dark) in [(Look::Day, 0), (Look::Night, 1)] {
                    for room in [760.0, 340.0] {
                        let rows = picture.rows(Language::Russian);
                        let s = Scene::of(&rows, world, &seed, room, look, rough);
                        let page = s.page(world, "art/");
                        let page =
                            page.replacen("<svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"", 1);
                        std::fs::write(out.join(format!("{seed}-{room}-{dark}.svg")), page)
                            .unwrap();
                    }
                }
            }
        }
    }
}
