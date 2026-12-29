//! The sea chart of an exam: a coast of its own, depths, and the course through the topics. As
//! much of the course is sailed as there are tasks solved.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use iced::advanced::text::Paragraph as _;
use iced::widget::canvas::{self, Frame, Geometry, LineDash, Path, Stroke, Text};
use iced::{Color, Event, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use kubatlas_content::Land;

use crate::smooth::{Glide, QUICK, ease, frame, still};
use crate::theme::{self, Sheet};

/// How far the points are apart at which the height is known.
const STEP: f32 = 9.0;
/// The frame around the chart.
pub const EDGE: f32 = 11.0;
/// From here up it is land, and from there up the water is shallow.
const LAND: f32 = 0.60;
const SHALLOWS: [f32; 2] = [0.53, 0.44];

pub struct Chart<Message> {
    /// What it shows.
    pub land: Land,
    /// So much at the left is covered by the title. The course begins after it.
    pub lead: f32,
    /// Each exam has another coast.
    pub name: String,
    pub ink: Sheet,
    /// The topics: the share of the points in percent, and whether everything there is solved.
    pub stops: Vec<(u32, bool)>,
    /// How much is solved, from 0 to 1.
    pub share: f32,
    /// What the topics are called.
    pub names: Vec<String>,
    /// What a press on a harbour does. Nothing: they only tell their names.
    pub pick: Vec<Message>,
    /// The topic that is shown alone.
    pub chosen: Option<usize>,
    /// The words on a label.
    pub text: Color,
}

/// What does not change while the window keeps its size.
struct Sea {
    land: Vec<Vec<Point>>,
    shallows: [Vec<Vec<Point>>; 2],
    depths: Vec<(Point, u32)>,
    course: Vec<Point>,
    rose: Option<Point>,
    kind: Land,
    /// Lines of the same height, in the mountains.
    heights: Vec<Vec<Vec<Point>>>,
    /// The quays of a port, and the containers on them with their colour from 0 to 3.
    quays: Vec<Rectangle>,
    boxes: Vec<(Rectangle, u8)>,
}

#[derive(Default)]
pub struct ChartState {
    paper: canvas::Cache,
    ink: Cell<Option<Sheet>>,
    sea: RefCell<Option<(String, Size, Sea)>>,
    /// Whose course is being drawn, and since when.
    begun: Option<(String, Instant)>,
    /// How much of it is there. Nothing: all of it.
    drawn: Option<f32>,
    share: Glide<f32>,
    /// The harbour under the pointer, and how far it has grown.
    over: Option<usize>,
    swell: Glide<f32>,
}

/// How long the course is being drawn.
const DRAWING: Duration = Duration::from_millis(1100);
/// How large a harbour is, and how near the pointer has to come.
const HARBOUR: f32 = 9.0;
const REACH: f32 = 17.0;

/// The same number for the same place, between 0 and 1.
fn chance(seed: u32, x: i32, y: i32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

fn noise(seed: u32, x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - left), ease(y - top));
    let at = |dx, dy| chance(seed, left as i32 + dx, top as i32 + dy);
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    upper + (lower - upper) * v
}

/// How high the ground is, from 0 to 1. The coasts lie above and below, the sea between them.
fn height(seed: u32, at: Point, tall: f32) -> f32 {
    let (mut sum, mut weight, mut wave) = (0.0, 0.5, 130.0);
    for octave in 0..4 {
        sum += noise(seed + octave, at.x / wave, at.y / wave) * weight;
        weight *= 0.5;
        wave *= 0.48;
    }
    let shore = (at.y / tall - 0.5).abs() * 2.0;
    sum * 0.92 + shore * shore * 0.30 - 0.02
}

/// The heights at all points of the net.
struct Net {
    wide: usize,
    tall: usize,
    all: Vec<f32>,
}

impl Net {
    fn at(&self, x: usize, y: usize) -> f32 {
        self.all[y * self.wide + x]
    }

    /// The lines along which the ground has this height, each of them closed.
    fn lines(&self, level: f32, size: Size) -> Vec<Vec<Point>> {
        // A side between two points of the net: where it begins, and whether it goes down.
        type Side = (usize, usize, bool);
        // Around the net everything is deep, so that every line closes.
        let deep = |x: usize, y: usize| {
            let inside = (1..=self.wide).contains(&x) && (1..=self.tall).contains(&y);
            if inside { self.at(x - 1, y - 1) } else { 0.0 }
        };
        let mut next: BTreeMap<Side, Side> = BTreeMap::new();
        for y in 0..=self.tall {
            for x in 0..=self.wide {
                let corners = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)];
                let kind = corners
                    .iter()
                    .enumerate()
                    .filter(|(_, (x, y))| deep(*x, *y) > level)
                    .fold(0, |sum, (i, _)| sum | 1 << i);
                let top = (x, y, false);
                let right = (x + 1, y, true);
                let bottom = (x, y + 1, false);
                let left = (x, y, true);
                let ways: &[(Side, Side)] = match kind {
                    1 => &[(top, left)],
                    2 => &[(right, top)],
                    3 => &[(right, left)],
                    4 => &[(bottom, right)],
                    5 => &[(top, left), (bottom, right)],
                    6 => &[(bottom, top)],
                    7 => &[(bottom, left)],
                    8 => &[(left, bottom)],
                    9 => &[(top, bottom)],
                    10 => &[(right, top), (left, bottom)],
                    11 => &[(right, bottom)],
                    12 => &[(left, right)],
                    13 => &[(top, right)],
                    14 => &[(left, top)],
                    _ => &[],
                };
                next.extend(ways.iter().copied());
            }
        }
        let place = |(x, y, down): Side| {
            let (from, to) = (
                deep(x, y),
                if down { deep(x, y + 1) } else { deep(x + 1, y) },
            );
            let t = ((level - from) / (to - from)).clamp(0.0, 1.0);
            let (x, y) = (x as f32 - 1.0, y as f32 - 1.0);
            let (x, y) = if down { (x, y + t) } else { (x + t, y) };
            Point::new(
                (x * STEP).clamp(0.0, size.width),
                (y * STEP).clamp(0.0, size.height),
            )
        };
        let mut lines = Vec::new();
        while let Some((first, mut side)) = next.pop_first() {
            let mut line = vec![place(first)];
            while side != first {
                line.push(place(side));
                let Some(onward) = next.remove(&side) else {
                    break;
                };
                side = onward;
            }
            // A rock of one point is only dirt.
            if line.len() > 7 {
                lines.push(line);
            }
        }
        lines
    }

    fn near(&self, at: Point) -> f32 {
        let x = ((at.x / STEP).round() as usize).min(self.wide - 1);
        let y = ((at.y / STEP).round() as usize).min(self.tall - 1);
        self.at(x, y)
    }

    /// Where land bars the course there is a strait.
    fn clear(&mut self, course: &[Point]) {
        for (i, high) in self.all.iter_mut().enumerate() {
            let (x, y) = ((i % self.wide) as f32, (i / self.wide) as f32);
            let at = Point::new(x * STEP, y * STEP);
            let away = course.iter().map(|p| p.distance(at));
            let away = away.fold(f32::MAX, f32::min);
            *high = high.min(SHALLOWS[1] + (away / 40.0).powi(2) * 0.25);
        }
    }

    /// From the left to the right edge through the deepest water.
    fn course(&self, size: Size) -> Vec<Point> {
        let price = |x: usize, y: usize| {
            let high = (self.at(x, y) - 0.36).max(0.0) * 14.0;
            let edge = (y as f32 / self.tall as f32 - 0.5).abs();
            high * high + edge * 1.2 + 0.2
        };
        let mut sums = vec![(0..self.tall).map(|y| price(0, y)).collect::<Vec<f32>>()];
        let mut from: Vec<Vec<usize>> = Vec::new();
        for x in 1..self.wide {
            let before = &sums[x - 1];
            let (mut sum, mut came) = (Vec::new(), Vec::new());
            for y in 0..self.tall {
                let near = y.saturating_sub(1)..=(y + 1).min(self.tall - 1);
                let turn = |other: usize| before[other] + if other == y { 0.0 } else { 0.35 };
                let best = near
                    .min_by(|a, b| turn(*a).total_cmp(&turn(*b)))
                    .unwrap_or(y);
                sum.push(turn(best) + price(x, y));
                came.push(best);
            }
            sums.push(sum);
            from.push(came);
        }
        let last = &sums[self.wide - 1];
        let mut y = (0..self.tall)
            .min_by(|a, b| last[*a].total_cmp(&last[*b]))
            .unwrap_or(0);
        let mut line = vec![y as f32];
        for came in from.iter().rev() {
            y = came[y];
            line.push(y as f32);
        }
        line.reverse();
        let points = (0..line.len()).map(|i| {
            let part = &line[i.saturating_sub(5)..(i + 6).min(line.len())];
            let y = part.iter().sum::<f32>() / part.len() as f32;
            Point::new(i as f32 * STEP, y * STEP)
        });
        let margin = size.width * 0.045 + EDGE;
        points
            .filter(|p| (margin..=size.width - margin).contains(&p.x))
            .collect()
    }
}

impl Sea {
    fn of(kind: Land, name: &str, size: Size, lead: f32) -> Self {
        let seed = name.bytes().fold(0x811c_9dc5_u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
        });
        let wide = (size.width / STEP).ceil() as usize + 1;
        let tall = (size.height / STEP).ceil() as usize + 1;
        let points = (0..tall).flat_map(|y| (0..wide).map(move |x| (x, y)));
        let all = points.map(|(x, y)| {
            height(
                seed,
                Point::new(x as f32 * STEP, y as f32 * STEP),
                size.height,
            )
        });
        let mut net = Net {
            wide,
            tall,
            all: all.collect(),
        };
        let mut course = net.course(size);
        net.clear(&course);
        let (quays, boxes) = if kind == Land::Port {
            port(seed, size, &course)
        } else {
            Default::default()
        };
        if lead > 0.0 {
            course.retain(|p| p.x > lead + 30.0);
        }
        let clear = |at: Point, by: f32| course.iter().all(|p| p.distance(at) > by);
        let mut depths = Vec::new();
        let mut rose = None;
        let (columns, rows) = ((size.width / 46.0) as i32, (size.height / 30.0) as i32);
        for y in 0..rows {
            for x in 0..columns {
                let at = Point::new(
                    (x as f32 + 0.2 + 0.6 * chance(seed, x, y + 900)) * 46.0,
                    (y as f32 + 0.2 + 0.6 * chance(seed, x + 900, y)) * 30.0,
                );
                let inside = Rectangle::new(
                    Point::new(26.0, 22.0),
                    Size::new(size.width - 52.0, size.height - 44.0),
                );
                let deep = net.near(at);
                let free = match kind {
                    Land::Sea => deep < LAND - 0.03,
                    Land::Port => !quays.iter().any(|q| q.expand(12.0).contains(at)),
                    // Not every height is written down.
                    Land::Trail => chance(seed, x + 70, y + 70) < 0.45,
                };
                if inside.contains(at) && at.x > lead + 14.0 && free && clear(at, 20.0) {
                    let number = match kind {
                        Land::Trail => 300 + (deep * 2400.0) as u32 / 5 * 5,
                        _ => 2 + ((LAND - deep).max(0.0) * 150.0) as u32,
                    };
                    depths.push((at, number));
                }
            }
        }
        // The rose stands where there is the most water around it.
        if size.height > 150.0 {
            let mut best = 0.0;
            for i in 0..40 {
                let at = Point::new(size.width * (0.1 + 0.02 * i as f32), size.height - 54.0);
                for at in [at, Point::new(at.x, 60.0)] {
                    let away = course.iter().map(|p| p.distance(at)).fold(80.0, f32::min);
                    let score = away / 80.0 + (LAND - net.near(at));
                    // It is printed on the water, never on land.
                    let berth = Rectangle::new(at - Vector::new(38.0, 38.0), Size::new(76.0, 76.0));
                    let afloat = kind == Land::Trail
                        || kind == Land::Port && !quays.iter().any(|q| q.intersects(&berth))
                        || kind == Land::Sea
                            && (0..12).all(|i| {
                                let a = (i as f32 * 30.0).to_radians();
                                let by = Vector::new(a.cos() * 38.0, a.sin() * 38.0);
                                net.near(at + by) < LAND
                            });
                    if afloat && away > 52.0 && at.x > lead + 50.0 && score > best {
                        (best, rose) = (score, Some(at));
                    }
                }
            }
        }
        if let Some(rose) = rose {
            depths.retain(|(at, _)| at.distance(rose) > 50.0);
        }
        let heights = match kind {
            Land::Trail => HEIGHTS.map(|level| net.lines(level, size)).to_vec(),
            _ => Vec::new(),
        };
        let port = kind == Land::Port;
        let lines = |level| {
            if port {
                Vec::new()
            } else {
                net.lines(level, size)
            }
        };
        Self {
            land: lines(LAND),
            shallows: SHALLOWS.map(lines),
            kind,
            heights,
            quays,
            boxes,
            depths,
            course,
            rose,
        }
    }

    fn draw(&self, frame: &mut Frame, ink: Sheet) {
        let size = frame.size();
        frame.fill_rectangle(Point::ORIGIN, size, ink.deep);
        // Deep water first, and the land over all of it.
        for (lines, tone) in [
            (&self.shallows[1], ink.water),
            (&self.shallows[0], ink.shallow),
        ] {
            frame.fill(&smooth(lines), filled(tone));
            frame.stroke(&smooth(lines), line(ink.coast.scale_alpha(0.28), 0.8));
        }
        let land = smooth(&self.land);
        // Along the shore the water is a little darker, as old charts have it.
        frame.stroke(&land, line(ink.coast.scale_alpha(0.13), 9.0));
        frame.stroke(&land, line(ink.coast.scale_alpha(0.13), 4.5));
        frame.fill(&land, filled(ink.land));
        frame.stroke(&land, line(ink.coast, 1.2));
        for lines in &self.heights {
            frame.stroke(&smooth(lines), line(ink.coast.scale_alpha(0.22), 0.8));
        }
        for quay in &self.quays {
            frame.fill_rectangle(quay.position(), quay.size(), ink.land);
            frame.stroke_rectangle(quay.position(), quay.size(), line(ink.coast, 1.0));
        }
        for (place, tone) in &self.boxes {
            let tone = match tone {
                0 => ink.shallow,
                1 => ink.coast.scale_alpha(0.30),
                2 => ink.course.scale_alpha(0.45),
                _ => ink.coast.scale_alpha(0.55),
            };
            frame.fill_rectangle(place.position(), place.size(), tone);
        }
        let grid = line(ink.coast.scale_alpha(0.14), 1.0);
        for i in 1..(size.width / 120.0) as i32 + 1 {
            let x = i as f32 * 120.0;
            frame.stroke(
                &Path::line(Point::new(x, 0.0), Point::new(x, size.height)),
                grid,
            );
        }
        for i in 1..(size.height / 80.0) as i32 + 1 {
            let y = i as f32 * 80.0;
            frame.stroke(
                &Path::line(Point::new(0.0, y), Point::new(size.width, y)),
                grid,
            );
        }
        for (at, depth) in &self.depths {
            frame.fill_text(words(
                depth.to_string(),
                *at,
                10.0,
                ink.coast.scale_alpha(0.62),
            ));
        }
        if let Some(middle) = self.rose {
            rose(frame, middle, ink);
        }
        border(frame, size, ink);
    }
}

/// The lines of the same height that are drawn beside those between two tones.
const HEIGHTS: [f32; 6] = [0.36, 0.40, 0.485, 0.565, 0.65, 0.70];

/// Quays from above and from below with containers in rows, and between them the fairway.
fn port(seed: u32, size: Size, course: &[Point]) -> (Vec<Rectangle>, Vec<(Rectangle, u8)>) {
    const WIDE: f32 = 84.0;
    const WATER: f32 = 34.0;
    let (mut quays, mut boxes) = (Vec::new(), Vec::new());
    for column in 0..(size.width / WIDE).ceil() as i32 {
        let left = column as f32 * WIDE;
        let near = course
            .iter()
            .filter(|p| p.x > left - WATER && p.x < left + WIDE + WATER);
        let (top, bottom) = near.fold((size.height / 2.0, size.height / 2.0), |(a, b), p| {
            (p.y.min(a), p.y.max(b))
        });
        // Between two quays there is water for the ships that are being unloaded.
        let basin = 12.0 + 16.0 * chance(seed, column, 7);
        for (side, (from, to)) in [(0.0, top - WATER), (bottom + WATER, size.height)]
            .into_iter()
            .enumerate()
        {
            let shorter = 26.0 * chance(seed, column, side as i32 + 20);
            let (from, to) = if side == 0 {
                (from, to - shorter)
            } else {
                (from + shorter, to)
            };
            if to - from < 30.0 {
                continue;
            }
            let quay = Rectangle::new(Point::new(left, from), Size::new(WIDE - basin, to - from));
            let (across, down) = (15.0, 8.0);
            for y in 0..((quay.height - 12.0) / down) as i32 {
                for x in 0..((quay.width - 10.0) / across) as i32 {
                    let at = (column * 31 + x, y + side as i32 * 97);
                    // Every third row is a way for the trucks.
                    if y % 3 == 2 || chance(seed, at.0, at.1) < 0.28 {
                        continue;
                    }
                    let corner = Point::new(
                        quay.x + 6.0 + x as f32 * across,
                        quay.y + 6.0 + y as f32 * down,
                    );
                    let tone = (chance(seed, at.0 + 400, at.1) * 4.0) as u8;
                    boxes.push((
                        Rectangle::new(corner, Size::new(across - 2.0, down - 2.0)),
                        tone.min(3),
                    ));
                }
            }
            quays.push(quay);
        }
    }
    (quays, boxes)
}

fn filled(color: Color) -> canvas::Fill {
    canvas::Fill {
        style: canvas::Style::Solid(color),
        rule: canvas::fill::Rule::EvenOdd,
    }
}

pub fn line(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default().with_color(color).with_width(width)
}

fn words(content: String, position: Point, size: f32, color: Color) -> Text {
    Text {
        content,
        position,
        color,
        size: size.into(),
        font: theme::TEXT,
        align_x: iced::alignment::Horizontal::Center.into(),
        align_y: iced::alignment::Vertical::Center,
        ..Text::default()
    }
}

/// Closed lines, round at their corners.
fn smooth(lines: &[Vec<Point>]) -> Path {
    let middle = |a: Point, b: Point| Point::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    Path::new(|p| {
        for line in lines {
            let count = line.len();
            p.move_to(middle(line[count - 1], line[0]));
            for i in 0..count {
                p.quadratic_curve_to(line[i], middle(line[i], line[(i + 1) % count]));
            }
            p.close();
        }
    })
}

/// The frame of a chart: a scale of light and dark parts between two lines.
fn border(frame: &mut Frame, size: Size, ink: Sheet) {
    let (w, h) = (size.width, size.height);
    for (x, y, wide, tall) in [
        (0.0, 0.0, w, EDGE),
        (0.0, h - EDGE, w, EDGE),
        (0.0, 0.0, EDGE, h),
        (w - EDGE, 0.0, EDGE, h),
    ] {
        frame.fill_rectangle(Point::new(x, y), Size::new(wide, tall), ink.paper);
    }
    let part = 30.0;
    let (from, thick) = (3.5, 4.0);
    // An odd number of parts: at both ends the scale is dark.
    let along = |long: f32| {
        let count = ((long - 2.0 * EDGE) / part / 2.0).floor() * 2.0 + 1.0;
        let part = (long - 2.0 * EDGE) / count;
        (0..count as i32)
            .step_by(2)
            .map(move |i| (EDGE + i as f32 * part, part))
    };
    for (x, part) in along(w) {
        for y in [from, h - from - thick] {
            frame.fill_rectangle(Point::new(x, y), Size::new(part, thick), ink.coast);
        }
    }
    for (y, part) in along(h) {
        for x in [from, w - from - thick] {
            frame.fill_rectangle(Point::new(x, y), Size::new(thick, part), ink.coast);
        }
    }
    // The corners are set in, and the scale runs between two fine lines.
    for (x, y) in [
        (from, from),
        (w - EDGE + from, from),
        (from, h - EDGE + from),
        (w - EDGE + from, h - EDGE + from),
    ] {
        frame.fill_rectangle(Point::new(x, y), Size::new(thick, thick), ink.course);
    }
    for (by, wide) in [(0.75, 1.5), (EDGE, 1.0)] {
        let inner = Size::new(w - 2.0 * by, h - 2.0 * by);
        frame.stroke_rectangle(Point::new(by, by), inner, line(ink.coast, wide));
    }
}

/// The compass rose, as charts print it: a ring of degrees and a needle to the north.
fn rose(frame: &mut Frame, middle: Point, ink: Sheet) {
    let tone = ink.course.scale_alpha(0.75);
    let at = |degrees: f32, by: f32| {
        let a = (degrees - 90.0).to_radians();
        middle + Vector::new(a.cos() * by, a.sin() * by)
    };
    for by in [35.0, 24.0] {
        frame.stroke(&Path::circle(middle, by), line(tone, 0.8));
    }
    for i in 0..36 {
        let long = if i % 9 == 0 {
            9.0
        } else if i % 3 == 0 {
            6.0
        } else {
            3.5
        };
        let degrees = i as f32 * 10.0;
        let mark = Path::line(at(degrees, 35.0), at(degrees, 35.0 - long));
        frame.stroke(&mark, line(tone, 0.9));
    }
    // Four long points and four short ones, each half dark and half light.
    for (from, long, wide) in [(45.0, 13.0, 3.6), (0.0, 23.0, 4.6)] {
        for i in 0..4 {
            let way = from + i as f32 * 90.0;
            for (side, dark) in [(-45.0, true), (45.0, false)] {
                let half = Path::new(|p| {
                    p.move_to(middle);
                    p.line_to(at(way + side, wide));
                    p.line_to(at(way, long));
                    p.close();
                });
                frame.fill(&half, if dark { ink.course } else { ink.paper });
                frame.stroke(&half, line(ink.course, 0.7));
            }
        }
    }
    // North is where the ring is broken.
    let north = Path::new(|p| {
        p.move_to(at(0.0, 42.0));
        p.line_to(at(-7.0, 33.0));
        p.line_to(at(7.0, 33.0));
        p.close();
    });
    frame.fill(&north, ink.course);
}

impl<Message> Chart<Message> {
    /// Where the harbours are on a course with this last point: each at the end of its share of
    /// the points.
    fn places(&self, last: usize) -> Vec<usize> {
        let whole = self.stops.iter().map(|s| s.0).sum::<u32>().max(1) as f32;
        let mut sum = 0.0;
        let place = |(weight, _): &(u32, bool)| {
            sum += *weight as f32 / whole;
            ((last as f32 * sum).round() as usize).min(last)
        };
        self.stops.iter().map(place).collect()
    }

    /// Draws up the sea, if this one is not there in this size yet.
    fn ready(&self, state: &ChartState, size: Size) {
        let mut kept = state.sea.borrow_mut();
        let known = |(name, of, sea): &(String, Size, Sea)| {
            *name == self.name && *of == size && sea.kind == self.land
        };
        if !kept.as_ref().is_some_and(known) {
            *kept = Some((
                self.name.clone(),
                size,
                Sea::of(self.land, &self.name, size, self.lead),
            ));
            state.paper.clear();
        }
    }

    /// The harbour at this point of the chart.
    fn near(&self, state: &ChartState, size: Size, at: Point) -> Option<usize> {
        self.ready(state, size);
        let sea = state.sea.borrow();
        let course = &sea.as_ref()?.2.course;
        let places = self.places(course.len().checked_sub(1)?).into_iter();
        let far = places.map(|place| course[place].distance(at)).enumerate();
        let (nearest, far) = far.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (far < REACH).then_some(nearest)
    }

    /// The name of a harbour, above it or below, but always on the chart.
    fn label(&self, frame: &mut Frame, name: &str, at: Point, t: f32) {
        let size = 13.0;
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
        let field = Size::new(measured.min_bounds().width + 20.0, 28.0);
        let whole = frame.size();
        let edge = EDGE + 4.0;
        let right = (whole.width - field.width - edge).max(edge);
        let x = (at.x - field.width / 2.0).clamp(edge, right);
        let above = at.y - field.height - 18.0;
        let (y, way) = if above > edge {
            (above, 1.0)
        } else {
            (at.y + 18.0, -1.0)
        };
        let corner = Point::new(x, y + 5.0 * (1.0 - t) * way);
        let back = Path::rounded_rectangle(corner, field, 6.0.into());
        frame.fill(&back, self.ink.paper.scale_alpha(t));
        frame.stroke(&back, line(self.ink.course.scale_alpha(t), 1.2));
        let middle = corner + Vector::new(field.width / 2.0, field.height / 2.0);
        frame.fill_text(Text {
            font: theme::STRONG,
            ..words(name.to_owned(), middle, size, self.text.scale_alpha(t))
        });
    }
}

impl<Message: Clone> canvas::Program<Message> for Chart<Message> {
    type State = ChartState;

    fn update(
        &self,
        state: &mut ChartState,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Some(at) = frame(event) {
            let known = |(name, _): &(String, Instant)| *name == self.name;
            if !state.begun.as_ref().is_some_and(known) {
                state.begun = Some((self.name.clone(), at));
                state.share = Glide::default();
                state.over = None;
            }
            let since = state.begun.as_ref().map_or(at, |(_, since)| *since);
            let t = at.saturating_duration_since(since).as_secs_f32() / DRAWING.as_secs_f32();
            state.drawn = (t < 1.0 && !still()).then(|| ease(t));
            let sails = state.share.step(self.share, at, DRAWING);
            let aim = if state.over.is_some() { 1.0 } else { 0.0 };
            let swells = state.swell.step(aim, at, QUICK);
            let moves = state.drawn.is_some() || sails || swells;
            return moves.then(canvas::Action::request_redraw);
        }
        let over = cursor
            .position_in(bounds)
            .and_then(|at| self.near(state, bounds.size(), at));
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) && let Some(pick) = over.and_then(|i| self.pick.get(i))
        {
            return Some(canvas::Action::publish(pick.clone()).and_capture());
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
        state: &ChartState,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.over.is_some() && !self.pick.is_empty() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        state: &ChartState,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = bounds.size();
        if size.width < 60.0 || size.height < 60.0 {
            return Vec::new();
        }
        self.ready(state, size);
        let kept = state.sea.borrow();
        if state.ink.replace(Some(self.ink)) != Some(self.ink) {
            state.paper.clear();
        }
        let Some((_, _, sea)) = kept.as_ref() else {
            return Vec::new();
        };
        let paper = state
            .paper
            .draw(renderer, size, |frame| sea.draw(frame, self.ink));

        let mut frame = Frame::new(renderer, size);
        let course = &sea.course;
        let last = course.len().saturating_sub(1);
        let upto = |share: f32| ((last as f32 * share).round() as usize).min(last);
        let way = |from: usize, to: usize| {
            Path::new(|p| {
                for (i, at) in course[from..=to].iter().enumerate() {
                    if i == 0 {
                        p.move_to(*at);
                    } else {
                        p.line_to(*at);
                    }
                }
            })
        };
        if course.is_empty() {
            return vec![paper];
        }
        let drawn = state.drawn.unwrap_or(1.0);
        let share = state.share.get(self.share);
        let (here, seen) = (upto(share * drawn), upto(drawn));
        if seen > here {
            let dashes = Stroke {
                line_dash: LineDash {
                    segments: &[7.0, 5.0],
                    offset: 0,
                },
                ..line(self.ink.course, 1.4)
            };
            frame.stroke(&way(here, seen), dashes);
        }
        if here > 0 {
            frame.stroke(&way(0, here), line(self.ink.course, 2.6));
        }
        // A harbour for each topic, at the end of its share of the points.
        let swell = state.swell.get(0.0);
        for (i, place) in self.places(last).into_iter().enumerate() {
            if place > seen {
                break;
            }
            let at = course[place];
            let grown = if state.over == Some(i) { swell } else { 0.0 };
            let ring = Path::circle(at, HARBOUR + 2.5 * grown);
            let chosen = self.chosen == Some(i);
            if chosen || grown > 0.0 {
                let tone = self
                    .ink
                    .course
                    .scale_alpha(if chosen { 0.9 } else { 0.5 * grown });
                frame.stroke(&Path::circle(at, HARBOUR + 5.5), line(tone, 1.6));
            }
            let (back, text) = if self.stops[i].1 || chosen {
                (self.ink.course, self.ink.paper)
            } else {
                (self.ink.paper, self.ink.course)
            };
            frame.fill(&ring, back);
            frame.stroke(&ring, line(self.ink.course, 1.4));
            let number = Text {
                font: theme::STRONG,
                ..words((i + 1).to_string(), at, 11.0, text)
            };
            frame.fill_text(number);
        }
        let ship = course[here];
        frame.fill(&Path::circle(ship, 5.0), self.ink.course);
        frame.stroke(&Path::circle(ship, 8.5), line(self.ink.course, 1.2));
        if let Some(i) = state.over
            && let (Some(name), Some(place)) = (self.names.get(i), self.places(last).get(i))
        {
            self.label(&mut frame, name, course[*place], swell);
        }
        vec![paper, frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title covers a part of the chart, and in a port no quay stands in the way.
    #[test]
    fn every_kind_of_chart_has_its_course() {
        for land in [Land::Sea, Land::Port, Land::Trail] {
            let sea = Sea::of(land, "cka", Size::new(1100.0, 200.0), 340.0);
            assert!(sea.course.len() > 30, "{land:?}");
            assert!(sea.course.iter().all(|p| p.x > 340.0), "{land:?}");
            let dry = |p: &Point| sea.quays.iter().any(|q| q.contains(*p));
            assert!(!sea.course.iter().any(dry), "{land:?}");
            assert_eq!(sea.quays.is_empty(), land != Land::Port);
        }
    }

    /// Whatever the exam and the size, there is water to sail on and land to look at.
    #[test]
    fn the_course_stays_on_the_water() {
        for name in ["cka", "ckad", "cks", "kcna", "kcsa", "rust-basics"] {
            for size in [Size::new(420.0, 168.0), Size::new(1100.0, 236.0)] {
                let sea = Sea::of(Land::Sea, name, size, 0.0);
                assert!(!sea.land.is_empty(), "{name} {size:?}");
                assert!(sea.course.len() > 30, "{name} {size:?}");
                assert_eq!(sea.course, Sea::of(Land::Sea, name, size, 0.0).course);
                for line in &sea.land {
                    let near = |p: &Point| sea.course.iter().any(|q| q.distance(*p) < 16.0);
                    assert!(
                        !line.iter().any(near),
                        "{name} {size:?}: land on the course"
                    );
                }
            }
        }
    }
}
