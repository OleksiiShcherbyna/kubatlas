//! Pictures in lessons: boxes and ways that appear one after the other, in the order in which
//! things happen. Then parcels run along the ways a few times. A click plays it once more, and the
//! pointer over it lets the parcels run again.

use iced::time::{Duration, Instant};

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::svg::{Handle, Renderer as _, Svg};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, renderer};
use iced::widget::canvas::{Frame, Path, Stroke, Text};
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, alignment,
};
use kubatlas_content::picture::{Join, Row};

use crate::smooth::{ease, frame, still};
use crate::theme::{self, BODY, Colors, SMALL};
use crate::view::width_in;

/// From one box to the next.
const STEP: Duration = Duration::from_millis(220);
/// How long one takes to appear.
const COMING: Duration = Duration::from_millis(220);
/// The widest a picture and one box of it get.
const WIDEST: f32 = 720.0;
const BOX: f32 = 210.0;
/// Narrower than this nobody can read a box: then they stand below each other.
const NARROW: f32 = 112.0;
const WAY: f32 = 46.0;
const BESIDE: f32 = 12.0;
const AIR: f32 = 12.0;
const LINE: f32 = 1.35;
/// A drawing over the words, and a small one beside them in a layer.
const ART: Size = Size::new(96.0, 72.0);
const SMALL_ART: Size = Size::new(44.0, 33.0);
/// How long a parcel is under way from one box to the next, and how often it sets out.
const TRIP: f32 = 0.75;
const PAUSE: f32 = 0.9;
const ROUNDS: u32 = 4;
/// How high a drawing hops when the parcel arrives.
const HOP: f32 = 7.0;

#[derive(Debug, Clone, PartialEq)]
struct Spot {
    at: Rectangle,
    name: Vec<String>,
    note: Vec<String>,
    marked: bool,
    heading: bool,
    /// Where the way to it begins and ends, and whether it is broken.
    way: Option<(Point, Point, bool)>,
    turn: usize,
    /// How many ways of its row lead to it.
    trips: usize,
    art: Option<&'static [u8]>,
    /// The drawing stands beside the words, not above them.
    beside: bool,
}

/// Where everything stands in a picture of a certain width.
#[derive(Debug, Clone, Default, PartialEq)]
struct Plan {
    spots: Vec<Spot>,
    turns: usize,
    /// The most ways one row has.
    trips: usize,
    size: Size,
}

/// What time it is in the film.
#[derive(Debug, Clone, Copy)]
struct Clock {
    gone: Option<Duration>,
    /// When everything is there and the parcels set out.
    there: f32,
    round: f32,
}

impl Clock {
    fn of(plan: &Plan, gone: Option<Duration>) -> Self {
        Self {
            gone,
            there: plan.coming().as_secs_f32(),
            round: plan.trips as f32 * TRIP + PAUSE,
        }
    }

    /// How far something is that appears at its turn, from 0 to 1.
    fn share(self, turn: usize, late: f32) -> f32 {
        let Some(gone) = self.gone else { return 1.0 };
        let begins = STEP.as_secs_f32() * (turn.saturating_sub(1) as f32) + late;
        ease((gone.as_secs_f32() - begins) / COMING.as_secs_f32())
    }

    /// The seconds since the parcels set out in this round.
    fn under_way(self) -> Option<f32> {
        let since = self.gone?.as_secs_f32() - self.there;
        (since >= 0.0).then_some(since % self.round)
    }

    /// Where the parcel is on the way with this number, from 0 to 1.
    fn parcel(self, trip: usize) -> Option<f32> {
        let on = self.under_way()? / TRIP - (trip as f32 - 1.0);
        (0.0..1.0).contains(&on).then_some(on)
    }

    /// How high a drawing is over its place: it hops when the parcel arrives.
    fn hop(self, trips: usize) -> f32 {
        let since = self.under_way().map(|s| (s - trips as f32 * TRIP) / 0.42);
        since
            .filter(|on| (0.0..1.0).contains(on))
            .map_or(0.0, |on| (on * std::f32::consts::PI).sin() * HOP)
    }
}

fn lines_of(words: &str, size: f32, font: iced::Font, room: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        if let Some(last) = lines.last_mut() {
            let longer = format!("{last} {word}");
            if width_in(&longer, size, font) <= room {
                *last = longer;
                continue;
            }
        }
        lines.push(word.to_owned());
    }
    lines
}

/// How wide a row of boxes without ways would like to be. Nothing: there are ways in it.
fn layer(row: &Row) -> Option<f32> {
    let Row::Boxes(boxes) = row else { return None };
    let loose = boxes.iter().all(|b| b.join == Join::Beside);
    let count = boxes.len().max(2) as f32;
    loose.then_some(count * BOX + (count - 1.0) * BESIDE)
}

/// Rows without ways right above each other are layers: they lie on each other, equally wide.
fn stack(rows: &[Row], nth: usize) -> Option<f32> {
    let own = layer(rows.get(nth)?)?;
    let above = rows[..nth].iter().rev().map_while(layer);
    let below = rows[nth + 1..].iter().map_while(layer);
    let others = above.chain(below).reduce(f32::max)?;
    Some(own.max(others))
}

impl Plan {
    /// How long it takes until everything is there.
    fn coming(&self) -> Duration {
        STEP * self.turns as u32 + COMING
    }

    /// How long the whole film is.
    fn whole(&self) -> Duration {
        let round = self.trips as f32 * TRIP + PAUSE;
        let rounds = if self.trips == 0 { 0 } else { ROUNDS };
        self.coming() + Duration::from_secs_f32(round) * rounds
    }

    fn of(rows: &[Row], room: f32) -> Self {
        let wide = room.min(WIDEST);
        let mut plan = Self::default();
        let (mut y, mut turn) = (0.0, 0);
        let mut stacked = false;
        for (nth, row) in rows.iter().enumerate() {
            let boxes = match row {
                Row::Heading(words) => {
                    y += if nth == 0 { 0.0 } else { 22.0 };
                    let name = lines_of(words, BODY, theme::STRONG, wide);
                    let high = name.len() as f32 * BODY * LINE;
                    plan.spots.push(Spot {
                        at: Rectangle::new(Point::new(0.0, y), Size::new(wide, high)),
                        name,
                        note: Vec::new(),
                        marked: false,
                        heading: true,
                        way: None,
                        turn,
                        trips: 0,
                        art: None,
                        beside: false,
                    });
                    y += high + 8.0;
                    stacked = false;
                    continue;
                }
                Row::Boxes(boxes) => boxes,
            };
            let gap = |join: Join| if join == Join::Beside { BESIDE } else { WAY };
            let gaps: f32 = boxes.iter().skip(1).map(|b| gap(b.join)).sum();
            let alone = boxes.len() == 1;
            let stack = stack(rows, nth).map(|w| w.min(wide));
            let each = (stack.unwrap_or(wide) - gaps) / boxes.len() as f32;
            let each = if stack.is_some() { each } else { each.min(BOX) };
            let down = !alone && each < NARROW;
            let across = if stack.is_some() && !down {
                each
            } else if alone {
                wide.min(2.0 * BOX)
            } else if down {
                wide.min(1.6 * BOX)
            } else {
                each
            };
            let after_heading =
                matches!(nth.checked_sub(1).map(|i| &rows[i]), Some(Row::Heading(_)));
            if nth > 0 && !after_heading {
                // Rows of one box are layers: they lie on each other.
                y += if stack.is_some() && stacked {
                    5.0
                } else {
                    22.0
                };
            }
            let text: Vec<_> = boxes
                .iter()
                .map(|b| {
                    let beside = stack.is_some() && b.art.is_some();
                    let taken = if beside { SMALL_ART.width + AIR } else { 0.0 };
                    let room = across - 2.0 * AIR - 2.0 * taken;
                    let name = lines_of(&b.name, BODY, theme::STRONG, room);
                    (name, lines_of(&b.note, SMALL, theme::TEXT, room))
                })
                .collect();
            let above = stack.is_none() && boxes.iter().any(|b| b.art.is_some());
            let above = if above { ART.height } else { 0.0 };
            let high = |(name, note): &(Vec<String>, Vec<String>)| {
                above + (name.len() as f32 * BODY + note.len() as f32 * SMALL) * LINE + 1.6 * AIR
            };
            let highest = text.iter().map(high).fold(0.0, f32::max);
            let mut x = 0.0;
            let mut trips = 0;
            let mut before: Option<Rectangle> = None;
            for (b, text) in boxes.iter().zip(text) {
                let tall = if down { high(&text) } else { highest };
                if before.is_some() {
                    let gap = gap(b.join);
                    if down {
                        y += gap * 0.75;
                    } else {
                        x += gap;
                    }
                }
                if before.is_none() || b.join != Join::Beside {
                    turn += 1;
                    trips += usize::from(before.is_some());
                }
                let at = Rectangle::new(Point::new(x, y), Size::new(across, tall));
                let way = before.filter(|_| b.join != Join::Beside).map(|from| {
                    let broken = b.join == Join::Broken;
                    if down {
                        let x = from.center_x();
                        (
                            Point::new(x, from.y + from.height + 4.0),
                            Point::new(x, at.y - 4.0),
                            broken,
                        )
                    } else {
                        let y = from.center_y();
                        (
                            Point::new(from.x + from.width + 5.0, y),
                            Point::new(at.x - 5.0, y),
                            broken,
                        )
                    }
                });
                plan.spots.push(Spot {
                    at,
                    name: text.0,
                    note: text.1,
                    marked: b.marked,
                    heading: false,
                    way,
                    turn,
                    trips,
                    art: b.art.as_deref().and_then(kubatlas_content::art::file),
                    beside: stack.is_some(),
                });
                before = Some(at);
                if down {
                    y += tall;
                } else {
                    x += across;
                }
            }
            if !down {
                y += highest;
            }
            stacked = stack.is_some();
            plan.trips = plan.trips.max(trips);
        }
        plan.turns = turn;
        plan.size = Size::new(room, y + 2.0);
        plan
    }
}

struct State {
    key: u64,
    start: Option<Instant>,
    /// How long it has been playing. Nothing: all of it is there.
    gone: Option<Duration>,
    plan: Plan,
    known: Option<(Vec<Row>, f32)>,
    /// The pointer is over it.
    over: bool,
}

pub struct Sketch {
    rows: Vec<Row>,
    colors: Colors,
    key: u64,
}

/// `key` says which picture it is: another one plays from the beginning.
pub fn sketch(colors: Colors, key: u64, rows: Vec<Row>) -> Sketch {
    Sketch { rows, colors, key }
}

impl Sketch {
    fn fresh(&self) -> State {
        State {
            key: self.key,
            start: None,
            gone: Some(Duration::ZERO),
            plan: Plan::default(),
            known: None,
            over: false,
        }
    }

    fn drawn(&self, frame: &mut Frame, plan: &Plan, gone: Option<Duration>) {
        let c = self.colors;
        let clock = Clock::of(plan, gone);
        let share = |turn, late| clock.share(turn, late);
        for spot in &plan.spots {
            let there = share(spot.turn, if spot.way.is_some() { 0.16 } else { 0.0 });
            if let Some((from, to, broken)) = spot.way {
                let on = share(spot.turn, 0.0);
                let tone = if broken { c.bad } else { c.soft };
                let end = from + (to - from) * if broken { on * 0.42 } else { on };
                if on > 0.0 {
                    let line = Stroke::default().with_color(tone).with_width(1.8);
                    frame.stroke(&Path::line(from, end), line);
                    let along = to - from;
                    let long = along.x.hypot(along.y).max(1.0);
                    let ahead = along * (1.0 / long);
                    let aside = Vector::new(-ahead.y, ahead.x);
                    if broken {
                        let line = Stroke::default()
                            .with_color(tone.scale_alpha(there))
                            .with_width(2.2);
                        let at = from + along * 0.68;
                        for way in [-1.0, 1.0] {
                            let arm = ahead * 4.5 + aside * (4.5 * way);
                            frame.stroke(&Path::line(at - arm, at + arm), line);
                        }
                    } else {
                        let head = Path::new(|p| {
                            p.move_to(end);
                            p.line_to(end - ahead * 8.0 + aside * 4.5);
                            p.line_to(end - ahead * 8.0 - aside * 4.5);
                            p.close();
                        });
                        frame.fill(&head, tone);
                    }
                    if let Some(on) = clock.parcel(spot.trips) {
                        // At a broken way it turns back.
                        let (at, fades) = if broken {
                            ((on * std::f32::consts::PI).sin() * 0.45, 1.0)
                        } else {
                            (on * on * (3.0 - 2.0 * on), (on * 8.0).min((1.0 - on) * 8.0))
                        };
                        let half = if broken { 4.0 } else { 5.0 };
                        let corner = from + along * at - Vector::new(half, half);
                        let size = Size::new(2.0 * half, 2.0 * half);
                        let shape = Path::rounded_rectangle(corner, size, 2.5.into());
                        let tone = if broken { c.bad } else { c.hue.bar };
                        frame.fill(&shape, tone.scale_alpha(fades.clamp(0.0, 1.0)));
                    }
                }
            }
            if there <= 0.0 {
                continue;
            }
            let lift = (1.0 - there) * 6.0;
            let at = Rectangle {
                y: spot.at.y + lift,
                ..spot.at
            };
            if spot.heading {
                let ink = (BODY, true, c.text.scale_alpha(there));
                written(frame, &spot.name, at.position(), false, ink);
                continue;
            }
            let (back, edge, name) = if spot.marked {
                (c.hue.wash, c.hue.bar, c.hue.ink)
            } else {
                (c.side, c.line, c.text)
            };
            let high = (spot.name.len() as f32 * BODY + spot.note.len() as f32 * SMALL) * LINE;
            let shape = Path::rounded_rectangle(at.position(), at.size(), theme::RADIUS.into());
            frame.fill(&shape, back.scale_alpha(there));
            let line = Stroke::default()
                .with_color(edge.scale_alpha(there))
                .with_width(if spot.marked { 1.6 } else { 1.0 });
            frame.stroke(&shape, line);
            let above = if spot.art.is_some() && !spot.beside {
                ART.height
            } else {
                0.0
            };
            let top = Point::new(at.center_x(), at.center_y() - (high - above) / 2.0);
            let ink = (BODY, true, name.scale_alpha(there));
            let below = written(frame, &spot.name, top, true, ink);
            let ink = (SMALL, false, c.soft.scale_alpha(there));
            written(frame, &spot.note, below, true, ink);
        }
    }

    /// The drawings, which lie over the boxes.
    fn hung(&self, renderer: &mut Renderer, plan: &Plan, gone: Option<Duration>, seen: Rectangle) {
        let clock = Clock::of(plan, gone);
        for spot in &plan.spots {
            let Some(file) = spot.art else { continue };
            let there = clock.share(spot.turn, if spot.way.is_some() { 0.16 } else { 0.0 });
            if there <= 0.0 {
                continue;
            }
            let broken = spot.way.is_some_and(|(.., broken)| broken);
            let hop = if broken || plan.trips == 0 || spot.beside {
                0.0
            } else {
                clock.hop(spot.trips)
            };
            let (size, corner) = if spot.beside {
                let y = spot.at.center_y() - SMALL_ART.height / 2.0;
                (SMALL_ART, Point::new(spot.at.x + AIR, y))
            } else {
                let x = spot.at.center_x() - ART.width / 2.0;
                (ART, Point::new(x, spot.at.y + AIR * 0.6))
            };
            // It drops into its place from above.
            let corner = corner - Vector::new(0.0, (1.0 - there) * 14.0 + hop);
            let bounds = Rectangle::new(corner, size);
            let svg = Svg::new(Handle::from_memory(file)).opacity(there);
            renderer.draw_svg(svg, bounds, seen);
        }
    }
}

/// Lines below each other from `at` on. Gives back where the next one would begin.
fn written(
    frame: &mut Frame,
    lines: &[String],
    mut at: Point,
    centred: bool,
    (size, bold, color): (f32, bool, Color),
) -> Point {
    use iced::advanced::text::Alignment;
    for line in lines {
        frame.fill_text(Text {
            content: line.clone(),
            position: at + Vector::new(0.0, size * LINE / 2.0),
            color,
            size: size.into(),
            font: if bold { theme::STRONG } else { theme::TEXT },
            align_x: if centred {
                Alignment::Center
            } else {
                Alignment::Left
            },
            align_y: alignment::Vertical::Center,
            ..Text::default()
        });
        at.y += size * LINE;
    }
    at
}

impl<Message> Widget<Message, Theme, Renderer> for Sketch {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.fresh())
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.key != self.key {
            *state = self.fresh();
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        let room = limits.max().width;
        let same = |(rows, wide): &(Vec<Row>, f32)| *rows == self.rows && *wide == room;
        if !state.known.as_ref().is_some_and(same) {
            state.plan = Plan::of(&self.rows, room);
            state.known = Some((self.rows.clone(), room));
        }
        layout::Node::new(state.plan.size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        if pressed && cursor.is_over(layout.bounds()) {
            state.start = None;
            state.gone = Some(Duration::ZERO);
            shell.capture_event();
            shell.request_redraw();
        }
        let Some(at) = frame(event) else { return };
        let over = cursor.is_over(layout.bounds());
        if over && !state.over && state.gone.is_none() && state.plan.trips > 0 && !still() {
            let there = state.plan.coming();
            state.gone = Some(there);
            state.start = at.checked_sub(there);
        }
        state.over = over;
        if state.gone.is_none() {
            return;
        }
        if still() {
            state.gone = None;
            return;
        }
        // It begins when somebody can see it.
        let bounds = layout.bounds();
        if state.start.is_none()
            && bounds.y + bounds.height.min(120.0) > viewport.y + viewport.height
        {
            return;
        }
        let gone = at.saturating_duration_since(*state.start.get_or_insert(at));
        state.gone = (gone < state.plan.whole()).then_some(gone);
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.intersection(viewport).is_none() {
            return;
        }
        let state = tree.state.downcast_ref::<State>();
        let mut frame = Frame::new(renderer, bounds.size());
        let gone = state.gone.filter(|_| !still());
        self.drawn(&mut frame, &state.plan, gone);
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
            let seen = Rectangle::new(Point::ORIGIN, bounds.size()).expand(HOP);
            self.hung(renderer, &state.plan, gone, seen);
        });
    }
}

impl<'a, Message: 'a> From<Sketch> for Element<'a, Message> {
    fn from(sketch: Sketch) -> Self {
        Self::new(sketch)
    }
}

#[cfg(test)]
mod tests {
    use kubatlas_content::{Language, Lesson};

    use super::*;

    #[test]
    fn everything_stays_inside_at_every_width() {
        let mut long_ones = Vec::new();
        for lesson in Lesson::built_in() {
            for picture in lesson.pieces().filter_map(|p| p.picture.as_ref()) {
                for language in Language::ALL {
                    for wide in [240.0, 330.0, 520.0, 900.0] {
                        let plan = Plan::of(&picture.rows(language), wide);
                        for spot in &plan.spots {
                            let end = spot.at.x + spot.at.width;
                            assert!(end <= wide + 0.5, "{} at {wide}", lesson.id);
                            assert!(spot.at.y + spot.at.height <= plan.size.height + 0.5);
                            let room = spot.at.width - if spot.heading { 0.0 } else { AIR };
                            for name in &spot.name {
                                let long = width_in(name, BODY, theme::STRONG);
                                if long > room {
                                    long_ones.push(format!("{}: {name} at {wide}", lesson.id));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(long_ones.is_empty(), "{long_ones:#?}");
    }
}
