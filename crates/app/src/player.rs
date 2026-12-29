//! The lessons inside the window: YouTube's own player lies on a card that floats above every page.
//!
//! The picture is a view of the system, not something we draw. So it is told each time where the
//! card is, and it is out of sight as soon as anything of ours lies above it.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use crate::smooth::{Glide, QUICK, frame};

/// The strip with the title, by which the card is moved.
pub const HEAD: f32 = 46.0;
/// The rim around the picture.
pub const RIM: f32 = 8.0;
const FROM_EDGE: f32 = 20.0;

/// Where the card lies: in a corner, or large in the middle.
fn place(size: Size, large: bool, corner: (bool, bool)) -> Rectangle {
    let rest = HEAD + RIM;
    let high = |width: f32| (width - 2.0 * RIM) * 9.0 / 16.0 + rest;
    if large {
        let room = size.height - crate::view::TOP - 2.0 * FROM_EDGE - rest;
        let width = (room * 16.0 / 9.0 + 2.0 * RIM)
            .min(size.width - 2.0 * FROM_EDGE)
            .clamp(320.0, 1500.0);
        let size_of = Size::new(width, high(width));
        let y = crate::view::TOP + (size.height - crate::view::TOP - size_of.height) / 2.0;
        let x = (size.width - width) / 2.0;
        return Rectangle::new(Point::new(x, y), size_of);
    }
    let width = (size.width * 0.27).clamp(330.0, 480.0);
    let size_of = Size::new(width, high(width));
    let x = if corner.0 {
        size.width - width - FROM_EDGE
    } else {
        FROM_EDGE
    };
    let y = if corner.1 {
        size.height - size_of.height - FROM_EDGE
    } else {
        crate::view::TOP + FROM_EDGE
    };
    Rectangle::new(Point::new(x, y), size_of)
}

/// The card, and with it the picture.
pub struct Float<'a, Message> {
    pub card: Element<'a, Message>,
    pub large: bool,
    /// Nothing of ours lies above it.
    pub free: bool,
    /// How large everything in the window is.
    pub scale: f32,
    /// What a press beside the large card does.
    pub away: Message,
}

#[derive(Default)]
struct State {
    card: Glide<Rectangle>,
    /// The window it was laid out for.
    size: Size,
    /// Right, and at the bottom.
    corner: Option<(bool, bool)>,
    /// Where on the card it is held.
    held: Option<Vector>,
}

impl State {
    fn aim(&self, large: bool) -> Rectangle {
        place(self.size, large, self.corner.unwrap_or((true, true)))
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Float<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.card)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.card));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.max();
        let state = tree.state.downcast_mut::<State>();
        if state.size != size {
            // The window changes: the card keeps to its corner and does not run after it.
            let fresh = state.size == Size::ZERO;
            state.size = size;
            let aim = state.aim(self.large);
            state.card = Glide::at(if fresh {
                aim + Vector::new(0.0, 36.0)
            } else {
                aim
            });
        }
        let at = state.card.get(state.aim(self.large));
        let limits = layout::Limits::new(at.size(), at.size());
        let card = self.card.as_widget_mut();
        let node = card.layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(size, vec![node.move_to(at.position())])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(inside) = layout.children().next() {
            let card = self.card.as_widget_mut();
            card.operate(&mut tree.children[0], inside, renderer, operation);
        }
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
        let Some(inside) = layout.children().next() else {
            return;
        };
        let bounds = inside.bounds();
        let state = tree.state.downcast_mut::<State>();
        if let Some(at) = frame(event) {
            if state.held.is_none() {
                let aim = state.aim(self.large);
                state.card.step(aim, at, QUICK * 2);
            }
            let here = state.card.get(bounds);
            if here != bounds {
                shell.invalidate_layout();
                shell.request_redraw();
            }
            let picture = Rectangle {
                x: bounds.x + RIM,
                y: bounds.y + HEAD,
                width: bounds.width - 2.0 * RIM,
                height: bounds.height - HEAD - RIM,
            };
            // Out of sight but for one point in the corner: a view that cannot be seen at all
            // would stop the film.
            let all = layout.bounds();
            let aside = Point::new(all.x + all.width - 1.0, all.y + all.height - 1.0);
            let picture = if self.free {
                picture
            } else {
                Rectangle::new(aside, picture.size())
            };
            screen::put(picture * self.scale, self.free);
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event {
            // The keys are for the window again, and not for the film.
            screen::give_back();
        }
        let card = self.card.as_widget_mut();
        card.update(
            &mut tree.children[0],
            event,
            inside,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let state = tree.state.downcast_mut::<State>();
        let Event::Mouse(event) = event else { return };
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                if let Some(at) = cursor.position_over(bounds) {
                    if !self.large && at.y < bounds.y + HEAD {
                        state.held = Some(at - bounds.position());
                    }
                    shell.capture_event();
                } else if self.large && cursor.position().is_some() {
                    shell.publish(self.away.clone());
                    shell.capture_event();
                }
            }
            mouse::Event::CursorMoved { position } => {
                if let Some(held) = state.held {
                    let to = *position - held;
                    let most = |all: f32, own: f32| (all - own).max(0.0);
                    let to = Point::new(
                        to.x.clamp(0.0, most(state.size.width, bounds.width)),
                        to.y.clamp(0.0, most(state.size.height, bounds.height)),
                    );
                    state.card = Glide::at(Rectangle::new(to, bounds.size()));
                    shell.invalidate_layout();
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                if state.held.take().is_some() {
                    let middle = state.card.get(bounds).center();
                    state.corner = Some((
                        middle.x > state.size.width / 2.0,
                        middle.y > state.size.height / 2.0,
                    ));
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            // The page behind the large picture rests.
            mouse::Event::WheelScrolled { .. } if self.large || cursor.is_over(bounds) => {
                shell.capture_event();
            }
            _ => {}
        }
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
        if let Some(inside) = layout.children().next() {
            let card = self.card.as_widget();
            card.draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                inside,
                cursor,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().held.is_some() {
            return mouse::Interaction::Grabbing;
        }
        let Some(inside) = layout.children().next() else {
            return mouse::Interaction::None;
        };
        let card = self.card.as_widget();
        let own = card.mouse_interaction(&tree.children[0], inside, cursor, viewport, renderer);
        let bounds = inside.bounds();
        match cursor.position_over(bounds) {
            _ if own != mouse::Interaction::None => own,
            Some(at) if !self.large && at.y < bounds.y + HEAD => mouse::Interaction::Grab,
            Some(_) => mouse::Interaction::Idle,
            None if self.large => mouse::Interaction::Idle,
            None => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let inside = layout.children().next()?;
        let card = self.card.as_widget_mut();
        card.overlay(
            &mut tree.children[0],
            inside,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<Float<'a, Message>> for Element<'a, Message> {
    fn from(float: Float<'a, Message>) -> Self {
        Self::new(float)
    }
}

/// How far a lesson is: the second, how many it has, and which one of a list it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reached {
    pub second: u32,
    pub of: u32,
    pub lesson: u32,
    pub lessons: u32,
}

/// What the page of the player says of itself: four numbers and nothing else.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn reached(words: &str) -> Option<Reached> {
    let mut all = words.split(' ').map(str::parse);
    let mut next = || all.next()?.ok();
    let (second, of, lesson, lessons) = (next()?, next()?, next()?, next()?);
    Some(Reached {
        second,
        of,
        lesson,
        lessons,
    })
}

/// The address of the player for a page of YouTube. Only pages of YouTube have one.
pub fn film(url: &str, language: &str, foreign: bool, second: u32, lesson: u32) -> Option<String> {
    let whole = |id: &str| {
        !id.is_empty()
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    let rest = url.strip_prefix("https://www.youtube.com/")?;
    let (what, list) = match rest.strip_prefix("watch?v=") {
        Some(id) => (id, None),
        None => ("videoseries", Some(rest.strip_prefix("playlist?list=")?)),
    };
    if !whole(list.unwrap_or(what)) {
        return None;
    }
    let mut to = format!(
        "https://www.youtube-nocookie.com/embed/{what}?autoplay=1&playsinline=1&rel=0&hl={language}"
    );
    if let Some(list) = list {
        to += &format!("&list={list}&index={lesson}");
    }
    if second > 0 {
        to += &format!("&start={second}");
    }
    if foreign {
        to += &format!("&cc_load_policy=1&cc_lang_pref={language}");
    }
    Some(to)
}

/// The view of the system. Linux has none that every system brings along.
#[cfg(target_os = "linux")]
pub mod screen {
    use iced::Rectangle;

    pub const THERE: bool = false;

    pub fn open(_: &dyn iced::window::Window, _: &str) -> Result<(), String> {
        Err(String::new())
    }
    pub fn put(_: Rectangle, _: bool) {}
    pub fn give_back() {}
    pub fn close() {}
    pub fn reached() -> Option<super::Reached> {
        None
    }
}

#[cfg(not(target_os = "linux"))]
pub mod screen {
    use std::cell::{Cell, RefCell};
    use std::mem::ManuallyDrop;

    use iced::Rectangle;
    use wry::dpi::{LogicalPosition, LogicalSize};
    use wry::http::{HeaderMap, HeaderValue, header::REFERER};
    use wry::{NewWindowResponse, Rect, WebView, WebViewBuilder};

    pub const THERE: bool = true;

    /// The player wants to know which program shows it.
    const WHO: &str = env!("CARGO_PKG_REPOSITORY");

    /// Tells us every other second how far the film is.
    const TELL: &str = "setInterval(() => {
        const p = document.getElementById('movie_player');
        if (!p || !p.getCurrentTime || !p.getDuration) return;
        const list = p.getPlaylist && p.getPlaylist();
        const all = [p.getCurrentTime(), p.getDuration(),
            list ? p.getPlaylistIndex() : 0, list ? list.length : 1];
        window.ipc.postMessage(all.map((n) => Math.max(0, Math.floor(n || 0))).join(' '));
    }, 2000)";

    // Views belong to the thread of the window, and so do these. A view that is still there when
    // the thread ends goes with the program: it cannot be taken down any more by then.
    thread_local! {
        static VIEW: RefCell<Option<ManuallyDrop<WebView>>> = const { RefCell::new(None) };
        static LAST: Cell<Option<(Rectangle, bool)>> = const { Cell::new(None) };
        static REACHED: Cell<Option<super::Reached>> = const { Cell::new(None) };
    }

    fn area(at: Rectangle) -> Rect {
        Rect {
            position: LogicalPosition::new(at.x.round(), at.y.round()).into(),
            size: LogicalSize::new(at.width.round(), at.height.round()).into(),
        }
    }

    /// The film plays on YouTube itself, in the browser.
    fn outside(url: &str) {
        if url.starts_with("https://") {
            drop(open::that_detached(url));
        }
    }

    pub fn open(window: &dyn iced::window::Window, url: &str) -> Result<(), String> {
        close();
        let mut head = HeaderMap::new();
        head.insert(REFERER, HeaderValue::from_static(WHO));
        let view = WebViewBuilder::new()
            .with_url_and_headers(url, head)
            .with_background_color((0, 0, 0, 255))
            .with_bounds(area(Rectangle::default()))
            .with_visible(false)
            .with_focused(false)
            .with_autoplay(true)
            .with_accept_first_mouse(true)
            .with_initialization_script_for_main_only(TELL, true)
            .with_ipc_handler(|said| {
                if let Some(now) = super::reached(said.body())
                    && now.second > 0
                {
                    REACHED.set(Some(now));
                }
            })
            .with_navigation_handler(|url| {
                // The title of the film leads to its page: that is one for the browser.
                let leaves = url.starts_with("https://www.youtube.com/watch");
                if leaves {
                    outside(&url);
                }
                !leaves && (url.starts_with("https://") || url.starts_with("about:"))
            })
            .with_new_window_req_handler(|url, _| {
                outside(&url);
                NewWindowResponse::Deny
            })
            .with_download_started_handler(|_, _| false)
            .build_as_child(&window)
            .map_err(|e| e.to_string())?;
        VIEW.set(Some(ManuallyDrop::new(view)));
        Ok(())
    }

    /// Puts the picture there, if it is not there yet.
    pub fn put(at: Rectangle, seen: bool) {
        VIEW.with_borrow(|view| {
            let Some(view) = view else { return };
            let before = LAST.get();
            if before == Some((at, seen)) {
                return;
            }
            LAST.set(Some((at, seen)));
            drop(view.set_bounds(area(at)));
            if before.is_none() {
                drop(view.set_visible(true));
            }
            if !seen {
                drop(view.focus_parent());
            }
        });
    }

    pub fn give_back() {
        VIEW.with_borrow(|view| {
            if let Some(view) = view {
                drop(view.focus_parent());
            }
        });
    }

    pub fn close() {
        give_back();
        if let Some(view) = VIEW.take() {
            drop(ManuallyDrop::into_inner(view));
        }
        LAST.set(None);
        REACHED.set(None);
    }

    /// How far the film was when it was last heard of.
    pub fn reached() -> Option<super::Reached> {
        REACHED.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lessons_of_youtube_have_a_film() {
        let to = film("https://www.youtube.com/watch?v=a-b_9", "ru", true, 75, 0).unwrap();
        assert!(to.starts_with("https://www.youtube-nocookie.com/embed/a-b_9?"));
        assert!(to.contains("start=75") && to.contains("cc_lang_pref=ru"));
        let to = film(
            "https://www.youtube.com/playlist?list=PL1",
            "en",
            false,
            0,
            4,
        )
        .unwrap();
        assert!(to.contains("/embed/videoseries?") && to.contains("list=PL1&index=4"));
        for bad in [
            "https://www.youtube.com/watch?v=",
            "https://www.youtube.com/watch?v=a&b=c",
            "https://example.com/watch?v=abc",
            "file:///etc/passwd",
        ] {
            assert_eq!(film(bad, "en", false, 0, 0), None, "{bad}");
        }
    }

    /// The card is whole in every window, keeps out of the bar, and its picture is 16 to 9.
    #[test]
    fn the_card_fits_into_every_window() {
        for size in [
            Size::new(960.0, 620.0),
            Size::new(1400.0, 880.0),
            Size::new(700.0, 420.0),
            Size::new(2560.0, 1400.0),
        ] {
            for (large, right, below) in [
                (true, true, true),
                (false, true, true),
                (false, false, true),
                (false, true, false),
                (false, false, false),
            ] {
                let card = place(size, large, (right, below));
                let all = Rectangle::new(Point::ORIGIN, size);
                assert!(card.is_within(&all), "{size:?} {card:?}");
                assert!(card.y >= crate::view::TOP, "{size:?} {card:?}");
                let ratio = (card.width - 2.0 * RIM) / (card.height - HEAD - RIM);
                assert!((ratio - 16.0 / 9.0).abs() < 0.01);
            }
        }
    }

    #[test]
    fn the_player_can_say_only_numbers() {
        let now = reached("75 3600 2 10").unwrap();
        assert_eq!(
            (now.second, now.of, now.lesson, now.lessons),
            (75, 3600, 2, 10)
        );
        assert_eq!(reached("75 x 2 10"), None);
        assert_eq!(reached("-1 5 2 10"), None);
        assert_eq!(reached("75"), None);
    }
}
