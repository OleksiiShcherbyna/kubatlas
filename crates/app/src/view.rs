//! The frame of the window and the pieces all pages are made of.

use iced::widget::{
    canvas, center, column, container, markdown, mouse_area, opaque, responsive, row, scrollable,
    space, stack, text as fragment, tooltip,
};
use iced::{Center, Color, Element, Fill, Shrink, Size, border, padding};
use kubatlas_content::{Exam, Language, Level, Place, Task as Exercise};
use kubatlas_store::Closing;

use crate::app::{App, LabState, Leave, Message, Page, Phase, Stage, Work};
use crate::chart::Chart;
use crate::code::Step;
use crate::icon::{Icon, icon};
use crate::logo::Logo;
use crate::smooth::{self, Mark, Ring, arrive, choice, rise, shaded};
use crate::theme::{
    self, BODY, CARD, Colors, GAP, Hue, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, Toward, WIDE,
};

/// The strip at the top by which the window is moved. The buttons of the window lie on it.
const TOP: f32 = 30.0;
/// What is left of the window around the sheet with the pages.
const RIM: f32 = 8.0;
/// The same during an exam, when it holds the name of it and the state of the cluster.
const BAR: f32 = 48.0;
/// How wide the pages at the left are, with their names and without.
const SIDE: f32 = 212.0;
const SLIM: f32 = 60.0;
/// How far the words of a page are from its edges.
pub const MARGIN: f32 = 36.0;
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

/// How wide these words are in one line.
fn width_of(words: &str, size: f32) -> f32 {
    use iced::advanced::text::Paragraph as _;
    <iced::Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(iced::advanced::Text {
        content: words,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: fragment::LineHeight::default(),
        font: theme::TEXT,
        align_x: iced::advanced::text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: fragment::Shaping::Advanced,
        wrapping: fragment::Wrapping::None,
    })
    .min_bounds()
    .width
}

/// One line of small words. What does not fit is left out after a whole word.
pub fn one_line<'a>(words: String, color: Color) -> View<'a> {
    let line = responsive(move |room| {
        let mut shown = words.clone();
        while width_of(&shown, SMALL) > room.width {
            let kept = shown.trim_end_matches('…').trim_end();
            let Some((kept, _)) = kept.rsplit_once(' ') else {
                break;
            };
            shown = format!("{}…", kept.trim_end_matches([',', ':']));
        }
        small(shown, color)
            .wrapping(fragment::Wrapping::None)
            .into()
    });
    container(line).height(SMALL * 1.3).clip(true).into()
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
    // The main thing to do needs no drawing to be seen.
    let sign = (look != Look::Primary).then(|| icon(which, ink, 16.0));
    let inside = row![]
        .push(sign)
        .push(strong(words, BODY))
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

/// A thin line across.
pub fn rule<'a>(c: Colors) -> View<'a> {
    let line = container(space()).width(Fill).height(1);
    line.style(theme::plain(c.line)).into()
}

/// Several views of the same thing: the chosen one is underlined.
pub fn tabs<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let mut line = row![].spacing(20);
    for (i, (name, message)) in names.into_iter().enumerate() {
        let here = chosen == Some(i);
        let look = if here { Look::Chosen } else { Look::Word };
        let words = strong(name, theme::LABEL).wrapping(fragment::Wrapping::None);
        line = line.push(
            smooth::press(c, look, words)
                .padding([9, 0])
                .on_press(message),
        );
    }
    choice(c, chosen, Mark::Line, line).into()
}

/// Several values of which one is chosen, in a hollow.
pub fn segments<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let mut line = row![];
    for (i, (name, message)) in names.into_iter().enumerate() {
        let words = text(name)
            .size(theme::LABEL)
            .wrapping(fragment::Wrapping::None);
        let (look, words) = if chosen == Some(i) {
            (Look::Chosen, words.font(theme::STRONG))
        } else {
            (Look::Word, words)
        };
        line = line.push(
            smooth::press(c, look, words)
                .padding([5, 12])
                .radius(theme::RADIUS - 1.0)
                .on_press(message),
        );
    }
    container(choice(c, chosen, Mark::Pill, line))
        .padding(2)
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
        .padding([2, 7])
        .style(theme::field(hue.wash, 4.0))
        .into()
}

/// How hard a task is: one, two or three steps, and the word for it.
pub fn effort<'a>(c: Colors, level: Level, name: &'a str) -> View<'a> {
    let steps = match level {
        Level::Easy => 1,
        Level::Medium => 2,
        Level::Hard => 3,
    };
    let mut line = row![].spacing(2).align_y(iced::Bottom).height(11);
    let tone = c.signs[steps as usize - 1].bar;
    for i in 0..3 {
        let tone = if i < steps { tone } else { c.line };
        let step = container(space()).width(3).height(5 + 3 * i);
        line = line.push(step.style(theme::plain(tone)));
    }
    let words = small(name, c.soft).wrapping(fragment::Wrapping::None);
    row![line, words].spacing(7).align_y(Center).into()
}

pub fn dot<'a>(color: Color, size: f32) -> View<'a> {
    container(space())
        .width(size)
        .height(size)
        .style(theme::field(color, size / 2.0))
        .into()
}

/// A number in a small field.
pub fn disc<'a>(back: Color, size: f32, content: impl Into<View<'a>>) -> View<'a> {
    container(content)
        .center(size)
        .style(theme::field(back, 4.0))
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

/// The same as a whole page, in the middle and no wider than is good to read.
pub fn page<'a>(c: Colors, width: f32, content: impl Into<View<'a>>) -> View<'a> {
    let column = container(content).width(Fill).max_width(width);
    let middle = container(column)
        .padding(padding::horizontal(MARGIN).top(GAP).bottom(MARGIN))
        .center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

/// A part of a page: its name, a line, and what belongs to it.
pub fn section<'a>(c: Colors, name: &'a str, content: impl Into<View<'a>>) -> View<'a> {
    column![strong(name, LARGE), rule(c), content.into()]
        .spacing(GAP)
        .width(Fill)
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

/// A sentence in which code stands between backticks.
fn note<'a>(c: Colors, words: &str) -> View<'a> {
    let part = |(i, part): (usize, &str)| {
        let part = iced::widget::span::<(), iced::Font>(part.to_owned());
        if i % 2 == 1 {
            part.font(theme::TERM)
                .size(theme::TERM_SIZE)
                .color(c.accent)
        } else {
            part
        }
    };
    let spans: Vec<_> = words.split('`').enumerate().map(part).collect();
    iced::widget::rich_text(spans)
        .size(BODY)
        .font(theme::TEXT)
        .width(Fill)
        .into()
}

/// A line of code with its colours. What does not fit goes on in the next line.
pub fn code_line<'a>(c: Colors, line: &[(crate::code::Kind, String)]) -> View<'a> {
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

/// How a text is drawn: a command that stands in a sentence shows its parts, and one that stands
/// alone has a field and the colours of a solution.
struct Prose(Colors);

impl<'a> markdown::Viewer<'a, Message> for Prose {
    fn on_link_click(url: markdown::Uri) -> Message {
        Message::Link(url)
    }

    fn paragraph(&self, settings: markdown::Settings, text: &markdown::Text) -> View<'a> {
        let mut spans = Vec::new();
        for span in text.spans(settings.style).iter() {
            let code = span.font == Some(theme::TERM);
            if !code || !span.text.trim().contains(' ') {
                let span = span.clone();
                spans.push(if code {
                    span.size(theme::TERM_SIZE)
                } else {
                    span
                });
                continue;
            }
            for (kind, words) in crate::code::inline(&span.text) {
                // The gap between two letters of code is wide. That of the text holds a command
                // together.
                for part in words.split_inclusive(' ') {
                    let word = part.trim_end_matches(' ');
                    if !word.is_empty() {
                        let word = iced::widget::span(word.to_owned())
                            .font(theme::TERM)
                            .size(theme::TERM_SIZE);
                        spans.push(word.color(kind.color(self.0)));
                    }
                    if word.len() < part.len() {
                        spans.push(iced::widget::span(" ").font(theme::STRONG));
                    }
                }
            }
        }
        iced::widget::rich_text(spans)
            .size(settings.text_size)
            .line_height(1.5)
            .on_link_click(Message::Link)
            .into()
    }

    fn code_block(
        &self,
        _: markdown::Settings,
        _: Option<&'a str>,
        code: &'a str,
        _: &'a [markdown::Text],
    ) -> View<'a> {
        let lines = crate::code::block(code);
        let lines = column(lines.iter().map(|l| code_line(self.0, l)));
        container(lines)
            .padding([NEAR, GAP])
            .width(Fill)
            .style(theme::field(self.0.code.back, theme::RADIUS))
            .into()
    }
}

impl App {
    pub fn colors(&self) -> Colors {
        let of = |dark| Colors {
            chart: theme::sheet_of(self.land(), dark),
            ..theme::colors(dark)
        };
        let (now, before) = (of(self.dark), of(!self.dark));
        let t = self.turning();
        if t < 1.0 { before.toward(now, t) } else { now }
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

    /// The chart of an exam, with as much of the course sailed as there is solved.
    /// So much at its left is under the title.
    pub fn chart<'a>(&self, exam: &Exam, lead: f32) -> View<'a> {
        let (all, solved) = self.standing(&exam.id);
        self.draw_chart(exam, solved as f32 / all.max(1) as f32, lead)
    }

    /// The same chart before the voyage: an exam knows nothing of what was practised.
    pub fn sea<'a>(&self, exam: &Exam) -> View<'a> {
        self.draw_chart(exam, 0.0, 0.0)
    }

    fn draw_chart<'a>(&self, exam: &Exam, share: f32, lead: f32) -> View<'a> {
        let stops = exam.domains.iter().map(|d| {
            let tasks = self.tasks_of(exam, d);
            let done = share > 0.0
                && !tasks.is_empty()
                && tasks.iter().all(|t| self.progress.solved(&t.id));
            (d.weight, done)
        });
        let names = exam.domains.iter().map(|d| d.title(self.language).into());
        // On the page of the tasks a harbour that is pressed shows its topic alone, and once more
        // all of them.
        let pick = exam.domains.iter().map(|d| {
            let alone = self.part.as_ref() == Some(&d.id);
            Message::Part((!alone).then(|| d.id.clone()))
        });
        let here = |d: &kubatlas_content::Domain| self.part.as_ref() == Some(&d.id);
        let tasks = self.page == Page::Practice;
        canvas(Chart {
            land: self.land(),
            lead,
            name: exam.id.clone(),
            ink: self.colors().chart,
            stops: stops.collect(),
            share,
            names: names.collect(),
            pick: if tasks { pick.collect() } else { Vec::new() },
            chosen: exam.domains.iter().position(here).filter(|_| tasks),
            text: self.colors().text,
        })
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub fn view(&self) -> View<'_> {
        crate::load_font();
        // What has room depends on how large the window is.
        responsive(move |size| self.window(size)).into()
    }

    fn window(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        // During an exam there is nowhere else to go. Beside a terminal every column counts.
        let sitting = self.sitting_now();
        let side = match self.page {
            _ if sitting => 0.0,
            Page::Task if size.width < 1300.0 => SLIM,
            _ if size.width < 1080.0 => SIDE - 18.0,
            _ => SIDE,
        };
        let top = if sitting { BAR } else { TOP };
        let inside = Size::new(size.width - side - 2.0 * RIM, size.height - top - 2.0 * RIM);
        let page = match self.page {
            Page::Practice => self.practice(inside),
            Page::Task => self.bench(inside),
            Page::ExamIntro => self.exam_intro(inside),
            Page::Exam => self.sitting(inside),
            Page::Drill => self.drill_page(),
            Page::Progress => self.history(),
            Page::Settings => self.settings(),
        };
        let bar = if sitting {
            self.bar()
        } else {
            grip(space().width(Fill).height(TOP))
        };
        let mut window = column![bar];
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
            window = window.push(container(line).padding(padding::horizontal(MARGIN).bottom(GAP)));
        }
        let page = arrive(self.arrived(), self.way, c.ground, page);
        let window = window.push(container(page).height(Fill));
        let sheet = container(container(window).width(Fill).height(Fill).clip(true))
            .padding(1)
            .style(theme::sheet(c));
        let left = if side > 0.0 { 0.0 } else { RIM };
        let sheet = container(sheet).padding(padding::all(RIM).left(left));
        if let Some(at) = self.welcome {
            let page = container(self.welcome(at, size)).style(theme::plain(c.ground));
            let above = self.calendar.map(|month| self.calendar_card(month));
            let above = self.leave_question().or(above);
            return stack![page].push(above).into();
        }
        let mut all = row![];
        if side > 0.0 {
            all = all.push(self.side(side, size.height < 700.0));
        }
        let window = container(all.push(sheet)).style(theme::plain(c.side));
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking));
        let above = if self.leave != Leave::No {
            self.leave_question()
        } else if asking && self.page == Page::Exam {
            Some(self.finish_question())
        } else if self.cheer && !self.sitting_now() {
            Some(self.cheer_card())
        } else if let Some(month) = self.calendar {
            Some(self.calendar_card(month))
        } else if self.lab_card {
            Some(self.lab_card())
        } else if self.languages {
            Some(self.language_list())
        } else {
            None
        };
        // Always a stack: the window under a card stays the same, and nothing in it comes anew.
        stack![window].push(above).into()
    }

    /// Whether the cluster is to be turned off with the window, or that it is just going.
    fn leave_question(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let always = match self.leave {
            Leave::No => return None,
            Leave::Asking(always) => always,
            Leave::Stopping => {
                let content = column![
                    strong(w.leaving, theme::HEAD),
                    text(w.leaving_why).size(BODY).color(c.soft),
                    crate::smooth::running(c.raised, c.hue.bar, 4.0),
                    press(c, Look::Plain, w.leave_now, Some(Message::Close)),
                ];
                return Some(
                    self.dialog(content.spacing(20).width(400), Message::Leave(self.leave)),
                );
            }
        };
        let words = column![text(w.leave_why).size(BODY).color(c.soft)]
            .push(
                self.sitting_now()
                    .then(|| text(w.leave_exam).size(BODY).color(c.signs[1].ink)),
            )
            .spacing(TIGHT);
        let tick = iced::widget::checkbox(always)
            .label(w.leave_always)
            .size(18)
            .text_size(BODY)
            .font(theme::TEXT)
            .style(theme::tick(c))
            .on_toggle(|on| Message::Leave(Leave::Asking(on)));
        let with = |closing| Some(Message::CloseWith(closing));
        let answers = row![
            press(c, Look::Primary, w.leave_stop, with(Closing::Stop)),
            press(c, Look::Plain, w.leave_keep, with(Closing::Keep)),
            space().width(Fill),
            press(c, Look::Quiet, w.cancel, Some(Message::Leave(Leave::No))),
        ]
        .spacing(NEAR);
        let content = column![strong(w.leave, theme::HEAD), words, tick, answers];
        Some(self.dialog(content.spacing(20).width(520), Message::Leave(Leave::No)))
    }

    /// The pages, and below them everything that can be learned.
    fn side(&self, wide: f32, low: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let slim = wide <= SLIM;
        let logo = canvas(Logo { tile: false }).width(24).height(24);
        let head: View<'_> = if slim {
            container(logo).center_x(Fill).into()
        } else {
            let name = row![logo, loud("Kubatlas", theme::LARGE)]
                .spacing(9)
                .align_y(Center);
            container(name).padding(padding::left(NEAR)).into()
        };
        let mut pages = vec![
            (Icon::Book, w.practice, Page::Practice),
            (Icon::Exam, self.exam_word(), Page::ExamIntro),
        ];
        if self.drills().next().is_some() {
            pages.push((Icon::Terminal, w.drill, Page::Drill));
        }
        pages.push((Icon::Progress, w.progress, Page::Progress));
        pages.push((Icon::Settings, w.settings, Page::Settings));
        let shown = match self.page {
            Page::Task => Page::Practice,
            Page::Exam => Page::ExamIntro,
            page => page,
        };
        let here = pages.iter().position(|(_, _, page)| *page == shown);
        let here = here.unwrap_or(0);
        let mut list = column![].spacing(2);
        for (i, (which, name, page)) in pages.into_iter().enumerate() {
            let look = if i == here { Look::Chosen } else { Look::Word };
            let ink = theme::paint(c, look, true, false, false).text;
            let sign = icon(which, ink, 17.0);
            list = list.push(if slim {
                let button = smooth::press(c, look, container(sign).center_x(Fill))
                    .padding([10, 0])
                    .width(Fill)
                    .on_press(Message::Go(page));
                explained(c, button, name, tooltip::Position::Right)
            } else {
                let words = strong(name, theme::LABEL).wrapping(fragment::Wrapping::None);
                let line = row![sign, words].spacing(10).align_y(Center);
                smooth::press(c, look, line)
                    .padding([if low { 4 } else { 7 }, 9])
                    .width(Fill)
                    .on_press(Message::Go(page))
                    .into()
            });
        }
        let list = choice(c, Some(here), Mark::Field, list);
        let mut side = column![grip(space().width(Fill).height(TOP - 10.0)), head, list];
        if !slim {
            // Whatever does not fit scrolls; what lies below it is always seen.
            let all = scrollable(self.subjects(low))
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                ))
                .style(theme::scroll(c))
                .height(Fill);
            side = side.push(all);
        } else {
            side = side.push(space::vertical());
        }
        side = side.push(if slim {
            column![
                self.rank_chip(true),
                self.lab_chip(true),
                self.tongue(),
                self.sky()
            ]
            .spacing(2)
            .align_x(Center)
            .width(Fill)
        } else {
            let mut foot = column![self.rank_chip(false), rule(c)].spacing(NEAR);
            if self.needs_cluster() {
                foot = foot.push(self.lab_chip(false));
            }
            foot.push(row![self.tongue(), self.sky()].spacing(2))
        });
        container(side.spacing(if low { NEAR } else { ROOM }))
            .padding(padding::all(10).top(0))
            .width(wide)
            .height(Fill)
            .style(theme::plain(c.side))
            .into()
    }

    /// Each subject with its exams, and how many of the tasks are solved.
    fn subjects(&self, low: bool) -> View<'_> {
        let c = self.colors();
        let mut list = column![].spacing(if low { NEAR } else { GAP });
        let chosen = self.subject().map(|s| s.id.as_str());
        for subject in &self.curriculum.subjects {
            let mut names = self.curriculum.exams_of(&subject.id).map(|e| &e.short);
            let named = !names.all(|name| *name == subject.name);
            if low && named && chosen != Some(&subject.id) {
                // Only the name, which leads to its first exam: there is no room for all of them.
                let first = self.curriculum.exams_of(&subject.id).next();
                let name = row![space().width(17), text(&subject.name).size(theme::LABEL)];
                list = list.push(
                    smooth::press(c, Look::Word, name.spacing(10))
                        .padding([4, 9])
                        .width(Fill)
                        .on_press(first.map(|e| Message::Exam(e.id.clone()))),
                );
                continue;
            }
            // A course that is called like its subject needs no heading above it.
            let head = named.then(|| {
                container(small(&subject.name, c.faint)).padding(padding::left(9).bottom(TIGHT))
            });
            let mut exams = column![].push(head);
            for exam in self.curriculum.exams_of(&subject.id) {
                let here = exam.id == self.exam;
                let (all, solved) = self.standing(&exam.id);
                let (look, name) = if here {
                    (Look::Chosen, strong(&exam.short, theme::LABEL))
                } else {
                    (Look::Word, text(&exam.short).size(theme::LABEL))
                };
                // The same mark as on the chart: here one is.
                let tone = if here {
                    c.chart.course
                } else {
                    Color::TRANSPARENT
                };
                let line = row![
                    container(dot(tone, 7.0)).center_x(17),
                    name.width(Fill).wrapping(fragment::Wrapping::None),
                    small(format!("{solved} / {all}"), c.faint).wrapping(fragment::Wrapping::None),
                ]
                .spacing(10)
                .align_y(Center);
                let go = if self.page == Page::ExamIntro {
                    Message::ExamFor(exam.id.clone())
                } else {
                    Message::Exam(exam.id.clone())
                };
                exams = exams.push(
                    smooth::press(c, look, line)
                        .padding([if low { 3 } else { 6 }, 9])
                        .width(Fill)
                        .on_press(go),
                );
            }
            list = list.push(exams);
        }
        list.into()
    }

    fn needs_cluster(&self) -> bool {
        self.subject().is_some_and(|s| s.lab == Place::Cluster)
    }

    /// The button with the language of the window.
    fn tongue(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let look = if self.languages {
            Look::Picked
        } else {
            Look::Quiet
        };
        let words = strong(letters(self.language), SMALL).wrapping(fragment::Wrapping::None);
        let button = smooth::press(c, look, container(words).center_x(18).center_y(18))
            .padding(9)
            .on_press(Message::Languages);
        explained(c, button, w.language, tooltip::Position::Top)
    }

    fn sky(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (sky, name) = if self.dark {
            (Icon::Sun, w.day)
        } else {
            (Icon::Moon, w.night)
        };
        let button = round(c, Look::Quiet, sky, Some(Message::Theme(!self.dark)));
        explained(c, button, name, tooltip::Position::Top)
    }

    /// The bar at the top during an exam.
    fn bar(&self) -> View<'_> {
        let sitting = self.sitting.as_ref();
        let exam = sitting.and_then(|s| self.curriculum.exam(&s.exam));
        let short = exam.map_or("", |e| e.short.as_str());
        let name = strong(format!("{} {short}", self.exam_word()), BODY);
        let mut right = row![].spacing(2).align_y(Center);
        if self.needs_cluster() {
            right = right.push(self.lab_chip(false));
        }
        let right = right.push(self.tongue()).push(self.sky());
        // The middle stays in the middle whatever stands beside it.
        let bar = row![
            space().width(Fill),
            name,
            container(right)
                .padding(padding::right(GAP))
                .width(Fill)
                .align_x(iced::Right),
        ]
        .align_y(Center)
        .height(BAR);
        grip(bar)
    }

    /// Where a small card opens: over the foot of the pages, or under the bar of an exam.
    fn beside<'a>(&self, card: impl Into<View<'a>>, away: Message) -> View<'a> {
        let card = rise(self.colors().ground, 0, opaque(card.into())).at_once();
        let place = container(card.radius(CARD)).width(Fill).height(Fill);
        let place = if self.sitting_now() {
            place
                .padding(padding::top(BAR).right(GAP))
                .align_x(iced::Right)
        } else {
            place
                .padding(padding::left(10).bottom(112))
                .align_y(iced::Bottom)
        };
        mouse_area(place).on_press(away).into()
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

    fn lab_chip(&self, slim: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = self.lab_words();
        let moving = matches!(
            self.lab_state,
            LabState::Busy(_) | LabState::Leaving | LabState::Going
        );
        let sign = if moving {
            ring(None, [c.line, tone], 13.0, 2.0, space())
        } else {
            dot(tone, 8.0)
        };
        if slim {
            let button = smooth::press(c, Look::Quiet, container(sign).center(18))
                .padding(9)
                .on_press(Message::LabCard);
            let words = format!("{}: {state}", w.lab);
            return explained(c, button, words, tooltip::Position::Right);
        }
        let state = small(state, c.soft).wrapping(fragment::Wrapping::None);
        if self.sitting_now() {
            let line = row![sign, state].spacing(NEAR).align_y(Center);
            return smooth::press(c, Look::Quiet, line)
                .padding([8, 10])
                .on_press(Message::LabCard)
                .into();
        }
        let line = row![
            container(sign).center_x(17),
            column![strong(w.lab, theme::LABEL), state],
        ]
        .spacing(10)
        .align_y(Center);
        smooth::press(c, Look::Quiet, line)
            .padding([6, 9])
            .width(Fill)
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
        self.beside(card, Message::Languages)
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
            text(w.lab_text).size(theme::LABEL).color(c.soft),
            text(w.lab_why).size(theme::LABEL).color(c.soft)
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
            let more = smooth::press(c, Look::Link, text(w.to_settings).size(theme::LABEL))
                .padding(0)
                .on_press(Message::Go(Page::Settings));
            card = card.push(more);
        }
        let card = container(card)
            .padding(WIDE)
            .width(380)
            .style(theme::afloat(c));
        self.beside(card, Message::LabCard)
    }

    pub fn prose<'a>(&self, items: &'a [markdown::Item]) -> View<'a> {
        let c = self.colors();
        let style = markdown::Style {
            font: theme::TEXT,
            inline_code_font: theme::TERM,
            code_block_font: theme::CODE,
            // Only the letters and their colours: a field behind them makes a text restless.
            inline_code_highlight: markdown::Highlight {
                background: Color::TRANSPARENT.into(),
                border: border::rounded(0),
            },
            inline_code_padding: padding::all(0),
            inline_code_color: c.accent,
            link_color: c.accent,
        };
        let mut settings = markdown::Settings::with_text_size(BODY + 1.0, style);
        settings.code_size = 14.5.into();
        settings.spacing = GAP.into();
        markdown::view_with(items, settings, &Prose(c))
    }

    /// The steps of a solution, each on a card of its own with what can be done with it.
    pub fn steps<'a>(&'a self, steps: &'a [Step]) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        // Before the task is prepared its commands would find nothing in the cluster.
        let ready = |w: &Work| matches!(w.stage, Stage::Working | Stage::Checking);
        let there = self.terminal.as_ref().is_some_and(|t| !t.ended)
            && (self.page != Page::Task || self.work.as_ref().is_some_and(ready));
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
                let button = round(c, Look::Quiet, which, Some(message));
                explained(c, button, name, tooltip::Position::Top)
            };
            let mut tools = row![tool(which, name, Message::Copy(step.code.clone()))];
            if there {
                let into = tool(Icon::Terminal, w.type_in, Message::Type(step.code.clone()));
                tools = tools.push(into);
            }
            let head = row![
                strong((i + 1).to_string(), BODY + 1.0)
                    .color(c.chart.course)
                    .width(14),
                note(c, &step.note),
                tools,
            ]
            .spacing(NEAR)
            .align_y(Center);
            let mut lines = column![];
            for line in &step.lines {
                lines = lines.push(code_line(c, line));
            }
            let code = container(lines)
                .padding([GAP, ROOM])
                .width(Fill)
                .style(theme::field(c.code.back, theme::RADIUS));
            list = list.push(rise(c.ground, 0, column![head, code].spacing(TIGHT)));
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
        let card = rise(self.colors().ground, 0, opaque(card)).at_once();
        let all = mouse_area(center(card.radius(CARD))).on_press(away);
        opaque(shaded(Color::from_rgba8(10, 14, 30, 0.55), all))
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
