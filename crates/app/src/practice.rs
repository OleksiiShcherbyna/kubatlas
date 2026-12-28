//! The first page: the exams as covers, their topics and their tasks.

use iced::widget::{column, container, row, scrollable, space, text_input, tooltip};
use iced::{Center, Color, Fill, Length, Size, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Level, Task as Exercise};

use crate::app::{App, Filter, Message};
use crate::icon::{Icon, icon};
use crate::smooth::{self, Mark, choice, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, WIDE};
use crate::view::{
    View, disc, effort, explained, loud, press_with, ring, round, segments, small, strong, text,
};

impl App {
    pub fn practice(&self, size: Size) -> View<'_> {
        let Some(exam) = self.current_exam() else {
            return space().into();
        };
        // In a low window the covers leave more room for the list.
        let low = size.height < 700.0;
        let slim = size.width < 1080.0;
        let below = row![
            container(self.topics(exam)).width(if slim { 260 } else { 320 }),
            self.list(exam, slim),
        ]
        .spacing(ROOM);
        column![self.covers(low, slim), below]
            .spacing(ROOM)
            .padding(padding::horizontal(ROOM))
            .into()
    }

    /// All exams in a row; the one that is chosen lies open.
    fn covers(&self, low: bool, slim: bool) -> View<'_> {
        let c = self.colors();
        let height = if low { 148.0 } else { 176.0 };
        let mut line = row![].spacing(GAP).height(height);
        for exam in &self.curriculum.exams {
            let (all, solved) = self.standing(&exam.id);
            let share = solved as f32 / all.max(1) as f32;
            if exam.id == self.exam {
                let open = self.open_cover(exam, share, low, slim);
                line = line.push(container(open).width(Length::FillPortion(46)));
                continue;
            }
            let hue = self.tone(&exam.id);
            let inside = column![
                loud(&exam.short, if slim { 19.0 } else { 22.0 }).color(hue.ink),
                space::vertical(),
                small(format!("{solved} / {all}"), c.soft),
                space().height(6),
                meter(share, c.raised, hue.bar, 6.0),
            ];
            let card = smooth::press(c, Look::Card, container(inside).height(Fill))
                .padding(if slim { ROOM } else { 20.0 })
                .radius(theme::CARD)
                .width(Fill)
                .height(Fill)
                .on_press(Message::Exam(exam.id.clone()));
            line = line.push(container(card).width(Length::FillPortion(13)));
        }
        line.into()
    }

    fn open_cover<'a>(&'a self, exam: &'a Exam, share: f32, low: bool, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let white = Color::WHITE;
        let quiet = Color {
            a: 0.86,
            ..Color::WHITE
        };
        let mut facts = exam.name.clone();
        if let Some(version) = exam.kubernetes.as_ref().filter(|_| !slim) {
            facts.push_str(&format!(", Kubernetes {version}"));
        }
        let mut buttons = row![].spacing(NEAR).align_y(Center);
        if let Some(task) = self.ahead() {
            let go = Message::Open(task.id.clone());
            // Who has not begun has nothing to continue.
            let first = !self.progress.tasks.contains_key(&task.id) && share <= 0.0;
            let name = if first { w.exam_start } else { w.go_on };
            let button = press_with(c, Look::OnCover, Icon::Start, name, Some(go));
            let title = self.title(task);
            buttons = buttons.push(explained(c, button, title, tooltip::Position::Bottom));
        }
        let random = match exam.kind {
            ExamKind::Tasks => w.random_task,
            ExamKind::Questions => w.random_question,
        };
        buttons = buttons.push(if slim {
            let button = round(c, Look::Glass, Icon::Random, Some(Message::Random));
            explained(c, button, random, tooltip::Position::Bottom)
        } else {
            press_with(c, Look::Glass, Icon::Random, random, Some(Message::Random))
        });
        let words = column![
            loud(&exam.short, if low { 26.0 } else { 36.0 }).color(white),
            text(facts).size(14.0).color(quiet),
            space::vertical(),
            buttons,
        ]
        .width(Fill);
        let size = if low { 84.0 } else { 116.0 };
        let track = Color {
            a: 0.22,
            ..Color::WHITE
        };
        let (all, solved) = self.standing(&exam.id);
        let number = column![
            loud(solved.to_string(), if low { 22.0 } else { 30.0 }).color(white),
            small(format!("/ {all}"), quiet),
        ]
        .align_x(Center);
        let gauge = ring(Some(share), [track, white], size, 9.0, number);
        let inside = row![words, gauge].align_y(Center).spacing(ROOM);
        let room = if low { 18.0 } else { 22.0 };
        self.cover(exam, container(inside).height(Fill), room)
    }

    /// The topics with their share of the points. One that is pressed is shown alone.
    fn topics<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let hue = self.tone(&exam.id);
        let mut list = column![].spacing(2);
        let mut here = Some(0);
        let everything = row![
            strong(w.all_topics, BODY).width(Fill),
            small(self.standing(&exam.id).0.to_string(), c.soft)
        ]
        .align_y(Center);
        list = list.push(
            smooth::press(c, Look::Chosen, everything)
                .padding([12.0, 14.0])
                .radius(theme::RADIUS)
                .width(Fill)
                .on_press(Message::Part(None)),
        );
        for (i, domain) in exam.domains.iter().enumerate() {
            let tasks = self.tasks_of(exam, domain);
            let solved = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            if self.part.as_deref() == Some(&domain.id) {
                here = Some(i + 1);
            }
            let share = solved as f32 / tasks.len().max(1) as f32;
            let name = row![
                text(domain.title(self.language)).size(14.0).width(Fill),
                strong(format!("{}%", domain.weight), 14.0).color(hue.ink),
            ]
            .spacing(NEAR);
            let state = row![
                meter(share, c.raised, hue.bar, 5.0),
                small(format!("{solved} / {}", tasks.len()), c.soft),
            ]
            .spacing(GAP)
            .align_y(Center);
            list = list.push(
                smooth::press(c, Look::Chosen, column![name, state].spacing(6))
                    .padding([11.0, 14.0])
                    .radius(theme::RADIUS)
                    .width(Fill)
                    .on_press(Message::Part(Some(domain.id.clone()))),
            );
        }
        let list = choice(c, here, Mark::Field, list);
        let card = container(
            scrollable(container(list).padding(NEAR))
                .style(theme::scroll(c))
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                )),
        )
        .width(Fill)
        .style(theme::card(c));
        container(card).padding(padding::bottom(ROOM)).into()
    }

    fn list<'a>(&'a self, exam: &'a Exam, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut groups = column![].spacing(ROOM);
        let mut any = false;
        for domain in &exam.domains {
            if let Some(group) = self.group(exam, domain) {
                any = true;
                groups = groups.push(group);
            }
        }
        if !any {
            let none = text(w.nothing_here).size(BODY).color(c.soft);
            groups = groups.push(container(none).center_x(Fill).padding(WIDE * 2.0));
        }
        let groups = scrollable(
            container(groups).padding(padding::right(ROOM).bottom(WIDE).top(TIGHT).left(TIGHT)),
        )
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(8).scroller_width(6),
        ))
        .style(theme::scroll(c))
        .height(Fill);
        column![self.filters(slim), groups]
            .spacing(GAP)
            .width(Fill)
            .into()
    }

    fn filters(&self, slim: bool) -> View<'_> {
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
            .font(theme::TEXT)
            .size(14.0)
            .padding([10, 16])
            .style(theme::entry(c));
        row![
            segments(c, here, names),
            container(container(find).max_width(if slim { 170 } else { 280 })).align_right(Fill),
        ]
        .spacing(GAP)
        .padding(padding::right(ROOM))
        .align_y(Center)
        .into()
    }

    /// The tasks of one topic, the easy ones first.
    pub fn tasks_of(&self, exam: &Exam, domain: &Domain) -> Vec<&Exercise> {
        let place = format!("{}/{}/", exam.id, domain.id);
        let ours = |t: &&Exercise| t.topics.iter().any(|topic| topic.starts_with(&place));
        let mut tasks: Vec<&Exercise> = self.library.tasks.iter().filter(ours).collect();
        tasks.sort_by_key(|t| (t.level, &t.id));
        tasks
    }

    /// What to go on with: a task that was begun, or else the next one that is not solved.
    pub fn ahead(&self) -> Option<&Exercise> {
        let exam = self.current_exam()?;
        let now = self.work.as_ref().map(|w| w.task.id.as_str());
        let all = exam.domains.iter().flat_map(|d| self.tasks_of(exam, d));
        let open: Vec<&Exercise> = all
            .filter(|t| !self.progress.solved(&t.id) && t.needs.is_empty())
            .filter(|t| self.page != crate::app::Page::Task || now != Some(&t.id))
            .collect();
        let begun = |t: &&&Exercise| self.progress.tasks.contains_key(&t.id);
        open.iter().find(begun).or(open.first()).copied()
    }

    /// One topic with its tasks, or nothing when none of them is wanted now.
    fn group<'a>(&'a self, exam: &'a Exam, domain: &'a Domain) -> Option<View<'a>> {
        let c = self.colors();
        if self.part.as_ref().is_some_and(|p| *p != domain.id) {
            return None;
        }
        let wanted = self.find.trim().to_lowercase();
        let mut tasks = self.tasks_of(exam, domain);
        tasks.retain(|t| match self.filter {
            Filter::All => true,
            Filter::ToDo => !self.progress.solved(&t.id),
            Filter::Only(level) => t.level == level,
        });
        tasks.retain(|t| self.title(t).to_lowercase().contains(&wanted));
        if tasks.is_empty() {
            return None;
        }
        let head = row![
            strong(domain.title(self.language), LARGE),
            small(tasks.len().to_string(), c.soft)
        ]
        .spacing(NEAR)
        .align_y(Center);
        let mut rows = column![].spacing(2);
        for task in tasks {
            rows = rows.push(self.task_row(task));
        }
        let card = container(rows).padding(6).width(Fill).style(theme::card(c));
        Some(
            column![container(head).padding(padding::left(TIGHT)), card]
                .spacing(NEAR)
                .into(),
        )
    }

    fn task_row<'a>(&'a self, task: &'a Exercise) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, _] = c.signs;
        let mark = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => disc(good.wash, 28.0, icon(Icon::Check, good.ink, 16.0)),
            Some(r) if r.tries > 0 => {
                let share = r.best as f32 / 100.0;
                ring(Some(share), [warn.wash, warn.bar], 28.0, 3.5, space())
            }
            _ => ring(Some(0.0), [c.raised, c.raised], 28.0, 3.5, space()),
        };
        let line = row![
            mark,
            text(self.title(task)).size(BODY).width(Fill),
            effort(c, task.level, w.level(task.level)),
            small(format!("{} {}", task.minutes, w.minutes), c.soft)
                .size(SMALL)
                .width(52)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(GAP)
        .align_y(Center);
        smooth::press(c, Look::Quiet, line)
            .padding([9.0, GAP])
            .radius(theme::RADIUS + 2.0)
            .width(Fill)
            .on_press(Message::Open(task.id.clone()))
            .into()
    }
}
