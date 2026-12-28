//! How the window looks.

use std::time::Duration;

use iced::widget::{
    button, canvas, checkbox, column, container, markdown, mouse_area, opaque, progress_bar, row,
    rule, scrollable, space, stack, text,
};
use iced::{Center, Color, Element, Fill, Font, Length, Padding, border, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Kind, Language, Level, Status, Task as Exercise};
use kubatlas_exam::{Score, clock_face};
use kubatlas_grader::{Report, Verdict};
use kubatlas_lab::Step;

use crate::app::{App, LabState, MULTIPASS, Message, Page, Phase, Sitting, Stage, Tab, Work};
use crate::logo::Logo;
use crate::theme::{self, BODY, Colors, LARGE, Look, SMALL, TITLE};
use crate::words;

type View<'a> = Element<'a, Message>;

const BOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..crate::FONT
};

fn strong<'a>(words: impl text::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(BOLD)
}

fn small<'a>(words: impl text::IntoFragment<'a>, color: Color) -> iced::widget::Text<'a> {
    text(words).size(SMALL).color(color)
}

fn press<'a>(
    c: Colors,
    look: Look,
    words: impl text::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    let label = text(words).size(BODY);
    let label = if look == Look::Primary {
        label.font(BOLD)
    } else {
        label
    };
    button(label)
        .padding([8, 14])
        .style(theme::pressable(c, look))
        .on_press_maybe(message)
        .into()
}

fn dot<'a>(color: Color, size: f32) -> View<'a> {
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
    progress_bar(0.0..=1.0, share)
        .girth(height)
        .style(move |_| progress_bar::Style {
            background: c.raised.into(),
            bar: tone.into(),
            border: border::rounded(height / 2.0),
        })
        .into()
}

fn tag<'a>(words: &'a str, tone: Color) -> View<'a> {
    container(small(words, tone))
        .padding([2, 8])
        .style(theme::tinted(tone))
        .into()
}

fn narrow() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6))
}

fn scrolling<'a>(c: Colors, content: impl Into<View<'a>>) -> View<'a> {
    scrollable(container(content).padding(padding::right(14)).width(Fill))
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .into()
}

/// The same in the middle of the page and no wider than is good to read.
fn page<'a>(c: Colors, width: f32, content: impl Into<View<'a>>) -> View<'a> {
    let column = container(content).width(Fill).max_width(width);
    let middle = container(column).padding([32, 24]).center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

impl App {
    fn colors(&self) -> Colors {
        theme::colors(self.dark)
    }

    /// From 0 to 1 while a page is coming.
    fn arrived(&self) -> f32 {
        self.arrival.interpolate(0.0, 1.0, self.frame)
    }

    pub fn view(&self) -> View<'_> {
        let c = self.colors();
        let page = match self.page {
            Page::Practice => self.practice(),
            Page::Task => self.bench(),
            Page::ExamIntro => self.exam_intro(),
            Page::Exam => self.sitting(),
            Page::Progress => self.history(),
        };
        // A new page rises into its place.
        let rise = (1.0 - self.arrived()) * 14.0;
        let mut window = column![self.header(), rule::horizontal(1).style(theme::line(c)),];
        if let Some(notice) = &self.notice {
            window = window.push(
                container(
                    row![
                        text(notice).size(BODY).width(Fill),
                        press(c, Look::Quiet, self.words().close, Some(Message::Dismiss)),
                    ]
                    .spacing(12)
                    .align_y(Center),
                )
                .padding([6, 20])
                .style(theme::tinted(c.bad)),
            );
        }
        window = window.push(container(page).padding(padding::top(rise)).height(Fill));
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking))
            && self.page == Page::Exam;
        if asking {
            stack![window, self.finish_question()].into()
        } else {
            window.into()
        }
    }

    fn header(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut left = row![
            canvas(Logo { tile: false }).width(28).height(28),
            strong("Kubatlas", LARGE),
        ]
        .spacing(10)
        .align_y(Center);
        // During an exam there is nowhere else to go.
        if !self.sitting_now() {
            left = left.push(space::horizontal().width(16));
            for (page, name) in [
                (Page::Practice, w.practice),
                (Page::ExamIntro, w.exam),
                (Page::Progress, w.progress),
            ] {
                let here = self.page == page
                    || (page == Page::Practice && self.page == Page::Task)
                    || (page == Page::ExamIntro && self.page == Page::Exam);
                let look = if here { Look::Chosen } else { Look::Quiet };
                left = left.push(press(c, look, name, Some(Message::Go(page))));
            }
        }
        let mut languages = row![].spacing(2);
        for language in Language::ALL {
            let look = if language == self.language {
                Look::Chosen
            } else {
                Look::Quiet
            };
            languages = languages.push(
                button(small(language.code().to_uppercase(), c.text))
                    .padding([6, 9])
                    .style(theme::pressable(c, look))
                    .on_press(Message::Language(language)),
            );
        }
        let other = if self.dark { w.day } else { w.night };
        container(
            row![
                left,
                space::horizontal(),
                self.lab_pill(),
                languages,
                press(c, Look::Quiet, other, Some(Message::Theme)),
            ]
            .spacing(14)
            .align_y(Center),
        )
        .padding([10, 20])
        .style(theme::panel(c))
        .into()
    }

    fn lab_pill(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = match self.lab_state {
            LabState::Unknown => (c.faint, "…"),
            LabState::Missing => (c.warn, w.lab_missing),
            LabState::Absent => (c.faint, w.lab_none),
            LabState::Stopped => (c.faint, w.lab_off),
            LabState::Running => (c.good, w.lab_on),
            LabState::Busy(_) => (c.warn, w.lab_busy),
        };
        let mut pill = row![dot(tone, 8.0), small(w.lab, c.soft), small(state, c.text)]
            .spacing(7)
            .align_y(Center);
        if self.lab_state == LabState::Running && !self.sitting_now() && !self.busy {
            pill = pill.push(
                button(small(w.lab_stop, c.soft))
                    .padding([4, 8])
                    .style(theme::pressable(c, Look::Quiet))
                    .on_press(Message::LabStop),
            );
        }
        pill.into()
    }

    // ---- Practice --------------------------------------------------------------------------

    fn practice(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut side = column![].spacing(4);
        for exam in &self.curriculum.exams {
            let (all, solved) = self.standing(&exam.id);
            let look = if exam.id == self.exam {
                Look::Chosen
            } else {
                Look::Quiet
            };
            let count = if all == 0 {
                "–".to_owned()
            } else {
                format!("{solved} / {all}")
            };
            side = side.push(
                button(
                    column![
                        row![
                            strong(&exam.short, BODY),
                            space::horizontal(),
                            small(count, c.soft)
                        ],
                        small(&exam.name, c.soft),
                    ]
                    .spacing(3),
                )
                .padding([10, 12])
                .width(Fill)
                .style(theme::pressable(c, look))
                .on_press(Message::Exam(exam.id.clone())),
            );
        }
        let side = container(side)
            .width(268)
            .height(Fill)
            .padding(12)
            .style(theme::panel(c));
        let Some(exam) = self.current_exam() else {
            return side.into();
        };
        let (all, solved) = self.standing(&exam.id);
        let mut facts = format!(
            "{all} {} · {}: {solved}",
            words::tasks(self.language, all),
            w.solved
        );
        if let Some(version) = &exam.kubernetes {
            facts.push_str(&format!(" · Kubernetes {version}"));
        }
        let mut list = column![
            column![
                strong(&exam.name, TITLE),
                text(facts).size(BODY).color(c.soft),
            ]
            .spacing(4),
            checkbox(self.drafts)
                .label(w.show_drafts)
                .text_size(BODY)
                .size(17)
                .on_toggle(Message::Drafts),
        ]
        .spacing(16);
        for domain in &exam.domains {
            list = list.push(self.domain(exam, domain));
        }
        row![
            side,
            container(scrolling(c, list.max_width(960)))
                .padding(Padding::from([24, 18]).left(32))
                .width(Fill)
        ]
        .into()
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
        let head = row![
            strong(domain.title(self.language), LARGE),
            space::horizontal(),
            small(format!("{}% {}", domain.weight, w.of_exam), c.soft),
        ]
        .align_y(Center);
        let mut rows = column![].spacing(2);
        if tasks.is_empty() {
            rows =
                rows.push(container(text(w.no_tasks).size(BODY).color(c.faint)).padding([8, 12]));
        }
        for task in tasks {
            rows = rows.push(self.task_row(task));
        }
        column![
            head,
            container(rows).padding(6).width(Fill).style(theme::card(c))
        ]
        .spacing(8)
        .into()
    }

    fn task_row<'a>(&'a self, task: &'a Exercise) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mark = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => dot(c.good, 9.0),
            Some(r) if r.tries > 0 => dot(c.warn, 9.0),
            _ => dot(c.line, 9.0),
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
        let mut line = row![mark, text(title).size(BODY).width(Fill)]
            .spacing(12)
            .align_y(Center);
        if task.status == Status::Imported {
            line = line.push(tag(w.draft, c.faint));
        }
        line = line.push(small(w.level(task.level), tone)).push(
            small(format!("{} {}", task.minutes, w.minutes), c.soft)
                .width(52)
                .align_x(iced::alignment::Horizontal::Right),
        );
        button(line)
            .padding([10, 12])
            .width(Fill)
            .style(theme::pressable(c, Look::Quiet))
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
            small(w.level(task.level), c.soft),
            small(format!("{} {}", task.minutes, w.minutes), c.soft),
        ]
        .spacing(12);
        if let Some((exam, domain, _)) = task.topics.first().and_then(|t| self.curriculum.find(t)) {
            facts = facts.push(small(
                format!("{} · {}", exam.short, domain.title(self.language)),
                c.soft,
            ));
        }
        let mut tabs = row![].spacing(4);
        let all: &[(Tab, &str)] = match task.kind() {
            Kind::Task => &[
                (Tab::Task, w.task),
                (Tab::Hints, w.hints),
                (Tab::Solution, w.solution),
                (Tab::Result, w.result),
            ],
            Kind::Question => &[],
        };
        for (tab, name) in all {
            let look = if *tab == work.tab {
                Look::Chosen
            } else {
                Look::Quiet
            };
            tabs = tabs.push(press(c, look, *name, Some(Message::Tab(*tab))));
        }
        let content = match work.tab {
            Tab::Task => self.question(work, false),
            Tab::Hints => self.hints(work),
            Tab::Solution => self.solution(work),
            Tab::Result => self.result(work),
        };
        let left = column![
            button(text(format!("‹ {}", w.back)).size(BODY))
                .padding([4, 0])
                .style(theme::pressable(c, Look::Quiet))
                .on_press(Message::Go(Page::Practice)),
            column![strong(&work.reading.title, 22.0), facts].spacing(5),
            tabs,
            content,
            self.actions(work),
        ]
        .spacing(14);
        match task.kind() {
            Kind::Question => container(left.max_width(760))
                .padding([18, 24])
                .center_x(Fill)
                .into(),
            Kind::Task => self.beside_terminal(left.into()),
        }
    }

    fn beside_terminal<'a>(&'a self, left: View<'a>) -> View<'a> {
        let c = self.colors();
        row![
            container(left)
                .padding([16, 20])
                .width(Length::FillPortion(42))
                .height(Fill)
                .style(theme::panel(c)),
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
            font: crate::FONT,
            inline_code_highlight: markdown::Highlight {
                background: c.raised.into(),
                border: border::rounded(4),
            },
            inline_code_padding: padding::left(1).right(1),
            inline_code_color: c.accent,
            link_color: c.accent,
            ..markdown::Style::from_palette(self.theme().palette())
        };
        markdown::view(items, markdown::Settings::with_text_size(BODY + 1.0, style))
            .map(Message::Link)
    }

    fn question<'a>(&'a self, work: &'a Work, exam: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut content = column![self.prose(&work.reading.question)].spacing(18);
        if !work.task.needs.is_empty() {
            let names = work.task.needs.join(", ");
            content = content.push(
                container(text(format!("{} {names}", w.needs)).size(BODY))
                    .padding(12)
                    .width(Fill)
                    .style(theme::tinted(c.warn)),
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
                docs = docs.push(
                    button(text(&doc.label).size(BODY).color(c.accent))
                        .padding([3, 0])
                        .style(theme::pressable(c, Look::Quiet))
                        .on_press_with(|| Message::Link(doc.url.clone())),
                );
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
            let tone = match work.answered {
                Some(_) if choice.correct => Some(c.good),
                Some(_) if picked => Some(c.bad),
                _ => None,
            };
            let look = match work.answered {
                Some(_) if choice.correct => Look::Right,
                Some(_) if picked => Look::Wrong,
                None if picked => Look::Chosen,
                _ => Look::Plain,
            };
            let line = row![
                dot(tone.unwrap_or(if picked { c.accent } else { c.line }), 9.0),
                container(self.prose(&work.reading.choices[i])).width(Fill)
            ]
            .spacing(12)
            .align_y(Center);
            list = list.push(
                button(line)
                    .padding([12, 14])
                    .width(Fill)
                    .style(theme::pressable(c, look))
                    .on_press_maybe(work.answered.is_none().then_some(Message::Pick(i))),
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
                .padding(16)
                .width(Fill)
                .style(theme::tinted(tone)),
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
                        strong((i + 1).to_string(), BODY).color(c.accent),
                        self.prose(hint)
                    ]
                    .spacing(12),
                )
                .padding(14)
                .width(Fill)
                .style(theme::card(c)),
            );
        }
        if all == 0 {
            list = list.push(text(w.no_hints).size(BODY).color(c.soft));
        } else if work.hints < all {
            let words = format!("{} ({} / {all})", w.next_hint, work.hints + 1);
            list = list.push(press(c, Look::Plain, words, Some(Message::Hint)));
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
        for (outcome, (name, why)) in report.outcomes.iter().zip(&work.reading.checks) {
            let (mark, color) = match outcome.verdict {
                Verdict::Passed => ("✓", c.good),
                Verdict::Failed { .. } => ("✕", c.bad),
                Verdict::Unknown(_) => ("?", c.warn),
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
                                    text(value).size(SMALL).font(Font::MONOSPACE).width(Fill)
                                ]
                                .spacing(8),
                            );
                        }
                    }
                }
                Verdict::Unknown(_) => said = said.push(text(w.unknown).size(BODY).color(c.soft)),
            }
            list = list.push(row![strong(mark, BODY).color(color).width(16), said].spacing(10));
        }
        list.into()
    }

    fn actions<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if work.task.kind() == Kind::Question {
            return match work.answered {
                None => press(
                    c,
                    Look::Primary,
                    w.answer,
                    (!work.picked.is_empty()).then_some(Message::Answer),
                ),
                Some(right) => {
                    let mut line = row![].spacing(8);
                    if let Some(next) = self.next_question(work) {
                        let open = Message::Open(next.id.clone());
                        line = line.push(press(c, Look::Primary, w.next, Some(open)));
                    }
                    if !right {
                        line = line.push(press(c, Look::Plain, w.again, Some(Message::Retry)));
                    }
                    line.into()
                }
            };
        }
        let on = self.lab_state == LabState::Running && !self.busy && work.task.needs.is_empty();
        match work.stage {
            Stage::Fresh => press(c, Look::Primary, w.start, on.then_some(Message::Start)),
            Stage::Preparing => press(c, Look::Primary, w.preparing, None),
            Stage::Checking => press(c, Look::Primary, w.checking, None),
            Stage::Working => row![
                press(c, Look::Primary, w.check, on.then_some(Message::Check)),
                press(c, Look::Plain, w.restart, on.then_some(Message::Start)),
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
                .style(theme::panel(Colors {
                    panel: theme::DARK.ground,
                    ..c
                }))
                .into();
        }
        let mut words = column![
            canvas(Logo { tile: false }).width(72).height(72),
            strong(w.lab_title, 22.0),
            text(w.lab_text).size(BODY).color(c.soft),
        ]
        .spacing(14)
        .max_width(440);
        match self.lab_state {
            LabState::Unknown | LabState::Running => {}
            LabState::Busy(step) => {
                let (name, share) = match step {
                    Step::Machine => (w.step_machine, 0.2),
                    Step::Kubernetes => (w.step_kubernetes, 0.55),
                    Step::Settling => (w.step_settling, 0.85),
                    Step::Ready => (w.step_settling, 1.0),
                };
                words = words
                    .push(text(name).size(BODY))
                    .push(bar(c, share, c.accent, 6.0));
            }
            LabState::Missing => {
                words = words.push(text(w.lab_install).size(BODY)).push(
                    row![
                        press(
                            c,
                            Look::Primary,
                            w.lab_get,
                            Some(Message::Link(MULTIPASS.into()))
                        ),
                        press(c, Look::Plain, w.lab_look, Some(Message::LabLook)),
                    ]
                    .spacing(8),
                );
            }
            LabState::Absent => {
                words = words
                    .push(text(w.lab_cost).size(BODY).color(c.soft))
                    .push(press(c, Look::Primary, w.lab_make, Some(Message::LabUp)));
            }
            LabState::Stopped => {
                words = words.push(press(c, Look::Primary, w.lab_start, Some(Message::LabUp)));
            }
        }
        container(words).center(Fill).padding(24).into()
    }

    // ---- The exam --------------------------------------------------------------------------

    fn exam_intro(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut choice = row![].spacing(6);
        for exam in &self.curriculum.exams {
            let look = if exam.id == self.exam {
                Look::Chosen
            } else {
                Look::Quiet
            };
            // Choosing here must not lead away from this page.
            choice = choice.push(press(
                c,
                look,
                &exam.short,
                Some(Message::ExamFor(exam.id.clone())),
            ));
        }
        let mut content = column![
            strong(w.exam, TITLE),
            text(w.exam_text).size(BODY + 1.0).color(c.soft),
            choice,
        ]
        .spacing(18);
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
                .style(theme::tinted(c.warn))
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
            .spacing(44)
        ]
        .spacing(16);
        if count < exam.length {
            plan = plan.push(small(w.exam_short, c.soft));
        }
        if !lab {
            let (words, message) = match self.lab_state {
                LabState::Absent => (w.lab_make, Some(Message::LabUp)),
                LabState::Stopped => (w.lab_start, Some(Message::LabUp)),
                LabState::Missing => (w.lab_get, Some(Message::Link(MULTIPASS.into()))),
                LabState::Unknown | LabState::Running | LabState::Busy(_) => (w.lab_busy, None),
            };
            plan = plan.push(small(w.exam_lab, c.warn));
            if self.lab_state == LabState::Absent {
                plan = plan.push(small(w.lab_cost, c.soft));
            }
            plan = plan.push(press(c, Look::Plain, words, message));
        }
        plan = plan.push(press(
            c,
            Look::Primary,
            w.exam_start,
            (lab && !self.busy).then_some(Message::Begin),
        ));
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
            container(text(words).size(LARGE).color(c.soft))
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
        let mut numbers = row![].spacing(4);
        for i in 0..sitting.works.len() {
            let look = if i == sitting.at {
                Look::Chosen
            } else {
                Look::Quiet
            };
            let color = if sitting.flags.contains(&i) {
                c.warn
            } else {
                c.text
            };
            numbers = numbers.push(
                button(small((i + 1).to_string(), color))
                    .padding([5, 9])
                    .style(theme::pressable(c, look))
                    .on_press(Message::Turn(i)),
            );
        }
        let flagged = sitting.flags.contains(&sitting.at);
        let side = column![
            row![
                strong(clock_face(left), TITLE).color(if hurry { c.bad } else { c.text }),
                small(w.left, c.soft),
                space::horizontal(),
                press(c, Look::Plain, w.exam_finish, Some(Message::Finish(true))),
            ]
            .spacing(8)
            .align_y(Center),
            numbers.wrap(),
            strong(&work.reading.title, 22.0),
            self.question(work, true),
            row![
                press(
                    c,
                    Look::Plain,
                    "‹",
                    sitting.at.checked_sub(1).map(Message::Turn)
                ),
                press(
                    c,
                    Look::Plain,
                    "›",
                    (sitting.at + 1 < sitting.works.len()).then_some(Message::Turn(sitting.at + 1))
                ),
                press(
                    c,
                    if flagged { Look::Chosen } else { Look::Quiet },
                    w.flag,
                    Some(Message::Flag)
                ),
            ]
            .spacing(8),
        ]
        .spacing(14);
        match work.task.kind() {
            Kind::Task => self.beside_terminal(side.into()),
            Kind::Question => container(side.max_width(760))
                .padding([18, 24])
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
        .padding(24)
        .style(theme::card(c));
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
                    dot(tone, 9.0),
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
                    .padding(14)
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
        let mut solved = column![strong(w.tasks_solved, LARGE)].spacing(12);
        for exam in &self.curriculum.exams {
            let (all, done) = self.standing(&exam.id);
            if all == 0 {
                continue;
            }
            solved = solved.push(
                row![
                    text(&exam.short).size(BODY).width(60),
                    bar(c, done as f32 / all as f32 * self.arrived(), c.accent, 8.0),
                    small(format!("{done} / {all}"), c.soft).width(60),
                ]
                .spacing(12)
                .align_y(Center),
            );
        }
        let mut exams = column![strong(w.history, LARGE)].spacing(10);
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
                .padding([12, 16])
                .style(theme::card(c)),
            );
        }
        let content = column![strong(w.progress, TITLE), solved, exams].spacing(28);
        page(c, 680.0, content)
    }
}

/// Words with Markdown's marks for code taken away, where plain text is drawn.
fn plain(words: &str) -> String {
    words.replace('`', "")
}
