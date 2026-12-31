//! Pictures in lessons: a scene in the world of the course, see `kubatlas_content::scene`. The
//! first thing is there, the carrier sets out, and what it comes to appears. It goes a few rounds
//! and rests. A click plays it once more, and the pointer over it sends the carrier off again.

use iced::time::{Duration, Instant};

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::svg::{Handle, Renderer as _, Svg};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, renderer};
use iced::widget::canvas::{Frame, Text};
use iced::{
    Color, Element, Event, Length, Point, Radians, Rectangle, Renderer, Size, Theme, Vector,
    alignment,
};
use kubatlas_content::picture::Row;
use kubatlas_content::scene::{self, Kind, LINE, Look, Scene, World};

use crate::smooth::{ease, frame, still};
use crate::theme::{self, Colors};
use crate::view::width_in;

/// How long a thing takes to appear, and how far from above it comes.
const COMING: f32 = 0.24;
const DROP: f32 = 16.0;
/// Things that wait for nobody come one after the other.
const NEXT: f32 = 0.07;
/// When the carrier sets out for the first time, and how often it goes.
const SETS_OUT: f32 = 0.35;
const ROUNDS: f32 = 4.0;

/// Everything of a picture that does not change while it plays.
struct Ready {
    rows: Vec<Row>,
    room: f32,
    dark: bool,
    scene: Scene,
    ground: Handle,
    things: Vec<Option<Handle>>,
    /// The carrier, looking to the right and to the left.
    hero: [Handle; 2],
}

struct State {
    key: u64,
    start: Option<Instant>,
    /// How long it has been playing. Nothing: all of it is there, and the carrier rests.
    gone: Option<Duration>,
    ready: Option<Ready>,
    /// The pointer is over it.
    over: bool,
}

pub struct Sketch {
    rows: Vec<Row>,
    lesson: String,
    colors: Colors,
    key: u64,
}

/// `key` says which picture it is: another one plays from the beginning.
pub fn sketch(colors: Colors, key: u64, lesson: &str, rows: Vec<Row>) -> Sketch {
    Sketch {
        rows,
        lesson: lesson.to_owned(),
        colors,
        key,
    }
}

fn look(kind: Kind) -> (f32, iced::Font) {
    match kind {
        Kind::Note => (scene::NOTE, theme::TEXT),
        _ => (scene::NAME, theme::STRONG),
    }
}

fn measured(words: &str, kind: Kind) -> f32 {
    let (size, font) = look(kind);
    width_in(words, size, font)
}

/// The same drawing, looking to the other side.
fn turned(svg: &str) -> String {
    svg.replacen('>', "><g transform=\"translate(80 0) scale(-1 1)\">", 1)
        .replace("</svg>", "</g></svg>")
}

impl Ready {
    fn of(sketch: &Sketch, room: f32) -> Self {
        let dark = sketch.dark();
        let world = World::of(&sketch.lesson);
        let seed = format!("{}{}", sketch.lesson, sketch.key % 100);
        let look = if dark { Look::Night } else { Look::Day };
        let scene = Scene::of(&sketch.rows, world, &seed, room, look, measured);
        let svg = |words: String| Handle::from_memory(words.into_bytes());
        let hero = world.hero();
        Self {
            rows: sketch.rows.clone(),
            room,
            dark,
            ground: svg(scene.ground.clone()),
            things: scene
                .things
                .iter()
                .map(|t| t.art.map(Handle::from_memory))
                .collect(),
            hero: [svg(hero.to_owned()), svg(turned(hero))],
            scene,
        }
    }

    /// How long the whole film is.
    fn whole(&self) -> f32 {
        let rounds = self.scene.trips.iter().map(|t| t.round() * ROUNDS);
        SETS_OUT + rounds.fold(COMING, f32::max)
    }
}

/// How far something has come, from 0 to 1, if the carrier passes `after` ways before it.
fn come(gone: Option<f32>, after: usize, nth: usize) -> f32 {
    let Some(gone) = gone else { return 1.0 };
    let begins = if after == 0 {
        nth as f32 * NEXT
    } else {
        SETS_OUT + scene::PACE * (after as f32 - 0.35)
    };
    ease((gone - begins) / COMING)
}

impl Sketch {
    fn dark(&self) -> bool {
        self.colors.ground.r < 0.5
    }

    fn fresh(&self) -> State {
        State {
            key: self.key,
            start: None,
            gone: Some(Duration::ZERO),
            ready: None,
            over: false,
        }
    }

    fn words(&self, frame: &mut Frame, scene: &Scene, gone: Option<f32>) {
        use iced::advanced::text::Alignment;
        let c = self.colors;
        for (nth, words) in scene.words.iter().enumerate() {
            let there = come(gone, words.after, nth / 2);
            if there <= 0.0 {
                continue;
            }
            let (size, font) = look(words.kind);
            let color = match words.kind {
                Kind::Marked => c.hue.ink,
                Kind::Note => c.soft,
                _ => c.text,
            };
            let align_x = if words.kind == Kind::Heading {
                Alignment::Left
            } else {
                Alignment::Center
            };
            for (nth, line) in words.lines.iter().enumerate() {
                let y = words.top + size * LINE * (nth as f32 + 0.5);
                frame.fill_text(Text {
                    content: line.clone(),
                    position: Point::new(words.x, y),
                    color: Color { a: there, ..color },
                    size: size.into(),
                    font,
                    align_x,
                    align_y: alignment::Vertical::Center,
                    ..Text::default()
                });
            }
        }
    }

    fn heroes(&self, renderer: &mut Renderer, ready: &Ready, gone: Option<f32>, seen: Rectangle) {
        let flies = World::of(&self.lesson).flies();
        let (wide, high) = scene::HERO;
        for trip in &ready.scene.trips {
            let time = gone.map_or(0.0, |g| (g - SETS_OUT).max(0.0));
            let mut hero = trip.hero(time);
            if time == 0.0 {
                // It waits, or rests from its rounds.
                hero.seen = 1.0;
            }
            let swing = (time * 11.0).sin();
            let (lift, tilt) = match (hero.moves, flies) {
                (_, true) => (swing * 3.0, 0.0),
                (true, false) => (swing.abs() * 3.0, swing * 0.06),
                (false, false) => (0.0, 0.0),
            };
            let corner = Point::new(hero.at.0 - wide / 2.0, hero.at.1 - high / 2.0 - lift);
            let svg = Svg::new(ready.hero[usize::from(hero.left)].clone())
                .opacity(hero.seen)
                .rotation(Radians(tilt));
            renderer.draw_svg(svg, Rectangle::new(corner, Size::new(wide, high)), seen);
        }
    }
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
        let room = limits.max().width.min(scene::WIDEST);
        let same = |r: &Ready| r.rows == self.rows && r.room == room && r.dark == self.dark();
        let ready = match state.ready.take().filter(same) {
            Some(ready) => ready,
            None => Ready::of(self, room),
        };
        let (_, high) = ready.scene.size;
        state.ready = Some(ready);
        layout::Node::new(Size::new(limits.max().width, high))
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
        if over && !state.over && state.gone.is_none() && !still() {
            // Everything is there already, only the carrier goes once more.
            let ways = state.ready.iter().flat_map(|r| &r.scene.trips);
            let round = ways.map(scene::Trip::round).fold(0.0, f32::max);
            let there = Duration::from_secs_f32(SETS_OUT + round);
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
        let whole = state.ready.as_ref().map_or(0.0, Ready::whole);
        state.gone = (gone.as_secs_f32() < whole).then_some(gone);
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
        let Some(ready) = &state.ready else { return };
        let gone = state.gone.filter(|_| !still()).map(|g| g.as_secs_f32());
        let (wide, high) = ready.scene.size;
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            let seen = Rectangle::new(Point::ORIGIN, Size::new(wide, high));
            renderer.draw_svg(Svg::new(ready.ground.clone()), seen, seen);
            for (nth, (thing, handle)) in ready.scene.things.iter().zip(&ready.things).enumerate() {
                let there = come(gone, thing.after, nth);
                let Some(handle) = handle.as_ref().filter(|_| there > 0.0) else {
                    continue;
                };
                let [x, y, w, h] = thing.at;
                let corner = Point::new(x, y - (1.0 - there) * DROP);
                let svg = Svg::new(handle.clone()).opacity(there);
                renderer.draw_svg(svg, Rectangle::new(corner, Size::new(w, h)), seen);
            }
            self.heroes(renderer, ready, gone, seen);
            let mut frame = Frame::new(renderer, seen.size());
            self.words(&mut frame, &ready.scene, gone);
            renderer.draw_geometry(frame.into_geometry());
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
    fn no_word_is_longer_than_its_place() {
        let mut long_ones = Vec::new();
        for lesson in Lesson::built_in() {
            let world = World::of(&lesson.id);
            for picture in lesson.pieces().filter_map(|p| p.picture.as_ref()) {
                for language in Language::ALL {
                    for room in [240.0, 330.0, 520.0, 760.0] {
                        let rows = picture.rows(language);
                        let s = Scene::of(&rows, world, &lesson.id, room, Look::Day, measured);
                        for words in &s.words {
                            for line in &words.lines {
                                let long = measured(line, words.kind);
                                let (left, right) = if words.kind == Kind::Heading {
                                    (words.x, words.x + long)
                                } else {
                                    (words.x - long / 2.0, words.x + long / 2.0)
                                };
                                if left < 0.0 || right > room {
                                    long_ones.push(format!("{}: {line} at {room}", lesson.id));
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
