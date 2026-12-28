//! Widgets that move softly: a button whose colours flow, a mark that glides to what is chosen, a
//! bar that grows. A new frame is asked for only while something is still on its way.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{
    Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, overlay, renderer,
};
use iced::widget::canvas;
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Point, Rectangle, Renderer, Size,
    Theme, Vector, border, touch, window,
};

use crate::icon::Play;
use crate::theme::{self, Colors, Look, Paint};

/// How long a colour or a mark is on its way.
const QUICK: Duration = Duration::from_millis(170);
/// How long a bar grows.
const CALM: Duration = Duration::from_millis(550);

/// Whether nothing is to move: some people get dizzy.
static STILL: AtomicBool = AtomicBool::new(false);

pub fn keep_still(still: bool) {
    STILL.store(still, Ordering::Relaxed);
}

pub fn still() -> bool {
    STILL.load(Ordering::Relaxed)
}

/// Fast at first and soft at the end.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Something that can be halfway to something else.
pub trait Between: Copy + PartialEq {
    fn between(self, to: Self, t: f32) -> Self;
}

impl Between for f32 {
    fn between(self, to: Self, t: f32) -> Self {
        mix(self, to, t)
    }
}

impl Between for Color {
    fn between(self, to: Self, t: f32) -> Self {
        // A colour that cannot be seen has no tone of its own to come from.
        let a = if self.a == 0.0 {
            Self { a: 0.0, ..to }
        } else {
            self
        };
        let b = if to.a == 0.0 {
            Self { a: 0.0, ..self }
        } else {
            to
        };
        Self {
            r: mix(a.r, b.r, t),
            g: mix(a.g, b.g, t),
            b: mix(a.b, b.b, t),
            a: mix(a.a, b.a, t),
        }
    }
}

impl Between for Paint {
    fn between(self, to: Self, t: f32) -> Self {
        Self {
            back: self.back.between(to.back, t),
            text: self.text.between(to.text, t),
            edge: self.edge.between(to.edge, t),
            lift: self.lift.between(to.lift, t),
        }
    }
}

impl Between for Rectangle {
    fn between(self, to: Self, t: f32) -> Self {
        Self {
            x: mix(self.x, to.x, t),
            y: mix(self.y, to.y, t),
            width: mix(self.width, to.width, t),
            height: mix(self.height, to.height, t),
        }
    }
}

/// A value on its way to another one.
#[derive(Debug, Clone, Copy)]
struct Glide<T> {
    way: Option<(T, T, Instant)>,
    now: Option<T>,
}

impl<T> Default for Glide<T> {
    fn default() -> Self {
        Self {
            way: None,
            now: None,
        }
    }
}

impl<T: Between> Glide<T> {
    /// Heads for `to`. Says whether another frame is needed. The very first value is simply there.
    fn step(&mut self, to: T, at: Instant, time: Duration) -> bool {
        let here = *self.now.get_or_insert(to);
        let aim = self.way.map_or(here, |(_, aim, _)| aim);
        if aim != to {
            self.way = Some((here, to, at));
        }
        if let Some((from, to, start)) = self.way {
            let gone = at.saturating_duration_since(start).as_secs_f32();
            let t = if still() {
                1.0
            } else {
                gone / time.as_secs_f32()
            };
            self.now = Some(from.between(to, ease(t)));
            if t >= 1.0 {
                self.now = Some(to);
                self.way = None;
            }
        }
        self.way.is_some()
    }

    fn get(&self, or: T) -> T {
        self.now.unwrap_or(or)
    }
}

/// The moment of a frame, if this event is one.
pub fn frame(event: &Event) -> Option<Instant> {
    match event {
        Event::Window(window::Event::RedrawRequested(at)) => Some(*at),
        _ => None,
    }
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, back: Color, edge: Border) {
    if bounds.width > 0.0 && bounds.height > 0.0 && (back.a > 0.0 || edge.color.a > 0.0) {
        let quad = renderer::Quad {
            bounds,
            border: edge,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, Background::Color(back));
    }
}

/// What only says that something is going on needs no more than thirty frames a second.
const UNHURRIED: Duration = Duration::from_millis(33);

/// A button whose colours flow from one state to the next.
pub struct Press<'a, Message> {
    content: Element<'a, Message>,
    colors: Colors,
    look: Look,
    message: Option<Message>,
    padding: Padding,
    width: Length,
    height: Length,
    radius: f32,
    seen: f32,
}

#[derive(Default)]
struct PressState {
    down: bool,
    over: bool,
    paint: Glide<Paint>,
}

pub fn press<'a, Message>(
    colors: Colors,
    look: Look,
    content: impl Into<Element<'a, Message>>,
) -> Press<'a, Message> {
    Press {
        content: content.into(),
        colors,
        look,
        message: None,
        padding: Padding::from([10, 18]),
        width: Length::Shrink,
        height: Length::Shrink,
        radius: theme::ROUND,
        seen: 1.0,
    }
}

impl<Message> Press<'_, Message> {
    pub fn on_press(mut self, message: impl Into<Option<Message>>) -> Self {
        self.message = message.into();
        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// How much of it is seen, from 0 to 1.
    pub fn seen(mut self, seen: f32) -> Self {
        self.seen = seen;
        self
    }

    fn paint(&self, state: &PressState) -> Paint {
        let on = self.message.is_some();
        theme::paint(self.colors, self.look, on, state.over && on, state.down)
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Press<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PressState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(PressState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::padded(limits, self.width, self.height, self.padding, |limits| {
            let content = self.content.as_widget_mut();
            content.layout(&mut tree.children[0], renderer, limits)
        })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(inner) = layout.children().next() {
                let content = self.content.as_widget_mut();
                content.operate(&mut tree.children[0], inner, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(inner) = layout.children().next() {
            let content = self.content.as_widget_mut();
            content.update(
                &mut tree.children[0],
                event,
                inner,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        let state = tree.state.downcast_mut::<PressState>();
        let over = cursor.is_over(layout.bounds());
        if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if over && self.message.is_some() =>
                {
                    state.down = true;
                    shell.request_redraw();
                    shell.capture_event();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
                    if state.down =>
                {
                    state.down = false;
                    if let (true, Some(message)) = (over, &self.message) {
                        shell.publish(message.clone());
                    }
                    shell.request_redraw();
                    shell.capture_event();
                }
                Event::Touch(touch::Event::FingerLost { .. }) => state.down = false,
                _ => {}
            }
        }
        if state.over != over {
            state.over = over;
            if let (true, true, Some(inner)) =
                (over, self.message.is_some(), layout.children().next())
            {
                let content = self.content.as_widget_mut();
                content.operate(&mut tree.children[0], inner, renderer, &mut Play);
            }
            shell.request_redraw();
        }
        if let Some(at) = frame(event) {
            let paint = self.paint(state);
            if state.paint.step(paint, at, QUICK) {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<PressState>();
        let mut paint = state.paint.get(self.paint(state));
        for color in [&mut paint.back, &mut paint.text, &mut paint.edge] {
            color.a *= self.seen;
        }
        paint.lift *= self.seen;
        let edge = Border {
            color: paint.edge,
            width: if paint.edge.a > 0.0 { 1.0 } else { 0.0 },
            radius: border::radius(self.radius),
        };
        let shadow = self.colors.shadow;
        let quad = renderer::Quad {
            bounds: layout.bounds(),
            border: edge,
            shadow: iced::Shadow {
                color: shadow.scale_alpha(if self.look == Look::Card {
                    0.45 + 0.55 * paint.lift
                } else {
                    paint.lift
                }),
                offset: Vector::new(0.0, 2.0 + 6.0 * paint.lift),
                blur_radius: 12.0 + 14.0 * paint.lift,
            },
            ..renderer::Quad::default()
        };
        if paint.back.a > 0.0 || paint.edge.a > 0.0 {
            renderer.fill_quad(quad, Background::Color(paint.back));
        }
        if let Some(inner) = layout.children().next() {
            let style = renderer::Style {
                text_color: paint.text,
            };
            let content = self.content.as_widget();
            content.draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                inner,
                cursor,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.message.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message: Clone + 'a> From<Press<'a, Message>> for Element<'a, Message> {
    fn from(press: Press<'a, Message>) -> Self {
        Self::new(press)
    }
}

/// What shows which one is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// A pill in the colour of the accent, in a hollow.
    Pill,
    /// A soft field behind a line of a list.
    Field,
}

/// A row or a column in which a mark glides to the chosen one.
pub struct Choice<'a, Message> {
    content: Element<'a, Message>,
    colors: Colors,
    chosen: Option<usize>,
    mark: Mark,
}

/// `content` is the row or the column itself: its children are what can be chosen.
pub fn choice<'a, Message>(
    colors: Colors,
    chosen: Option<usize>,
    mark: Mark,
    content: impl Into<Element<'a, Message>>,
) -> Choice<'a, Message> {
    Choice {
        content: content.into(),
        colors,
        chosen,
        mark,
    }
}

impl<Message> Choice<'_, Message> {
    /// The place of the chosen one, from the corner of the whole.
    fn place(&self, layout: Layout<'_>) -> Option<Rectangle> {
        let corner = layout.bounds().position();
        let chosen = layout.children().nth(self.chosen?)?;
        Some(chosen.bounds() - Vector::new(corner.x, corner.y))
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Choice<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Glide<Rectangle>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Glide::<Rectangle>::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(at) = frame(event) {
            let glide = tree.state.downcast_mut::<Glide<Rectangle>>();
            match self.place(layout) {
                Some(place) => {
                    if glide.step(place, at, QUICK) {
                        shell.request_redraw();
                    }
                }
                None => *glide = Glide::default(),
            }
        }
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let place = self.place(layout).map(|place| {
            let glide = tree.state.downcast_ref::<Glide<Rectangle>>();
            let corner = layout.bounds().position();
            glide.get(place) + Vector::new(corner.x, corner.y)
        });
        let c = self.colors;
        if let Some(place) = place {
            let (back, radius) = match self.mark {
                Mark::Pill => (c.hue.fill, theme::ROUND),
                Mark::Field => (c.hue.wash, theme::RADIUS),
            };
            fill(renderer, place, back, border::rounded(radius));
        }
        let content = self.content.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
}

impl<'a, Message: 'a> From<Choice<'a, Message>> for Element<'a, Message> {
    fn from(choice: Choice<'a, Message>) -> Self {
        Self::new(choice)
    }
}

/// A bar that grows to its share, or runs to and fro while nobody knows how long it takes.
pub struct Meter {
    share: Option<f32>,
    back: Color,
    tone: Color,
    height: f32,
}

pub fn meter(share: f32, back: Color, tone: Color, height: f32) -> Meter {
    Meter {
        share: Some(share.clamp(0.0, 1.0)),
        back,
        tone,
        height,
    }
}

/// The bar for work without a known end.
pub fn running(back: Color, tone: Color, height: f32) -> Meter {
    Meter {
        share: None,
        back,
        tone,
        height,
    }
}

#[derive(Default)]
struct MeterState {
    share: Glide<f32>,
    since: Option<Instant>,
    /// Where the running part is, from 0 to 1.
    at: f32,
}

impl<Message> Widget<Message, Theme, Renderer> for Meter {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<MeterState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(MeterState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, self.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let Some(at) = frame(event) else { return };
        let state = tree.state.downcast_mut::<MeterState>();
        let moving = if let Some(share) = self.share {
            state.since = None;
            state.share.step(share, at, CALM)
        } else {
            let since = *state.since.get_or_insert(at);
            // Resting in the middle it still says that something is going on.
            state.at = if still() {
                0.35
            } else {
                (at.saturating_duration_since(since).as_secs_f32() / 1.4).fract()
            };
            !still()
        };
        if moving && self.share.is_none() {
            shell.request_redraw_at(at + UNHURRIED);
        } else if moving {
            shell.request_redraw();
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
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<MeterState>();
        let whole = layout.bounds();
        let round = border::rounded(self.height / 2.0);
        fill(renderer, whole, self.back, round);
        let (from, to) = match self.share {
            Some(share) => (0.0, state.share.get(share)),
            None => {
                let head = ease(state.at) * 1.35;
                (head - 0.35, head)
            }
        };
        let (from, to) = (from.max(0.0), to.min(1.0));
        if to <= from {
            return;
        }
        // Never narrower than its own round ends.
        let width = (whole.width * (to - from))
            .max(self.height)
            .min(whole.width);
        let x = (whole.x + whole.width * from).min(whole.x + whole.width - width);
        let part = Rectangle::new(Point::new(x, whole.y), Size::new(width, self.height));
        fill(renderer, part, self.tone, round);
    }
}

impl<'a, Message: 'a> From<Meter> for Element<'a, Message> {
    fn from(meter: Meter) -> Self {
        Self::new(meter)
    }
}

/// A share as a ring that closes. What stands in it is put over it.
pub struct Ring {
    /// From 0 to 1; `None` turns, for work without a known end.
    pub share: Option<f32>,
    pub back: Color,
    pub tone: Color,
    pub thick: f32,
}

#[derive(Debug, Default)]
pub struct RingState {
    share: Glide<f32>,
    since: Option<Instant>,
    turn: f32,
}

impl<Message> canvas::Program<Message> for Ring {
    type State = RingState;

    fn update(
        &self,
        state: &mut RingState,
        event: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let at = frame(event)?;
        let moving = if let Some(share) = self.share {
            // It closes from nothing when it comes.
            state
                .share
                .now
                .get_or_insert(if still() { share } else { 0.0 });
            state.share.step(share, at, CALM)
        } else {
            let since = *state.since.get_or_insert(at);
            state.turn = (at.saturating_duration_since(since).as_secs_f32() / 1.1).fract();
            !still()
        };
        if self.share.is_none() {
            return moving.then(|| canvas::Action::request_redraw_at(at + UNHURRIED));
        }
        moving.then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        state: &RingState,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use std::f32::consts::{FRAC_PI_2, TAU};
        let mut drawing = canvas::Frame::new(renderer, bounds.size());
        let middle = drawing.center();
        let radius = (bounds.width.min(bounds.height) - self.thick) / 2.0;
        let line = |color| {
            canvas::Stroke::default()
                .with_width(self.thick)
                .with_color(color)
                .with_line_cap(canvas::LineCap::Round)
        };
        drawing.stroke(&canvas::Path::circle(middle, radius), line(self.back));
        let (from, share) = match self.share {
            Some(share) => (0.0, state.share.get(if still() { share } else { 0.0 })),
            None => (state.turn, 0.28),
        };
        if share > 0.0 {
            let start = from * TAU - FRAC_PI_2;
            let arc = canvas::Path::new(|p| {
                p.arc(canvas::path::Arc {
                    center: middle,
                    radius,
                    start_angle: iced::Radians(start),
                    end_angle: iced::Radians(start + TAU * share.min(0.9999)),
                });
            });
            drawing.stroke(&arc, line(self.tone));
        }
        vec![drawing.into_geometry()]
    }
}

/// The wheel of a ship at the right of a cover, with its handles. It turns into its place.
pub struct Wheel {
    /// From 0 to 1 while the page comes.
    pub t: f32,
    pub ink: Color,
    /// Leaves room at the right for the ring with the numbers.
    pub aside: bool,
}

impl<Message> canvas::Program<Message> for Wheel {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        const SPOKES: usize = 8;
        let mut drawing = canvas::Frame::new(renderer, bounds.size());
        let size = bounds.height;
        let from_right = if self.aside { 1.55 } else { 0.72 };
        let middle = Point::new(bounds.width - size * from_right, size * 0.56);
        let turn = (1.0 - self.t) * 0.6 + 0.2;
        let at = |i: usize, by: f32| {
            let a = turn + std::f32::consts::TAU * i as f32 / SPOKES as f32;
            middle + Vector::new(a.cos() * by, a.sin() * by) * size
        };
        let line = |width: f32| {
            canvas::Stroke::default()
                .with_width(width * size)
                .with_color(self.ink)
                .with_line_cap(canvas::LineCap::Round)
        };
        drawing.stroke(&canvas::Path::circle(middle, size * 0.44), line(0.075));
        drawing.stroke(&canvas::Path::circle(middle, size * 0.13), line(0.055));
        for i in 0..SPOKES {
            drawing.stroke(&canvas::Path::line(at(i, 0.18), at(i, 0.39)), line(0.035));
            drawing.stroke(&canvas::Path::line(at(i, 0.52), at(i, 0.64)), line(0.06));
        }
        vec![drawing.into_geometry()]
    }
}

/// Soft hills at the lower edge of the window, behind everything. They are drawn once for each
/// size and theme.
pub struct Hills {
    pub ground: Color,
    pub tones: [Color; 2],
}

#[derive(Default)]
pub struct HillsState {
    drawn: canvas::Cache,
    tones: std::cell::Cell<Option<[Color; 2]>>,
}

impl<Message> canvas::Program<Message> for Hills {
    type State = HillsState;

    fn draw(
        &self,
        state: &HillsState,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        if state.tones.replace(Some(self.tones)) != Some(self.tones) {
            state.drawn.clear();
        }
        let drawn = state.drawn.draw(renderer, bounds.size(), |frame| {
            let (w, h) = (bounds.width, bounds.height);
            let [green, blue] = self.tones;
            // Where it begins at the left, where it ends at the right, how high it swings, and
            // its colour.
            for (left, right, swing, tone) in [
                (0.62, 0.90, 0.16, blue),
                (0.70, 1.02, 0.12, green),
                (0.86, 0.94, -0.10, green),
            ] {
                let hill = canvas::Path::new(|p| {
                    p.move_to(Point::new(0.0, h * left));
                    p.bezier_curve_to(
                        Point::new(w * 0.18, h * (left - swing)),
                        Point::new(w * 0.42, h * (right + swing)),
                        Point::new(w, h * right),
                    );
                    p.line_to(Point::new(w, h));
                    p.line_to(Point::new(0.0, h));
                    p.close();
                });
                // Clear at the crest, and lost further down.
                let top = h * (left.min(right) - 0.08);
                let light = canvas::gradient::Linear::new(Point::new(0.0, top), Point::new(0.0, h))
                    .add_stop(0.0, tone)
                    .add_stop(1.0, self.ground);
                frame.fill(&hill, light);
            }
        });
        vec![drawn]
    }
}

/// The practice exams as columns, the oldest at the left, with a line at the pass mark.
pub struct Columns {
    /// Percent, and the colour of the column.
    pub all: Vec<(f32, Color)>,
    pub mark: f32,
    pub line: Color,
    pub back: Color,
    pub t: f32,
}

impl<Message> canvas::Program<Message> for Columns {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut drawing = canvas::Frame::new(renderer, bounds.size());
        let count = self.all.len().max(8) as f32;
        let gap = 8.0;
        let wide = ((bounds.width + gap) / count - gap).clamp(3.0, 44.0);
        let round = border::radius((wide / 2.0).min(8.0));
        for (i, (percent, tone)) in self.all.iter().enumerate() {
            let x = i as f32 * (wide + gap);
            let whole = Size::new(wide, bounds.height);
            let track = canvas::Path::rounded_rectangle(Point::new(x, 0.0), whole, round);
            drawing.fill(&track, self.back);
            let high = (bounds.height * percent / 100.0 * self.t).max(6.0);
            let column = canvas::Path::rounded_rectangle(
                Point::new(x, bounds.height - high),
                Size::new(wide, high),
                round,
            );
            drawing.fill(&column, *tone);
        }
        let y = bounds.height * (1.0 - self.mark / 100.0);
        let dashes = canvas::Stroke {
            line_dash: canvas::LineDash {
                segments: &[5.0, 5.0],
                offset: 0,
            },
            ..canvas::Stroke::default()
                .with_width(1.5)
                .with_color(self.line)
        };
        let line = canvas::Path::line(Point::new(0.0, y), Point::new(bounds.width, y));
        drawing.stroke(&line, dashes);
        vec![drawing.into_geometry()]
    }
}

/// A page that glides into its place out of the colour of the ground, from where `way` says. Nothing is laid out anew.
pub struct Arrive<'a, Message> {
    content: Element<'a, Message>,
    t: f32,
    way: Vector,
    ground: Color,
}

pub fn arrive<'a, Message>(
    t: f32,
    way: Vector,
    ground: Color,
    content: impl Into<Element<'a, Message>>,
) -> Arrive<'a, Message> {
    Arrive {
        content: content.into(),
        t,
        way,
        ground,
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Arrive<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget_mut();
        content.update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget();
        if self.t >= 1.0 {
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
            return;
        }
        let bounds = layout.bounds();
        renderer.with_layer(bounds, |renderer| {
            renderer.with_translation(self.way * (1.0 - self.t), |renderer| {
                content.draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
        });
        renderer.with_layer(bounds, |renderer| {
            // Only a breath of it: with more, every change would look like a flash.
            let veil = self.ground.scale_alpha((1.0 - self.t) * 0.15);
            fill(renderer, bounds, veil, Border::default());
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let content = self.content.as_widget_mut();
        content.overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a, Message: 'a> From<Arrive<'a, Message>> for Element<'a, Message> {
    fn from(arrive: Arrive<'a, Message>) -> Self {
        Self::new(arrive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_value_is_simply_there_and_the_next_one_glides() {
        let (mut glide, start) = (Glide::default(), Instant::now());
        assert!(!glide.step(1.0_f32, start, QUICK));
        assert_eq!(glide.now, Some(1.0));
        assert!(glide.step(3.0, start, QUICK));
        assert!(glide.step(3.0, start + QUICK / 2, QUICK));
        let half = glide.get(0.0);
        assert!(half > 2.0 && half < 3.0, "fast at first: {half}");
        // Turned round on the way it goes on from where it is.
        assert!(glide.step(1.0, start + QUICK / 2, QUICK));
        assert_eq!(glide.now, Some(half));
        assert!(
            !glide.step(1.0, start + QUICK * 2, QUICK),
            "no frame for nothing"
        );
        assert_eq!(glide.now, Some(1.0));
    }

    #[test]
    fn nothing_flashes_dark_on_its_way_from_clear() {
        let red = Color::from_rgb(0.9, 0.2, 0.2);
        let half = Color::TRANSPARENT.between(red, 0.5);
        assert!((half.r - red.r).abs() < 1e-6 && (half.a - 0.5).abs() < 1e-6);
    }
}
