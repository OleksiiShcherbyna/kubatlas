//! The picture of a course. Each one shows what the course is about, and every task is a piece of
//! it: a blade in a rack, a pod in a comb, a brick in a tower, a container on a ship. What is
//! solved has its colour. A press on a piece opens the task, one beside it shows the topic alone.

use iced::time::{Duration, Instant};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};

use iced::advanced::text::Paragraph as _;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke, Text};
use iced::{Color, Event, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::smooth::{Glide, QUICK, ease, frame, still};
use crate::theme::{self, mix};

/// A task in the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub name: String,
    pub done: bool,
}

/// A topic with its tasks.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub name: String,
    /// For lines and edges.
    pub color: Color,
    /// For whole pieces.
    pub area: Color,
    pub stops: Vec<Stop>,
}

/// What a press does. Empty: the picture only tells names.
#[derive(Debug, Clone)]
pub struct Picks<Message> {
    pub tracks: Vec<Message>,
    pub stops: Vec<Vec<Message>>,
}

pub struct Scene<Message> {
    /// Each course has another picture.
    pub name: String,
    pub tracks: Vec<Track>,
    pub picks: Option<Picks<Message>>,
    /// The topic that is shown alone.
    pub chosen: Option<usize>,
    /// The piece where it goes on.
    pub next: Option<(usize, usize)>,
    pub ground: Color,
    pub ink: Color,
    /// What stands on a piece that has its colour.
    pub on_line: Color,
}

/// What is seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The servers of a cluster, in racks.
    Racks,
    /// Pods, side by side in a comb.
    Comb,
    /// The towers of a wall, brick by brick.
    Towers,
    /// Hosts around their switches.
    Net,
    Clouds,
    Shields,
    /// Containers on a ship.
    Ship,
    /// The rooms of a gopher under the ground.
    Burrow,
    /// Houses at night. Where all is well again there is light.
    Night,
    /// Chests with drawers for tools.
    Chests,
    /// Boilers with their gauges, joined by a pipe.
    Boilers,
    /// Folders full of sheets on a desk, and a glass to look closer.
    Folders,
    /// Parcels on a belt, and a lamp above each stop.
    Belt,
    /// Plans on a drawing board, room by room, and a ruler above them.
    Plans,
    /// Dials on a panel, and the line a pen draws above them.
    Dials,
    /// Graphics cards in their slots, and those who wait for one.
    Cards,
    /// Fruit in the crowns of trees that grow out of one ground.
    Trees,
    /// Jars with labels on the shelves of a pantry.
    Jars,
    /// Disks in stacks, as one draws a database.
    Disks,
}

impl Kind {
    fn of(exam: &str) -> Self {
        match exam {
            "cka" => Self::Racks,
            "cks" => Self::Towers,
            "ckne" => Self::Net,
            "kcna" => Self::Clouds,
            "kcsa" => Self::Shields,
            "docker" => Self::Ship,
            "go" => Self::Burrow,
            "oncall" => Self::Night,
            "tools" => Self::Chests,
            "review" => Self::Folders,
            "linux" => Self::Boilers,
            "cicd" => Self::Belt,
            "terraform" => Self::Plans,
            "observability" => Self::Dials,
            "ai" => Self::Cards,
            "git" => Self::Trees,
            "helm" => Self::Jars,
            "postgres" => Self::Disks,
            _ => Self::Comb,
        }
    }
}

/// How large the sign with the number of a topic is.
const SIGN: f32 = 11.0;
const GAP: f32 = 3.0;
const DRAWING: Duration = Duration::from_millis(500);

/// One topic in the picture.
#[derive(Debug, Clone)]
struct Zone {
    /// What stands behind the pieces.
    body: Rectangle,
    /// Where the number is.
    head: Point,
    pieces: Vec<Rectangle>,
}

fn around(at: Point, wide: f32, high: f32) -> Rectangle {
    Rectangle::new(
        Point::new(at.x - wide / 2.0, at.y - high / 2.0),
        Size::new(wide, high),
    )
}

/// Pieces in rows and columns, of the same size in every topic.
struct Grid {
    /// How wide a piece is for its height: at least, and at most.
    shape: [f32; 2],
    rows: usize,
    /// Not flatter than this, where there are so many pieces.
    least: usize,
    tallest: f32,
    /// Every other row is moved by this part of a piece.
    shift: f32,
    /// Around the pieces of a topic.
    rim: f32,
    /// At least that much between two topics.
    between: f32,
    upward: bool,
    /// How far below the pieces the number stands.
    under: f32,
}

fn grid(counts: &[usize], room: Rectangle, g: &Grid) -> Vec<Zone> {
    let n = counts.len();
    let spare = (n - 1) as f32 * g.between + n as f32 * 2.0 * g.rim;
    let high = room.height - 2.0 * g.rim;
    let columns = |rows: usize| counts.iter().map(move |c| c.div_ceil(rows).max(1));
    let mut best = (0.0, 1, 1.0, 1.0);
    let most = counts.iter().copied().max().unwrap_or(1).max(1);
    for rows in g.least.min(most)..=g.rows {
        let all: usize = columns(rows).sum();
        let all = all as f32 + g.shift * n as f32;
        let mut tall = (high / rows as f32).min(g.tallest);
        let wide = ((room.width - spare) / all).min(tall * g.shape[1]);
        tall = tall.min(wide / g.shape[0]);
        if wide * tall > best.0 {
            best = (wide * tall, rows, wide, tall);
        }
    }
    let (_, rows, wide, tall) = best;
    let body = |cols: usize| (cols as f32 + g.shift) * wide + 2.0 * g.rim;
    let used: f32 = columns(rows).map(body).sum();
    // What is left over goes between them and to the sides.
    let between = ((room.width - used) / (n as f32 + 0.6)).clamp(g.between, 46.0);
    let mut x = room.x + (room.width - used - between * (n - 1) as f32) / 2.0;
    let floor = room.y + room.height;
    let mut zones = Vec::with_capacity(n);
    for (count, cols) in counts.iter().zip(columns(rows)) {
        let size = Size::new(body(cols), rows as f32 * tall + 2.0 * g.rim);
        let body = Rectangle::new(Point::new(x, floor - size.height), size);
        let piece = |nth: usize| {
            let (row, col) = (nth / cols, nth % cols);
            let line = if g.upward { rows - 1 - row } else { row };
            let moved = if row % 2 == 1 { g.shift } else { 0.0 };
            Rectangle {
                x: body.x + g.rim + (col as f32 + moved) * wide + GAP / 2.0,
                y: body.y + g.rim + line as f32 * tall + GAP / 2.0,
                width: wide - GAP,
                height: tall - GAP,
            }
        };
        zones.push(Zone {
            body,
            head: Point::new(body.center_x(), floor + SIGN + g.under),
            pieces: (0..*count).map(piece).collect(),
        });
        x += body.width + between;
    }
    zones
}

/// The round parts of a cloud: middle and radius, in parts of its width.
const PUFFS: [[f32; 3]; 4] = [
    [0.18, 0.38, 0.18],
    [0.42, 0.25, 0.25],
    [0.68, 0.30, 0.21],
    [0.84, 0.40, 0.16],
];
/// How high a cloud and a shield are for their width.
const CLOUD: f32 = 0.56;
const SHIELD: f32 = 1.12;

/// Half the width of a shield at this height, both in parts of its size.
fn waist(v: f32) -> f32 {
    if v < 0.42 {
        0.5
    } else {
        0.5 * ((v - 0.42) / 0.58 * FRAC_PI_2).cos().max(0.0).powf(0.75)
    }
}

/// Whether a piece as large as this is whole within the shape.
fn within(kind: Kind, body: Rectangle, at: Point, half: f32) -> bool {
    let w = body.width;
    let (x, y) = (at.x - body.x, at.y - body.y);
    if kind == Kind::Clouds {
        let level = y > w * 0.36 && y + half < body.height && x > half && x + half < w;
        let level = level && x > w * 0.12 && x < w * 0.9;
        let mut puffs = PUFFS.iter().map(|p| p.map(|v| v * w));
        return level || puffs.any(|[a, b, r]| (x - a).hypot(y - b) + half * 1.15 < r);
    }
    let low = (y + half) / body.height;
    // The tip is for the number.
    y > half + 4.0
        && y + half < body.height - 2.0 * SIGN - 6.0
        && (x - w / 2.0).abs() + half + 3.0 < waist(low) * w
}

fn inside(kind: Kind, body: Rectangle, step: f32) -> Vec<Rectangle> {
    let half = step / 2.0;
    let (cols, rows) = (
        (body.width / step).floor() as usize,
        (body.height / step).floor() as usize,
    );
    let left = body.x + (body.width - cols as f32 * step) / 2.0;
    let mut all = Vec::new();
    for row in 0..rows {
        for col in 0..cols {
            let x = left + (col as f32 + 0.5) * step;
            let y = if kind == Kind::Clouds {
                body.y + body.height - (row as f32 + 0.5) * step - 2.0
            } else {
                body.y + (row as f32 + 0.5) * step + 6.0
            };
            let at = Point::new(x, y);
            if within(kind, body, at, half) {
                all.push(around(at, step - GAP, step - GAP));
            }
        }
    }
    all
}

/// Shapes that are filled with round pieces. A topic with more tasks has a larger one.
fn filled(kind: Kind, counts: &[usize], room: Rectangle) -> Vec<Zone> {
    let n = counts.len() as f32;
    let ratio = if kind == Kind::Clouds { CLOUD } else { SHIELD };
    let widest = room.height / ratio;
    let body = |wide: f32| Rectangle::with_size(Size::new(wide, wide * ratio));
    // The largest pieces with which all shapes still stand side by side.
    let mut step = 24.0;
    let widths = loop {
        let wide = |count: &usize| {
            let mut wide = 40.0;
            while inside(kind, body(wide), step).len() < *count && wide <= widest {
                wide += 3.0;
            }
            wide
        };
        let widths: Vec<f32> = counts.iter().map(wide).collect();
        let used: f32 = widths.iter().sum();
        let fits = used + 8.0 * (n - 1.0) <= room.width && widths.iter().all(|w| *w <= widest);
        if fits || step < 7.0 {
            break widths;
        }
        step -= 0.5;
    };
    let used: f32 = widths.iter().sum();
    let between = ((room.width - used) / (n + 0.6)).clamp(4.0, 60.0);
    let mut x = room.x + (room.width - used - between * (n - 1.0)) / 2.0;
    let mut zones = Vec::with_capacity(counts.len());
    for (count, wide) in counts.iter().zip(widths) {
        let high = wide * ratio;
        let y = if kind == Kind::Clouds {
            room.y + room.height - high
        } else {
            room.y + (room.height - high) / 2.0
        };
        let body = Rectangle::new(Point::new(x, y), Size::new(wide, high));
        let mut pieces = inside(kind, body, step);
        pieces.truncate(*count);
        let head = if kind == Kind::Clouds {
            Point::new(body.center_x(), y + high + SIGN + 7.0)
        } else {
            Point::new(body.center_x(), y + high - SIGN - 9.0)
        };
        zones.push(Zone { body, head, pieces });
        x += wide + between;
    }
    zones
}

/// Hosts stand around the switch of their topic.
fn net(counts: &[usize], size: Size) -> Vec<Zone> {
    let n = counts.len();
    let wide = (size.width - 16.0) / n as f32;
    let sway = (size.height * 0.07).min(16.0);
    let zone = |(i, count): (usize, &usize)| {
        let up = if i % 2 == 0 { -sway } else { sway };
        let head = Point::new(8.0 + wide * (i as f32 + 0.5), size.height / 2.0 + up);
        let far = Vector::new(
            (wide / 2.0 - 11.0).min(size.height * 0.62),
            size.height / 2.0 - sway - 13.0,
        );
        let start = if i % 2 == 0 { 0.0 } else { 0.5 };
        let host = |nth: usize| {
            let turn = (nth as f32 + start) / *count as f32 * TAU - FRAC_PI_2;
            // With many hosts every other one stands nearer.
            let near = if *count > 9 && nth % 2 == 1 {
                0.62
            } else {
                1.0
            };
            let off = Vector::new(turn.cos() * far.x, turn.sin() * far.y) * near;
            around(head + off, 17.0, 17.0)
        };
        Zone {
            body: around(head, 2.0 * SIGN + 14.0, 2.0 * SIGN + 14.0),
            head,
            pieces: (0..*count).map(host).collect(),
        }
    };
    counts.iter().enumerate().map(zone).collect()
}

fn zones(kind: Kind, counts: &[usize], size: Size) -> Vec<Zone> {
    if counts.is_empty() {
        return Vec::new();
    }
    // Under the picture stand the numbers, above it is a little air.
    let room = |side: f32, top: f32, below: f32| Rectangle {
        x: side,
        y: top,
        width: size.width - 2.0 * side,
        height: size.height - top - below,
    };
    let below = 2.0 * SIGN + 12.0;
    let base = Grid {
        shape: [1.0, 1.0],
        rows: 14,
        least: 1,
        tallest: 34.0,
        shift: 0.0,
        rim: 0.0,
        between: 10.0,
        upward: false,
        under: 7.0,
    };
    match kind {
        Kind::Racks => {
            let g = Grid {
                shape: [1.9, 5.0],
                tallest: 24.0,
                rim: 6.0,
                ..base
            };
            grid(counts, room(8.0, 20.0, below), &g)
        }
        Kind::Comb => {
            let g = Grid {
                shape: [1.1547, 1.1547],
                shift: 0.5,
                rim: 3.0,
                ..base
            };
            grid(counts, room(8.0, 10.0, below), &g)
        }
        Kind::Towers => {
            let g = Grid {
                shape: [1.5, 2.6],
                tallest: 26.0,
                shift: 0.5,
                rim: 5.0,
                between: 14.0,
                upward: true,
                ..base
            };
            grid(counts, room(8.0, 22.0, below), &g)
        }
        Kind::Ship => {
            let g = Grid {
                shape: [1.5, 2.5],
                rows: 6,
                tallest: 32.0,
                between: 9.0,
                upward: true,
                ..base
            };
            let side = (size.width * 0.09).clamp(40.0, 110.0);
            grid(counts, room(side, 8.0, below + 16.0), &g)
        }
        Kind::Burrow => {
            let g = Grid {
                shape: [1.0, 1.35],
                rows: 5,
                tallest: 38.0,
                rim: 11.0,
                between: 20.0,
                ..base
            };
            grid(counts, room(14.0, 46.0, below), &g)
        }
        Kind::Night => {
            let g = Grid {
                shape: [0.8, 1.5],
                rows: 5,
                least: 2,
                tallest: 40.0,
                rim: 12.0,
                between: 26.0,
                upward: true,
                ..base
            };
            grid(counts, room(20.0, 34.0, below), &g)
        }
        Kind::Boilers => {
            let g = Grid {
                shape: [1.0, 1.12],
                rows: 5,
                least: 2,
                tallest: 40.0,
                rim: 13.0,
                between: 24.0,
                ..base
            };
            grid(counts, room(16.0, 46.0, below + 6.0), &g)
        }
        Kind::Jars => {
            let g = Grid {
                shape: [0.78, 0.9],
                rows: 3,
                least: 2,
                tallest: 44.0,
                rim: 12.0,
                between: 26.0,
                under: 24.0,
                upward: true,
                ..base
            };
            grid(counts, room(20.0, 14.0, below + 18.0), &g)
        }
        Kind::Disks => {
            let g = Grid {
                shape: [3.0, 4.6],
                rows: 6,
                least: 3,
                tallest: 25.0,
                rim: 0.0,
                between: 40.0,
                under: 20.0,
                upward: true,
                ..base
            };
            grid(counts, room(20.0, 14.0, below + 14.0), &g)
        }
        Kind::Trees => {
            let g = Grid {
                shape: [1.0, 1.0],
                rows: 3,
                least: 2,
                tallest: 40.0,
                rim: 15.0,
                between: 34.0,
                under: 33.0,
                upward: true,
                ..base
            };
            grid(counts, room(20.0, 12.0, below + 28.0), &g)
        }
        Kind::Cards => {
            let g = Grid {
                shape: [1.1, 1.5],
                rows: 3,
                least: 2,
                tallest: 46.0,
                rim: 13.0,
                between: 34.0,
                under: 13.0,
                ..base
            };
            grid(counts, room(20.0, 50.0, below + 6.0), &g)
        }
        Kind::Dials => {
            let g = Grid {
                shape: [1.0, 1.0],
                rows: 3,
                least: 2,
                tallest: 50.0,
                rim: 12.0,
                between: 30.0,
                under: 13.0,
                ..base
            };
            grid(counts, room(20.0, 56.0, below + 6.0), &g)
        }
        Kind::Plans => {
            let g = Grid {
                shape: [1.0, 1.3],
                rows: 3,
                least: 2,
                tallest: 48.0,
                rim: 13.0,
                between: 30.0,
                under: 13.0,
                ..base
            };
            grid(counts, room(20.0, 52.0, below + 6.0), &g)
        }
        Kind::Belt => {
            let g = Grid {
                shape: [1.0, 1.25],
                rows: 3,
                least: 2,
                tallest: 46.0,
                rim: 12.0,
                between: 34.0,
                upward: true,
                under: 19.0,
                ..base
            };
            grid(counts, room(30.0, 44.0, below + 14.0), &g)
        }
        Kind::Folders => {
            let g = Grid {
                shape: [0.7, 0.86],
                rows: 3,
                tallest: 68.0,
                rim: 13.0,
                between: 26.0,
                ..base
            };
            grid(counts, room(24.0, 74.0, below), &g)
        }
        Kind::Chests => {
            let g = Grid {
                shape: [2.2, 3.6],
                rows: 5,
                tallest: 25.0,
                rim: 9.0,
                between: 26.0,
                upward: true,
                ..base
            };
            grid(counts, room(16.0, 26.0, below + 8.0), &g)
        }
        Kind::Net => net(counts, size),
        Kind::Clouds => filled(kind, counts, room(8.0, 8.0, below)),
        Kind::Shields => filled(kind, counts, room(8.0, 6.0, 6.0)),
    }
}

/// What the pointer is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over {
    Track(usize),
    Stop(usize, usize),
}

/// What the picture was drawn from. While it stays the same the drawing stays too.
#[derive(Debug, Clone, PartialEq)]
struct Drawn {
    size: Size,
    tracks: Vec<Track>,
    ground: Color,
    alone: Option<usize>,
    dim: f32,
    share: f32,
}

/// Of which exam, with how many tasks, and how large.
type Known = (String, Vec<usize>, Size, Vec<Zone>);

#[derive(Default)]
pub struct State {
    still: canvas::Cache,
    drawn: RefCell<Option<Drawn>>,
    zones: RefCell<Option<Known>>,
    begun: Option<(String, Instant)>,
    /// How much of the picture is there. Nothing: all of it.
    share: Option<f32>,
    /// The topic that is, or just was, shown alone.
    alone: Option<usize>,
    dim: Glide<f32>,
    over: Option<Over>,
    swell: Glide<f32>,
}

pub fn line(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default().with_color(color).with_width(width)
}

fn soft(color: Color, width: f32) -> Stroke<'static> {
    line(color, width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

fn block(at: Rectangle, round: f32) -> Path {
    Path::rounded_rectangle(at.position(), at.size(), round.into())
}

/// A flat cylinder, seen a little from above.
fn disk(at: Rectangle) -> Path {
    let deep = (at.height * 0.2).min(5.0);
    let (left, right) = (at.x, at.x + at.width);
    let (top, foot) = (at.y + deep, at.y + at.height - deep);
    let side = at.width * 0.12;
    Path::new(|p| {
        p.move_to(Point::new(left, top));
        p.bezier_curve_to(
            Point::new(left + side, top - deep * 1.3),
            Point::new(right - side, top - deep * 1.3),
            Point::new(right, top),
        );
        p.line_to(Point::new(right, foot));
        p.bezier_curve_to(
            Point::new(right - side, foot + deep * 1.3),
            Point::new(left + side, foot + deep * 1.3),
            Point::new(left, foot),
        );
        p.close();
    })
}

fn shape(corners: impl IntoIterator<Item = Point>) -> Path {
    Path::new(|p| {
        for (i, at) in corners.into_iter().enumerate() {
            if i == 0 {
                p.move_to(at);
            } else {
                p.line_to(at);
            }
        }
        p.close();
    })
}

/// How the pieces of one topic are painted.
#[derive(Clone, Copy)]
struct Paint {
    edge: Color,
    area: Color,
    wash: Color,
    ground: Color,
    ink: Color,
}

/// One piece. `seen` lets it come, from 0 to 1.
fn piece(frame: &mut Frame, kind: Kind, at: Rectangle, p: Paint, done: bool, seen: f32) {
    let middle = at.center();
    let (w, h) = (at.width, at.height);
    let area = p.area.scale_alpha(seen);
    let edge = p.edge.scale_alpha(seen * if done { 1.0 } else { 0.7 });
    let detail = |a: f32| {
        if done {
            p.ink.scale_alpha(a * seen)
        } else {
            p.edge.scale_alpha(a * seen)
        }
    };
    let outline = match kind {
        Kind::Racks | Kind::Towers | Kind::Night | Kind::Chests | Kind::Folders | Kind::Belt => {
            block(at, 2.0)
        }
        Kind::Ship => block(at, 1.5),
        Kind::Comb => {
            let r = w / 3.0_f32.sqrt();
            let corner = |i: u8| {
                let turn = (f32::from(i) + 0.5) * TAU / 6.0;
                middle + Vector::new(turn.cos() * r, turn.sin() * r)
            };
            shape((0..6).map(corner))
        }
        Kind::Plans => Path::rectangle(at.position(), at.size()),
        // Below it is let free for the contacts.
        Kind::Cards => block(
            Rectangle {
                height: h - 5.0,
                ..at
            },
            2.0,
        ),
        Kind::Boilers | Kind::Dials => Path::circle(middle, w.min(h) / 2.0 - 1.5),
        Kind::Trees => Path::circle(middle, w.min(h) / 2.0 - 4.0),
        // Above it is the lid.
        Kind::Jars => block(
            Rectangle {
                y: at.y + 8.0,
                height: h - 8.0,
                ..at
            },
            6.0,
        ),
        Kind::Disks => disk(at),
        Kind::Net | Kind::Clouds | Kind::Shields | Kind::Burrow => {
            Path::circle(middle, w.min(h) / 2.0)
        }
    };
    let ground = if kind == Kind::Net { p.ground } else { p.wash };
    frame.fill(&outline, if done { area } else { ground.scale_alpha(seen) });
    frame.stroke(&outline, line(edge, if done { 1.0 } else { 1.2 }));
    let rod = |a: Point, b: Point| Path::line(a, b);
    match kind {
        Kind::Racks if w > 14.0 && h > 6.0 => {
            // A lamp, and the slots for the air.
            let lamp = Point::new(at.x + h.min(14.0) / 2.0 + 1.0, middle.y);
            frame.fill(&Path::circle(lamp, (h * 0.16).clamp(1.2, 2.4)), detail(0.8));
            let from = at.x + w * 0.45;
            if w > 24.0 {
                for i in 0..2_u8 {
                    let y = middle.y + (f32::from(i) - 0.5) * h * 0.32;
                    let to = Point::new(at.x + w - 5.0, y);
                    frame.stroke(&rod(Point::new(from, y), to), line(detail(0.3), 1.0));
                }
            }
        }
        Kind::Ship if w > 16.0 && h > 9.0 => {
            // The ribs of its walls.
            let ribs = (w / 7.0).floor().clamp(2.0, 9.0);
            for i in 1..ribs as u8 {
                let x = at.x + w * f32::from(i) / ribs;
                let (a, b) = (at.y + 3.0, at.y + h - 3.0);
                frame.stroke(
                    &rod(Point::new(x, a), Point::new(x, b)),
                    line(detail(0.24), 1.0),
                );
            }
        }
        Kind::Comb if w > 15.0 => {
            // The cube of a container within the pod.
            let r = w * 0.2;
            let corner = |i: u8| {
                let turn = (f32::from(i) + 0.5) * TAU / 6.0;
                middle + Vector::new(turn.cos() * r, turn.sin() * r)
            };
            let thin = soft(detail(0.6), 1.1);
            frame.stroke(&shape((0..6).map(corner)), thin);
            for i in [0, 2, 4] {
                frame.stroke(&rod(middle, corner(i)), thin);
            }
        }
        Kind::Night => {
            // The bars of a window.
            let bar = line(detail(0.35), 1.2);
            let (left, top) = (Point::new(at.x, middle.y), Point::new(middle.x, at.y));
            frame.stroke(&rod(left, left + Vector::new(w, 0.0)), bar);
            frame.stroke(&rod(top, top + Vector::new(0.0, h)), bar);
        }
        Kind::Net => frame.fill(&Path::circle(middle, w * 0.14), detail(0.8)),
        Kind::Boilers => {
            // The needle: it rests at the left, and stands high where the work is done.
            let long = w.min(h) * 0.32;
            let turn: f32 = if done { -0.9 } else { -2.5 };
            let foot = middle + Vector::new(0.0, long * 0.25);
            let tip = foot + Vector::new(turn.cos() * long, turn.sin() * long);
            frame.stroke(&rod(foot, tip), soft(detail(0.8), 1.8));
            frame.fill(&Path::circle(foot, 1.9), detail(0.8));
        }
        Kind::Jars => {
            let lid = Rectangle {
                x: at.x + 4.0,
                y: at.y + 2.0,
                width: w - 8.0,
                height: 5.0,
            };
            frame.fill(&block(lid, 1.5), detail(0.5));
            let label = Rectangle {
                x: at.x + w * 0.2,
                y: at.y + h * 0.42,
                width: w * 0.6,
                height: h * 0.32,
            };
            frame.stroke(&block(label, 1.5), line(detail(0.55), 1.0));
            let y = label.y + label.height / 2.0;
            let word = rod(
                Point::new(label.x + 3.0, y),
                Point::new(label.x + label.width * 0.7, y),
            );
            frame.stroke(&word, line(detail(0.6), 1.2));
        }
        Kind::Disks => {
            // The rim of the upper side, and a lamp at the front.
            let deep = (h * 0.2).min(5.0);
            let rim = Path::new(|p| {
                p.move_to(Point::new(at.x, at.y + deep));
                p.bezier_curve_to(
                    Point::new(at.x + w * 0.12, at.y + deep * 2.3),
                    Point::new(at.x + w * 0.88, at.y + deep * 2.3),
                    Point::new(at.x + w, at.y + deep),
                );
            });
            frame.stroke(&rim, line(detail(0.6), 1.1));
            let lamp = Point::new(at.x + w * 0.84, at.y + h * 0.66);
            frame.fill(&Path::circle(lamp, 1.7), detail(0.85));
        }
        Kind::Trees => {
            // A commit hangs like a fruit on its stalk, with a leaf.
            let r = w.min(h) / 2.0 - 4.0;
            let top = Point::new(middle.x, middle.y - r);
            let stalk = Path::new(|p| {
                p.move_to(top + Vector::new(0.0, r * 0.3));
                p.quadratic_curve_to(top, top + Vector::new(r * 0.25, -3.5));
            });
            frame.stroke(&stalk, line(detail(0.8), 1.5));
            let leaf = Path::new(|p| {
                p.move_to(top + Vector::new(0.0, r * 0.12));
                p.quadratic_curve_to(
                    top + Vector::new(r * 0.55, -r * 0.35),
                    top + Vector::new(r * 0.75, r * 0.2),
                );
                p.quadratic_curve_to(
                    top + Vector::new(r * 0.3, r * 0.35),
                    top + Vector::new(0.0, r * 0.12),
                );
            });
            frame.fill(&leaf, detail(0.45));
            let shine = Path::new(|p| {
                p.move_to(middle + Vector::new(-r * 0.58, r * 0.1));
                p.quadratic_curve_to(
                    middle + Vector::new(-r * 0.5, r * 0.55),
                    middle + Vector::new(-r * 0.08, r * 0.62),
                );
            });
            frame.stroke(&shine, line(detail(0.4), 1.2));
        }
        Kind::Cards => {
            // A fan on the card, and below the contacts that go into the slot.
            let r = ((h - 5.0) * 0.32).max(3.0);
            let hub = Point::new(at.x + w * 0.38, at.y + (h - 5.0) / 2.0);
            frame.stroke(&Path::circle(hub, r), line(detail(0.7), 1.3));
            for i in 0..3_u8 {
                let turn = f32::from(i) / 3.0 * TAU + 0.4;
                let (tip, bend) = (turn + 0.9, turn + 0.3);
                let blade = Path::new(|p| {
                    p.move_to(hub);
                    p.quadratic_curve_to(
                        hub + Vector::new(bend.cos() * r * 0.75, bend.sin() * r * 0.75),
                        hub + Vector::new(tip.cos() * r * 0.8, tip.sin() * r * 0.8),
                    );
                });
                frame.stroke(&blade, line(detail(0.6), 1.2));
            }
            for i in 0..3_u8 {
                let y = at.y + (h - 5.0) * (0.3 + 0.2 * f32::from(i));
                let x = at.x + w * 0.72;
                let chip = rod(Point::new(x, y), Point::new(x + w * 0.16, y));
                frame.stroke(&chip, line(detail(0.45), 1.3));
            }
            for i in 0..6_u8 {
                let x = at.x + w * (0.16 + 0.09 * f32::from(i));
                let pin = rod(Point::new(x, at.y + h - 4.5), Point::new(x, at.y + h - 1.0));
                frame.stroke(&pin, line(edge.scale_alpha(0.8), 1.4));
            }
        }
        Kind::Dials => {
            // The scale from the left over the top to the right, and a needle that differs.
            let r = w.min(h) / 2.0 - 1.5;
            let to = |part: f32, far: f32| {
                let turn = (0.4 + 0.7 * part) * TAU;
                middle + Vector::new(turn.cos() * r * far, turn.sin() * r * far)
            };
            for i in 0..=4_u8 {
                let part = f32::from(i) / 4.0;
                frame.stroke(&rod(to(part, 0.66), to(part, 0.84)), line(detail(0.6), 1.2));
            }
            let shown = 0.15 + ((at.x * 0.37 + at.y * 0.73) % 1.0).abs() * 0.7;
            frame.stroke(&rod(middle, to(shown, 0.56)), line(detail(0.9), 1.6));
            frame.fill(&Path::circle(middle, (r * 0.1).max(1.5)), detail(0.9));
        }
        Kind::Plans => {
            // The door of the room and how it swings, and a wall within.
            let r = (w.min(h) * 0.34).max(3.0);
            let hinge = Point::new(at.x + w * 0.2, at.y + h);
            let open = hinge - Vector::new(0.0, r);
            frame.stroke(&rod(hinge, open), line(detail(0.75), 1.6));
            let swing = Path::new(|p| {
                p.move_to(open);
                p.quadratic_curve_to(
                    Point::new(hinge.x + r * 0.85, hinge.y - r * 0.85),
                    hinge + Vector::new(r, 0.0),
                );
            });
            frame.stroke(&swing, line(detail(0.45), 1.0));
            let wall = Point::new(at.x + w * 0.64, at.y);
            frame.stroke(
                &rod(wall, wall + Vector::new(0.0, h * 0.42)),
                line(detail(0.5), 1.4),
            );
        }
        Kind::Belt => {
            // The tape round the parcel, and its label.
            let top = Point::new(middle.x, at.y + 1.0);
            let tape = rod(top, top + Vector::new(0.0, h * 0.34));
            frame.stroke(&tape, line(detail(0.4), (w * 0.14).clamp(2.0, 5.0)));
            for (y, long) in [(0.62, 0.42), (0.78, 0.28)] {
                let from = Point::new(at.x + w * 0.18, at.y + h * y);
                let one = rod(from, from + Vector::new(w * long, 0.0));
                frame.stroke(&one, soft(detail(0.5), 1.6));
            }
        }
        Kind::Folders => {
            // Lines of writing, and a tick under what has been checked.
            let left = at.x + w * 0.2;
            for (y, long) in [(0.2, 0.6), (0.36, 0.44), (0.52, 0.52)] {
                let from = Point::new(left, at.y + h * y);
                let one = rod(from, from + Vector::new(w * long, 0.0));
                frame.stroke(&one, soft(detail(0.45), 1.4));
            }
            if done {
                let tick = Path::new(|p| {
                    p.move_to(Point::new(middle.x - w * 0.02, at.y + h * 0.76));
                    p.line_to(Point::new(middle.x + w * 0.1, at.y + h * 0.86));
                    p.line_to(Point::new(middle.x + w * 0.32, at.y + h * 0.64));
                });
                frame.stroke(&tick, soft(detail(0.95), 2.0));
            }
        }
        Kind::Chests => {
            // The handle of a drawer.
            let half = (w * 0.13).clamp(3.0, 9.0);
            let y = middle.y - h * 0.06;
            let grip = rod(
                Point::new(middle.x - half, y),
                Point::new(middle.x + half, y),
            );
            frame.stroke(&grip, soft(detail(0.7), 2.4));
        }
        _ => {}
    }
}

impl<Message> Scene<Message> {
    fn ready(&self, state: &State, size: Size) {
        let counts = || self.tracks.iter().map(|t| t.stops.len());
        let mut kept = state.zones.borrow_mut();
        let known = kept.as_ref().is_some_and(|(name, of, at, _)| {
            *name == self.name && *at == size && of.iter().copied().eq(counts())
        });
        if !known {
            let counts: Vec<usize> = counts().collect();
            let zones = zones(Kind::of(&self.name), &counts, size);
            *kept = Some((self.name.clone(), counts, size, zones));
        }
    }

    fn near(&self, state: &State, size: Size, at: Point) -> Option<Over> {
        self.ready(state, size);
        let kept = state.zones.borrow();
        let zones = &kept.as_ref()?.3;
        for (i, zone) in zones.iter().enumerate() {
            // Of a topic that is shown alone only its own pieces can be pressed.
            if self.chosen.is_none_or(|c| c == i) {
                let hit = |p: &Rectangle| p.expand(GAP / 2.0 + 0.5).contains(at);
                if let Some(nth) = zone.pieces.iter().position(hit) {
                    return Some(Over::Stop(i, nth));
                }
            }
        }
        let zone = |z: &Zone| z.body.contains(at) || z.head.distance(at) < SIGN + 5.0;
        zones.iter().position(zone).map(Over::Track)
    }

    fn paint(&self, i: usize, drawn: &Drawn) -> Paint {
        let track = &self.tracks[i];
        let off = drawn.alone.is_some_and(|alone| alone != i);
        let pale = if off { 0.78 * drawn.dim } else { 0.0 };
        let tone = |c: Color| mix(c, self.ground, pale);
        Paint {
            edge: tone(track.color),
            area: tone(track.area),
            wash: mix(self.ground, track.color, 0.12 * (1.0 - pale)),
            ground: self.ground,
            ink: self.on_line,
        }
    }

    /// What stands behind and around the pieces, and holds the topics together.
    fn behind(&self, frame: &mut Frame, kind: Kind, zones: &[Zone], drawn: &Drawn) {
        let seen = (drawn.share * 2.5).min(1.0);
        let faint = |t: f32| mix(self.ground, self.ink, t).scale_alpha(seen);
        let (Some(first), Some(last)) = (zones.first(), zones.last()) else {
            return;
        };
        match kind {
            Kind::Racks => {
                // One cable feeds all racks.
                let y = 7.0;
                let from = Point::new(first.body.center_x(), y);
                let to = Point::new(last.body.center_x(), y);
                frame.stroke(&Path::line(from, to), soft(faint(0.28), 2.0));
            }
            Kind::Ship => {
                let deck = first.body.y + first.body.height + 2.0;
                let (left, right) = (first.body.x, last.body.x + last.body.width);
                let side = left.min(frame.width() - right) - 6.0;
                let keel = frame.height() - 12.0;
                let hull = shape([
                    Point::new(left - side * 0.86, deck),
                    Point::new(right + side * 0.92, deck),
                    Point::new(right + side * 0.45, keel),
                    Point::new(left - side * 0.62, keel),
                ]);
                frame.fill(&hull, faint(0.16));
                // The bridge at the stern, with its windows and a funnel.
                let wide = side * 0.5;
                let high = (deck - 12.0).min(wide * 1.5).min(74.0);
                let house = Rectangle {
                    x: left - side * 0.76,
                    y: deck - high,
                    width: wide,
                    height: high,
                };
                frame.fill(&block(house, 2.0), faint(0.16));
                let glass = Rectangle {
                    x: house.x + wide * 0.16,
                    y: house.y + high * 0.16,
                    width: wide * 0.68,
                    height: high * 0.14,
                };
                frame.fill(&block(glass, 1.0), faint(0.42));
                for i in 0..3_u8 {
                    let at = Point::new(
                        house.x + wide * (0.26 + 0.24 * f32::from(i)),
                        house.y + high * 0.62,
                    );
                    frame.fill(&Path::circle(at, (wide * 0.06).min(2.6)), faint(0.42));
                }
                // The mast at the bow, and the water.
                let mast = Point::new(right + side * 0.62, deck);
                let top = Point::new(mast.x, deck - high * 0.7);
                frame.stroke(&Path::line(mast, top), soft(faint(0.3), 2.0));
                let wave = Path::new(|p| {
                    let step = 22.0;
                    let mut x = 0.0;
                    p.move_to(Point::new(x, keel + 5.0));
                    while x < frame.width() {
                        p.quadratic_curve_to(
                            Point::new(x + step / 4.0, keel + 0.5),
                            Point::new(x + step / 2.0, keel + 5.0),
                        );
                        p.quadratic_curve_to(
                            Point::new(x + step * 0.75, keel + 9.5),
                            Point::new(x + step, keel + 5.0),
                        );
                        x += step;
                    }
                });
                let sea = self.tracks.first().map_or(self.ink, |t| t.color);
                let sea = mix(sea, self.ground, 0.35).scale_alpha(seen);
                frame.stroke(&wave, soft(sea, 1.8));
            }
            Kind::Net => {
                // From switch to switch.
                for pair in zones.windows(2) {
                    let way = Path::line(pair[0].head, pair[1].head);
                    frame.stroke(&way, soft(faint(0.3), 3.0));
                }
            }
            Kind::Towers => {
                // The wall between the towers.
                for pair in zones.windows(2) {
                    let (a, b) = (pair[0].body, pair[1].body);
                    let high = a.height * 0.42;
                    let from = a.x + a.width;
                    let wall = Rectangle {
                        x: from,
                        y: a.y + a.height - high,
                        width: b.x - from,
                        height: high,
                    };
                    frame.fill(&Path::rectangle(wall.position(), wall.size()), faint(0.09));
                    battlements(frame, wall, 6.0, faint(0.09));
                }
            }
            Kind::Burrow => {
                // The grass, and a way from room to room.
                let grass = Path::line(Point::new(0.0, 36.0), Point::new(frame.width(), 36.0));
                frame.stroke(&grass, soft(faint(0.28), 2.0));
                for pair in zones.windows(2) {
                    let (a, b) = (pair[0].body, pair[1].body);
                    let y = a.y + a.height * 0.6;
                    let way = Path::line(Point::new(a.x + a.width, y), Point::new(b.x, y));
                    frame.stroke(&way, line(faint(0.09), 12.0));
                }
            }
            Kind::Night => {
                // The street, the moon and a few stars.
                let y = first.body.y + first.body.height;
                let street = Path::line(Point::new(0.0, y), Point::new(frame.width(), y));
                frame.stroke(&street, soft(faint(0.28), 2.0));
                let moon = Point::new(frame.width() - 34.0, 24.0);
                frame.fill(&Path::circle(moon, 12.0), faint(0.24));
                let bite = Path::circle(moon + Vector::new(5.0, -4.0), 10.5);
                frame.fill(&bite, self.ground.scale_alpha(seen));
                for [x, y] in [
                    [0.06, 20.0],
                    [0.2, 9.0],
                    [0.37, 24.0],
                    [0.58, 11.0],
                    [0.8, 19.0],
                ] {
                    let star = Point::new(frame.width() * x, y);
                    frame.fill(&Path::circle(star, 1.6), faint(0.3));
                }
            }
            Kind::Boilers => {
                // The floor, and the pipe with a wheel to shut it.
                let y = first.body.y + first.body.height + 7.0;
                let (left, right) = (first.body.x - 30.0, last.body.x + last.body.width + 30.0);
                let floor = Path::line(Point::new(left, y), Point::new(right, y));
                frame.stroke(&floor, soft(faint(0.28), 2.0));
                let high = first.body.y - 24.0;
                let ends = (first.body.center_x(), last.body.center_x() + 46.0);
                let pipe = Path::line(Point::new(ends.0, high), Point::new(ends.1, high));
                frame.stroke(&pipe, soft(faint(0.2), 6.0));
                let wheel = Point::new(ends.1, high);
                frame.fill(&Path::circle(wheel, 9.0), self.ground.scale_alpha(seen));
                frame.stroke(&Path::circle(wheel, 9.0), line(faint(0.36), 2.5));
                for turn in [0.0, TAU / 4.0] {
                    let arm = Vector::new(turn.cos() * 9.0, turn.sin() * 9.0);
                    let spoke = Path::line(wheel - arm, wheel + arm);
                    frame.stroke(&spoke, line(faint(0.36), 1.6));
                }
            }
            Kind::Disks => {
                // The table they stand on, and the cable from one to the next.
                let y = first.body.y + first.body.height + 5.0;
                let left = (first.body.x - 16.0).max(2.0);
                let right = (last.body.x + last.body.width + 16.0).min(frame.width() - 2.0);
                let table = Path::line(Point::new(left, y), Point::new(right, y));
                frame.stroke(&table, line(faint(0.4), 1.8));
                for pair in zones.windows(2) {
                    let from = pair[0].body.x + pair[0].body.width;
                    let to = pair[1].body.x;
                    let cable = Path::new(|p| {
                        p.move_to(Point::new(from, y - 14.0));
                        p.bezier_curve_to(
                            Point::new(from + (to - from) * 0.4, y - 1.0),
                            Point::new(from + (to - from) * 0.6, y - 1.0),
                            Point::new(to, y - 14.0),
                        );
                    });
                    frame.stroke(&cable, line(faint(0.3), 1.2));
                }
            }
            Kind::Trees => {
                // One ground for all of them, and the roots join below it.
                let left = (first.body.x - 14.0).max(2.0);
                let right = (last.body.x + last.body.width + 14.0).min(frame.width() - 2.0);
                let y = first.body.y + first.body.height + 18.0;
                let ground = Path::line(Point::new(left, y), Point::new(right, y));
                frame.stroke(&ground, line(faint(0.4), 1.8));
                let tufts = ((right - left) / 38.0).floor().clamp(3.0, 80.0) as u8;
                for i in 1..tufts {
                    let x = left + 38.0 * f32::from(i) + f32::from(i % 3) * 6.0;
                    for lean in [-3.0, 0.5, 4.0] {
                        let blade = Path::line(Point::new(x, y), Point::new(x + lean, y - 5.0));
                        frame.stroke(&blade, line(faint(0.3), 1.1));
                    }
                }
            }
            Kind::Cards => {
                // Those who wait for a card: a row on its way to the hatch at the right.
                let left = (first.body.x - 14.0).max(2.0);
                let right = (last.body.x + last.body.width + 14.0).min(frame.width() - 2.0);
                let y = first.body.y - 24.0;
                let rope = Path::line(Point::new(left, y + 9.0), Point::new(right, y + 9.0));
                frame.stroke(&rope, line(faint(0.28), 1.4));
                let all = ((right - left) / 24.0).floor().clamp(4.0, 120.0) as u8;
                for i in 0..all {
                    // Where somebody has just been let in, a gap is left.
                    if i % 9 == 7 || i + 2 > all {
                        continue;
                    }
                    let x = left + 12.0 + 24.0 * f32::from(i);
                    let tone = if i % 5 == 2 { 0.5 } else { 0.32 };
                    frame.fill(&Path::circle(Point::new(x, y - 7.0), 3.4), faint(tone));
                    let body = Rectangle::new(Point::new(x - 4.5, y - 2.0), Size::new(9.0, 9.0));
                    frame.fill(&block(body, 3.5), faint(tone));
                }
                let hatch =
                    Rectangle::new(Point::new(right - 16.0, y - 14.0), Size::new(16.0, 23.0));
                frame.stroke(&block(hatch, 2.0), line(faint(0.45), 1.5));
            }
            Kind::Dials => {
                // The strip of paper and the pen's line: quiet, a sharp rise, quiet again.
                let left = (first.body.x - 14.0).max(2.0);
                let right = (last.body.x + last.body.width + 14.0).min(frame.width() - 2.0);
                let y = first.body.y - 46.0;
                let strip = Rectangle::new(Point::new(left, y), Size::new(right - left, 30.0));
                frame.fill(&block(strip, 2.0), faint(0.06));
                frame.stroke(&block(strip, 2.0), line(faint(0.24), 1.4));
                let steps = ((right - left) / 7.0).floor().clamp(8.0, 250.0) as u8;
                let pen = Path::new(|p| {
                    for i in 0..=steps {
                        let part = f32::from(i) / f32::from(steps);
                        let calm = (part * 61.0).sin() * 2.2 + (part * 23.0).sin() * 1.8;
                        let peak =
                            |at: f32, high: f32| high * (-((part - at) * 46.0).powi(2)).exp();
                        let up = calm + peak(0.31, 15.0) + peak(0.74, 11.0);
                        let x = left + 6.0 + (right - left - 12.0) * part;
                        let to = Point::new(x, y + 22.0 - up);
                        if i == 0 { p.move_to(to) } else { p.line_to(to) }
                    }
                });
                frame.stroke(&pen, line(faint(0.5), 1.6));
            }
            Kind::Plans => {
                // The ruler lies above the plans.
                let left = (first.body.x - 14.0).max(2.0);
                let right = (last.body.x + last.body.width + 14.0).min(frame.width() - 2.0);
                let y = first.body.y - 42.0;
                let ruler = Rectangle::new(Point::new(left, y), Size::new(right - left, 18.0));
                frame.fill(&block(ruler, 2.0), faint(0.08));
                frame.stroke(&block(ruler, 2.0), line(faint(0.28), 1.6));
                let marks = ((right - left) / 12.0).floor().clamp(4.0, 250.0) as u8;
                for i in 1..marks {
                    let x = left + (right - left) * f32::from(i) / f32::from(marks);
                    let long = if i % 5 == 0 { 9.0 } else { 5.0 };
                    let from = Point::new(x, y + 18.0);
                    let mark = Path::line(from, from - Vector::new(0.0, long));
                    frame.stroke(&mark, line(faint(0.3), 1.2));
                }
            }
            Kind::Belt => {
                // The belt runs over its rollers.
                let y = first.body.y + first.body.height;
                let left = (first.body.x - 26.0).max(2.0);
                let right = (last.body.x + last.body.width + 26.0).min(frame.width() - 2.0);
                let belt = Rectangle::new(Point::new(left, y), Size::new(right - left, 13.0));
                frame.fill(&block(belt, 6.5), faint(0.09));
                frame.stroke(&block(belt, 6.5), line(faint(0.3), 1.6));
                let many = ((right - left - 18.0) / 26.0).floor().clamp(3.0, 60.0);
                for i in 0..=many as u8 {
                    let x = left + 9.0 + (right - left - 18.0) * f32::from(i) / many;
                    frame.fill(&Path::circle(Point::new(x, y + 6.5), 2.6), faint(0.3));
                }
            }
            Kind::Folders => {
                // The desk, and the glass that lies on it.
                let y = first.body.y + first.body.height + 6.0;
                let (left, right) = (first.body.x - 30.0, last.body.x + last.body.width + 60.0);
                let top = Path::line(Point::new(left, y), Point::new(right, y));
                frame.stroke(&top, soft(faint(0.28), 4.0));
                let glass = Point::new(last.body.x + last.body.width + 28.0, y - 34.0);
                frame.stroke(&Path::circle(glass, 11.0), line(faint(0.34), 3.0));
                let from = glass + Vector::new(8.0, 8.0);
                frame.stroke(
                    &Path::line(from, from + Vector::new(12.0, 14.0)),
                    soft(faint(0.34), 5.0),
                );
            }
            Kind::Chests => {
                // The bench they stand on.
                let y = first.body.y + first.body.height + 6.0;
                let (left, right) = (first.body.x - 30.0, last.body.x + last.body.width + 30.0);
                let top = Path::line(Point::new(left, y), Point::new(right, y));
                frame.stroke(&top, soft(faint(0.28), 4.0));
            }
            _ => {}
        }
        for (i, zone) in zones.iter().enumerate() {
            let p = self.paint(i, drawn);
            let (wash, edge) = (p.wash.scale_alpha(seen), p.edge.scale_alpha(seen));
            let b = zone.body;
            let whole = self.tracks[i].stops.iter().all(|s| s.done);
            match kind {
                Kind::Racks => {
                    let plug = Point::new(b.center_x(), 7.0);
                    let top = Point::new(b.center_x(), b.y);
                    frame.stroke(&Path::line(plug, top), soft(faint(0.28), 2.0));
                    frame.fill(
                        &Path::circle(plug, 3.5),
                        if whole { edge } else { faint(0.28) },
                    );
                    for x in [b.x + 5.0, b.x + b.width - 9.0] {
                        let foot = Point::new(x, b.y + b.height - 1.0);
                        frame.fill(&Path::rectangle(foot, Size::new(4.0, 4.0)), edge);
                    }
                    frame.fill(&block(b, 4.0), wash);
                    frame.stroke(&block(b, 4.0), line(edge, 1.4));
                }
                Kind::Towers => {
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                    battlements(frame, b, 9.0, wash);
                    if whole {
                        // The flag is up.
                        let foot = Point::new(b.center_x(), b.y - 8.0);
                        let top = foot - Vector::new(0.0, 13.0);
                        frame.stroke(&Path::line(foot, top), soft(edge, 1.6));
                        let cloth = [
                            top,
                            top + Vector::new(13.0, 4.0),
                            top + Vector::new(0.0, 8.0),
                        ];
                        frame.fill(&shape(cloth), edge);
                    }
                }
                Kind::Net => {
                    for (host, stop) in zone.pieces.iter().zip(&self.tracks[i].stops) {
                        let (tone, wide) = if stop.done {
                            (edge, 2.4)
                        } else {
                            (edge.scale_alpha(0.45), 1.2)
                        };
                        frame.stroke(&Path::line(zone.head, host.center()), soft(tone, wide));
                    }
                }
                Kind::Clouds => {
                    let w = b.width;
                    for [x, y, r] in PUFFS {
                        let at = b.position() + Vector::new(x * w, y * w);
                        frame.fill(&Path::circle(at, r * w), wash);
                    }
                    let low = Rectangle {
                        x: b.x + w * 0.02,
                        y: b.y + w * 0.33,
                        width: w * 0.96,
                        height: b.height - w * 0.33,
                    };
                    frame.fill(&block(low, w * 0.11), wash);
                }
                Kind::Shields => {
                    let side = |i: u8| {
                        let v = f32::from(i) / 24.0;
                        (waist(v) * b.width, b.y + v * b.height)
                    };
                    let middle = b.center_x();
                    let right = (0..=24).map(|i| {
                        let (x, y) = side(i);
                        Point::new(middle + x, y)
                    });
                    let left = (0..24).rev().map(|i| {
                        let (x, y) = side(i);
                        Point::new(middle - x, y)
                    });
                    let outline = shape(right.chain(left));
                    frame.fill(&outline, wash);
                    frame.stroke(&outline, soft(edge, if whole { 2.6 } else { 1.4 }));
                }
                Kind::Burrow => {
                    let round = (b.height * 0.32).min(24.0);
                    let hole = Point::new(b.center_x(), 36.0);
                    let room = Point::new(b.center_x(), b.y + 4.0);
                    let tunnel = |wide| line(p.wash.scale_alpha(seen), wide);
                    frame.stroke(&Path::line(hole, room), tunnel(20.0));
                    frame.fill(&block(b, round), wash);
                    // Who has done everything here looks out of the hole.
                    gopher(
                        frame,
                        hole,
                        edge,
                        self.ground,
                        if whole { 1.0 } else { 0.0 },
                    );
                }
                Kind::Night => {
                    let eaves = b.y - 1.0;
                    let roof = [
                        Point::new(b.x - 5.0, eaves),
                        Point::new(b.center_x(), eaves - 18.0),
                        Point::new(b.x + b.width + 5.0, eaves),
                    ];
                    frame.fill(
                        &shape(roof),
                        edge.scale_alpha(if whole { 0.9 } else { 0.4 }),
                    );
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                }
                Kind::Boilers => {
                    // Round shoulders, a neck up to the pipe, and two feet.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    let neck = Rectangle::new(
                        Point::new(b.center_x() - 5.0, b.y - 24.0),
                        Size::new(10.0, 24.0),
                    );
                    frame.fill(&Path::rectangle(neck.position(), neck.size()), tone);
                    let collar = Point::new(b.center_x() - 11.0, b.y - 5.0);
                    frame.fill(&Path::rectangle(collar, Size::new(22.0, 5.0)), tone);
                    for foot in [b.x + 14.0, b.x + b.width - 22.0] {
                        let at = Point::new(foot, b.y + b.height);
                        frame.fill(&Path::rectangle(at, Size::new(8.0, 6.0)), tone);
                    }
                    frame.fill(&block(b, 14.0), wash);
                    frame.stroke(&block(b, 14.0), line(tone, 1.4));
                }
                Kind::Jars => {
                    // A cupboard on short legs, with a board under each row of jars.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    frame.fill(&block(b, 5.0), wash);
                    frame.stroke(&block(b, 5.0), line(tone, 1.2));
                    let mut row = f32::NAN;
                    for piece in &zone.pieces {
                        let y = piece.y + piece.height + 1.5;
                        if (y - row).abs() > 1.0 || row.is_nan() {
                            row = y;
                            let board =
                                Path::line(Point::new(b.x, y), Point::new(b.x + b.width, y));
                            frame.stroke(&board, line(tone, 1.4));
                        }
                    }
                    for x in [b.x + 10.0, b.x + b.width - 10.0] {
                        let foot = b.y + b.height;
                        let leg = Path::line(Point::new(x, foot), Point::new(x, foot + 6.0));
                        frame.stroke(&leg, line(tone, 2.4));
                    }
                }
                Kind::Trees => {
                    // The crown, and the trunk down to the ground.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    let foot = b.y + b.height + 18.0;
                    let x = b.x + b.width / 2.0;
                    let trunk = Path::new(|p| {
                        p.move_to(Point::new(x - 5.0, b.y + b.height - 1.0));
                        p.quadratic_curve_to(
                            Point::new(x - 4.0, foot - 5.0),
                            Point::new(x - 11.0, foot),
                        );
                        p.line_to(Point::new(x + 11.0, foot));
                        p.quadratic_curve_to(
                            Point::new(x + 4.0, foot - 5.0),
                            Point::new(x + 5.0, b.y + b.height - 1.0),
                        );
                    });
                    frame.fill(&trunk, wash);
                    frame.stroke(&trunk, line(tone, 1.2));
                    frame.fill(&block(b, 26.0), wash);
                    frame.stroke(&block(b, 26.0), line(tone, 1.2));
                }
                Kind::Cards => {
                    // The board that carries them, with a lamp for the power.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    frame.fill(&block(b, 3.0), wash);
                    frame.stroke(&block(b, 3.0), line(tone, 1.2));
                    let lamp = Point::new(b.x + b.width - 7.0, b.y + b.height - 6.5);
                    frame.fill(&Path::circle(lamp, 2.2), tone);
                }
                Kind::Dials => {
                    // A plate held by four screws.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    frame.fill(&block(b, 4.0), wash);
                    frame.stroke(&block(b, 4.0), line(tone, 1.2));
                    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        let screw = Point::new(
                            b.x + 6.0 + (b.width - 12.0) * x,
                            b.y + 6.0 + (b.height - 12.0) * y,
                        );
                        frame.fill(&Path::circle(screw, 1.6), tone);
                    }
                }
                Kind::Plans => {
                    // The sheet comes off a roll; a stamp says that all of it has been built.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                    frame.stroke(&Path::rectangle(b.position(), b.size()), line(tone, 1.2));
                    let roll = Rectangle::new(
                        Point::new(b.x - 5.0, b.y - 10.0),
                        Size::new(b.width + 10.0, 10.0),
                    );
                    frame.fill(&block(roll, 5.0), self.ground.scale_alpha(seen));
                    frame.fill(&block(roll, 5.0), tone);
                }
                Kind::Belt => {
                    // A lamp on its post: it shines once everything here has gone through.
                    let tone = edge.scale_alpha(if whole { 0.9 } else { 0.4 });
                    let lamp = Point::new(b.center_x(), b.y - 25.0);
                    let post = Path::line(lamp, Point::new(lamp.x, b.y));
                    frame.stroke(&post, line(tone, 3.0));
                    let hood = Rectangle::new(
                        Point::new(lamp.x - 19.0, lamp.y - 9.0),
                        Size::new(38.0, 18.0),
                    );
                    frame.fill(&block(hood, 9.0), self.ground.scale_alpha(seen));
                    frame.stroke(&block(hood, 9.0), line(tone, 2.0));
                    for (x, lit) in [(-8.5, !whole), (8.5, whole)] {
                        let light = Path::circle(lamp + Vector::new(x, 0.0), 4.2);
                        frame.fill(&light, edge.scale_alpha(if lit { 0.85 } else { 0.18 }));
                    }
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                    frame.stroke(&Path::rectangle(b.position(), b.size()), line(tone, 1.2));
                }
                Kind::Folders => {
                    // The flap that sticks out at the top.
                    let wide = (b.width * 0.42).clamp(24.0, 70.0);
                    let flap = [
                        Point::new(b.x, b.y + 1.0),
                        Point::new(b.x, b.y - 9.0),
                        Point::new(b.x + wide - 8.0, b.y - 9.0),
                        Point::new(b.x + wide, b.y + 1.0),
                    ];
                    frame.fill(
                        &shape(flap),
                        edge.scale_alpha(if whole { 0.9 } else { 0.4 }),
                    );
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                }
                Kind::Chests => {
                    // The lid with its handle; whoever has emptied the chest sees it shine.
                    let half = (b.width * 0.16).clamp(10.0, 26.0);
                    let (x, y) = (b.center_x(), b.y - 7.0);
                    let handle = Path::new(|p| {
                        p.move_to(Point::new(x - half, y));
                        p.line_to(Point::new(x - half, y - 9.0));
                        p.line_to(Point::new(x + half, y - 9.0));
                        p.line_to(Point::new(x + half, y));
                    });
                    frame.stroke(&handle, soft(edge, 3.0));
                    let lid =
                        Path::rectangle(Point::new(b.x - 3.0, y), Size::new(b.width + 6.0, 7.0));
                    frame.fill(&lid, edge.scale_alpha(if whole { 0.9 } else { 0.4 }));
                    frame.fill(&Path::rectangle(b.position(), b.size()), wash);
                    for foot in [b.x + 6.0, b.x + b.width - 12.0] {
                        let at = Point::new(foot, b.y + b.height);
                        frame.fill(&Path::rectangle(at, Size::new(6.0, 4.0)), edge);
                    }
                }
                Kind::Comb | Kind::Ship | Kind::Disks => {}
            }
        }
    }

    fn picture(&self, frame: &mut Frame, zones: &[Zone], drawn: &Drawn) {
        let kind = Kind::of(&self.name);
        self.behind(frame, kind, zones, drawn);
        for (i, (track, zone)) in self.tracks.iter().zip(zones).enumerate() {
            let p = self.paint(i, drawn);
            let many = zone.pieces.len().max(1) as f32;
            for (nth, (stop, at)) in track.stops.iter().zip(&zone.pieces).enumerate() {
                // One after the other, and the topics together.
                let late = nth as f32 / many * 0.6;
                let t = ease(((drawn.share - late) / 0.4).clamp(0.0, 1.0));
                if t <= 0.0 {
                    continue;
                }
                let at = if kind == Kind::Ship {
                    // The crane lets them down.
                    *at - Vector::new(0.0, 46.0 * (1.0 - t))
                } else {
                    let size = 0.4 + 0.6 * t;
                    around(at.center(), at.width * size, at.height * size)
                };
                piece(frame, kind, at, p, stop.done, t);
            }
            let seen = (drawn.share * 2.5).min(1.0);
            frame.fill(&Path::circle(zone.head, SIGN), p.area.scale_alpha(seen));
            if kind == Kind::Net {
                frame.stroke(&Path::circle(zone.head, SIGN), line(p.edge, 1.4));
            }
            frame.fill_text(Text {
                font: theme::STRONG,
                ..words(
                    (i + 1).to_string(),
                    zone.head,
                    13.0,
                    self.on_line.scale_alpha(seen),
                )
            });
        }
    }

    /// The name of a piece, above it or below, but always on the picture.
    fn label(&self, frame: &mut Frame, name: &str, over: Rectangle, t: f32) {
        const TALL: f32 = 28.0;
        let size = 14.0;
        let measured = <Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(
            iced::advanced::Text {
                content: name,
                bounds: Size::INFINITE,
                size: size.into(),
                line_height: iced::widget::text::LineHeight::default(),
                font: theme::STRONG,
                align_x: iced::advanced::text::Alignment::Left,
                align_y: iced::alignment::Vertical::Top,
                shaping: iced::widget::text::Shaping::Advanced,
                wrapping: iced::widget::text::Wrapping::None,
            },
        );
        let at = over.center();
        let field = Size::new(measured.min_bounds().width + 20.0, TALL);
        let right = (frame.width() - field.width).max(0.0);
        let x = (at.x - field.width / 2.0).clamp(0.0, right);
        let above = over.y - TALL - 7.0;
        let (y, way) = if above >= 0.0 {
            (above, 1.0)
        } else {
            (over.y + over.height + 7.0, -1.0)
        };
        let corner = Point::new(x, y + 4.0 * (1.0 - t) * way);
        let back = Path::rounded_rectangle(corner, field, theme::RADIUS.into());
        frame.fill(&back, self.ink.scale_alpha(t));
        let middle = corner + Vector::new(field.width / 2.0, TALL / 2.0);
        frame.fill_text(Text {
            font: theme::STRONG,
            ..words(name.to_owned(), middle, size, self.ground.scale_alpha(t))
        });
    }
}

/// The head of a gopher over a hole. `out` says how far it dares: with 0 only its ears are seen.
fn gopher(frame: &mut Frame, hole: Point, tone: Color, ground: Color, out: f32) {
    let top = hole.y - 7.0 - 15.0 * out;
    for side in [-1.0, 1.0] {
        frame.fill(
            &Path::circle(Point::new(hole.x + side * 9.0, top + 3.0), 4.0),
            tone,
        );
    }
    let head = Rectangle::new(
        Point::new(hole.x - 11.0, top),
        Size::new(22.0, hole.y - top),
    );
    frame.fill(
        &Path::rounded_rectangle(
            head.position(),
            head.size(),
            iced::border::top(11.0_f32.min(head.height)),
        ),
        tone,
    );
    if out > 0.5 {
        for side in [-1.0, 1.0] {
            let eye = Point::new(hole.x + side * 4.6, top + 8.0);
            frame.fill(&Path::circle(eye, 3.5), ground);
            frame.fill(&Path::circle(eye + Vector::new(0.8, 0.4), 1.5), tone);
        }
        let teeth = Rectangle::new(Point::new(hole.x - 1.8, top + 14.0), Size::new(3.6, 4.0));
        frame.fill(&block(teeth, 1.0), ground);
    }
}

/// The teeth on top of a wall.
fn battlements(frame: &mut Frame, wall: Rectangle, high: f32, tone: Color) {
    let teeth = (wall.width / 13.0).floor().max(1.0);
    let step = wall.width / (teeth * 2.0 + 1.0);
    for i in 0..=teeth as u16 {
        let at = Point::new(wall.x + step * 2.0 * f32::from(i), wall.y - high);
        frame.fill(&Path::rectangle(at, Size::new(step, high)), tone);
    }
}

fn words(content: String, position: Point, size: f32, color: Color) -> Text {
    Text {
        content,
        position,
        color,
        size: size.into(),
        font: theme::TEXT,
        align_x: iced::advanced::text::Alignment::Center,
        align_y: iced::alignment::Vertical::Center,
        ..Text::default()
    }
}

impl<Message: Clone> canvas::Program<Message> for Scene<Message> {
    type State = State;

    fn update(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Some(at) = frame(event) {
            let known = |(name, _): &(String, Instant)| *name == self.name;
            if !state.begun.as_ref().is_some_and(known) {
                state.begun = Some((self.name.clone(), at));
                state.over = None;
                state.alone = None;
                state.dim = Glide::default();
            }
            let since = state.begun.as_ref().map_or(at, |(_, since)| *since);
            let t = at.saturating_duration_since(since).as_secs_f32() / DRAWING.as_secs_f32();
            state.share = (t < 1.0 && !still()).then(|| ease(t));
            state.alone = self.chosen.or(state.alone);
            let dims = state
                .dim
                .step(f32::from(u8::from(self.chosen.is_some())), at, QUICK);
            let swells = state
                .swell
                .step(f32::from(u8::from(state.over.is_some())), at, QUICK);
            let moves = state.share.is_some() || dims || swells;
            return moves.then(canvas::Action::request_redraw);
        }
        let over = cursor
            .position_in(bounds)
            .and_then(|at| self.near(state, bounds.size(), at));
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        if pressed && let (Some(over), Some(picks)) = (over, &self.picks) {
            let pick = match over {
                Over::Track(i) => picks.tracks.get(i),
                Over::Stop(i, nth) => picks.stops.get(i).and_then(|t| t.get(nth)),
            };
            return pick.map(|pick| canvas::Action::publish(pick.clone()).and_capture());
        }
        if over != state.over {
            state.over = over;
            // From one to the next it grows anew.
            state.swell = Glide::default();
            state.swell.step(0.0, Instant::now(), QUICK);
            return Some(canvas::Action::request_redraw());
        }
        None
    }

    fn mouse_interaction(
        &self,
        state: &State,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.over.is_some() && self.picks.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        state: &State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = bounds.size();
        if size.width < 60.0 || size.height < 40.0 {
            return Vec::new();
        }
        self.ready(state, size);
        let kept = state.zones.borrow();
        let Some((_, _, _, zones)) = kept.as_ref() else {
            return Vec::new();
        };
        let now = Drawn {
            size,
            tracks: self.tracks.clone(),
            ground: self.ground,
            alone: self.chosen.or(state.alone),
            dim: state.dim.get(f32::from(u8::from(self.chosen.is_some()))),
            share: state.share.unwrap_or(1.0),
        };
        if state.drawn.borrow().as_ref() != Some(&now) {
            state.still.clear();
        }
        let picture = state
            .still
            .draw(renderer, size, |frame| self.picture(frame, zones, &now));
        let mut frame = Frame::new(renderer, size);
        // The name of what the pointer is on lies above the pieces and their numbers.
        let mut name = Frame::new(renderer, size);
        let kind = Kind::of(&self.name);
        let swell = state.swell.get(0.0);
        let grown = |at: Rectangle| at.expand(2.5 * swell);
        // Here it goes on: the one piece in the colour of the words.
        let next = |frame: &mut Frame, i: usize, at: Rectangle| {
            let p = Paint {
                edge: self.ink,
                area: self.ink,
                // A sheet that nobody has checked yet stays without a tick.
                ink: if matches!(kind, Kind::Folders | Kind::Boilers) {
                    self.ink
                } else {
                    self.ground
                },
                ..self.paint(i, &now)
            };
            piece(frame, kind, at, p, true, 1.0);
            let size = at.width.min(at.height) * 0.24;
            frame.fill(&Path::circle(at.center(), size), self.tracks[i].area);
        };
        let place = |i: usize, nth: usize| zones.get(i).and_then(|z| z.pieces.get(nth)).copied();
        if now.share >= 1.0
            && let Some((i, nth)) = self.next
            && let Some(at) = place(i, nth)
        {
            next(&mut frame, i, at);
        }
        match state.over {
            Some(Over::Stop(i, nth)) => {
                if let (Some(at), Some(track)) = (place(i, nth), self.tracks.get(i))
                    && let Some(stop) = track.stops.get(nth)
                {
                    let at = grown(at);
                    if self.next == Some((i, nth)) {
                        next(&mut frame, i, at);
                    } else {
                        piece(&mut frame, kind, at, self.paint(i, &now), stop.done, 1.0);
                    }
                    self.label(&mut name, &stop.name, at, swell);
                }
            }
            Some(Over::Track(i)) => {
                if let (Some(zone), Some(track)) = (zones.get(i), self.tracks.get(i)) {
                    let ring = Path::circle(zone.head, SIGN + 3.0 * swell);
                    frame.stroke(&ring, line(track.color.scale_alpha(swell), 1.8));
                    let head = around(zone.head, 2.0 * SIGN, 2.0 * SIGN);
                    self.label(&mut name, &track.name, head, swell);
                }
            }
            None => {}
        }
        *state.drawn.borrow_mut() = Some(now);
        vec![picture, frame.into_geometry(), name.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the course and the size: all of it is in the picture, large enough to be hit, and
    /// no piece covers another.
    #[test]
    fn every_task_has_its_place() {
        let courses: [(&str, &[usize]); 33] = [
            ("helm", &[5, 4, 7, 4]),
            ("helm", &[1, 9, 2, 3]),
            ("postgres", &[5, 6, 5, 5]),
            ("postgres", &[1, 9, 2, 3]),
            ("git", &[5, 4, 4, 5]),
            ("git", &[1, 9, 2, 3]),
            ("ai", &[7, 4, 6]),
            ("ai", &[1, 9, 2]),
            ("observability", &[5, 5, 6, 3]),
            ("observability", &[1, 9, 2, 3]),
            ("terraform", &[6, 6, 4, 5]),
            ("terraform", &[1, 9, 2, 3]),
            ("cicd", &[8, 7, 6, 6]),
            ("cicd", &[1, 2, 9, 3]),
            ("linux", &[5, 5, 5, 5, 4, 5]),
            ("linux", &[1, 2, 3, 1, 2, 9]),
            ("review", &[4, 5, 3]),
            ("review", &[12, 14, 9]),
            ("oncall", &[0, 0, 0]),
            ("tools", &[6, 4, 4, 4, 6]),
            ("cka", &[0, 2]),
            ("oncall", &[3, 4, 3]),
            ("oncall", &[9, 12, 10]),
            ("cka", &[18, 24, 29, 5, 19]),
            ("ckad", &[19, 8, 14, 20, 14]),
            ("cks", &[15, 18, 12, 22, 13, 20]),
            ("ckne", &[7, 6, 5, 4, 3, 3]),
            ("kcna", &[65, 41, 24, 18]),
            ("kcsa", &[20, 32, 32, 24, 24, 16]),
            ("docker", &[13, 12, 7, 7, 7, 7, 7]),
            ("docker", &[1, 1]),
            ("go", &[6, 5, 5, 5, 5, 5]),
            ("rust", &[3]),
        ];
        for (name, counts) in courses {
            for size in [
                Size::new(600.0, 150.0),
                Size::new(960.0, 200.0),
                Size::new(1500.0, 300.0),
            ] {
                let all = zones(Kind::of(name), counts, size);
                let whole = Rectangle::with_size(size);
                let mut pieces: Vec<Rectangle> = Vec::new();
                for (zone, count) in all.iter().zip(counts) {
                    assert_eq!(zone.pieces.len(), *count, "{name} {size:?}");
                    let sign = around(zone.head, 2.0 * SIGN, 2.0 * SIGN);
                    assert!(sign.is_within(&whole), "{name} {size:?} {sign:?}");
                    pieces.extend(zone.pieces.iter().copied());
                }
                for (i, a) in pieces.iter().enumerate() {
                    assert!(a.is_within(&whole), "{name} {size:?} {a:?}");
                    assert!(a.width.min(a.height) >= 6.0, "{name} {size:?} {a:?}");
                    for b in &pieces[i + 1..] {
                        let both = a.intersection(b);
                        let clear = both.is_none_or(|x| x.width.min(x.height) < 0.5);
                        assert!(clear, "{name} {size:?}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
