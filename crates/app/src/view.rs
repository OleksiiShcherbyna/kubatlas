//! How the window looks.

use std::time::Duration;

use iced::widget::{
    canvas, column, container, markdown, mouse_area, opaque, responsive, row, rule, scrollable,
    space, stack, text as fragment, tooltip,
};
use iced::{Center, Color, Element, Fill, Length, Shrink, border, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Kind, Language, Level, Status, Task as Exercise};
use kubatlas_exam::{Score, clock_face};
use kubatlas_grader::{Report, Verdict};
use kubatlas_lab::Step;

use crate::app::{App, LabState, Message, Page, Phase, Sitting, Stage, Tab, Work};
use crate::icon::{Icon, icon, popping};
use crate::logo::Logo;
use crate::smooth::{self, Ring, arrive, choice, meter};
use crate::theme::{
    self, BODY, Colors, FAR, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE,
};
use crate::words;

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
            .padding([6, 14])
            .on_press(message);
        if which.is_some() && narrow && chosen != Some(i) {
            let words = container(small(name, c.text))
                .padding([5, 10])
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

fn tag<'a>(c: Colors, words: &'a str, tone: Color) -> View<'a> {
    container(small(words, tone))
        .padding([3, 9])
        .style(theme::tinted(c, tone))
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
        theme::colors(self.dark)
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
        let mut window = column![
            self.header(width),
            rule::horizontal(1).style(theme::line(c)),
        ];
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
                .style(theme::tinted(c, c.bad)),
            );
        }
        window = window.push(container(arrive(self.arrived(), self.way, c, page)).height(Fill));
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking))
            && self.page == Page::Exam;
        let [slope, glows] = theme::scene(c, 1.0);
        let ground = |layer: iced::Gradient| {
            move |_: &iced::Theme| container::Style {
                background: Some(layer.into()),
                ..container::Style::default()
            }
        };
        let window = container(container(window).style(ground(glows))).style(ground(slope));
        if asking {
            stack![window, self.finish_question()].into()
        } else {
            window.into()
        }
    }

    fn header(&self, width: f32) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut left = row![
            canvas(Logo { tile: false }).width(28).height(28),
            strong("Kubatlas", LARGE),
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
        container(
            row![
                left,
                space::horizontal(),
                self.lab_pill(width < 1280.0),
                segments(c, language, codes),
            ]
            .spacing(ROOM)
            .align_y(Center),
        )
        .padding([GAP, WIDE])
        .style(theme::panel(c))
        .into()
    }

    fn lab_pill(&self, narrow: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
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
        if self.lab_state == LabState::Running && !self.sitting_now() && !self.busy {
            pill = pill.push(
                smooth::press(
                    c,
                    Look::Quiet,
                    row![icon(Icon::Power, c.soft, 14.0), small(w.lab_stop, c.soft)]
                        .spacing(6)
                        .align_y(Center),
                )
                .padding([5, 10])
                .on_press(Message::LabStop),
            );
        }
        pill.into()
    }

    // ---- Practice --------------------------------------------------------------------------

    fn practice(&self) -> View<'_> {
        let c = self.colors();
        let mut cards = row![].spacing(GAP);
        for exam in &self.curriculum.exams {
            cards = cards.push(self.exam_card(exam));
        }
        let here = self.curriculum.exams.iter().position(|e| e.id == self.exam);
        let mut content = column![choice(c, here, cards).framed()].spacing(WIDE + NEAR);
        // What all this is made for, so that one can see whether it is up to date.
        let mut about = concat!("Kubatlas ", env!("CARGO_PKG_VERSION")).to_owned();
        if let Some(exam) = self.current_exam() {
            content = content.push(self.practice_head(exam));
            for domain in &exam.domains {
                content = content.push(self.domain(exam, domain));
            }
            if let Some(version) = &exam.kubernetes {
                about.push_str(&format!(". {} Kubernetes {version}", self.words().made_for));
            }
        }
        page(c, 1080.0, content.push(small(about, c.faint)))
    }

    /// One of the exams, with how much of it is done.
    fn exam_card<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let c = self.colors();
        let (all, solved) = self.standing(&exam.id);
        let here = exam.id == self.exam;
        let share = solved as f32 / all.max(1) as f32;
        let place = self.curriculum.exams.iter().position(|e| e.id == exam.id);
        let tone = *place.and_then(|i| c.exams.get(i)).unwrap_or(&c.accent);
        let ring = canvas(Ring {
            share,
            back: theme::with_alpha(tone, 0.24),
            tone,
        });
        let percent = small(format!("{:.0}%", share * 100.0), c.soft);
        let ring = stack![
            ring.width(48).height(48),
            container(percent).center(48).padding(0)
        ];
        let ink = if here { tone } else { c.text };
        let words = column![
            strong(&exam.short, LARGE).color(ink),
            small(format!("{solved} / {all}"), c.soft)
        ]
        .spacing(2);
        let inside = row![ring, words].spacing(GAP).align_y(Center);
        smooth::press(c, Look::Card, inside)
            .padding(GAP)
            .radius(theme::ROUND)
            .width(Fill)
            .on_press(Message::Exam(exam.id.clone()))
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
        let content = column![
            row![
                column![
                    strong(&exam.name, TITLE),
                    text(facts).size(BODY).color(c.soft)
                ]
                .spacing(TIGHT)
                .width(Fill),
                press_with(
                    c,
                    Look::Primary,
                    Icon::Random,
                    random,
                    (all > 0).then_some(Message::Random)
                ),
            ]
            .spacing(ROOM)
            .align_y(Center),
        ]
        .spacing(ROOM);
        content.into()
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
        let head = row![
            strong(domain.title(self.language), LARGE).width(Fill),
            small(format!("{}% {}", domain.weight, w.of_exam), c.soft),
            container(meter(
                solved as f32 / all.max(1) as f32,
                c.raised,
                theme::bar(c, c.accent),
                6.0
            ))
            .width(96),
            small(format!("{solved} / {all}"), c.soft)
                .width(44)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(ROOM)
        .align_y(Center);
        let mut rows = column![].spacing(2);
        if tasks.is_empty() {
            rows = rows
                .push(container(text(w.no_tasks).size(BODY).color(c.faint)).padding([GAP, GAP]));
        }
        for task in tasks {
            rows = rows.push(self.task_row(task));
        }
        column![
            head,
            container(rows)
                .padding(NEAR)
                .width(Fill)
                .style(theme::card(c))
        ]
        .spacing(NEAR)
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
            Level::Medium => c.soft,
            Level::Hard => c.warn,
        };
        let right = iced::alignment::Horizontal::Right;
        let mut line = row![mark, text(title).size(BODY).width(Fill)]
            .spacing(GAP)
            .align_y(Center);
        if task.status == Status::Imported {
            line = line.push(tag(c, w.draft, c.faint));
        }
        line = line
            .push(small(w.level(task.level), tone).width(64).align_x(right))
            .push(
                small(format!("{} {}", task.minutes, w.minutes), c.soft)
                    .width(52)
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
        let mut facts = row![
            small(w.level(task.level), c.soft),
            small(format!("{} {}", task.minutes, w.minutes), c.soft),
        ]
        .spacing(GAP);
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
            Tab::Task => self.question(work, false),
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
                .push(container(meter(share, c.raised, theme::bar(c, c.accent), 6.0)).width(160))
                .push(small(format!("{solved} / {all}"), c.soft));
        }
        left = left
            .push(beside_bar(top))
            .push(column![strong(&work.reading.title, 22.0), facts].spacing(6));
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
            left = left.push(beside_bar(smooth::running(
                c.raised,
                theme::bar(c, c.accent),
                4.0,
            )));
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

    fn question<'a>(&'a self, work: &'a Work, exam: bool) -> View<'a> {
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
        if let (Some(source), false) = (&work.task.source, exam) {
            content = content.push(small(
                format!("{} {} ({})", w.based_on, source.project, source.license),
                c.faint,
            ));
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
                Some(_) if choice.correct => (Look::Right, c.ground, c.good),
                Some(_) if picked => (Look::Wrong, c.ground, c.bad),
                None if picked => (Look::Picked, c.on_accent, c.accent),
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
                        badge((i + 1).to_string(), c.accent, theme::chosen(c)),
                        container(self.prose(hint)).width(Fill)
                    ]
                    .spacing(GAP),
                )
                .padding(ROOM)
                .width(Fill)
                .style(theme::card(c)),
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
                .style(theme::sheet(theme::terminal(self.dark), c))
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
                    .push(smooth::running(c.raised, theme::bar(c, c.accent), 6.0))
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
        container(words).center(Fill).padding(24).into()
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
        let mut list = column![meter(
            self.lab_share(now),
            c.raised,
            theme::bar(c, c.accent),
            6.0
        )]
        .spacing(GAP);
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
        let here = self.curriculum.exams.iter().position(|e| e.id == self.exam);
        // Choosing here must not lead away from this page.
        let names = self.curriculum.exams.iter();
        let names = names.map(|e| (e.short.as_str(), Message::ExamFor(e.id.clone())));
        let kinds = segments(c, here, names);
        let mut content = column![
            strong(w.exam, TITLE),
            text(w.exam_text).size(BODY + 1.0).color(c.soft),
            kinds,
        ]
        .spacing(WIDE);
        if let (Some(exam), Some((count, minutes))) = (self.current_exam(), self.exam_plan()) {
            content = content.push(self.plan(exam, count, minutes));
        }
        page(c, 680.0, content)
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
            column![strong(number, TITLE), small(name, c.soft)].spacing(2)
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
            .spacing(48)
        ]
        .spacing(16);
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
            let bar = container(smooth::running(c.raised, theme::bar(c, c.accent), 6.0)).width(260);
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
            self.question(work, true),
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
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.5).into()),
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
        let shown = (f64::from(score.percent) * f64::from(self.arrived())).round();
        let mut content = column![
            row![
                strong(format!("{shown}%"), 52.0).color(tone),
                column![
                    strong(words, 22.0),
                    small(
                        self.curriculum
                            .exam(&sitting.exam)
                            .map_or(String::new(), |e| format!("{}: {}%", w.needed, e.passing)),
                        c.soft
                    )
                ]
                .spacing(2),
            ]
            .spacing(18)
            .align_y(Center),
        ]
        .spacing(22);
        content = content.push(self.domains(&sitting.exam, &score.domains));
        let mut tasks = column![].spacing(10);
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
        let mut lines = column![].spacing(ROOM);
        for exam in &self.curriculum.exams {
            let (all, done) = self.standing(&exam.id);
            if all == 0 {
                continue;
            }
            lines = lines.push(
                row![
                    strong(&exam.short, BODY).width(56),
                    bar(c, done as f32 / all as f32 * self.arrived(), c.accent, 8.0),
                    small(format!("{done} / {all}"), c.soft)
                        .width(56)
                        .align_x(iced::alignment::Horizontal::Right),
                ]
                .spacing(ROOM)
                .align_y(Center),
            );
        }
        let solved = column![
            strong(w.tasks_solved, LARGE),
            container(lines)
                .padding(WIDE)
                .width(Fill)
                .style(theme::card(c))
        ]
        .spacing(GAP);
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
        page(c, 680.0, content)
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
