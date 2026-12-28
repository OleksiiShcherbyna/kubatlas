//! How the window looks.

use std::time::Duration;

use iced::widget::{
    canvas, column, container, markdown, mouse_area, opaque, responsive, row, scrollable, space,
    stack, text as fragment, tooltip,
};
use iced::{Center, Color, Element, Fill, Length, Shrink, border, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Kind, Language, Level, Status, Task as Exercise};
use kubatlas_exam::{Score, clock_face};
use kubatlas_grader::{Report, Verdict};
use kubatlas_lab::Step;

use crate::app::{App, Filter, LabState, Message, Page, Phase, Sitting, Stage, Tab, Work};
use crate::icon::{Icon, icon, popping};
use crate::logo::Logo;
use crate::smooth::{self, Comb, Ring, arrive, choice, fold, meter};
use crate::theme::{
    self, BODY, Colors, FAR, GAP, LARGE, Look, NEAR, RADIUS, ROOM, SMALL, TIGHT, TITLE, WIDE,
};
use crate::words;

/// Above what lies on the bar of the window. On macOS the buttons of the window are there; the
/// pictures are drawn with room for them on every system.
const TOP: f32 = if cfg!(any(target_os = "macos", test)) {
    30.0
} else {
    8.0
};
/// How wide the list of exams is.
const EXAMS: f32 = 244.0;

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

/// Several of which one is chosen, in a row with a common ground.
pub fn segments<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let plain = names
        .into_iter()
        .map(|(name, message)| (None, name, message));
    tabs(c, chosen, false, plain)
}

/// The same with a drawing before the names. Where it is narrow only the chosen one has its name.
fn tabs<'a>(
    c: Colors,
    chosen: Option<usize>,
    narrow: bool,
    names: impl IntoIterator<Item = (Option<Icon>, &'a str, Message)>,
) -> View<'a> {
    let mut line = row![].spacing(2);
    for (i, (which, name, message)) in names.into_iter().enumerate() {
        let look = if chosen == Some(i) {
            Look::Chosen
        } else {
            Look::Quiet
        };
        let ink = theme::paint(c, look, true, false, false).text;
        let mut inside = row![].spacing(NEAR).align_y(Center);
        if let Some(which) = which {
            // As high as a line of text, so that a tab without words is no lower.
            inside = inside.push(container(icon(which, ink, 16.0)).center_y(20));
        }
        if which.is_none() || !narrow || chosen == Some(i) {
            inside = inside.push(text(name).size(BODY));
        }
        let button = smooth::press(c, look, inside)
            .padding([7, 15])
            .on_press(message);
        if which.is_some() && narrow && chosen != Some(i) {
            let words = container(small(name, c.text))
                .padding([6, 11])
                .style(theme::afloat(c));
            let tip = tooltip(button, words, tooltip::Position::Bottom).gap(NEAR);
            line = line.push(tip);
            continue;
        }
        line = line.push(button);
    }
    container(choice(c, chosen, line))
        .padding(3)
        .style(theme::track(c))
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

/// A letter or a mark in a small square.
fn badge<'a>(words: String, ink: Color, back: Color) -> View<'a> {
    container(
        text(words)
            .size(SMALL)
            .font(theme::face().strong)
            .color(ink),
    )
    .center(26)
    .style(move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(NEAR),
        ..container::Style::default()
    })
    .into()
}

fn tag<'a>(c: Colors, words: impl fragment::IntoFragment<'a>, tone: Color) -> View<'a> {
    container(small(words, tone))
        .padding([3, 10])
        .style(theme::field(theme::hue_of(c, tone).wash, 12.0))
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
    let middle = container(column).padding([FAR, WIDE]).center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

impl App {
    pub fn colors(&self) -> Colors {
        theme::colors(self.dark, self.place())
    }

    /// Which of the exams is chosen.
    fn place(&self) -> usize {
        let mut exams = self.curriculum.exams.iter();
        exams.position(|e| e.id == self.exam).unwrap_or(0)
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
            Page::Practice => self.practice(),
            Page::Task => self.bench(width),
            Page::ExamIntro => self.exam_intro(),
            Page::Exam => self.sitting(),
            Page::Progress => self.history(),
            Page::Settings => self.settings(),
        };
        let mut window = column![self.header(width)];
        if let Some(notice) = &self.notice {
            window = window.push(
                container(
                    row![
                        icon(Icon::Wrong, c.bad, 18.0),
                        text(notice).size(BODY).width(Fill),
                        press(c, Look::Quiet, self.words().close, Some(Message::Dismiss)),
                    ]
                    .spacing(12)
                    .align_y(Center),
                )
                .padding([NEAR, WIDE])
                .style(theme::plain(theme::hue_of(c, c.bad).wash)),
            );
        }
        let page = container(arrive(self.arrived(), self.way, c.ground, page)).height(Fill);
        // The exams stay where they are while the page beside them changes.
        window = window.push(if matches!(self.page, Page::Practice | Page::ExamIntro) {
            View::from(row![self.exams(), page])
        } else {
            page.into()
        });
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking))
            && self.page == Page::Exam;
        let window = container(window).style(theme::plain(c.ground));
        if asking {
            stack![window, self.finish_question()].into()
        } else {
            window.into()
        }
    }

    /// The dark bar: the buttons of the window, where one is, the lab and the language.
    fn header(&self, width: f32) -> View<'_> {
        let (c, w) = (theme::bar_colors(self.place()), self.words());
        let mut left = row![
            canvas(Logo { tile: false }).width(26).height(26),
            strong("Kubatlas", LARGE).color(c.text),
        ]
        .spacing(GAP)
        .align_y(Center);
        // During an exam there is nowhere else to go.
        if !self.sitting_now() {
            let here = match self.page {
                Page::Practice | Page::Task => 0,
                Page::ExamIntro | Page::Exam => 1,
                Page::Progress => 2,
                Page::Settings => 3,
            };
            let pages = [
                (Icon::Practice, w.practice, Page::Practice),
                (Icon::Exam, w.exam, Page::ExamIntro),
                (Icon::Progress, w.progress, Page::Progress),
                (Icon::Settings, w.settings, Page::Settings),
            ];
            left = left.push(space::horizontal().width(NEAR)).push(tabs(
                c,
                Some(here),
                width < 1140.0,
                pages.map(|(which, name, page)| (Some(which), name, Message::Go(page))),
            ));
        }
        let language = Language::ALL.iter().position(|l| *l == self.language);
        let codes = Language::ALL.map(|l| match l {
            Language::English => ("EN", Message::Language(l)),
            Language::Ukrainian => ("UK", Message::Language(l)),
            Language::Russian => ("RU", Message::Language(l)),
        });
        let (sky, other) = if self.dark {
            (Icon::Sun, false)
        } else {
            (Icon::Moon, true)
        };
        let day = smooth::press(c, Look::Quiet, icon(sky, c.soft, 18.0))
            .padding(9)
            .on_press(Message::Theme(other));
        let line = row![
            left,
            space::horizontal(),
            self.lab_pill(width < 1280.0),
            day,
            segments(c, language, codes),
        ]
        .spacing(ROOM)
        .align_y(Center);
        let bar = container(line)
            .padding(padding::horizontal(WIDE).top(TOP).bottom(NEAR))
            .style(theme::plain(theme::BAR));
        mouse_area(bar)
            .on_press(Message::Drag)
            .on_double_click(Message::Zoom)
            .into()
    }

    fn lab_pill(&self, narrow: bool) -> View<'_> {
        let (c, w) = (theme::bar_colors(self.place()), self.words());
        let (tone, state) = match self.lab_state {
            LabState::Unknown => (c.faint, "…"),
            LabState::Missing => (c.warn, w.lab_missing),
            LabState::Absent => (c.faint, w.lab_none),
            LabState::Stopped => (c.faint, w.lab_off),
            LabState::Running => (c.good, w.lab_on),
            LabState::Busy(_) => (c.warn, w.lab_busy),
        };
        let mut pill = row![dot(tone, 8.0)].spacing(NEAR).align_y(Center);
        if !narrow {
            pill = pill.push(small(w.lab, c.soft));
        }
        pill = pill.push(small(state, c.text));
        // The switch is always there; what it does depends on the lab. During an exam it rests.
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
        let switch = smooth::press(c, Look::Plain, icon(Icon::Power, ink, 18.0))
            .padding(9)
            .on_press(message);
        let words = container(small(words, c.text))
            .padding([6, 11])
            .style(theme::afloat(c));
        pill = pill.push(tooltip(switch, words, tooltip::Position::Bottom).gap(NEAR));
        pill.into()
    }

    // ---- Practice --------------------------------------------------------------------------

    /// The exams, at the left of what belongs to the chosen one.
    fn exams(&self) -> View<'_> {
        let c = self.colors();
        let mut list = column![].spacing(TIGHT);
        for (exam, hue) in self.curriculum.exams.iter().zip(c.exams) {
            list = list.push(self.exam_entry(exam, hue));
        }
        let list = choice(c, Some(self.place()), list).washed();
        // What all this is made for, so that one can see whether it is up to date.
        let version = concat!("Kubatlas ", env!("CARGO_PKG_VERSION"));
        let foot = container(small(version, c.faint)).padding([0, 14]);
        container(column![list, space::vertical(), foot])
            .padding(padding::all(ROOM).top(WIDE))
            .width(EXAMS)
            .height(Fill)
            .into()
    }

    /// One of the exams, with how much of it is done.
    fn exam_entry<'a>(&'a self, exam: &'a Exam, hue: theme::Hue) -> View<'a> {
        let c = self.colors();
        let (all, solved) = self.standing(&exam.id);
        let ring = canvas(Ring {
            share: solved as f32 / all.max(1) as f32,
            back: hue.fill.scale_alpha(if self.dark { 0.3 } else { 0.55 }),
            tone: hue.bar,
            width: 4.5,
            core: Color::TRANSPARENT,
        });
        let here = exam.id == self.exam;
        let words = column![
            strong(&exam.short, LARGE).color(if here { hue.ink } else { c.text }),
            small(format!("{solved} / {all}"), c.soft)
        ]
        .spacing(2);
        let inside = row![ring.width(40).height(40), words]
            .spacing(14)
            .align_y(Center);
        // On the page of the practice exam one chooses for which one.
        let message = if self.page == Page::ExamIntro {
            Message::ExamFor(exam.id.clone())
        } else {
            Message::Exam(exam.id.clone())
        };
        let look = if here { Look::Chosen } else { Look::Quiet };
        smooth::press(c, look, inside)
            .padding([GAP, 14.0])
            .radius(theme::ROUND)
            .width(Fill)
            .on_press(message)
            .into()
    }

    fn practice(&self) -> View<'_> {
        let c = self.colors();
        let Some(exam) = self.current_exam() else {
            return space().into();
        };
        let mut content = column![self.practice_head(exam), self.filters()].spacing(ROOM);
        for domain in &exam.domains {
            content = content.push(self.domain(exam, domain));
        }
        page(c, 1040.0, content)
    }

    /// A pastel card with hexagons on it that opens a page.
    fn banner<'a>(&self, inside: impl Into<View<'a>>) -> View<'a> {
        let c = self.colors();
        let comb = canvas(Comb { tone: c.hue.bar }).width(Fill).height(Fill);
        let inside = container(inside).padding([WIDE, 28.0]).width(Fill);
        let all = stack![inside].push_under(comb).width(Fill);
        container(all)
            .clip(true)
            .style(theme::field(c.hue.wash, 22.0))
            .into()
    }

    /// A ring with the share in its middle.
    fn dial<'a>(&self, share: f32, shown: String, tone: theme::Hue, side: f32) -> View<'a> {
        let c = self.colors();
        let ring = canvas(Ring {
            share,
            back: if self.dark {
                tone.fill.scale_alpha(0.25)
            } else {
                c.panel
            },
            tone: tone.bar,
            width: side / 11.0,
            core: tone.wash,
        });
        stack![
            ring.width(side).height(side),
            container(strong(shown, side / 4.6).color(tone.ink)).center(side)
        ]
        .into()
    }

    fn practice_head<'a>(&'a self, exam: &'a Exam) -> View<'a> {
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
        let random = press_with(
            c,
            Look::Primary,
            Icon::Random,
            random,
            (all > 0).then_some(Message::Random),
        );
        let share = solved as f32 / all.max(1) as f32;
        let words = column![
            column![
                strong(&exam.name, TITLE),
                text(facts).size(BODY).color(c.soft)
            ]
            .spacing(6),
            random
        ]
        .spacing(20)
        .width(Fill);
        let dial = self.dial(share, format!("{:.0}%", share * 100.0), c.hue, 104.0);
        self.banner(row![words, dial].spacing(WIDE).align_y(Center))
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
        segments(c, here, names)
    }

    fn domain<'a>(&'a self, exam: &'a Exam, domain: &'a Domain) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let place = format!("{}/{}/", exam.id, domain.id);
        let mut tasks: Vec<&Exercise> = self
            .library
            .tasks
            .iter()
            .filter(|t| t.topics.iter().any(|topic| topic.starts_with(&place)))
            .filter(|t| self.drafts || t.status == Status::Ready)
            .collect();
        tasks.sort_by_key(|t| (t.status == Status::Imported, t.level, &t.id));
        let ready = tasks.iter().filter(|t| t.status == Status::Ready);
        let (all, solved) = ready.fold((0, 0), |(all, solved), t| {
            (all + 1, solved + usize::from(self.progress.solved(&t.id)))
        });
        let none = if tasks.is_empty() {
            w.no_tasks
        } else {
            w.nothing_here
        };
        tasks.retain(|t| match self.filter {
            Filter::All => true,
            Filter::ToDo => !self.progress.solved(&t.id),
            Filter::Only(level) => t.level == level,
        });
        let open = !self.folded.contains(&place);
        let mark = if open { Icon::Open } else { Icon::Forward };
        let share = solved as f32 / all.max(1) as f32;
        let head = row![
            icon(mark, c.faint, 18.0),
            strong(domain.title(self.language), LARGE).width(Fill),
            small(format!("{}% {}", domain.weight, w.of_exam), c.soft),
            container(meter(share, c.raised, c.hue.bar, 6.0)).width(84),
            small(format!("{solved} / {all}"), c.soft)
                .width(44)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(GAP)
        .align_y(Center);
        let head = smooth::press(c, Look::Quiet, head)
            .padding([GAP, GAP])
            .width(Fill)
            .on_press(Message::Fold(place));
        let mut rows = column![];
        if tasks.is_empty() {
            rows = rows.push(container(text(none).size(BODY).color(c.faint)).padding([GAP, 42.0]));
        }
        for task in tasks {
            rows = rows.push(self.task_row(task));
        }
        container(column![head, fold(open, rows)])
            .padding(NEAR)
            .width(Fill)
            .style(theme::card(c))
            .into()
    }

    fn task_row<'a>(&'a self, task: &'a Exercise) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mark = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => icon(Icon::Right, c.good, 18.0),
            Some(r) if r.tries > 0 => icon(Icon::Begun, c.warn, 18.0),
            _ => icon(Icon::Untouched, c.mark, 18.0),
        };
        let title = task
            .translation
            .get(self.language.code())
            .map_or(task.title.as_str(), |t| t.title.as_str());
        let tone = match task.level {
            Level::Easy => c.good,
            Level::Medium => c.warn,
            Level::Hard => c.bad,
        };
        let right = iced::alignment::Horizontal::Right;
        let mut line = row![mark, text(title).size(BODY).width(Fill)]
            .spacing(GAP)
            .align_y(Center);
        if task.status == Status::Imported {
            line = line.push(tag(c, w.draft, c.faint));
        }
        line = line
            .push(container(tag(c, w.level(task.level), tone)).center_x(84))
            .push(
                small(format!("{} {}", task.minutes, w.minutes), c.soft)
                    .width(48)
                    .align_x(right),
            );
        smooth::press(c, Look::Quiet, line)
            .padding([10, 12])
            .width(Fill)
            .on_press(Message::Open(task.id.clone()))
            .into()
    }

    // ---- One task --------------------------------------------------------------------------

    fn bench(&self, width: f32) -> View<'_> {
        let Some(work) = &self.work else {
            return space().into();
        };
        let (c, w) = (self.colors(), self.words());
        let task = &work.task;
        let tone = match task.level {
            Level::Easy => c.good,
            Level::Medium => c.warn,
            Level::Hard => c.bad,
        };
        let mut facts = row![
            tag(c, w.level(task.level), tone),
            small(format!("{} {}", task.minutes, w.minutes), c.soft),
        ]
        .spacing(GAP)
        .align_y(Center);
        if let Some((exam, domain, _)) = task.topics.first().and_then(|t| self.curriculum.find(t)) {
            facts = facts.push(small(
                format!("{}, {}", exam.short, domain.title(self.language)),
                c.soft,
            ));
        }
        let names = [
            (Icon::Task, Tab::Task, w.task),
            (Icon::Hint, Tab::Hints, w.hints),
            (Icon::Solution, Tab::Solution, w.solution),
            (Icon::Result, Tab::Result, w.result),
        ];
        let content = match work.tab {
            Tab::Task => self.question(work),
            Tab::Hints => self.hints(work),
            Tab::Solution => self.solution(work),
            Tab::Result => self.result(work),
        };
        let back = row![icon(Icon::Back, c.soft, 16.0), text(w.back).size(BODY)];
        let back = smooth::press(c, Look::Plain, back.spacing(6).align_y(Center))
            .padding(padding::vertical(5).left(9).right(13))
            .on_press(Message::Go(Page::Practice));
        let mut top = row![back, space::horizontal()].spacing(GAP).align_y(Center);
        let mut left = column![].spacing(ROOM);
        if task.kind() == Kind::Question {
            // How far one is with all the questions of this exam.
            let (all, solved) = self.standing(exam_of(task));
            let share = solved as f32 / all.max(1) as f32;
            top = top
                .push(container(meter(share, c.raised, c.hue.bar, 6.0)).width(160))
                .push(small(format!("{solved} / {all}"), c.soft));
        }
        left = left
            .push(beside_bar(top))
            .push(column![strong(&work.reading.title, 22.0), facts].spacing(NEAR));
        if task.kind() == Kind::Task {
            let here = names.iter().position(|(_, tab, _)| *tab == work.tab);
            left = left.push(tabs(
                c,
                here,
                width < 1300.0,
                names.map(|(which, tab, name)| (Some(which), name, Message::Tab(tab))),
            ));
        }
        if matches!(work.stage, Stage::Preparing | Stage::Checking) {
            left = left.push(beside_bar(smooth::running(c.raised, c.hue.bar, 4.0)));
        }
        let left = left.push(content).push(self.actions(work));
        match task.kind() {
            Kind::Question => container(left.max_width(760.0 + ROOM))
                .padding([WIDE, WIDE])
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
                .height(Fill)
                .style(theme::sheet(c.panel, c)),
            container(self.lab_side())
                .width(Length::FillPortion(58))
                .height(Fill),
        ]
        .spacing(GAP)
        .padding(GAP)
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
            let (look, ink, back) = match work.answered {
                Some(_) if choice.correct => (Look::Right, c.on_accent, c.signs[0].fill),
                Some(_) if picked => (Look::Wrong, c.on_accent, c.signs[2].fill),
                None if picked => (Look::Picked, c.on_accent, c.hue.fill),
                _ => (Look::Answer, c.soft, c.raised),
            };
            let line = row![
                badge((i + 1).to_string(), ink, back),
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
            let (words, tone) = if right {
                (w.right, c.good)
            } else {
                (w.wrong, c.bad)
            };
            list = list.push(
                container(
                    column![
                        strong(words, LARGE).color(tone),
                        self.prose(&work.reading.explanation)
                    ]
                    .spacing(8),
                )
                .padding(ROOM)
                .width(Fill)
                .style(theme::tinted(c, tone)),
            );
        }
        list.into()
    }

    fn hints<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let all = work.reading.hints.len();
        let mut list = column![].spacing(10);
        for (i, hint) in work.reading.hints.iter().take(work.hints).enumerate() {
            list = list.push(
                container(
                    row![
                        badge((i + 1).to_string(), c.accent, c.hue.wash),
                        container(self.prose(hint)).width(Fill)
                    ]
                    .spacing(GAP),
                )
                .padding(ROOM)
                .width(Fill)
                .style(theme::field(c.raised, RADIUS)),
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
                bar(c, share * self.arrived(), tone, 6.0),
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
                .padding([10, 12])
                .width(Fill)
                .height(Fill)
                .style(theme::sheet(theme::TERMINAL, c))
                .into();
        }
        let mut words = column![
            canvas(Logo { tile: false }).width(72).height(72),
            strong(w.lab_title, 22.0),
            text(w.lab_text).size(BODY).color(c.soft).align_x(Center),
        ]
        .align_x(Center)
        .spacing(ROOM)
        .max_width(440);
        match self.lab_state {
            LabState::Unknown | LabState::Running => {}
            LabState::Busy(step) => {
                words = words.push(self.lab_steps(step));
            }
            LabState::Missing if self.installing => {
                words = words
                    .push(text(w.lab_wait).size(BODY).align_x(Center))
                    .push(smooth::running(c.raised, c.hue.bar, 6.0))
                    .push(press(c, Look::Plain, w.lab_look, Some(Message::LabLook)));
            }
            LabState::Missing => {
                words = words
                    .push(text(w.lab_install).size(BODY).align_x(Center))
                    .push(
                        row![
                            press(c, Look::Primary, w.lab_get, Some(Message::LabInstall)),
                            press(c, Look::Plain, w.lab_look, Some(Message::LabLook)),
                        ]
                        .spacing(NEAR),
                    );
            }
            LabState::Absent => {
                words = words
                    .push(
                        text(self.lab_price())
                            .size(BODY)
                            .color(c.soft)
                            .align_x(Center),
                    )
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
            .padding(24)
            .style(theme::card(c))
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
        let mut head = column![strong(w.exam, TITLE)].spacing(6);
        if let Some(exam) = self.current_exam() {
            head = head.push(text(&exam.name).size(LARGE).color(c.accent));
        }
        head = head.push(text(w.exam_text).size(BODY).color(c.soft));
        let mut content = column![self.banner(container(head).max_width(600))].spacing(ROOM);
        if let (Some(exam), Some((count, minutes))) = (self.current_exam(), self.exam_plan()) {
            content = content.push(self.plan(exam, count, minutes));
        }
        page(c, 1040.0, content)
    }

    fn plan<'a>(&'a self, exam: &'a Exam, count: usize, minutes: u32) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if count == 0 {
            return container(text(w.exam_none).size(BODY))
                .padding(16)
                .width(Fill)
                .style(theme::tinted(c, c.warn))
                .into();
        }
        let fact = |number: String, name: &'a str| {
            let words = column![strong(number, 30.0).color(c.accent), small(name, c.soft)];
            container(words.spacing(2))
                .padding([ROOM, 20.0])
                .width(Fill)
                .style(theme::field(c.raised, RADIUS))
        };
        let lab = exam.kind == ExamKind::Questions || self.lab_state == LabState::Running;
        let mut plan = column![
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
        .spacing(20);
        if count < exam.length {
            plan = plan.push(small(w.exam_short, c.soft));
        }
        if !lab {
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
        } else {
            let begin = (!self.busy).then_some(Message::Begin);
            plan = plan.push(press_with(
                c,
                Look::Primary,
                Icon::Start,
                w.exam_start,
                begin,
            ));
        }
        container(plan)
            .padding(24)
            .width(Fill)
            .style(theme::card(c))
            .into()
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
                    .radius(NEAR)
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
            beside_bar(
                row![
                    strong(clock_face(left), TITLE).color(if hurry { c.bad } else { c.text }),
                    small(w.left, c.soft),
                    space::horizontal(),
                    press(c, Look::Plain, w.exam_finish, Some(Message::Finish(true))),
                ]
                .spacing(8)
                .align_y(Center)
            ),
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
                .padding([WIDE, WIDE])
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
                background: Some(Color::from_rgba8(23, 26, 37, 0.45).into()),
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
        let hue = theme::hue_of(c, tone);
        let shown = f32::from(score.percent as u16) * self.arrived();
        let mark = self.curriculum.exam(&sitting.exam);
        let mark = mark.map_or(String::new(), |e| format!("{}: {}%", w.needed, e.passing));
        let head = row![
            self.dial(shown / 100.0, format!("{shown:.0}%"), hue, 132.0),
            column![strong(words, 30.0), text(mark).size(BODY).color(c.soft)].spacing(6),
        ]
        .spacing(WIDE)
        .align_y(Center);
        let head = container(head)
            .padding(WIDE)
            .width(Fill)
            .style(theme::field(hue.wash, 22.0));
        let mut content = column![head].spacing(ROOM);
        let domains = container(self.domains(&sitting.exam, &score.domains))
            .padding(WIDE)
            .width(Fill)
            .style(theme::card(c));
        content = content.push(domains);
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
            tasks = tasks.push(
                container(entry)
                    .padding(ROOM)
                    .width(Fill)
                    .style(theme::card(c)),
            );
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
                        bar(c, share * self.arrived(), c.accent, 6.0),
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
        let mut tiles = row![].spacing(GAP);
        for (exam, hue) in self.curriculum.exams.iter().zip(c.exams) {
            let (all, done) = self.standing(&exam.id);
            let share = done as f32 / all.max(1) as f32 * self.arrived();
            let words = column![
                strong(&exam.short, LARGE).color(hue.ink),
                small(format!("{done} / {all}"), c.soft)
            ]
            .spacing(2)
            .align_x(Center);
            let dial = self.dial(share, format!("{:.0}%", share * 100.0), hue, 84.0);
            let tile = column![dial, words].spacing(GAP).align_x(Center);
            tiles = tiles.push(
                container(tile)
                    .padding([20, 0])
                    .center_x(Fill)
                    .style(theme::field(hue.wash, theme::ROUND)),
            );
        }
        let solved = column![strong(w.tasks_solved, LARGE), tiles].spacing(GAP);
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
            exams = exams.push(
                container(
                    row![
                        strong(record.exam.to_uppercase(), BODY).width(60),
                        strong(format!("{}%", record.percent), LARGE)
                            .color(tone)
                            .width(70),
                        text(words).size(BODY).width(Fill),
                        small(clock_face(Duration::from_secs(record.took)), c.soft),
                    ]
                    .spacing(12)
                    .align_y(Center),
                )
                .padding([GAP, WIDE])
                .style(theme::card(c)),
            );
        }
        let content = column![strong(w.progress, TITLE), solved, exams].spacing(FAR);
        page(c, 860.0, content)
    }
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
