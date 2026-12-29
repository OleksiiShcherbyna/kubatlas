//! The terminal beside the task.

use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use iced::futures::{SinkExt, Stream};
use iced::{Element, Font, Subscription, Task};
use kubatlas_lab::Shell;
use term_core::{Palette, Rgb, Session, SessionConfig, SessionEvent, Snapshot};
use term_ui::{Bindings, CellMetrics, Command, Message as Event, Selection, TerminalView};

/// A running shell and what is seen of it.
pub struct Terminal {
    id: u64,
    session: Arc<Session>,
    snapshot: Snapshot,
    metrics: CellMetrics,
    bindings: Bindings,
    selection: Option<Selection>,
    /// The shell has ended.
    pub ended: bool,
}

/// What happens in a terminal.
#[derive(Debug, Clone)]
pub enum Message {
    /// The screen changed.
    Redraw(u64),
    /// The shell ended.
    Ended(u64),
    /// Something in the widget.
    Event(Event),
    /// Text from the clipboard.
    Paste(Option<String>),
}

/// What programs in the terminal colour, in the tones of the window: normal, then bright.
const ANSI: [u32; 16] = [
    0x2f333a, 0xe39a8f, 0x9ccbab, 0xe0c084, 0x93b6d8, 0xb9a8e0, 0x8ac5ca, 0xcbcac6, 0x8d949e,
    0xf2b8ae, 0xb4dfc2, 0xf0d6a0, 0xb4d1ea, 0xcfc2ee, 0xa9dade, 0xf7f5f0,
];

const FONT: Font = crate::MONO;

fn rgb(c: iced::Color) -> Rgb {
    let [r, g, b, _] = c.into_rgba8();
    Rgb { r, g, b }
}

fn palette() -> Palette {
    let c = crate::theme::DARK;
    Palette {
        foreground: rgb(c.text),
        background: rgb(crate::theme::TERMINAL),
        cursor: rgb(c.accent),
        min_contrast: 3.0,
        ansi: ANSI.map(Rgb::hex),
    }
}

struct Feed {
    id: u64,
    session: Arc<Session>,
}

impl Hash for Feed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

/// Turns the events of a shell, which are waited for on a thread, into messages.
fn follow(feed: &Feed) -> impl Stream<Item = Message> + use<> {
    let (id, session) = (feed.id, Arc::clone(&feed.session));
    iced::stream::channel(1, async move |mut out| {
        let (tell, mut told) = tokio::sync::mpsc::channel(1);
        std::thread::spawn(move || {
            while !tell.is_closed() {
                let message = match session.wait_event(Duration::from_secs(2)) {
                    Some(SessionEvent::Wakeup) => Message::Redraw(id),
                    Some(SessionEvent::Exited(_)) => Message::Ended(id),
                    _ => continue,
                };
                let last = matches!(message, Message::Ended(_));
                if tell.blocking_send(message).is_err() || last {
                    break;
                }
            }
        });
        while let Some(message) = told.recv().await {
            if out.send(message).await.is_err() {
                break;
            }
        }
    })
}

fn cells(size: u16) -> CellMetrics {
    CellMetrics::measure(FONT, f32::from(size)).with_line_padding(2.0)
}

impl Terminal {
    /// Starts a shell.
    pub fn open(id: u64, shell: Shell, size: u16) -> Result<Self, String> {
        let session = Session::spawn(SessionConfig {
            program: Some(shell.program),
            args: shell.args,
            scrollback: 10_000,
            palette: palette(),
            ..SessionConfig::default()
        })
        .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot().map_err(|e| e.to_string())?;
        Ok(Self {
            id,
            session: Arc::new(session),
            snapshot,
            metrics: cells(size),
            bindings: Bindings::from_config(&std::collections::BTreeMap::new()).0,
            selection: None,
            ended: false,
        })
    }

    /// Another size of the text. The widget then tells how many lines have room.
    pub fn resize(&mut self, size: u16) {
        self.metrics = cells(size);
    }

    fn look(&mut self) {
        // One picture that cannot be taken is made up for by the next.
        if let Ok(snapshot) = self.session.snapshot() {
            self.snapshot = snapshot;
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        self.selection = None;
        // A shell that has just ended takes nothing more; its end is reported by itself.
        let _ = self.session.scroll_to_bottom();
        let _ = self.session.write(bytes);
    }

    fn selected(&self) -> Option<String> {
        let (from, to) = self.selection.filter(|s| !s.is_empty())?.ordered();
        self.session.text_in_range(from, to).ok()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Redraw(id) if id == self.id => self.look(),
            Message::Ended(id) if id == self.id => self.ended = true,
            Message::Redraw(_) | Message::Ended(_) => {}
            Message::Paste(text) => {
                if let Some(text) = text {
                    let bracketed = self.snapshot.modes.bracketed_paste;
                    self.send(&term_ui::paste_guard::encode(&text, bracketed));
                }
            }
            Message::Event(event) => match event {
                Event::Input(bytes) => self.send(&bytes),
                Event::Resize { cols, rows } => {
                    let _ = self.session.resize(cols, rows);
                    self.look();
                }
                Event::Scroll(lines) => {
                    let _ = self.session.scroll(lines);
                    self.look();
                }
                Event::Select(selection) => self.selection = selection,
                Event::Command(Command::Copy) => {
                    if let Some(text) = self.selected() {
                        return iced::clipboard::write(text);
                    }
                }
                Event::Command(Command::Paste) => {
                    return iced::clipboard::read().map(Message::Paste);
                }
                _ => {}
            },
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if self.ended {
            return Subscription::none();
        }
        Subscription::run_with(
            Feed {
                id: self.id,
                session: Arc::clone(&self.session),
            },
            follow,
        )
    }

    pub fn view(&self, focused: bool) -> Element<'_, Message> {
        let c = crate::theme::DARK;
        let view = TerminalView {
            // The ground is that of the card it lies in.
            opacity: 0.0,
            snapshot: &self.snapshot,
            metrics: self.metrics,
            selection: self.selection,
            font: FONT,
            cursor_color: rgb(c.accent),
            selection_color: rgb(crate::theme::SELECTED),
            focused,
            bindings: &self.bindings,
            middle_click_paste: true,
            right_click_paste: false,
            ligatures: false,
            cursor_shape: None,
            cursor_on: true,
            word_separators: " \t\"'`()[]{}<>|;,",
            weights: (iced::font::Weight::Normal, iced::font::Weight::Bold),
            matches: &[],
            current_match: None,
        };
        Element::from(
            iced::widget::canvas(view)
                .width(iced::Fill)
                .height(iced::Fill),
        )
        .map(Message::Event)
    }
}
