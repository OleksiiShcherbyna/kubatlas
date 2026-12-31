//! Small line drawings beside the words. They are from Lucide (ISC licence, see
//! `assets/icons/LICENSE`).

use iced::time::{Duration, Instant};
use std::any::Any;
use std::f32::consts::{PI, TAU};

use iced::advanced::svg::{Handle, Renderer as _, Svg};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use crate::smooth;
use crate::view::View;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Exam,
    Progress,
    Settings,
    Back,
    Forward,
    Down,
    Up,
    Right,
    Wrong,
    Untouched,
    Begun,
    Random,
    Hint,
    Link,
    Next,
    Flag,
    Again,
    Lab,
    Start,
    Check,
    Power,
    Sun,
    Moon,
    Copy,
    Terminal,
    Close,
    Book,
    List,
    Find,
    Widen,
    Narrow,
    Calendar,
    Video,
    Map,
    #[allow(dead_code)] // Only the page in a browser has a breakage of the day.
    Alarm,
}

impl Icon {
    fn file(self) -> &'static [u8] {
        match self {
            Self::Exam => include_bytes!("../assets/icons/timer.svg"),
            Self::Progress => include_bytes!("../assets/icons/chart-column.svg"),
            Self::Settings => include_bytes!("../assets/icons/settings.svg"),
            Self::Back => include_bytes!("../assets/icons/chevron-left.svg"),
            Self::Forward => include_bytes!("../assets/icons/chevron-right.svg"),
            Self::Down => include_bytes!("../assets/icons/chevron-down.svg"),
            Self::Up => include_bytes!("../assets/icons/chevron-up.svg"),
            Self::Right => include_bytes!("../assets/icons/circle-check.svg"),
            Self::Wrong => include_bytes!("../assets/icons/circle-x.svg"),
            Self::Untouched => include_bytes!("../assets/icons/circle.svg"),
            Self::Begun => include_bytes!("../assets/icons/circle-dot.svg"),
            Self::Random => include_bytes!("../assets/icons/shuffle.svg"),
            Self::Hint => include_bytes!("../assets/icons/lightbulb.svg"),
            Self::Link => include_bytes!("../assets/icons/external-link.svg"),
            Self::Next => include_bytes!("../assets/icons/arrow-right.svg"),
            Self::Flag => include_bytes!("../assets/icons/flag.svg"),
            Self::Again => include_bytes!("../assets/icons/rotate-ccw.svg"),
            Self::Lab => include_bytes!("../assets/icons/server.svg"),
            Self::Start => include_bytes!("../assets/icons/play.svg"),
            Self::Check => include_bytes!("../assets/icons/check.svg"),
            Self::Power => include_bytes!("../assets/icons/power.svg"),
            Self::Sun => include_bytes!("../assets/icons/sun.svg"),
            Self::Moon => include_bytes!("../assets/icons/moon.svg"),
            Self::Copy => include_bytes!("../assets/icons/copy.svg"),
            Self::Terminal => include_bytes!("../assets/icons/terminal.svg"),
            Self::Close => include_bytes!("../assets/icons/x.svg"),
            Self::Book => include_bytes!("../assets/icons/book-open.svg"),
            Self::List => include_bytes!("../assets/icons/list-checks.svg"),
            Self::Find => include_bytes!("../assets/icons/search.svg"),
            Self::Alarm => include_bytes!("../assets/icons/siren.svg"),
            Self::Map => include_bytes!("../assets/icons/network.svg"),
            Self::Widen => include_bytes!("../assets/icons/maximize-2.svg"),
            Self::Calendar => include_bytes!("../assets/icons/calendar-days.svg"),
            Self::Video => include_bytes!("../assets/icons/circle-play.svg"),
            Self::Narrow => include_bytes!("../assets/icons/minimize-2.svg"),
        }
    }
}

/// How an icon stands at one moment of its movement.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pose {
    /// In parts of a whole turn.
    turn: f32,
    /// In parts of its own size, to the right and down.
    shift: (f32, f32),
    scale: f32,
}

const REST: Pose = Pose {
    turn: 0.0,
    shift: (0.0, 0.0),
    scale: 1.0,
};

impl Icon {
    /// How long its movement takes.
    fn time(self) -> Duration {
        Duration::from_millis(match self {
            Self::Settings | Self::Sun | Self::Moon | Self::Again | Self::Exam | Self::Flag => 420,
            _ => 280,
        })
    }

    /// Each has a movement of its own that fits what it shows. It begins and ends at rest.
    fn pose(self, t: f32) -> Pose {
        // There and back.
        let away = (t * PI).sin();
        // To and fro, ever weaker.
        let swing = |times: f32| (t * times * TAU).sin() * (1.0 - t);
        let turned = 1.0 - (1.0 - t).powi(3);
        let (turn, shift, scale) = match self {
            Self::Settings | Self::Sun => (turned, (0.0, 0.0), 1.0),
            Self::Again => (-turned, (0.0, 0.0), 1.0),
            Self::Exam | Self::Moon | Self::Alarm => (swing(3.0) * 0.06, (0.0, 0.0), 1.0),
            Self::Flag => (swing(2.0) * 0.05, (0.0, 0.0), 1.0),
            Self::Progress | Self::Lab => (0.0, (0.0, -away * 0.18), 1.0),
            Self::Back => (0.0, (-away * 0.25, 0.0), 1.0),
            Self::Forward | Self::Next | Self::Start => (0.0, (away * 0.25, 0.0), 1.0),
            Self::Down => (0.0, (0.0, away * 0.18), 1.0),
            Self::Up => (0.0, (0.0, -away * 0.18), 1.0),
            Self::Link => (0.0, (away * 0.15, -away * 0.15), 1.0),
            Self::Wrong => (0.0, (swing(2.5) * 0.18, 0.0), 1.0),
            Self::Hint => (swing(1.5) * 0.03, (0.0, 0.0), 1.0 + away * 0.25),
            Self::Book
            | Self::List
            | Self::Find
            | Self::Right
            | Self::Check
            | Self::Begun
            | Self::Copy
            | Self::Terminal
            | Self::Widen
            | Self::Narrow
            | Self::Calendar
            | Self::Video
            | Self::Map
            | Self::Close => (0.0, (0.0, 0.0), 1.0 + away * 0.18),
            // These two stay calm: what they do is weighty enough.
            Self::Random | Self::Power | Self::Untouched => return REST,
        };
        Pose { turn, shift, scale }
    }
}

/// The drawing turned by so many degrees. The lines themselves are turned, not their picture, so
/// they stay sharp. There is room around it for the corners, half as much again as the drawing.
fn turned(file: &[u8], degrees: i32) -> Vec<u8> {
    let whole = String::from_utf8_lossy(file).replace("0 0 24 24", "-6 -6 36 36");
    let Some(open) = whole
        .find("<svg")
        .and_then(|i| Some(i + whole[i..].find('>')? + 1))
    else {
        return file.to_vec();
    };
    let (head, rest) = whole.split_at(open);
    let inside = rest.trim_end().trim_end_matches("</svg>");
    format!("{head}<g transform=\"rotate({degrees} 12 12)\">{inside}</g></svg>").into_bytes()
}

/// Grows out of nothing, a little too far, and settles.
fn pop(t: f32) -> f32 {
    let back = t - 1.0;
    1.0 + 2.7 * back.powi(3) + 1.7 * back.powi(2)
}

/// An icon that can move.
pub struct Drawn {
    which: Icon,
    color: Color,
    size: f32,
    pops: Option<Duration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    Gesture,
    Pop(Duration),
}

#[derive(Debug)]
struct Moving {
    which: Icon,
    now: Option<(Move, Instant)>,
    /// How far the movement is, from 0 to 1, as of the last frame.
    t: f32,
    /// What is to begin with the next frame.
    next: Option<Move>,
}

/// One of them, as high as it is wide.
pub fn icon<'a>(which: Icon, color: Color, size: f32) -> View<'a> {
    Element::new(Drawn {
        which,
        color,
        size,
        pops: None,
    })
}

/// The same, but it pops up when it comes, as the `nth` in its row.
pub fn popping<'a>(which: Icon, color: Color, size: f32, nth: usize) -> View<'a> {
    Element::new(Drawn {
        which,
        color,
        size,
        pops: Some(Duration::from_millis(35) * nth.min(12) as u32),
    })
}

/// Told to what lies in a button when the pointer comes: the icons there move once.
pub struct Play;

impl Operation for Play {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(moving) = state.downcast_mut::<Moving>()
            && moving.now.is_none()
        {
            moving.next = Some(Move::Gesture);
        }
    }
}

impl Moving {
    /// Goes on to this moment. Says whether another frame is needed.
    fn step(&mut self, at: Instant) -> bool {
        if smooth::still() {
            (self.now, self.next) = (None, None);
            return false;
        }
        if let Some(next) = self.next.take() {
            self.now = Some((next, at));
        }
        let Some((what, start)) = self.now else {
            return false;
        };
        let gone = at.saturating_duration_since(start);
        let (gone, time) = match what {
            Move::Gesture => (gone, self.which.time()),
            Move::Pop(wait) => (gone.saturating_sub(wait), Duration::from_millis(200)),
        };
        self.t = (gone.as_secs_f32() / time.as_secs_f32()).min(1.0);
        if self.t >= 1.0 {
            self.now = None;
        }
        self.now.is_some()
    }

    fn pose(&self) -> Pose {
        match self.now {
            None => REST,
            Some((Move::Gesture, _)) => self.which.pose(self.t),
            Some((Move::Pop(_), _)) => Pose {
                scale: pop(self.t).max(0.0),
                ..REST
            },
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Drawn {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Moving>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Moving {
            which: self.which,
            now: None,
            t: 0.0,
            next: self.pops.map(Move::Pop),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let moving = tree.state.downcast_mut::<Moving>();
        // A step that is done, an answer that has become right: the new mark pops up.
        if moving.which != self.which {
            moving.which = self.which;
            moving.now = None;
            moving.next = Some(Move::Pop(self.pops.unwrap_or_default()));
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.size.into(), self.size.into())
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size, self.size)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let moving = tree.state.downcast_mut::<Moving>();
        operation.custom(None, layout.bounds(), moving);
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
        if let Some(at) = smooth::frame(event)
            && tree.state.downcast_mut::<Moving>().step(at)
        {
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
        viewport: &Rectangle,
    ) {
        let pose = tree.state.downcast_ref::<Moving>().pose();
        let size = self.size * pose.scale;
        if size < 1.0 {
            return;
        }
        let (x, y) = pose.shift;
        let center = layout.bounds().center() + Vector::new(x * self.size, y * self.size);
        let degrees = (pose.turn * 360.0).round() as i32 % 360;
        let (handle, size) = if degrees == 0 {
            (Handle::from_memory(self.which.file()), size)
        } else {
            let file = turned(self.which.file(), degrees);
            (Handle::from_memory(file), size * 1.5)
        };
        let corner = center - Vector::new(size / 2.0, size / 2.0);
        let svg = Svg::new(handle).color(self.color);
        renderer.draw_svg(
            svg,
            Rectangle::new(corner, Size::new(size, size)),
            *viewport,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Icon; 23] = [
        Icon::Exam,
        Icon::Progress,
        Icon::Settings,
        Icon::Back,
        Icon::Forward,
        Icon::Right,
        Icon::Wrong,
        Icon::Untouched,
        Icon::Begun,
        Icon::Random,
        Icon::Hint,
        Icon::Link,
        Icon::Next,
        Icon::Flag,
        Icon::Again,
        Icon::Lab,
        Icon::Alarm,
        Icon::Start,
        Icon::Check,
        Icon::Power,
        Icon::Copy,
        Icon::Terminal,
        Icon::Close,
    ];

    #[test]
    fn every_movement_begins_and_ends_at_rest() {
        for which in ALL {
            for t in [0.0, 1.0] {
                let pose = which.pose(t);
                let turn = pose.turn - pose.turn.round();
                let off = [turn, pose.shift.0, pose.shift.1, pose.scale - 1.0];
                assert!(off.iter().all(|o| o.abs() < 0.001), "{which:?} {pose:?}");
            }
        }
        assert!(pop(0.0).abs() < 0.001 && (pop(1.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn it_moves_once_and_asks_for_no_frame_afterwards() {
        let start = Instant::now();
        let mut moving = Moving {
            which: Icon::Settings,
            now: None,
            t: 0.0,
            next: None,
        };
        assert!(!moving.step(start), "no frame for nothing");
        Play.custom(None, Rectangle::default(), &mut moving);
        assert!(moving.step(start));
        assert!(moving.step(start + Duration::from_millis(300)));
        assert_ne!(moving.pose(), REST);
        assert!(!moving.step(start + Duration::from_secs(1)));
        assert_eq!(moving.pose(), REST);
    }
}
