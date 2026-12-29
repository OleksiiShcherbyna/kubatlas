//! The map of an exam, drawn as the map of a metro: a line for each topic, a station for each
//! task. Where a task is solved the line is built, elsewhere it is only marked out.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use iced::advanced::text::Paragraph as _;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke, Text};
use iced::{Color, Event, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::smooth::{Glide, QUICK, ease, frame, still};
use crate::theme::{self, mix};

/// A task on the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub name: String,
    pub done: bool,
}

/// A topic with its tasks.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub name: String,
    pub color: Color,
    pub stops: Vec<Stop>,
}

/// What a press on the map does. Empty: it only tells names.
#[derive(Debug, Clone)]
pub struct Picks<Message> {
    pub tracks: Vec<Message>,
    pub stops: Vec<Vec<Message>>,
}

pub struct Network<Message> {
    /// Each exam has another map.
    pub name: String,
    pub tracks: Vec<Track>,
    pub picks: Option<Picks<Message>>,
    /// The topic that is shown alone.
    pub chosen: Option<usize>,
    /// The station where it goes on.
    pub next: Option<(usize, usize)>,
    pub ground: Color,
    pub ink: Color,
    /// The number on a sign.
    pub on_line: Color,
}

/// How wide a line is where it is only marked out, and where it is built.
const THIN: f32 = 3.0;
const THICK: f32 = 8.0;
/// How large the sign with the number at the head of a line is.
const SIGN: f32 = 11.0;
const REACH: f32 = 15.0;
/// How much of a line stays without stations beside a bend or a crossing.
const FREE: f32 = 16.0;
const DRAWING: Duration = Duration::from_millis(900);

/// The way of one line in small steps, and how far each point is from its beginning.
#[derive(Debug, Clone, Default)]
struct Way {
    points: Vec<Point>,
    far: Vec<f32>,
    /// Where on it the stations are.
    stops: Vec<f32>,
    /// How large a station may be so that it does not touch the next one.
    room: f32,
}

impl Way {
    fn long(&self) -> f32 {
        self.far.last().copied().unwrap_or(0.0)
    }

    /// How far it goes up or down at once.
    fn steep(&self) -> f32 {
        let steps = self.points.windows(2).map(|s| s[1].y - s[0].y);
        let mut most = 0.0_f32;
        let mut now = 0.0;
        for step in steps {
            now = if step == 0.0 { 0.0 } else { now + step };
            most = most.max(f32::abs(now));
        }
        most
    }

    fn at(&self, far: f32) -> Point {
        let next = self.far.partition_point(|f| *f < far);
        let Some(to) = self.points.get(next) else {
            return self.points.last().copied().unwrap_or(Point::ORIGIN);
        };
        let Some(before) = next.checked_sub(1) else {
            return *to;
        };
        let from = self.points[before];
        let step = (self.far[next] - self.far[before]).max(0.001);
        from + (*to - from) * ((far - self.far[before]) / step)
    }

    fn part(&self, from: f32, to: f32) -> Path {
        Path::new(|p| {
            p.move_to(self.at(from));
            for (i, at) in self.points.iter().enumerate() {
                if self.far[i] > from && self.far[i] < to {
                    p.line_to(*at);
                }
            }
            p.line_to(self.at(to));
        })
    }

    /// Through these corners, each of them made round.
    fn through(corners: &[Point]) -> Self {
        const ROUND: f32 = 30.0;
        const STEPS: u8 = 16;
        let mut points = Vec::new();
        for (i, at) in corners.iter().enumerate() {
            let (Some(before), Some(after)) = (
                i.checked_sub(1).and_then(|i| corners.get(i)),
                corners.get(i + 1),
            ) else {
                points.push(*at);
                continue;
            };
            let toward = |other: &Point| {
                let far = at.distance(*other).max(0.001);
                *at + (*other - *at) * (ROUND.min(far / 2.0) / far)
            };
            let (from, to) = (toward(before), toward(after));
            for step in 0..=STEPS {
                let t = f32::from(step) / f32::from(STEPS);
                let (a, b) = (from + (*at - from) * t, *at + (to - *at) * t);
                points.push(a + (b - a) * t);
            }
        }
        let mut far = Vec::with_capacity(points.len());
        let mut sum = 0.0;
        for (i, at) in points.iter().enumerate() {
            if i > 0 {
                sum += at.distance(points[i - 1]);
            }
            far.push(sum);
        }
        Self {
            points,
            far,
            stops: Vec::new(),
            room: 1.0,
        }
    }
}

/// The same number for the same name.
fn seed(name: &str) -> u32 {
    let step = |h: u32, b: u8| (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    name.bytes().fold(0x811c_9dc5, step)
}

/// The ways of all lines. They run side by side; at one or two places one of them crosses over
/// to the other side, and the rest move up.
fn ways(name: &str, counts: &[usize], size: Size) -> Vec<Way> {
    let n = counts.len();
    if n == 0 {
        return Vec::new();
    }
    let seed = seed(name);
    let (left, right) = (SIGN + 5.0, size.width - 14.0);
    let gap = ((size.height - 44.0) / (n.max(2) - 1) as f32).clamp(8.0, 46.0);
    let top = (size.height - gap * (n - 1) as f32) / 2.0;
    // Room for the label of the uppermost stations is made by the label itself: it goes below.
    let y = |row: usize| top + gap * row as f32;
    let whole = right - left;
    let last = n - 1;
    let up = seed.is_multiple_of(2);
    let flip = |row: usize| if up { row } else { last - row };
    let shift = ((seed >> 4) % 7) as f32 / 100.0 - 0.03;
    let wide = gap * last as f32;
    let mut moves = Vec::new();
    if n > 2 && whole > wide * 2.0 + 420.0 {
        moves.push((0.34 + shift, flip(last), flip(1)));
        moves.push((0.68 + shift, flip(0), flip(last - 1)));
    } else if n > 2 && whole > wide + 200.0 {
        moves.push((0.5 + shift, flip(last), flip(1)));
    }
    let mut rows: Vec<usize> = (0..n).collect();
    let mut corners: Vec<Vec<Point>> = (0..n).map(|i| vec![Point::new(left, y(i))]).collect();
    // The level parts of each line, from and to.
    let mut level: Vec<Vec<[f32; 2]>> = vec![Vec::new(); n];
    let mut begun = vec![left + SIGN + 9.0; n];
    for (share, from, to) in moves {
        let middle = left + whole * share;
        for i in 0..n {
            let row = rows[i];
            let new = match row {
                _ if row == from => to,
                _ if from > to && (to..from).contains(&row) => row + 1,
                _ if from < to && (from + 1..=to).contains(&row) => row - 1,
                _ => row,
            };
            if new != row {
                let half = gap * new.abs_diff(row) as f32 / 2.0;
                corners[i].push(Point::new(middle - half, y(row)));
                corners[i].push(Point::new(middle + half, y(new)));
                // Where the one that goes over them all meets this row. No station lies there.
                let meets = |row: usize| {
                    let off = row as f32 - (from + to) as f32 / 2.0;
                    middle + gap * if to > from { off } else { -off }
                };
                let before = (middle - half).min(meets(row));
                let after = (middle + half).max(meets(new));
                level[i].push([begun[i], before - FREE]);
                begun[i] = after + FREE;
                rows[i] = new;
            }
        }
    }
    let mut all = Vec::with_capacity(n);
    for i in 0..n {
        corners[i].push(Point::new(right, y(rows[i])));
        level[i].push([begun[i], right]);
        let mut way = Way::through(&corners[i]);
        // The stations stand on the level parts, equally far from each other.
        let room: f32 = level[i].iter().map(|[a, b]| (b - a).max(0.0)).sum();
        let step = room / counts[i].max(1) as f32;
        way.room = (step / 16.0).clamp(0.4, 1.0);
        for nth in 0..counts[i] {
            let mut rest = step * (nth as f32 + 0.5);
            let mut x = right;
            for [a, b] in &level[i] {
                let long = (b - a).max(0.0);
                if rest <= long {
                    x = a + rest;
                    break;
                }
                rest -= long;
            }
            // Every line goes to the right all the time, so there is one place for each x.
            let next = way.points.partition_point(|p| p.x < x).max(1);
            let far = match (way.points.get(next - 1), way.points.get(next)) {
                (Some(a), Some(b)) => {
                    let part = (x - a.x) / (b.x - a.x).max(0.001);
                    way.far[next - 1] + (way.far[next] - way.far[next - 1]) * part
                }
                _ => way.long(),
            };
            way.stops.push(far);
        }
        all.push(way);
    }
    // One size for the whole map.
    let least = all.iter().map(|way| way.room).fold(1.0, f32::min);
    all.iter_mut().for_each(|way| way.room = least);
    all
}

/// What the pointer is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over {
    Track(usize),
    Stop(usize, usize),
}

/// What the lines were drawn from. While it stays the same the drawing stays too.
#[derive(Debug, Clone, PartialEq)]
struct Drawn {
    size: Size,
    tracks: Vec<Track>,
    ground: Color,
    alone: Option<usize>,
    dim: f32,
    share: f32,
}

/// The ways of a map: of which exam, with how many stations, and how large.
type Known = (String, Vec<usize>, Size, Vec<Way>);

#[derive(Default)]
pub struct State {
    lines: canvas::Cache,
    drawn: RefCell<Option<Drawn>>,
    ways: RefCell<Option<Known>>,
    begun: Option<(String, Instant)>,
    /// How much of the map is there. Nothing: all of it.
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

impl<Message> Network<Message> {
    fn ready(&self, state: &State, size: Size) {
        let counts = || self.tracks.iter().map(|t| t.stops.len());
        let mut kept = state.ways.borrow_mut();
        let known = kept.as_ref().is_some_and(|(name, of, at, _)| {
            *name == self.name && *at == size && of.iter().copied().eq(counts())
        });
        if !known {
            let counts: Vec<usize> = counts().collect();
            let ways = ways(&self.name, &counts, size);
            *kept = Some((self.name.clone(), counts, size, ways));
        }
    }

    fn near(&self, state: &State, size: Size, at: Point) -> Option<Over> {
        self.ready(state, size);
        let kept = state.ways.borrow();
        let ways = &kept.as_ref()?.3;
        let mut best = (REACH, None);
        for (i, way) in ways.iter().enumerate() {
            // Of a topic that is shown alone only its own stations can be pressed.
            if self.chosen.is_none_or(|c| c == i) {
                for (nth, far) in way.stops.iter().enumerate() {
                    let off = way.at(*far).distance(at);
                    if off < best.0 {
                        best = (off, Some(Over::Stop(i, nth)));
                    }
                }
            }
            let head = way.at(0.0).distance(at);
            if head < best.0 {
                best = (head, Some(Over::Track(i)));
            }
        }
        best.1
    }

    fn lines(&self, frame: &mut Frame, ways: &[Way], drawn: &Drawn) {
        // The one that crosses the others goes over them, whole.
        let mut order: Vec<usize> = (0..self.tracks.len().min(ways.len())).collect();
        order.sort_by(|a, b| ways[*a].steep().total_cmp(&ways[*b].steep()));
        for i in order {
            let (track, way) = (&self.tracks[i], &ways[i]);
            let off = drawn.alone.is_some_and(|alone| alone != i);
            let tone = if off {
                mix(track.color, self.ground, 0.78 * drawn.dim)
            } else {
                track.color
            };
            // One line sets out a little after the other.
            let late = i as f32 * 0.07;
            let share = ((drawn.share - late) / (1.0 - 0.07 * self.tracks.len() as f32)).min(1.0);
            if share <= 0.0 {
                continue;
            }
            let seen = way.long() * share;
            let stroke = |wide| {
                line(tone, wide)
                    .with_line_cap(LineCap::Round)
                    .with_line_join(LineJoin::Round)
            };
            // What is built, as pieces from and to. Neighbours make one piece.
            let half = |a: f32, b: f32| f32::midpoint(a, b);
            let mut built: Vec<[f32; 2]> = Vec::new();
            for (nth, _) in track.stops.iter().enumerate().filter(|(_, s)| s.done) {
                let here = way.stops[nth];
                let from = nth.checked_sub(1).map_or(0.0, |b| half(way.stops[b], here));
                let next = way.stops.get(nth + 1);
                let to = next.map_or(way.long(), |n| half(here, *n)).min(seen);
                match built.last_mut() {
                    Some(last) if from <= last[1] + 0.1 => last[1] = to.max(last[1]),
                    _ if from < seen => built.push([from, to]),
                    _ => {}
                }
            }
            frame.stroke(&way.part(0.0, seen), stroke(THIN));
            for [from, to] in &built {
                frame.stroke(&way.part(*from, *to), stroke(THICK));
            }
            for (stop, far) in track.stops.iter().zip(&way.stops) {
                if *far > seen {
                    break;
                }
                self.station(frame, way.at(*far), tone, stop.done, way.room, 0.0);
            }
            let head = way.at(0.0);
            frame.fill(&Path::circle(head, SIGN), tone);
            frame.fill_text(Text {
                font: theme::STRONG,
                ..words((i + 1).to_string(), head, 13.0, self.on_line)
            });
        }
    }

    fn station(
        &self,
        frame: &mut Frame,
        at: Point,
        tone: Color,
        done: bool,
        room: f32,
        grown: f32,
    ) {
        // The one that is pointed at shows itself in full.
        let room = room + (1.0 - room) * grown;
        if done {
            frame.fill(
                &Path::circle(at, (6.5 + 2.5 * grown) * room.max(0.65)),
                tone,
            );
            frame.fill(&Path::circle(at, (2.6 + 1.2 * grown) * room), self.ground);
        } else {
            let ring = Path::circle(at, (4.5 + 2.5 * grown) * room);
            frame.fill(&ring, self.ground);
            frame.stroke(&ring, line(tone, 1.2 + 0.8 * room));
        }
    }

    /// The name of a station, above it or below, but always on the map.
    fn label(&self, frame: &mut Frame, name: &str, at: Point, t: f32) {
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
        let field = Size::new(measured.min_bounds().width + 20.0, TALL);
        let right = (frame.width() - field.width).max(0.0);
        let x = (at.x - field.width / 2.0).clamp(0.0, right);
        let above = at.y - TALL - 13.0;
        let (y, way) = if above >= 0.0 {
            (above, 1.0)
        } else {
            (at.y + 13.0, -1.0)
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

impl<Message: Clone> canvas::Program<Message> for Network<Message> {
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
        let kept = state.ways.borrow();
        let Some((_, _, _, ways)) = kept.as_ref() else {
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
            state.lines.clear();
        }
        let lines = state
            .lines
            .draw(renderer, size, |frame| self.lines(frame, ways, &now));
        let mut frame = Frame::new(renderer, size);
        if now.share >= 1.0
            && let Some((i, nth)) = self.next
            && let (Some(way), Some(track)) = (ways.get(i), self.tracks.get(i))
            && let Some(far) = way.stops.get(nth)
        {
            // Here it goes on.
            let at = way.at(*far);
            frame.fill(&Path::circle(at, 10.5), self.ground);
            frame.fill(&Path::circle(at, 8.5), self.ink);
            frame.fill(&Path::circle(at, 3.8), track.color);
        }
        let swell = state.swell.get(0.0);
        match state.over {
            Some(Over::Stop(i, nth)) => {
                if let (Some(way), Some(track)) = (ways.get(i), self.tracks.get(i))
                    && let (Some(far), Some(stop)) = (way.stops.get(nth), track.stops.get(nth))
                {
                    let at = way.at(*far);
                    if self.next != Some((i, nth)) {
                        self.station(&mut frame, at, track.color, stop.done, way.room, swell);
                    }
                    self.label(&mut frame, &stop.name, at, swell);
                }
            }
            Some(Over::Track(i)) => {
                if let (Some(way), Some(track)) = (ways.get(i), self.tracks.get(i)) {
                    let at = way.at(0.0);
                    let ring = Path::circle(at, SIGN + 3.0 * swell);
                    frame.stroke(&ring, line(track.color.scale_alpha(swell), 1.6));
                    self.label(&mut frame, &track.name, at, swell);
                }
            }
            None => {}
        }
        *state.drawn.borrow_mut() = Some(now);
        vec![lines, frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the exam and the size: all of it is on the map, and no station covers another.
    #[test]
    fn every_station_has_its_place() {
        let counts: [&[usize]; 6] = [
            &[18, 24, 29, 5, 19],
            &[19, 8, 14, 20, 14],
            &[15, 18, 12, 22, 13, 20],
            &[27, 24, 8, 17],
            &[8, 8, 5, 5, 5, 5],
            &[3],
        ];
        for (name, counts) in ["cka", "ckad", "cks", "kcna", "docker", "go"]
            .iter()
            .zip(counts)
        {
            for size in [Size::new(640.0, 150.0), Size::new(1500.0, 300.0)] {
                let ways = ways(name, counts, size);
                assert_eq!(ways.len(), counts.len());
                let whole = Rectangle::with_size(size);
                let mut all = Vec::new();
                for (way, count) in ways.iter().zip(counts) {
                    assert_eq!(way.stops.len(), *count, "{name}");
                    assert!(way.points.iter().all(|p| whole.contains(*p)), "{name}");
                    let steps = way.points.windows(2);
                    assert!(steps.into_iter().all(|s| s[1].x >= s[0].x - 0.01), "{name}");
                    all.extend(way.stops.iter().map(|far| way.at(*far)));
                }
                for (i, a) in all.iter().enumerate() {
                    for b in &all[i + 1..] {
                        assert!(a.distance(*b) > 9.0, "{name} {size:?}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
