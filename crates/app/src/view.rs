//! The frame of the window and the pieces all pages are made of.

use iced::widget::{
    canvas, center, column, container, markdown, mouse_area, opaque, responsive, row, scrollable,
    space, stack, text as fragment, tooltip,
};
use iced::{Center, Color, Element, Fill, Shrink, Size, border, padding};
use kubatlas_content::{Exam, Language, Level, Task as Exercise};

use crate::app::{App, LabState, Message, Page, Phase};
use crate::code::Step;
use crate::icon::{Icon, icon};
use crate::logo::Logo;
use crate::smooth::{self, Mark, Ring, arrive, choice};
use crate::theme::{
    self, BODY, CARD, Colors, GAP, Hue, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, WIDE,
};

/// How high the bar at the top is.
const TOP: f32 = 64.0;
/// Room for the buttons of the window, which macOS puts into that bar. The pictures are drawn
/// with it on every system.
const BUTTONS: f32 = if cfg!(any(target_os = "macos", test)) {
    84.0
} else {
    WIDE
};

pub type View<'a> = Element<'a, Message>;

pub fn text<'a>(words: impl fragment::IntoFragment<'a>) -> iced::widget::Text<'a> {
    iced::widget::text(words).font(theme::TEXT)
}

pub fn strong<'a>(words: impl fragment::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(theme::STRONG)
}

/// For titles and large numbers.
pub fn loud<'a>(words: impl fragment::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(theme::LOUD)
}

pub fn small<'a>(words: impl fragment::IntoFragment<'a>, color: Color) -> iced::widget::Text<'a> {
    text(words).size(SMALL).color(color)
}

pub fn press<'a>(
    c: Colors,
    look: Look,
    words: impl fragment::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    smooth::press(c, look, strong(words, BODY))
        .on_press(message)
        .into()
}

/// A button with a drawing before its words.
pub fn press_with<'a>(
    c: Colors,
    look: Look,
    which: Icon,
    words: impl fragment::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    let ink = theme::paint(c, look, message.is_some(), false, false).text;
    let inside = row![icon(which, ink, 17.0), strong(words, BODY)]
        .spacing(NEAR)
        .align_y(Center);
    smooth::press(c, look, inside).on_press(message).into()
}

/// A round button with only a drawing.
pub fn round<'a>(c: Colors, look: Look, which: Icon, message: Option<Message>) -> View<'a> {
    let ink = theme::paint(c, look, message.is_some(), false, false).text;
    smooth::press(c, look, icon(which, ink, 18.0))
        .padding(10)
        .on_press(message)
        .into()
}

/// A link: only its words, in the colour of the accent.
pub fn link<'a>(c: Colors, words: &'a str, message: Message) -> View<'a> {
    let line = row![text(words).size(BODY), icon(Icon::Link, c.accent, 14.0)];
    smooth::press(c, Look::Link, line.spacing(6).align_y(Center))
        .padding([4, 0])
        .on_press(message)
        .into()
}

/// Several of which one is chosen, as pills in a hollow.
pub fn segments<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let mut line = row![];
    for (i, (name, message)) in names.into_iter().enumerate() {
        let words = text(name).size(14.0).wrapping(fragment::Wrapping::None);
        let (look, words) = if chosen == Some(i) {
            (Look::Chosen, words.font(theme::STRONG))
        } else {
            (Look::Word, words)
        };
        line = line.push(
            smooth::press(c, look, words)
                .padding([7, 14])
                .on_press(message),
        );
    }
    container(choice(c, chosen, Mark::Pill, line))
        .padding(3)
        .style(theme::track(c))
        .into()
}

/// Something with words that come up beside it.
pub fn explained<'a>(
    c: Colors,
    what: impl Into<View<'a>>,
    words: impl fragment::IntoFragment<'a>,
    side: tooltip::Position,
) -> View<'a> {
    let words = container(small(words, c.text))
        .padding([8, 13])
        .max_width(320)
        .style(theme::afloat(c));
    tooltip(what, words, side).gap(NEAR).into()
}

/// A few words on a wash of colour.
pub fn tag<'a>(hue: Hue, words: impl fragment::IntoFragment<'a>) -> View<'a> {
    let words = small(words, hue.ink)
        .font(theme::STRONG)
        .wrapping(fragment::Wrapping::None);
    container(words)
        .padding([3, 10])
        .style(theme::field(hue.wash, theme::ROUND))
        .into()
}

/// How hard a task is.
pub fn effort<'a>(c: Colors, level: Level, name: &'a str) -> View<'a> {
    let [good, warn, bad] = c.signs;
    let hue = match level {
        Level::Easy => good,
        Level::Medium => warn,
        Level::Hard => bad,
    };
    tag(hue, name)
}

pub fn dot<'a>(color: Color, size: f32) -> View<'a> {
    container(space())
        .width(size)
        .height(size)
        .style(theme::field(color, size / 2.0))
        .into()
}

/// A drawing or a number in a round field.
pub fn disc<'a>(back: Color, size: f32, content: impl Into<View<'a>>) -> View<'a> {
    container(content)
        .center(size)
        .style(theme::field(back, size / 2.0))
        .into()
}

/// A ring with something in it.
pub fn ring<'a>(
    share: Option<f32>,
    [back, tone]: [Color; 2],
    size: f32,
    thick: f32,
    inside: impl Into<View<'a>>,
) -> View<'a> {
    let ring = canvas(Ring {
        share,
        back,
        tone,
        thick,
    });
    stack![
        ring.width(size).height(size),
        container(inside).center(size)
    ]
    .into()
}

/// A bar for work without a known end.
pub fn working<'a>(c: Colors) -> View<'a> {
    smooth::running(c.raised, c.hue.bar, 6.0).into()
}

fn narrow() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(8).scroller_width(6))
}

pub fn scrolling<'a>(c: Colors, content: impl Into<View<'a>>) -> View<'a> {
    scrollable(
        container(content)
            .padding(padding::right(ROOM).bottom(ROOM))
            .width(Fill),
    )
    .direction(narrow())
    .style(theme::scroll(c))
    .height(Fill)
    .into()
}

/// The same in the middle of the page and no wider than is good to read.
pub fn page<'a>(c: Colors, width: f32, content: impl Into<View<'a>>) -> View<'a> {
    let column = container(content).width(Fill).max_width(width);
    let middle = container(column)
        .padding(padding::horizontal(WIDE).top(NEAR).bottom(WIDE + ROOM))
        .center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

/// A card with a name.
pub fn section<'a>(c: Colors, name: &'a str, content: impl Into<View<'a>>) -> View<'a> {
    container(column![strong(name, LARGE), content.into()].spacing(ROOM))
        .padding(WIDE)
        .width(Fill)
        .style(theme::card(c))
        .into()
}

/// What the window can be moved by.
pub fn grip<'a>(what: impl Into<View<'a>>) -> View<'a> {
    mouse_area(what)
        .on_press(Message::Drag)
        .on_double_click(Message::Zoom)
        .into()
}

/// The exam a task counts for first.
pub fn exam_of(task: &Exercise) -> &str {
    let topic = task.topics.first().map_or("", String::as_str);
    topic.split('/').next().unwrap_or(topic)
}

/// A line of code with its colours. What does not fit goes on in the next line.
fn code_line<'a>(c: Colors, line: &'a [(crate::code::Kind, String)]) -> View<'a> {
    let spans = line.iter().map(|(kind, words)| {
        // A line may end between words, but not within `-l` or a path. The sign that says so is
        // not seen, and what is copied does not have it.
        let words = words.replace('-', "-\u{2060}").replace('/', "/\u{2060}");
        iced::widget::span::<(), iced::Font>(words)
            .color(kind.color(c))
            .font(theme::CODE)
    });
    let spans: Vec<_> = spans.collect();
    iced::widget::rich_text(spans)
        .size(14.0)
        .line_height(1.6)
        .font(theme::CODE)
        .wrapping(fragment::Wrapping::WordOrGlyph)
        .width(Fill)
        .into()
}

impl App {
    pub fn colors(&self) -> Colors {
        theme::colors(self.dark)
    }

    /// Which one of the exams this is, and its colour.
    pub fn place_of(&self, exam: &str) -> usize {
        let place = self.curriculum.exams.iter().position(|e| e.id == exam);
        place.unwrap_or(0)
    }

    pub fn tone(&self, exam: &str) -> Hue {
        self.colors().exams[self.place_of(exam) % 5]
    }

    /// From 0 to 1 while a page is coming.
    pub fn arrived(&self) -> f32 {
        if self.within {
            return 1.0;
        }
        self.arrival.interpolate(0.0, 1.0, self.frame)
    }

    /// The part of a page that changes while the rest stays. `ground` is what lies behind it.
    pub fn soft<'a>(&self, ground: Color, part: impl Into<View<'a>>) -> View<'a> {
        let t = if self.within {
            self.arrival.interpolate(0.0, 1.0, self.frame)
        } else {
            1.0
        };
        arrive(t, self.way, ground, part).into()
    }

    /// Something on the cover of an exam.
    pub fn cover<'a>(&self, exam: &Exam, content: impl Into<View<'a>>, room: f32) -> View<'a> {
        let wheel = canvas(smooth::Wheel {
            t: self.arrived(),
            ink: Color::WHITE,
        });
        // The colours of the exam before flow into those of this one.
        let mut colors = theme::COVERS[self.place_of(&exam.id) % 5];
        for (i, other) in theme::COVERS.into_iter().enumerate() {
            let left = self.open_cover_of(i);
            if i != self.place_of(&exam.id) && left > 0.0 {
                for (color, before) in colors.iter_mut().zip(other) {
                    *color = theme::mix(*color, before, left);
                }
            }
        }
        // What lies in it says how large it is; the drawing fills what there is.
        let under = container(wheel.width(Fill).height(Fill))
            .width(Fill)
            .height(Fill)
            .clip(true)
            .style(theme::cover(colors));
        stack![container(content).padding(room).width(Fill)]
            .push_under(under)
            .into()
    }

    pub fn view(&self) -> View<'_> {
        crate::load_font();
        // What has room depends on how large the window is.
        responsive(move |size| self.window(size)).into()
    }

    fn window(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let inside = Size::new(size.width, size.height - TOP);
        let page = match self.page {
            Page::Practice => self.practice(inside),
            Page::Task => self.bench(inside),
            Page::ExamIntro => self.exam_intro(inside),
            Page::Exam => self.sitting(inside),
            Page::Progress => self.history(),
            Page::Settings => self.settings(),
        };
        let mut window = column![self.top(size.width)];
        if let Some(notice) = &self.notice {
            let bad = c.signs[2];
            let line = row![
                icon(Icon::Wrong, bad.ink, 20.0),
                text(notice).size(BODY).width(Fill),
                press(c, Look::Danger, w.close, Some(Message::Dismiss)),
            ]
            .spacing(GAP)
            .align_y(Center);
            let line = container(line)
                .padding(padding::all(NEAR).left(ROOM))
                .style(theme::field(bad.wash, CARD));
            window = window.push(container(line).padding(padding::horizontal(ROOM).bottom(GAP)));
        }
        let page = arrive(self.arrived(), self.way, c.ground, page);
        let window = window.push(container(page).height(Fill));
        let window = container(window).style(theme::plain(c.ground));
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking));
        if asking && self.page == Page::Exam {
            stack![window, self.finish_question()].into()
        } else if self.lab_card {
            stack![window, self.lab_card()].into()
        } else if self.languages {
            stack![window, self.language_list()].into()
        } else {
            window.into()
        }
    }

    /// The bar at the top: where one is, and how the cluster is doing.
    fn top(&self, width: f32) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut name = row![canvas(Logo { tile: false }).width(28).height(28)]
            .spacing(NEAR)
            .align_y(Center);
        if width >= 1080.0 {
            name = name.push(loud("Kubatlas", LARGE));
        }
        let pages = [
            (w.practice, Page::Practice),
            (w.exam, Page::ExamIntro),
            (w.progress, Page::Progress),
        ];
        let here = match self.page {
            Page::Practice | Page::Task => Some(0),
            Page::ExamIntro | Page::Exam => Some(1),
            Page::Progress => Some(2),
            Page::Settings => None,
        };
        let middle: View<'_> = if self.sitting_now() {
            // During an exam there is nowhere else to go.
            let short = self.sitting.as_ref().map_or("", |s| s.exam.as_str());
            strong(format!("{} {}", w.exam, short.to_uppercase()), BODY).into()
        } else {
            let mut line = row![].spacing(2);
            for (i, (name, page)) in pages.into_iter().enumerate() {
                let look = if here == Some(i) {
                    Look::Here
                } else {
                    Look::Word
                };
                let words = strong(name, BODY).wrapping(fragment::Wrapping::None);
                line = line.push(
                    smooth::press(c, look, words)
                        .padding([9, 18])
                        .on_press(Message::Go(page)),
                );
            }
            container(choice(c, here, Mark::Page, line))
                .padding(4)
                .style(theme::field(c.panel, theme::ROUND))
                .into()
        };
        let sky = if self.dark { Icon::Sun } else { Icon::Moon };
        let look = if self.languages {
            Look::Picked
        } else {
            Look::Quiet
        };
        let tongue = strong(letters(self.language), SMALL).wrapping(fragment::Wrapping::None);
        let tongue = smooth::press(c, look, container(tongue).center_x(18).center_y(18))
            .padding(10)
            .on_press(Message::Languages);
        let free = !self.sitting_now();
        let below = tooltip::Position::Bottom;
        let mut right = row![self.lab_chip(width >= 1080.0)]
            .spacing(TIGHT)
            .align_y(Center);
        right = right.push(explained(c, tongue, w.language, below));
        right = right.push(round(c, Look::Quiet, sky, Some(Message::Theme(!self.dark))));
        if free {
            let look = if self.page == Page::Settings {
                Look::Picked
            } else {
                Look::Quiet
            };
            let gear = round(c, look, Icon::Settings, Some(Message::Go(Page::Settings)));
            right = right.push(explained(c, gear, w.settings, below));
        }
        // The middle stays in the middle whatever stands beside it.
        let bar = row![
            container(name)
                .padding(padding::left(BUTTONS))
                .width(Fill)
                .align_y(Center),
            middle,
            container(right)
                .padding(padding::right(ROOM))
                .width(Fill)
                .align_x(iced::Right),
        ]
        .align_y(Center)
        .height(TOP);
        grip(bar)
    }

    /// How the cluster is, with the colour of that.
    pub fn lab_words(&self) -> (Color, &'static str) {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, bad] = c.signs;
        match self.lab_state {
            LabState::Unknown => (c.mark, w.lab_looking),
            LabState::Missing => (warn.bar, w.lab_missing),
            LabState::Absent => (c.mark, w.lab_none),
            LabState::Stopped => (c.mark, w.lab_off),
            LabState::Running => (good.bar, w.lab_on),
            LabState::Busy(_) => (warn.bar, w.lab_busy),
            LabState::Leaving => (warn.bar, w.lab_leaving),
            LabState::Going => (bad.bar, w.lab_going),
        }
    }

    fn lab_chip(&self, wide: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = self.lab_words();
        let moving = matches!(
            self.lab_state,
            LabState::Busy(_) | LabState::Leaving | LabState::Going
        );
        let sign = if moving {
            ring(None, [c.raised, tone], 14.0, 2.5, space())
        } else {
            dot(tone, 9.0)
        };
        let mut line = row![sign].spacing(NEAR).align_y(Center);
        if wide {
            line = line.push(strong(w.lab, 14.0));
        }
        line = line.push(small(state, c.soft).wrapping(fragment::Wrapping::None));
        smooth::press(c, Look::Card, line)
            .padding([9, 14])
            .on_press(Message::LabCard)
            .into()
    }

    /// The languages to choose from, under their button.
    fn language_list(&self) -> View<'_> {
        let c = self.colors();
        let mut list = column![].width(190);
        for language in Language::ALL {
            let here = language == self.language;
            let mut line = row![text(name_of(language)).size(BODY).width(Fill)];
            if here {
                line = line.push(icon(Icon::Check, c.accent, 17.0));
            }
            let look = if here { Look::Chosen } else { Look::Quiet };
            list = list.push(
                smooth::press(c, look, line.align_y(Center))
                    .padding([10, 14])
                    .radius(theme::RADIUS)
                    .width(Fill)
                    .on_press(Message::Language(language)),
            );
        }
        let card = container(list).padding(6).style(theme::afloat(c));
        let place = container(opaque(card))
            .padding(padding::top(TOP).right(ROOM))
            .width(Fill)
            .height(Fill)
            .align_x(iced::Right);
        mouse_area(place).on_press(Message::Languages).into()
    }

    /// What the cluster is for, and its switch.
    fn lab_card(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = self.lab_words();
        let free = !self.sitting_now() && !self.busy && !self.installing;
        let button = match self.lab_state {
            LabState::Running => Some((Icon::Power, w.lab_stop, Message::LabStop)),
            LabState::Stopped => Some((Icon::Power, w.lab_start, Message::LabUp)),
            LabState::Absent => Some((Icon::Lab, w.lab_make, Message::LabUp)),
            LabState::Missing => Some((Icon::Lab, w.lab_get, Message::LabInstall)),
            _ => None,
        };
        let head = row![dot(tone, 10.0), strong(w.lab, LARGE), small(state, c.soft)]
            .spacing(NEAR)
            .align_y(Center);
        let mut card = column![
            head,
            text(w.lab_text).size(14.0).color(c.soft),
            text(w.lab_why).size(14.0).color(c.soft)
        ]
        .spacing(GAP);
        if let LabState::Busy(_) = self.lab_state {
            card = card.push(working(c));
        }
        if let Some((which, name, message)) = button {
            card = card.push(press_with(
                c,
                Look::Plain,
                which,
                name,
                free.then_some(message),
            ));
        }
        if !self.sitting_now() {
            let more = smooth::press(c, Look::Link, text(w.to_settings).size(14.0))
                .padding(0)
                .on_press(Message::Go(Page::Settings));
            card = card.push(more);
        }
        let card = container(card)
            .padding(WIDE)
            .width(380)
            .style(theme::afloat(c));
        let place = container(opaque(card))
            .padding(padding::top(TOP).right(ROOM))
            .width(Fill)
            .height(Fill)
            .align_x(iced::Right);
        mouse_area(place).on_press(Message::LabCard).into()
    }

    pub fn prose<'a>(&self, items: &'a [markdown::Item]) -> View<'a> {
        let c = self.colors();
        let style = markdown::Style {
            font: theme::TEXT,
            inline_code_font: theme::CODE,
            code_block_font: theme::CODE,
            inline_code_highlight: markdown::Highlight {
                background: c.hue.wash.into(),
                border: border::rounded(6),
            },
            inline_code_padding: padding::left(2).right(2),
            inline_code_color: c.accent,
            link_color: c.accent,
        };
        let mut settings = markdown::Settings::with_text_size(BODY + 1.0, style);
        settings.code_size = 14.5.into();
        settings.spacing = GAP.into();
        markdown::view(items, settings).map(Message::Link)
    }

    /// The steps of a solution, each on a card of its own with what can be done with it.
    pub fn steps<'a>(&'a self, steps: &'a [Step]) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let there = self.terminal.as_ref().is_some_and(|t| !t.ended);
        let mut list = column![].spacing(GAP);
        for (i, step) in steps.iter().enumerate() {
            let copied = self
                .copied
                .as_ref()
                .is_some_and(|(code, _)| *code == step.code);
            let (which, name) = if copied {
                (Icon::Check, w.copied)
            } else {
                (Icon::Copy, w.copy)
            };
            let tool = |which, name, message| {
                let line = row![icon(which, c.soft, 14.0), small(name, c.soft)];
                smooth::press(c, Look::Quiet, line.spacing(6).align_y(Center))
                    .padding([5, 10])
                    .on_press(message)
            };
            let head = row![
                disc(
                    c.hue.wash,
                    26.0,
                    strong((i + 1).to_string(), SMALL).color(c.accent)
                ),
                text(step.note.as_str()).size(BODY).width(Fill),
            ]
            .spacing(GAP)
            .align_y(Center);
            let mut tools = row![tool(which, name, Message::Copy(step.code.clone()))];
            if there {
                let into = tool(Icon::Terminal, w.type_in, Message::Type(step.code.clone()));
                tools = tools.push(into);
            }
            let mut lines = column![];
            for line in &step.lines {
                lines = lines.push(code_line(c, line));
            }
            let lines = column![lines, container(tools).align_right(Fill)].spacing(NEAR);
            let code = container(lines)
                .padding(padding::all(ROOM).bottom(NEAR).right(NEAR))
                .width(Fill)
                .style(theme::field(c.code.back, theme::RADIUS));
            list = list.push(column![head, code].spacing(NEAR));
        }
        list.into()
    }

    /// The title of a task in the language of the window.
    pub fn title<'a>(&self, task: &'a Exercise) -> &'a str {
        let ours = task.translation.get(self.language.code());
        ours.map_or(task.title.as_str(), |t| t.title.as_str())
    }

    /// The card that asks something before anything else can be done.
    pub fn dialog<'a>(&self, content: impl Into<View<'a>>, away: Message) -> View<'a> {
        let card = container(content)
            .padding(FAR_IN)
            .width(Shrink)
            .style(theme::afloat(self.colors()));
        let shade = center(opaque(card)).style(|_| container::Style {
            background: Some(Color::from_rgba8(10, 14, 30, 0.55).into()),
            ..container::Style::default()
        });
        opaque(mouse_area(shade).on_press(away))
    }
}

const FAR_IN: f32 = 28.0;

/// A language in two letters.
fn letters(language: Language) -> &'static str {
    match language {
        Language::English => "EN",
        Language::Ukrainian => "UA",
        Language::Russian => "RU",
    }
}

/// The names of the languages in themselves.
pub fn name_of(language: Language) -> &'static str {
    match language {
        Language::English => "English",
        Language::Ukrainian => "Українська",
        Language::Russian => "Русский",
    }
}
