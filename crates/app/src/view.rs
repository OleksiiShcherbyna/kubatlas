//! How the window looks.

use std::time::Duration;

use iced::widget::{
    canvas, column, container, markdown, mouse_area, opaque, responsive, row, rule, scrollable,
    space, stack, text as fragment, text_input, tooltip,
};
use iced::{Center, Color, Element, Fill, Length, Shrink, border, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Kind, Language, Level, Task as Exercise};
use kubatlas_exam::{Score, clock_face};
use kubatlas_grader::{Report, Verdict};
use kubatlas_lab::Step;

use crate::app::{App, Filter, LabState, Message, Page, Phase, Sitting, Stage, Tab, Work};
use crate::icon::{Icon, icon, popping};
use crate::logo::Logo;
use crate::smooth::{self, Cells, Mark, arrive, choice, fold, meter};
use crate::theme::{
    self, BODY, Colors, FAR, GAP, HUGE, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE,
};
use crate::words;

/// Above what lies in the corner of the window. On macOS the buttons of the window are there; the
/// pictures are drawn with room for them on every system.
const TOP: f32 = if cfg!(any(target_os = "macos", test)) {
    40.0
} else {
    16.0
};
/// How wide the list at the left is, and what is left of it beside a terminal.
const SIDE: f32 = 228.0;
const RAIL: f32 = 76.0;

pub type View<'a> = Element<'a, Message>;

/// Text in the font of the page.
pub fn text<'a>(words: impl fragment::IntoFragment<'a>) -> iced::widget::Text<'a> {
    iced::widget::text(words).font(theme::face().text)
}

pub fn strong<'a>(words: impl fragment::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(theme::face().strong)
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
    smooth::press(c, look, label(look, words))
        .on_press(message)
        .into()
}

fn label<'a>(look: Look, words: impl fragment::IntoFragment<'a>) -> iced::widget::Text<'a> {
    match look {
        Look::Primary => strong(words, BODY),
        _ => text(words).size(BODY),
    }
}

/// A button with a drawing before its words.
fn press_with<'a>(
    c: Colors,
    look: Look,
    which: Icon,
    words: impl fragment::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    let ink = theme::paint(c, look, message.is_some(), false, false).text;
    let inside = row![icon(which, ink, 16.0), label(look, words)]
        .spacing(NEAR)
        .align_y(Center);
    smooth::press(c, look, inside).on_press(message).into()
}

/// A link: only its words, in the colour of the accent.
fn link<'a>(c: Colors, words: &'a str, message: Message) -> View<'a> {
    let line = row![text(words).size(BODY), icon(Icon::Link, c.faint, 14.0)];
    smooth::press(c, Look::Link, line.spacing(6).align_y(Center))
        .padding([4, 0])
        .on_press(message)
        .into()
}

/// Several of which one is chosen, in a row.
fn several<'a>(
    c: Colors,
    chosen: Option<usize>,
    mark: Mark,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let (gap, padding) = match mark {
        Mark::Block => (2.0, [6.0, 12.0]),
        Mark::Line => (22.0, [9.0, 0.0]),
    };
    let mut line = row![].spacing(gap);
    for (i, (name, message)) in names.into_iter().enumerate() {
        let look = if chosen == Some(i) {
            Look::Chosen
        } else {
            Look::Word
        };
        line = line.push(
            smooth::press(c, look, text(name).size(BODY))
                .padding(padding)
                .on_press(message),
        );
    }
    choice(c, chosen, mark, line).into()
}

/// The same in a frame, as one thing that is set.
pub fn segments<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    container(several(c, chosen, Mark::Block, names))
        .padding(2)
        .style(theme::track(c))
        .into()
}

/// Something with words that come up beside it.
fn explained<'a>(
    c: Colors,
    what: impl Into<View<'a>>,
    words: impl fragment::IntoFragment<'a>,
    side: tooltip::Position,
) -> View<'a> {
    let words = container(small(words, c.text))
        .padding([6, 11])
        .style(theme::afloat(c));
    tooltip(what, words, side).gap(NEAR).into()
}

/// A thin line across.
fn across<'a>(c: Colors) -> View<'a> {
    rule::horizontal(1).style(theme::line(c)).into()
}

/// How hard a task is, as one, two or three bars.
fn effort<'a>(c: Colors, level: Level, name: &'a str) -> View<'a> {
    let much = match level {
        Level::Easy => 1,
        Level::Medium => 2,
        Level::Hard => 3,
    };
    let mut bars = row![].spacing(2).align_y(iced::Bottom);
    for i in 0..3 {
        let ink = if i < much { c.soft } else { c.line };
        bars = bars.push(
            container(space())
                .width(3)
                .height(5 + 3 * i)
                .style(theme::field(ink, 1.0)),
        );
    }
    row![bars, small(name, c.soft)]
        .spacing(NEAR)
        .align_y(Center)
        .into()
}

pub fn dot<'a>(color: Color, size: f32) -> View<'a> {
    container(space())
        .width(size)
        .height(size)
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: border::rounded(size / 2.0),
            ..container::Style::default()
        })
        .into()
}

fn bar<'a>(c: Colors, share: f32, tone: Color, height: f32) -> View<'a> {
    meter(share, c.raised, theme::bar(c, tone), height).into()
}

/// A number in a small frame, like a key.
fn badge<'a>(words: String, ink: Color, edge: Color) -> View<'a> {
    container(small(words, ink).font(theme::face().strong))
        .center(24)
        .style(move |_| container::Style {
            border: border::rounded(4).width(1).color(edge),
            ..container::Style::default()
        })
        .into()
}

fn narrow() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6))
}

/// Beside something that scrolls: ends where the text there ends, not where its bar is.
fn beside_bar<'a>(content: impl Into<View<'a>>) -> View<'a> {
    container(content)
        .width(Fill)
        .padding(padding::right(ROOM))
        .into()
}

fn scrolling<'a>(c: Colors, content: impl Into<View<'a>>) -> View<'a> {
    scrollable(container(content).padding(padding::right(ROOM)).width(Fill))
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .into()
}

/// The same in the middle of the page and no wider than is good to read.
pub fn page<'a>(c: Colors, width: f32, content: impl Into<View<'a>>) -> View<'a> {
    let column = container(content).width(Fill).max_width(width);
    let middle = container(column)
        .padding(padding::horizontal(FAR).top(NEAR).bottom(FAR + ROOM))
        .center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

impl App {
    pub fn colors(&self) -> Colors {
        theme::colors(self.dark)
    }

    /// The colour of an exam on the map.
    fn tone(&self, exam: &str) -> theme::Hue {
        let exams = self.curriculum.exams.iter().zip(self.colors().exams);
        let mut ours = exams.filter(|(e, _)| e.id == exam);
        ours.next().map_or(self.colors().hue, |(_, hue)| hue)
    }

    /// From 0 to 1 while a page is coming.
    fn arrived(&self) -> f32 {
        self.arrival.interpolate(0.0, 1.0, self.frame)
    }

    pub fn view(&self) -> View<'_> {
        crate::load_font();
        // What has room depends on how wide the window is.
        responsive(move |size| self.window(size.width)).into()
    }

    fn window(&self, width: f32) -> View<'_> {
        theme::set_face(self.language);
        let c = self.colors();
        let page = match self.page {
            Page::Practice => self.practice(width - SIDE),
            Page::Task => self.bench(),
            Page::ExamIntro => self.exam_intro(),
            Page::Exam => self.sitting(),
            Page::Progress => self.history(),
            Page::Settings => self.settings(),
        };
        // Beside a terminal every bit of width counts.
        let slim = match self.page {
            Page::Task => self
                .work
                .as_ref()
                .is_some_and(|w| w.task.kind() == Kind::Task),
            _ => self.page == Page::Exam && self.sitting_now(),
        };
        let mut window = column![];
        if let Some(notice) = &self.notice {
            window = window.push(
                container(
                    row![
                        icon(Icon::Wrong, c.bad, 18.0),
                        text(notice).size(BODY).width(Fill),
                        press(c, Look::Quiet, self.words().close, Some(Message::Dismiss)),
                    ]
                    .spacing(GAP)
                    .align_y(Center),
                )
                .padding([NEAR, WIDE])
                .style(theme::plain(theme::hue_of(c, c.bad).wash)),
            );
        }
        if !slim {
            window = window.push(grip(space().width(Fill).height(TOP - NEAR)));
        }
        let page = arrive(self.arrived(), self.way, c.ground, page);
        window = window.push(container(page).height(Fill));
        let left = if slim { self.rail() } else { self.side() };
        let window = row![left, rule::vertical(1).style(theme::line(c)), window];
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking))
            && self.page == Page::Exam;
        let window = container(window).style(theme::plain(c.ground));
        if asking {
            stack![window, self.finish_question()].into()
        } else {
            window.into()
        }
    }

    /// The list at the left: the exams, the other pages, the lab and how the window looks.
    fn side(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let name = row![
            canvas(Logo { tile: false }).width(24).height(24),
            strong("Kubatlas", LARGE),
            // What all this is, so that one can see whether it is up to date.
            small(env!("CARGO_PKG_VERSION"), c.faint),
        ]
        .spacing(NEAR)
        .align_y(Center);
        let look = |chosen| if chosen { Look::Chosen } else { Look::Quiet };
        let place = padding::horizontal(GAP);
        let heading = container(small(w.practice, c.faint)).padding(place.bottom(6));
        let mut list = column![heading].spacing(1);
        let mut here = None;
        let exams = self.curriculum.exams.iter().zip(c.exams);
        for (i, (exam, hue)) in exams.enumerate() {
            let chosen = matches!(self.page, Page::Practice | Page::Task) && exam.id == self.exam;
            if chosen {
                here = Some(i + 1);
            }
            let (all, solved) = self.standing(&exam.id);
            let line = row![
                container(space())
                    .width(10)
                    .height(10)
                    .style(theme::field(hue.bar, 2.0)),
                text(&exam.short).size(BODY).width(Fill),
                small(format!("{solved} / {all}"), c.faint),
            ]
            .spacing(GAP)
            .align_y(Center);
            list = list.push(
                smooth::press(c, look(chosen), line)
                    .padding([7.0, GAP])
                    .width(Fill)
                    .on_press(Message::Exam(exam.id.clone())),
            );
        }
        list = list.push(space().height(ROOM));
        let before = self.curriculum.exams.len() + 2;
        for (i, (which, name, page)) in self.pages().into_iter().enumerate() {
            let chosen = page == self.page || (page, self.page) == (Page::ExamIntro, Page::Exam);
            if chosen {
                here = Some(before + i);
            }
            let ink = theme::paint(c, look(chosen), true, false, false).text;
            let line = row![icon(which, ink, 16.0), text(name).size(BODY)]
                .spacing(GAP - 3.0)
                .align_y(Center);
            list = list.push(
                smooth::press(c, look(chosen), line)
                    .padding([7.0, GAP - 3.0])
                    .width(Fill)
                    .on_press(Message::Go(page)),
            );
        }
        let language = Language::ALL.iter().position(|l| *l == self.language);
        let codes = Language::ALL.map(|l| (code(l), Message::Language(l)));
        let mut codes_line = row![].spacing(1);
        for (i, (name, message)) in codes.into_iter().enumerate() {
            let words = small(
                name,
                theme::paint(c, look(language == Some(i)), true, false, false).text,
            );
            codes_line = codes_line.push(
                smooth::press(c, look(language == Some(i)), words)
                    .padding([6, 9])
                    .on_press(message),
            );
        }
        let foot = row![
            choice(c, language, Mark::Block, codes_line),
            space::horizontal(),
            self.sky(),
        ]
        .align_y(Center);
        let all = column![
            container(name).padding(place),
            space().height(WIDE),
            choice(c, here, Mark::Block, list),
            space::vertical(),
            across(c),
            self.lab_line(),
            across(c),
            foot,
        ]
        .spacing(NEAR);
        grip(
            container(all)
                .padding(padding::all(NEAR + 2.0).top(TOP))
                .width(SIDE)
                .height(Fill)
                .style(theme::plain(c.side)),
        )
    }

    /// The pages besides practice.
    fn pages(&self) -> [(Icon, &'static str, Page); 3] {
        let w = self.words();
        [
            (Icon::Exam, w.exam, Page::ExamIntro),
            (Icon::Progress, w.progress, Page::Progress),
            (Icon::Settings, w.settings, Page::Settings),
        ]
    }

    /// The same beside a terminal: only drawings.
    fn rail(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let right = tooltip::Position::Right;
        let mut all = column![canvas(Logo { tile: false }).width(26).height(26)]
            .spacing(TIGHT)
            .align_x(Center);
        // During an exam there is nowhere else to go.
        if !self.sitting_now() {
            all = all.push(space().height(GAP));
            let practice = (Icon::Practice, w.practice, Page::Practice);
            for (which, name, page) in [practice].into_iter().chain(self.pages()) {
                let button = smooth::press(c, Look::Quiet, icon(which, c.soft, 18.0))
                    .padding(10)
                    .on_press(Message::Go(page));
                all = all.push(explained(c, button, name, right));
            }
        }
        let (switch, words) = self.switch_of_lab();
        let next = Language::ALL.iter().position(|l| *l == self.language);
        let next = Language::ALL[next.map_or(0, |i| (i + 1) % Language::ALL.len())];
        let language = smooth::press(c, Look::Quiet, small(code(self.language), c.soft))
            .padding([8, 9])
            .on_press(Message::Language(next));
        let all = all
            .push(space::vertical())
            .push(dot(self.lab_words().0, 7.0))
            .push(explained(c, switch, words, right))
            .push(space().height(NEAR))
            .push(explained(c, language, w.language, right))
            .push(self.sky());
        grip(
            container(all)
                .padding(padding::vertical(ROOM).top(TOP + NEAR))
                .center_x(RAIL)
                .height(Fill)
                .style(theme::plain(c.side)),
        )
    }

    /// Changes between light and dark.
    fn sky(&self) -> View<'_> {
        let c = self.colors();
        let which = if self.dark { Icon::Sun } else { Icon::Moon };
        smooth::press(c, Look::Quiet, icon(which, c.soft, 17.0))
            .padding(8)
            .on_press(Message::Theme(!self.dark))
            .into()
    }

    /// How the lab is, with the colour of that.
    fn lab_words(&self) -> (Color, &'static str) {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, _] = c.signs;
        match self.lab_state {
            LabState::Unknown => (c.mark, "…"),
            LabState::Missing => (warn.bar, w.lab_missing),
            LabState::Absent => (c.mark, w.lab_none),
            LabState::Stopped => (c.mark, w.lab_off),
            LabState::Running => (good.bar, w.lab_on),
            LabState::Busy(_) => (warn.bar, w.lab_busy),
        }
    }

    /// The switch is always there; what it does depends on the lab. During an exam it rests.
    fn switch_of_lab(&self) -> (View<'_>, &'static str) {
        let (c, w) = (self.colors(), self.words());
        let (words, message) = match self.lab_state {
            LabState::Running => (w.lab_stop, Some(Message::LabStop)),
            LabState::Stopped => (w.lab_start, Some(Message::LabUp)),
            LabState::Absent => (w.lab_make, Some(Message::LabUp)),
            LabState::Missing => (w.lab_get, Some(Message::LabInstall)),
            LabState::Unknown | LabState::Busy(_) => (w.lab_busy, None),
        };
        let message = message.filter(|_| !self.sitting_now() && !self.busy && !self.installing);
        let ink = match (&message, self.lab_state) {
            (None, _) => c.mark,
            (_, LabState::Running) => c.good,
            _ => c.text,
        };
        let switch = smooth::press(c, Look::Plain, icon(Icon::Power, ink, 17.0))
            .padding(8)
            .on_press(message);
        (switch.into(), words)
    }

    fn lab_line(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = self.lab_words();
        let (switch, words) = self.switch_of_lab();
        let said = column![
            text(w.lab).size(BODY),
            row![dot(tone, 7.0), small(state, c.soft)]
                .spacing(6)
                .align_y(Center)
        ]
        .width(Fill);
        let switch = explained(c, switch, words, tooltip::Position::Top);
        container(row![said, switch].align_y(Center))
            .padding(padding::vertical(TIGHT).left(GAP))
            .into()
    }

    // ---- Practice --------------------------------------------------------------------------

    fn practice(&self, width: f32) -> View<'_> {
        let c = self.colors();
        let Some(exam) = self.current_exam() else {
            return space().into();
        };
        let mut content = column![
            self.practice_head(exam, width > 900.0),
            self.map(exam, width > 900.0),
            self.filters()
        ]
        .spacing(WIDE);
        let mut any = false;
        for domain in &exam.domains {
            if let Some(part) = self.domain(exam, domain) {
                any = true;
                content = content.push(part);
            }
        }
        if !any {
            content = content.push(text(self.words().nothing_here).size(BODY).color(c.soft));
        }
        page(c, 1000.0, content)
    }

    fn practice_head<'a>(&'a self, exam: &'a Exam, wide: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let (all, solved) = self.standing(&exam.id);
        let mut facts = format!(
            "{all} {}, {}: {solved}",
            words::tasks(self.language, all),
            w.solved
        );
        if let Some(version) = &exam.kubernetes {
            facts.push_str(&format!(", Kubernetes {version}"));
        }
        let random = match exam.kind {
            ExamKind::Tasks => w.random_task,
            ExamKind::Questions => w.random_question,
        };
        let any = (all > 0).then_some(Message::Random);
        let random = if wide {
            press_with(c, Look::Plain, Icon::Random, random, any)
        } else {
            let button = smooth::press(c, Look::Plain, icon(Icon::Random, c.text, 18.0));
            explained(c, button.on_press(any), random, tooltip::Position::Bottom)
        };
        let mut buttons = row![random].spacing(NEAR).align_y(Center);
        if let Some(task) = self.ahead() {
            let go = Message::Open(task.id.clone());
            // Who has not begun has nothing to continue.
            let first = solved == 0 && !self.progress.tasks.contains_key(&task.id);
            let name = if first { w.exam_start } else { w.go_on };
            let button = press_with(c, Look::Primary, Icon::Start, name, Some(go));
            let title = self.title(task);
            buttons = buttons.push(explained(c, button, title, tooltip::Position::Bottom));
        }
        let words = column![
            strong(&exam.name, TITLE),
            text(facts).size(BODY).color(c.soft)
        ]
        .spacing(TIGHT)
        .width(Fill);
        row![words, buttons]
            .spacing(WIDE)
            .align_y(iced::Bottom)
            .into()
    }

    /// The title of a task in the language of the window.
    fn title<'a>(&self, task: &'a Exercise) -> &'a str {
        let ours = task.translation.get(self.language.code());
        ours.map_or(task.title.as_str(), |t| t.title.as_str())
    }

    /// The colour of a task on the map.
    fn cell(&self, task: &Exercise, hue: theme::Hue) -> Color {
        match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => hue.bar,
            Some(r) if r.tries > 0 => theme::with_alpha(hue.bar, 0.45),
            _ => theme::with_alpha(self.colors().mark, 0.38),
        }
    }

    /// The exam as a map: each part is as wide as its share of the points, and each square is a
    /// task. A part that is pressed is shown alone.
    fn map<'a>(&'a self, exam: &'a Exam, named: bool) -> View<'a> {
        let c = self.colors();
        let hue = self.tone(&exam.id);
        let mut all = row![].spacing(TIGHT);
        for domain in &exam.domains {
            let tasks = self.tasks_of(exam, domain);
            let cells = Cells {
                colors: tasks.iter().map(|t| self.cell(t, hue)).collect(),
                shown: self.arrived(),
            };
            let chosen = self.part.as_deref() == Some(&domain.id);
            let ink = if chosen { hue.ink } else { c.text };
            let share = strong(format!("{}%", domain.weight), LARGE).color(ink);
            let title = domain.title(self.language);
            let mut inside = column![share];
            if named {
                let name = small(title, c.soft);
                inside = inside.push(container(name).height(52).clip(true));
            }
            let inside = inside
                .push(space().height(GAP))
                .push(canvas(cells).width(Fill).height(42));
            let look = if chosen { Look::Picked } else { Look::Plain };
            // The mark of the exam, not of what can be pressed.
            let colors = Colors { hue, ..c };
            let part = smooth::press(colors, look, inside)
                .padding([GAP, 10.0])
                .width(Fill)
                .on_press(Message::Part(domain.id.clone()));
            let part = if named {
                part.into()
            } else {
                explained(c, part, title, tooltip::Position::Bottom)
            };
            all = all.push(container(part).width(Length::FillPortion(domain.weight as u16)));
        }
        all.into()
    }

    fn filters(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let all = [
            (w.all, Filter::All),
            (w.to_do, Filter::ToDo),
            (w.easy, Filter::Only(Level::Easy)),
            (w.medium, Filter::Only(Level::Medium)),
            (w.hard, Filter::Only(Level::Hard)),
        ];
        let here = all.iter().position(|(_, f)| *f == self.filter);
        let names = all.map(|(name, filter)| (name, Message::Filter(filter)));
        let find = text_input(w.find, &self.find)
            .on_input(Message::Find)
            .font(theme::face().text)
            .size(BODY)
            .padding([7, 12])
            .style(theme::entry(c));
        row![
            several(c, here, Mark::Block, names),
            container(container(find).max_width(260)).align_right(Fill),
        ]
        .spacing(ROOM)
        .align_y(Center)
        .into()
    }

    /// The tasks of one part, the easy ones first.
    fn tasks_of(&self, exam: &Exam, domain: &Domain) -> Vec<&Exercise> {
        let place = format!("{}/{}/", exam.id, domain.id);
        let ours = |t: &&Exercise| t.topics.iter().any(|topic| topic.starts_with(&place));
        let mut tasks: Vec<&Exercise> = self.library.tasks.iter().filter(ours).collect();
        tasks.sort_by_key(|t| (t.level, &t.id));
        tasks
    }

    /// What to go on with: a task that was begun, or else the next one that is not solved.
    fn ahead(&self) -> Option<&Exercise> {
        let exam = self.current_exam()?;
        let all = exam.domains.iter().flat_map(|d| self.tasks_of(exam, d));
        let open: Vec<&Exercise> = all.filter(|t| !self.progress.solved(&t.id)).collect();
        let begun = |t: &&&Exercise| self.progress.tasks.contains_key(&t.id);
        open.iter().find(begun).or(open.first()).copied()
    }

    /// One part with its tasks, or nothing when none of them is wanted now.
    fn domain<'a>(&'a self, exam: &'a Exam, domain: &'a Domain) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        if self.part.as_ref().is_some_and(|p| *p != domain.id) {
            return None;
        }
        let place = format!("{}/{}/", exam.id, domain.id);
        let mut tasks = self.tasks_of(exam, domain);
        let none = tasks.is_empty();
        let all = tasks.len();
        let solved = tasks.iter().filter(|t| self.progress.solved(&t.id));
        let solved = solved.count();
        let wanted = self.find.trim().to_lowercase();
        tasks.retain(|t| match self.filter {
            Filter::All => true,
            Filter::ToDo => !self.progress.solved(&t.id),
            Filter::Only(level) => t.level == level,
        });
        tasks.retain(|t| self.title(t).to_lowercase().contains(&wanted));
        if tasks.is_empty() && !(none && wanted.is_empty() && self.filter == Filter::All) {
            return None;
        }
        // What one looks for is never hidden.
        let open = !self.folded.contains(&place) || !wanted.is_empty();
        let mark = if open { Icon::Open } else { Icon::Forward };
        let head = row![
            icon(mark, c.faint, 16.0),
            strong(domain.title(self.language), LARGE).width(Fill),
            small(format!("{}% {}", domain.weight, w.of_exam), c.soft),
            small(format!("{solved} / {all}"), c.soft)
                .width(56)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(GAP)
        .align_y(Center);
        let head = smooth::press(c, Look::Quiet, head)
            .padding([NEAR, GAP])
            .width(Fill)
            .on_press(Message::Fold(place));
        let mut rows = column![];
        if none {
            let words = text(w.no_tasks).size(BODY).color(c.faint);
            rows = rows.push(container(words).padding([GAP, 40.0]));
        }
        for task in tasks {
            rows = rows.push(self.task_row(task));
        }
        Some(column![head, across(c), space().height(TIGHT), fold(open, rows)].into())
    }

    fn task_row<'a>(&'a self, task: &'a Exercise) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mark = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => icon(Icon::Right, c.good, 16.0),
            Some(r) if r.tries > 0 => icon(Icon::Begun, c.warn, 16.0),
            _ => icon(Icon::Untouched, c.mark, 16.0),
        };
        let line = row![
            mark,
            text(self.title(task)).size(BODY).width(Fill),
            container(effort(c, task.level, w.level(task.level))).width(96),
            small(format!("{} {}", task.minutes, w.minutes), c.soft)
                .width(56)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(GAP)
        .align_y(Center);
        smooth::press(c, Look::Quiet, line)
            .padding([NEAR, GAP])
            .width(Fill)
            .on_press(Message::Open(task.id.clone()))
            .into()
    }

    // ---- One task --------------------------------------------------------------------------

    fn bench(&self) -> View<'_> {
        let Some(work) = &self.work else {
            return space().into();
        };
        let (c, w) = (self.colors(), self.words());
        let task = &work.task;
        let mut facts = row![
            effort(c, task.level, w.level(task.level)),
            small(format!("{} {}", task.minutes, w.minutes), c.soft),
        ]
        .spacing(ROOM)
        .align_y(Center);
        let topic = task.topics.first().and_then(|t| self.curriculum.find(t));
        let mut place = w.back.to_string();
        if let Some((exam, domain, _)) = topic {
            place.clone_from(&exam.short);
            facts = facts.push(small(domain.title(self.language), c.soft));
        }
        let content = match work.tab {
            Tab::Task => self.question(work),
            Tab::Hints => self.hints(work),
            Tab::Solution => self.solution(work),
            Tab::Result => self.result(work),
        };
        let back = row![icon(Icon::Back, c.soft, 16.0), text(place).size(BODY)];
        let back = smooth::press(c, Look::Word, back.spacing(TIGHT).align_y(Center))
            .padding([5, 0])
            .on_press(Message::Go(Page::Practice));
        let mut top = row![back, space::horizontal()].spacing(GAP).align_y(Center);
        if task.kind() == Kind::Question {
            // How far one is with all the questions of this exam.
            let (all, solved) = self.standing(exam_of(task));
            let share = solved as f32 / all.max(1) as f32;
            top = top
                .push(container(meter(share, c.raised, c.hue.bar, 4.0)).width(160))
                .push(small(format!("{solved} / {all}"), c.soft));
        }
        let mut left = column![
            grip(beside_bar(top)),
            column![strong(&work.reading.title, 24.0), facts.wrap()].spacing(NEAR)
        ]
        .spacing(ROOM);
        if task.kind() == Kind::Task {
            let names = [
                (Tab::Task, w.task),
                (Tab::Hints, w.hints),
                (Tab::Solution, w.solution),
                (Tab::Result, w.result),
            ];
            let here = names.iter().position(|(tab, _)| *tab == work.tab);
            let names = names.map(|(tab, name)| (name, Message::Tab(tab)));
            let tabs = column![several(c, here, Mark::Line, names), across(c)];
            left = left.push(beside_bar(tabs));
        }
        if matches!(work.stage, Stage::Preparing | Stage::Checking) {
            left = left.push(beside_bar(smooth::running(c.raised, c.hue.bar, 3.0)));
        }
        let left = left.push(content).push(self.actions(work));
        match task.kind() {
            Kind::Question => container(left.max_width(760.0 + ROOM))
                .padding(padding::horizontal(FAR).top(NEAR).bottom(WIDE))
                .center_x(Fill)
                .into(),
            Kind::Task => self.beside_terminal(left.into()),
        }
    }

    fn beside_terminal<'a>(&'a self, left: View<'a>) -> View<'a> {
        let c = self.colors();
        row![
            container(left)
                .padding(padding::all(WIDE).vertical(ROOM).right(WIDE - ROOM))
                .width(Length::FillPortion(42))
                .height(Fill),
            rule::vertical(1).style(theme::line(c)),
            container(self.lab_side())
                .width(Length::FillPortion(58))
                .height(Fill),
        ]
        .into()
    }

    fn prose<'a>(&self, items: &'a [markdown::Item]) -> View<'a> {
        let c = self.colors();
        let style = markdown::Style {
            font: theme::face().text,
            inline_code_font: theme::face().code,
            code_block_font: theme::face().code,
            inline_code_highlight: markdown::Highlight {
                background: c.raised.into(),
                border: border::rounded(4),
            },
            inline_code_padding: padding::left(1).right(1),
            inline_code_color: c.accent,
            link_color: c.accent,
        };
        markdown::view(items, markdown::Settings::with_text_size(BODY + 1.0, style))
            .map(Message::Link)
    }

    fn question<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut content = column![self.prose(&work.reading.question)].spacing(WIDE);
        if !work.task.needs.is_empty() {
            let names = work.task.needs.join(", ");
            content = content.push(
                container(text(format!("{} {names}", w.needs)).size(BODY))
                    .padding(ROOM)
                    .width(Fill)
                    .style(theme::tinted(c, c.warn)),
            );
        }
        if work.task.kind() == Kind::Question {
            content = content.push(self.choices(work));
        }
        if !work.task.docs.is_empty() {
            // Only the exams with practical tasks let one read the documentation.
            let label = if work.task.kind() == Kind::Question {
                w.read_more
            } else {
                w.docs
            };
            let mut docs = column![small(label, c.soft)].spacing(2);
            for doc in &work.task.docs {
                docs = docs.push(link(c, &doc.label, Message::Link(doc.url.clone())));
            }
            content = content.push(docs);
        }
        scrolling(c, content)
    }

    fn choices<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![].spacing(8);
        let right = work.right_answers().len();
        if right > 1 {
            list = list.push(small(format!("{}: {right}", w.choose), c.soft));
        }
        for (i, choice) in work.task.choices.iter().enumerate() {
            let picked = work.picked.contains(&i);
            // After the answer the right ones are shown, and a wrong pick is marked.
            let (look, ink, edge) = match work.answered {
                Some(_) if choice.correct => (Look::Right, c.good, c.signs[0].bar),
                Some(_) if picked => (Look::Wrong, c.bad, c.signs[2].bar),
                None if picked => (Look::Picked, c.accent, c.hue.bar),
                _ => (Look::Answer, c.soft, c.line),
            };
            let line = row![
                badge((i + 1).to_string(), ink, edge),
                container(self.prose(&work.reading.choices[i])).width(Fill)
            ]
            .spacing(GAP)
            .align_y(Center);
            let pick = work.answered.is_none().then_some(Message::Pick(i));
            list = list.push(
                smooth::press(c, look, line)
                    .padding([GAP, ROOM])
                    .width(Fill)
                    .on_press(pick),
            );
        }
        if let Some(right) = work.answered {
            let (words, mark, tone) = if right {
                (w.right, Icon::Right, c.good)
            } else {
                (w.wrong, Icon::Wrong, c.bad)
            };
            let verdict = row![
                popping(mark, tone, 20.0, 0),
                strong(words, LARGE).color(tone)
            ];
            list = list.push(
                container(
                    column![
                        verdict.spacing(NEAR).align_y(Center),
                        self.prose(&work.reading.explanation)
                    ]
                    .spacing(NEAR),
                )
                .padding(padding::top(ROOM)),
            );
        }
        list.into()
    }

    fn hints<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let all = work.reading.hints.len();
        let mut list = column![].spacing(ROOM);
        for (i, hint) in work.reading.hints.iter().take(work.hints).enumerate() {
            if i > 0 {
                list = list.push(across(c));
            }
            list = list.push(
                row![
                    badge((i + 1).to_string(), c.soft, c.line),
                    container(self.prose(hint)).width(Fill)
                ]
                .spacing(GAP),
            );
        }
        if all == 0 {
            list = list.push(text(w.no_hints).size(BODY).color(c.soft));
        } else if work.hints < all {
            let words = format!("{} ({} / {all})", w.next_hint, work.hints + 1);
            list = list.push(press_with(
                c,
                Look::Plain,
                Icon::Hint,
                words,
                Some(Message::Hint),
            ));
        }
        scrolling(c, list)
    }

    fn solution<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if work.task.solution.is_empty() {
            return scrolling(c, text(w.no_solution).size(BODY).color(c.soft));
        }
        if !work.solution_shown {
            return scrolling(
                c,
                column![
                    text(w.peek).size(BODY).color(c.soft),
                    press(c, Look::Plain, w.show_solution, Some(Message::Peek)),
                ]
                .spacing(14),
            );
        }
        scrolling(
            c,
            column![
                self.prose(&work.solution),
                self.prose(&work.reading.explanation)
            ]
            .spacing(16),
        )
    }

    fn result<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        match &work.report {
            Some(report) => scrolling(c, self.report(work, report)),
            None => scrolling(c, text(w.not_checked).size(BODY).color(c.soft)),
        }
    }

    fn report<'a>(&'a self, work: &'a Work, report: &'a Report) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let (earned, total) = (report.earned(), report.total());
        let (outcome, tone) = if report.passed() {
            (w.all_right, c.good)
        } else {
            (w.not_yet, c.warn)
        };
        let share = earned as f32 / total.max(1) as f32;
        let mut list = column![
            column![
                row![
                    strong(outcome, LARGE).color(tone),
                    space::horizontal(),
                    text(words::points(self.language, earned, total)).size(BODY),
                ]
                .align_y(Center),
                bar(c, share * self.arrived(), tone, 4.0),
            ]
            .spacing(8)
        ]
        .spacing(14);
        let rows = report.outcomes.iter().zip(&work.reading.checks);
        for (nth, (outcome, (name, why))) in rows.enumerate() {
            let (mark, color) = match outcome.verdict {
                Verdict::Passed => (Icon::Right, c.good),
                Verdict::Failed { .. } => (Icon::Wrong, c.bad),
                Verdict::Unknown(_) => (Icon::Begun, c.warn),
            };
            let mut said = column![text(name).size(BODY)].spacing(4).width(Fill);
            match &outcome.verdict {
                Verdict::Passed => {}
                Verdict::Failed { wanted, found, .. } => {
                    if !why.is_empty() {
                        said = said.push(text(plain(why)).size(BODY).color(c.soft));
                    }
                    for (label, value) in [(w.wanted, w.said(wanted)), (w.found, w.said(found))] {
                        if !value.is_empty() {
                            said = said.push(
                                row![
                                    small(label, c.faint).width(82),
                                    text(value).size(SMALL).font(theme::face().code).width(Fill)
                                ]
                                .spacing(8),
                            );
                        }
                    }
                }
                Verdict::Unknown(_) => said = said.push(text(w.unknown).size(BODY).color(c.soft)),
            }
            list = list.push(row![popping(mark, color, 18.0, nth), said].spacing(GAP));
        }
        list.into()
    }

    fn actions<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if work.task.kind() == Kind::Question {
            return match work.answered {
                None => row![
                    press(
                        c,
                        Look::Primary,
                        w.answer,
                        (!work.picked.is_empty()).then_some(Message::Answer),
                    ),
                    small(w.keys, c.faint),
                ]
                .spacing(ROOM)
                .align_y(Center)
                .into(),
                Some(right) => {
                    let mut line = row![].spacing(NEAR);
                    if self.another(work).is_some() {
                        line = line.push(press_with(
                            c,
                            Look::Primary,
                            Icon::Next,
                            w.next,
                            Some(Message::Next),
                        ));
                    }
                    if !right {
                        line = line.push(press_with(
                            c,
                            Look::Plain,
                            Icon::Again,
                            w.again,
                            Some(Message::Retry),
                        ));
                    }
                    line.into()
                }
            };
        }
        let on = self.lab_state == LabState::Running && !self.busy && work.task.needs.is_empty();
        match work.stage {
            Stage::Fresh => press_with(
                c,
                Look::Primary,
                Icon::Start,
                w.start,
                on.then_some(Message::Start),
            ),
            Stage::Preparing => press(c, Look::Primary, w.preparing, None),
            Stage::Checking => press(c, Look::Primary, w.checking, None),
            Stage::Working => row![
                press_with(
                    c,
                    Look::Primary,
                    Icon::Check,
                    w.check,
                    on.then_some(Message::Check)
                ),
                press_with(
                    c,
                    Look::Plain,
                    Icon::Again,
                    w.restart,
                    on.then_some(Message::Start)
                ),
            ]
            .spacing(8)
            .into(),
        }
    }

    // ---- The lab ---------------------------------------------------------------------------

    fn lab_side(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        if let (LabState::Running, Some(terminal)) = (self.lab_state, &self.terminal) {
            if terminal.ended {
                return container(
                    column![
                        text(w.shell_ended).size(BODY).color(c.soft),
                        press(c, Look::Plain, w.shell_open, Some(Message::TerminalOpen)),
                    ]
                    .spacing(12)
                    .align_x(Center),
                )
                .center(Fill)
                .into();
            }
            return container(terminal.view(self.notice.is_none()).map(Message::Terminal))
                .padding(padding::all(ROOM).right(NEAR))
                .width(Fill)
                .height(Fill)
                .style(theme::plain(theme::TERMINAL))
                .into();
        }
        let mut words = column![
            strong(w.lab_title, 24.0),
            text(w.lab_text).size(BODY).color(c.soft),
        ]
        .spacing(ROOM)
        .max_width(440);
        match self.lab_state {
            LabState::Unknown | LabState::Running => {}
            LabState::Busy(step) => {
                words = words.push(self.lab_steps(step));
            }
            LabState::Missing if self.installing => {
                words = words
                    .push(text(w.lab_wait).size(BODY))
                    .push(smooth::running(c.raised, c.hue.bar, 6.0))
                    .push(press(c, Look::Plain, w.lab_look, Some(Message::LabLook)));
            }
            LabState::Missing => {
                words = words.push(text(w.lab_install).size(BODY)).push(
                    row![
                        press(c, Look::Primary, w.lab_get, Some(Message::LabInstall)),
                        press(c, Look::Plain, w.lab_look, Some(Message::LabLook)),
                    ]
                    .spacing(NEAR),
                );
            }
            LabState::Absent => {
                words = words
                    .push(text(self.lab_price()).size(BODY).color(c.soft))
                    .push(press_with(
                        c,
                        Look::Primary,
                        Icon::Lab,
                        w.lab_make,
                        Some(Message::LabUp),
                    ));
            }
            LabState::Stopped => {
                words = words.push(press_with(
                    c,
                    Look::Primary,
                    Icon::Power,
                    w.lab_start,
                    Some(Message::LabUp),
                ));
            }
        }
        container(words)
            .center(Fill)
            .padding(WIDE)
            .style(theme::plain(c.side))
            .into()
    }

    /// What the lab takes, and whether anything is left to download.
    pub fn lab_price(&self) -> &'static str {
        let w = self.words();
        if self.lab_inside() {
            w.lab_inside
        } else {
            w.lab_cost
        }
    }

    /// The steps of a lab being made: done, under way, still to come.
    fn lab_steps(&self, now: Step) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![meter(self.lab_share(now), c.raised, c.hue.bar, 6.0)].spacing(GAP);
        for (step, name) in [
            (Step::Machine, w.step_machine),
            (Step::Kubernetes, w.step_kubernetes),
            (Step::Settling, w.step_settling),
        ] {
            let (mark, ink, tone) = match step.cmp(&now) {
                std::cmp::Ordering::Less => (icon(Icon::Right, c.good, 18.0), c.soft, c.good),
                std::cmp::Ordering::Equal => (icon(Icon::Begun, c.accent, 18.0), c.text, c.accent),
                std::cmp::Ordering::Greater => {
                    (icon(Icon::Untouched, c.mark, 18.0), c.faint, c.line)
                }
            };
            let mut line = row![mark, text(name).size(BODY).color(ink).width(Fill)]
                .spacing(GAP)
                .align_y(Center);
            if step == now {
                line = line
                    .push(container(smooth::running(c.raised, theme::bar(c, tone), 4.0)).width(72));
            }
            list = list.push(container(line).height(24).align_y(Center));
        }
        list.into()
    }

    // ---- The exam --------------------------------------------------------------------------

    fn exam_intro(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let exams = &self.curriculum.exams;
        let here = exams.iter().position(|e| e.id == self.exam);
        let names = exams
            .iter()
            .map(|e| (e.short.as_str(), Message::ExamFor(e.id.clone())));
        let head = column![
            strong(w.exam, TITLE),
            text(w.exam_text).size(BODY).color(c.soft)
        ];
        let mut content = column![head.spacing(NEAR), segments(c, here, names)].spacing(WIDE);
        if let (Some(exam), Some((count, minutes))) = (self.current_exam(), self.exam_plan()) {
            content = content.push(self.plan(exam, count, minutes));
        }
        page(c, 760.0, content)
    }

    fn plan<'a>(&'a self, exam: &'a Exam, count: usize, minutes: u32) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if count == 0 {
            return text(w.exam_none).size(BODY).into();
        }
        let fact = |number: String, name: &'a str| {
            column![strong(number, 36.0), small(name, c.soft)].width(Length::FillPortion(1))
        };
        let lab = exam.kind == ExamKind::Questions || self.lab_state == LabState::Running;
        let mut plan = column![
            strong(&exam.name, LARGE),
            row![
                fact(count.to_string(), words::tasks(self.language, count)),
                fact(
                    minutes.to_string(),
                    words::minutes(self.language, minutes as usize)
                ),
                fact(format!("{}%", exam.passing), w.needed),
            ]
            .spacing(GAP)
        ]
        .spacing(ROOM);
        if count < exam.length {
            plan = plan.push(small(w.exam_short, c.soft));
        }
        if lab {
            let begin = (!self.busy).then_some(Message::Begin);
            plan = plan.push(press_with(
                c,
                Look::Primary,
                Icon::Start,
                w.exam_start,
                begin,
            ));
        } else {
            let (words, message) = match self.lab_state {
                LabState::Absent => (w.lab_make, Some(Message::LabUp)),
                LabState::Stopped => (w.lab_start, Some(Message::LabUp)),
                LabState::Missing if self.installing => (w.lab_wait, None),
                LabState::Missing => (w.lab_get, Some(Message::LabInstall)),
                LabState::Unknown | LabState::Running | LabState::Busy(_) => (w.lab_busy, None),
            };
            plan = plan.push(text(w.exam_lab).size(BODY).color(c.warn));
            if self.lab_state == LabState::Absent {
                plan = plan.push(small(self.lab_price(), c.soft));
            }
            plan = plan.push(match self.lab_state {
                LabState::Busy(step) => self.lab_steps(step),
                _ => press(c, Look::Primary, words, message),
            });
        }
        // What the points are given for.
        let hue = self.tone(&exam.id);
        let most = exam.domains.iter().map(|d| d.weight).max().unwrap_or(1);
        let mut parts = column![across(c)].spacing(GAP);
        for domain in &exam.domains {
            let share = domain.weight as f32 / most as f32;
            parts = parts.push(
                row![
                    text(domain.title(self.language))
                        .size(BODY)
                        .width(Length::FillPortion(3)),
                    container(meter(share, Color::TRANSPARENT, hue.bar, 8.0))
                        .width(Length::FillPortion(2)),
                    small(format!("{}%", domain.weight), c.soft)
                        .width(40)
                        .align_x(iced::alignment::Horizontal::Right),
                ]
                .spacing(ROOM)
                .align_y(Center),
            );
        }
        let tips = column![strong(w.good_to_know, LARGE), self.prose(&self.tips)].spacing(GAP);
        column![plan, parts, tips].spacing(FAR).into()
    }

    fn sitting(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let Some(sitting) = &self.sitting else {
            return space().into();
        };
        let wait = |words| {
            let bar = container(smooth::running(c.raised, c.hue.bar, 6.0)).width(260);
            container(
                column![text(words).size(LARGE).color(c.soft), bar]
                    .spacing(ROOM)
                    .align_x(Center),
            )
            .center(Fill)
            .into()
        };
        match &sitting.phase {
            Phase::Preparing => return wait(w.preparing),
            Phase::Grading => return wait(w.exam_grading),
            Phase::Done(score) => return self.exam_result(sitting, score),
            Phase::Running | Phase::Asking => {}
        }
        let Some(work) = sitting.works.get(sitting.at) else {
            return space().into();
        };
        let left = sitting.clock.left(self.now);
        let hurry = left < Duration::from_secs(300);
        let mut numbers = row![].spacing(TIGHT);
        for (i, other) in sitting.works.iter().enumerate() {
            let look = if i == sitting.at {
                Look::Picked
            } else if other.picked.is_empty() {
                Look::Quiet
            } else {
                Look::Plain
            };
            let color = if sitting.flags.contains(&i) {
                c.warn
            } else {
                c.text
            };
            let number = small((i + 1).to_string(), color)
                .width(Fill)
                .align_x(Center);
            numbers = numbers.push(
                smooth::press(c, look, number)
                    .padding([6, 0])
                    .width(34)
                    .on_press(Message::Turn(i)),
            );
        }
        let share = left.as_secs_f32() / sitting.clock.seconds.max(1) as f32;
        let flagged = sitting.flags.contains(&sitting.at);
        let turn = |which, to: Option<usize>| {
            let ink = theme::paint(c, Look::Plain, to.is_some(), false, false).text;
            smooth::press(c, Look::Plain, icon(which, ink, 18.0)).on_press(to.map(Message::Turn))
        };
        let side = column![
            grip(beside_bar(
                row![
                    strong(clock_face(left), TITLE).color(if hurry { c.bad } else { c.text }),
                    small(w.left, c.soft),
                    space::horizontal(),
                    press(c, Look::Plain, w.exam_finish, Some(Message::Finish(true))),
                ]
                .spacing(8)
                .align_y(Center)
            )),
            beside_bar(meter(
                share,
                c.raised,
                theme::bar(c, if hurry { c.bad } else { c.accent }),
                4.0
            )),
            numbers.wrap().vertical_spacing(TIGHT),
            strong(&work.reading.title, 22.0),
            self.question(work),
            row![
                turn(Icon::Back, sitting.at.checked_sub(1)),
                turn(
                    Icon::Forward,
                    (sitting.at + 1 < sitting.works.len()).then_some(sitting.at + 1)
                ),
                press_with(
                    c,
                    if flagged { Look::Picked } else { Look::Quiet },
                    Icon::Flag,
                    w.flag,
                    Some(Message::Flag)
                ),
            ]
            .spacing(8),
        ]
        .spacing(ROOM);
        match work.task.kind() {
            Kind::Task => self.beside_terminal(side.into()),
            Kind::Question => container(side.max_width(760.0 + ROOM))
                .padding([ROOM, FAR])
                .center_x(Fill)
                .into(),
        }
    }

    fn finish_question(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let card = container(
            column![
                strong(w.exam_sure, LARGE),
                row![
                    press(c, Look::Primary, w.exam_finish, Some(Message::Grade)),
                    press(c, Look::Plain, w.exam_go_on, Some(Message::Finish(false))),
                ]
                .spacing(8),
            ]
            .spacing(18),
        )
        .padding(WIDE)
        .width(Shrink)
        .style(theme::afloat(c));
        let shade = container(opaque(card))
            .center(Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba8(12, 14, 17, 0.45).into()),
                ..container::Style::default()
            });
        opaque(mouse_area(shade).on_press(Message::Finish(false)))
    }

    fn exam_result<'a>(&'a self, sitting: &'a Sitting, score: &'a Score) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let (words, tone) = if score.passed {
            (w.passed, c.good)
        } else {
            (w.failed, c.warn)
        };
        let shown = score.percent as f32 * self.arrived();
        let mark = self.curriculum.exam(&sitting.exam);
        let mark = mark.map_or(String::new(), |e| format!("{}: {}%", w.needed, e.passing));
        let head = row![
            strong(format!("{shown:.0}%"), HUGE).color(tone),
            column![strong(words, 24.0), text(mark).size(BODY).color(c.soft)].spacing(TIGHT),
        ]
        .spacing(WIDE)
        .align_y(Center);
        let mut content = column![head, self.domains(&sitting.exam, &score.domains)].spacing(FAR);
        let mut tasks = column![].spacing(GAP);
        for work in &sitting.works {
            let share = work.points().share();
            let tone = if share >= 1.0 {
                c.good
            } else if share > 0.0 {
                c.warn
            } else {
                c.bad
            };
            let mut entry = column![
                row![
                    icon(
                        if share >= 1.0 {
                            Icon::Right
                        } else {
                            Icon::Wrong
                        },
                        tone,
                        18.0
                    ),
                    strong(&work.reading.title, BODY).width(Fill),
                    press(
                        c,
                        Look::Quiet,
                        w.open,
                        Some(Message::Open(work.task.id.clone()))
                    ),
                ]
                .spacing(12)
                .align_y(Center)
            ]
            .spacing(8);
            if let Some(report) = work.report.as_ref().filter(|r| !r.passed()) {
                entry = entry.push(self.report(work, report));
            }
            if work.task.kind() == Kind::Question && share < 1.0 {
                // What one learns from is the mistake.
                entry = entry
                    .push(self.prose(&work.reading.question))
                    .push(small(w.right_answer, c.good));
                for i in work.right_answers() {
                    entry = entry.push(self.prose(&work.reading.choices[i]));
                }
                entry = entry.push(self.prose(&work.reading.explanation));
            }
            tasks = tasks.push(across(c)).push(entry);
        }
        content = content.push(tasks);
        page(c, 760.0, content)
    }

    fn domains<'a>(
        &'a self,
        exam: &str,
        percents: &'a std::collections::BTreeMap<String, u32>,
    ) -> View<'a> {
        let c = self.colors();
        let mut list = column![].spacing(10);
        let known = self.curriculum.exam(exam);
        for domain in known.iter().flat_map(|e| &e.domains) {
            if let Some(percent) = percents.get(&domain.id) {
                let share = *percent as f32 / 100.0;
                list = list.push(
                    column![
                        row![
                            text(domain.title(self.language)).size(BODY),
                            space::horizontal(),
                            small(format!("{percent}%"), c.soft)
                        ],
                        bar(c, share * self.arrived(), c.accent, 4.0),
                    ]
                    .spacing(5),
                );
            }
        }
        list.into()
    }

    // ---- Progress --------------------------------------------------------------------------

    fn history(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut maps = column![].spacing(NEAR);
        for exam in &self.curriculum.exams {
            let (all, done) = self.standing(&exam.id);
            let hue = self.tone(&exam.id);
            let tasks = exam.domains.iter().flat_map(|d| self.tasks_of(exam, d));
            let cells = Cells {
                colors: tasks.map(|t| self.cell(t, hue)).collect(),
                shown: self.arrived(),
            };
            let line = row![
                column![
                    strong(&exam.short, LARGE),
                    small(format!("{done} / {all}"), c.soft)
                ]
                .width(76),
                canvas(cells).width(Fill).height(42),
            ]
            .spacing(ROOM)
            .align_y(Center);
            maps = maps.push(
                smooth::press(c, Look::Plain, line)
                    .padding([GAP, ROOM])
                    .width(Fill)
                    .on_press(Message::Exam(exam.id.clone())),
            );
        }
        let solved = column![strong(w.tasks_solved, LARGE), maps].spacing(GAP);
        let mut exams = column![strong(w.history, LARGE)].spacing(GAP);
        if self.progress.exams.is_empty() {
            exams = exams.push(text(w.no_history).size(BODY).color(c.soft));
        }
        for record in self.progress.exams.iter().rev().take(30) {
            let (words, tone) = if record.passed {
                (w.passed, c.good)
            } else {
                (w.failed, c.warn)
            };
            exams = exams.push(across(c)).push(
                row![
                    strong(record.exam.to_uppercase(), BODY).width(60),
                    strong(format!("{}%", record.percent), LARGE)
                        .color(tone)
                        .width(70),
                    text(words).size(BODY).width(Fill),
                    small(clock_face(Duration::from_secs(record.took)), c.soft),
                ]
                .spacing(GAP)
                .align_y(Center),
            );
        }
        let content = column![strong(w.progress, TITLE), solved, exams].spacing(FAR);
        page(c, 760.0, content)
    }
}

/// Two letters for a language.
fn code(language: Language) -> &'static str {
    match language {
        Language::English => "EN",
        Language::Ukrainian => "UK",
        Language::Russian => "RU",
    }
}

/// What the window can be moved by.
fn grip<'a>(what: impl Into<View<'a>>) -> View<'a> {
    mouse_area(what)
        .on_press(Message::Drag)
        .on_double_click(Message::Zoom)
        .into()
}

/// The exam a task counts for first.
fn exam_of(task: &Exercise) -> &str {
    let topic = task.topics.first().map_or("", String::as_str);
    topic.split('/').next().unwrap_or(topic)
}

/// Words with Markdown's marks for code taken away, where plain text is drawn.
fn plain(words: &str) -> String {
    words.replace('`', "")
}
