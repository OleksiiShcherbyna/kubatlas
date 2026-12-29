//! The first page: the chart of the exam, its topics and its tasks.

use iced::widget::{column, container, row, scrollable, space, stack, text_input, tooltip};
use iced::{Center, Fill, Size, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Level, Task as Exercise};

use crate::app::{App, Filter, LIST, MARKED, Message};
use crate::icon::{Icon, icon};
use crate::smooth::{self, Mark, choice, meter};
use crate::theme::{self, BODY, GAP, Look, NEAR, ROOM, SMALL, TIGHT, WIDE};
use crate::view::{
    MARGIN, View, dot, effort, explained, loud, press, press_with, ring, round, rule, small,
    strong, tabs, text,
};

/// So narrow there is no column for the topics; their names in the list do the same.
const NARROW: f32 = 860.0;

impl App {
    pub fn practice(&self, size: Size) -> View<'_> {
        let Some(exam) = self.current_exam() else {
            return space().into();
        };
        // In a low window the chart leaves more room for the list.
        let low = size.height < 700.0;
        let slim = size.width < NARROW;
        let list = self.list(exam, slim, low);
        let below: View<'_> = if slim {
            list
        } else {
            row![container(self.topics(exam)).width(290), list]
                .spacing(MARGIN)
                .into()
        };
        let margin = if slim { WIDE } else { MARGIN };
        let cards = self.standing_cards(exam, slim).filter(|_| !low);
        let cards = cards.map(|c| container(c).padding(padding::right(GAP)));
        column![self.head(exam, low, slim)]
            .push(cards)
            .push(below)
            .spacing(ROOM)
            .padding(padding::left(margin).right(margin - GAP).top(NEAR))
            .into()
    }

    /// The chart over the whole width, and on it, as on a printed one, a title: the exam, how far
    /// one is, and what comes next.
    fn head<'a>(&'a self, exam: &'a Exam, low: bool, slim: bool) -> View<'a> {
        const TITLE: f32 = 330.0;
        let (c, w) = (self.colors(), self.words());
        let below = tooltip::Position::Bottom;
        let mut buttons = row![].spacing(NEAR).align_y(Center);
        let (all, solved) = self.standing(&exam.id);
        let next = self.ahead();
        if let Some(task) = next {
            // Who has not begun has nothing to continue.
            let first = !self.progress.tasks.contains_key(&task.id) && solved == 0;
            let name = if first { w.exam_start } else { w.go_on };
            let go = Some(Message::Open(task.id.clone()));
            buttons = buttons.push(press(c, Look::Primary, name, go));
        }
        let random = match exam.kind {
            ExamKind::Tasks => w.random_task,
            ExamKind::Questions => w.random_question,
        };
        if all > 0 {
            let go = round(c, Look::Plain, Icon::Random, Some(Message::Random));
            buttons = buttons.push(explained(c, go, random, below));
        }
        let name = match &exam.version {
            Some(version) => {
                let subject = self.subject().map_or("", |s| s.name.as_str());
                format!("{}\n{subject} {version}", exam.name)
            }
            None => exam.name.clone(),
        };
        let count = strong(format!("{solved} / {all}"), BODY);
        let short = loud(&exam.short, theme::HUGE).line_height(1.1);
        let short = explained(c, short, name, below);
        let share = solved as f32 / all.max(1) as f32;
        let mut words = column![
            row![short, space::horizontal(), count].align_y(iced::Bottom),
            meter(share, c.line, c.chart.course, 3.0),
        ]
        .spacing(NEAR);
        if let Some(task) = next {
            let title = strong(self.title(task), BODY).wrapping(iced::widget::text::Wrapping::None);
            let title = container(title).width(Fill).clip(true);
            words = words.push(column![small(w.up_next, c.soft), title].spacing(2));
        }
        let words = words.push(space().height(2)).push(buttons);
        let card = container(words)
            .padding(ROOM)
            .width(if slim { 280.0 } else { TITLE })
            .height(Fill)
            .align_y(Center)
            .style(theme::field(c.ground, 0.0));
        // Within the scale that runs along the edge.
        let edge = crate::chart::EDGE;
        let lead = if slim { 280.0 } else { TITLE } + edge;
        let height = if low { 210.0 } else { 220.0 };
        let chart = stack![
            self.chart(exam, lead),
            container(card).padding(padding::all(edge).right(0))
        ];
        container(chart)
            .height(height)
            .padding(padding::right(GAP))
            .into()
    }

    /// The topics with their share of the points, numbered as on the chart. One that is pressed
    /// is shown alone.
    fn topics<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut here = Some(0);
        let everything = row![
            strong(w.all_topics, theme::LABEL).width(Fill),
            small(self.standing(&exam.id).0.to_string(), c.soft)
        ]
        .align_y(Center);
        let mut list = column![
            smooth::press(c, Look::Chosen, everything)
                .padding([9, 10])
                .width(Fill)
                .on_press(Message::Part(None))
        ]
        .spacing(2);
        for (i, domain) in exam.domains.iter().enumerate() {
            let tasks = self.tasks_of(exam, domain);
            let solved = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            if self.part.as_deref() == Some(&domain.id) {
                here = Some(i + 1);
            }
            let share = solved as f32 / tasks.len().max(1) as f32;
            let name = row![
                strong((i + 1).to_string(), theme::LABEL)
                    .color(c.chart.course)
                    .width(14),
                text(domain.title(self.language))
                    .size(theme::LABEL)
                    .width(Fill),
                small(format!("{}%", domain.weight), c.soft),
            ]
            .spacing(NEAR);
            let state = row![
                space().width(14),
                meter(share, c.line, c.chart.course, 3.0),
                // As wide everywhere, so that all bars end at the same line.
                small(format!("{solved} / {}", tasks.len()), c.soft)
                    .width(50)
                    .align_x(iced::alignment::Horizontal::Right),
            ]
            .spacing(NEAR)
            .align_y(Center);
            list = list.push(
                smooth::press(c, Look::Chosen, column![name, state].spacing(TIGHT))
                    .padding([8, 10])
                    .width(Fill)
                    .on_press(Message::Part(Some(domain.id.clone()))),
            );
        }
        let list = choice(c, here, Mark::Field, list);
        scrollable(container(list).padding(padding::bottom(ROOM)))
            .style(theme::scroll(c))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .into()
    }

    fn list<'a>(&'a self, exam: &'a Exam, slim: bool, low: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut groups = column![].spacing(WIDE);
        let mut any = false;
        let next = self.ahead().map(|t| t.id.as_str());
        for domain in &exam.domains {
            if let Some(group) = self.group(exam, domain, next) {
                any = true;
                groups = groups.push(group);
            }
        }
        if !any {
            let none = text(w.nothing_here).size(BODY).color(c.soft);
            groups = groups.push(container(none).center_x(Fill).padding(WIDE * 2.0));
        }
        // It scrolls with the list, so that in a low window it takes nothing away from it.
        let groups = column![]
            .push(self.standing_cards(exam, slim).filter(|_| low))
            .push(self.course_card())
            .push(self.repeat_card())
            .push(groups)
            .spacing(GAP);
        let groups = scrollable(container(groups).padding(padding::right(GAP).bottom(WIDE)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(8).scroller_width(6),
            ))
            .id(LIST)
            .style(theme::scroll(c))
            .height(Fill);
        let head = column![self.filters(slim), rule(c)].padding(padding::right(GAP));
        column![head, self.soft(c.ground, groups)]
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
            .padding(padding::vertical(7).left(32).right(10))
            .style(theme::entry(c));
        let sign = container(icon(Icon::Find, c.faint, 16.0)).padding(padding::left(10));
        let find = stack![find, sign.center_y(Fill)];
        row![
            tabs(c, here, names),
            container(container(find).max_width(if slim { 150 } else { 240 })).align_right(Fill),
        ]
        .spacing(GAP)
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

    /// What went wrong in the chosen exam and is due once more, the longest waiting first.
    pub fn to_repeat(&self) -> Vec<&Exercise> {
        let due = |t: &&Exercise| self.progress.to_repeat(&t.id, self.now);
        let mut tasks: Vec<&Exercise> = self.library.of(&self.exam).filter(due).collect();
        tasks.sort_by_key(|t| self.progress.tasks.get(&t.id).map(|r| r.last));
        tasks
    }

    /// Says that something is to be done once more, and starts it.
    fn repeat_card(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let count = self.to_repeat().len();
        let only = self.filter == Filter::Again;
        if count == 0 && !only {
            return None;
        }
        let words = column![
            strong(format!("{}: {count}", w.repeat_due), BODY),
            small(w.repeat_why, c.soft),
        ]
        .width(Fill);
        let filter = if only { Filter::All } else { Filter::Again };
        let name = if only { w.repeat_all } else { w.repeat_show };
        let go = (count > 0).then_some(Message::Repeat);
        let line = row![
            icon(Icon::Again, c.warn, 18.0),
            words,
            press(c, Look::Quiet, name, Some(Message::Filter(filter))),
            press_with(c, Look::Primary, Icon::Start, w.repeat, go),
        ]
        .spacing(GAP)
        .align_y(Center);
        let card = container(line)
            .padding([10.0, GAP])
            .width(Fill)
            .style(theme::card(c));
        Some(card.into())
    }

    /// What to go on with: a task that was begun, or else the next one that is not solved.
    pub fn ahead(&self) -> Option<&Exercise> {
        let exam = self.current_exam()?;
        let now = self.work.as_ref().map(|w| w.task.id.as_str());
        // Who looks at one topic goes on in it.
        let wanted = |d: &&Domain| self.part.as_ref().is_none_or(|p| *p == d.id);
        let all = exam.domains.iter().filter(wanted);
        let all = all.flat_map(|d| self.tasks_of(exam, d));
        let open: Vec<&Exercise> = all
            .filter(|t| !self.progress.solved(&t.id) && t.needs.is_empty())
            .filter(|t| self.page != crate::app::Page::Task || now != Some(&t.id))
            .collect();
        if self.filter == Filter::Again {
            let mut again = self.to_repeat().into_iter();
            if let Some(next) = again.find(|t| now != Some(&t.id)) {
                return Some(next);
            }
        }
        if let Some(next) = self.next_of_course() {
            return Some(next);
        }
        let begun = |t: &&&Exercise| self.progress.tasks.contains_key(&t.id);
        open.iter().find(begun).or(open.first()).copied()
    }

    /// The tasks of the list as it stands, from top to bottom. One that belongs to two topics
    /// stands where it is met first, or the keys would go round in a circle.
    pub fn shown(&self) -> Vec<&Exercise> {
        let domains = self.current_exam().into_iter().flat_map(|exam| {
            let all = exam.domains.iter();
            all.flat_map(move |domain| self.wanted(exam, domain))
        });
        let mut met = std::collections::BTreeSet::new();
        domains.filter(|t| met.insert(&t.id)).collect()
    }

    /// The tasks of one topic that are wanted now.
    fn wanted(&self, exam: &Exam, domain: &Domain) -> Vec<&Exercise> {
        if self.part.as_ref().is_some_and(|p| *p != domain.id) {
            return Vec::new();
        }
        let find = self.find.trim().to_lowercase();
        let mut tasks = self.tasks_of(exam, domain);
        tasks.retain(|t| match self.filter {
            Filter::All => true,
            Filter::ToDo => !self.progress.solved(&t.id),
            Filter::Again => self.progress.to_repeat(&t.id, self.now),
            Filter::Course => self.course().is_some_and(|c| c.ids.contains(&t.id)),
            Filter::Only(level) => t.level == level,
        });
        tasks.retain(|t| self.title(t).to_lowercase().contains(&find));
        tasks
    }

    /// One topic with its tasks, or nothing when none of them is wanted now.
    fn group<'a>(
        &'a self,
        exam: &'a Exam,
        domain: &'a Domain,
        next: Option<&str>,
    ) -> Option<View<'a>> {
        let c = self.colors();
        let tasks = self.wanted(exam, domain);
        if tasks.is_empty() {
            return None;
        }
        let place = exam.domains.iter().position(|d| d.id == domain.id);
        let head = row![
            strong((place.unwrap_or(0) + 1).to_string(), theme::LARGE).color(c.chart.course),
            strong(domain.title(self.language), theme::LARGE),
            small(tasks.len().to_string(), c.faint)
        ]
        .spacing(10)
        .align_y(Center);
        let head = smooth::press(c, Look::Chosen, head)
            .padding([TIGHT, 0.0])
            .on_press(Message::Part(Some(domain.id.clone())));
        let mut rows = column![];
        for (i, task) in tasks.into_iter().enumerate() {
            let line = (i > 0).then(|| rule(c));
            let row = self.task_row(task, next == Some(&task.id));
            let row = column![].push(line).push(row);
            rows = rows.push(smooth::rise(c.ground, 0, row));
        }
        Some(column![head, rows].spacing(TIGHT).into())
    }

    /// `next` is the one the button on the cover starts.
    fn task_row<'a>(&'a self, task: &'a Exercise, next: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let sign: View<'a> = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => icon(Icon::Check, c.good, 17.0),
            // The mark of the place on the chart.
            _ if next => dot(c.chart.course, 9.0),
            Some(r) if r.tries > 0 => {
                let share = r.best as f32 / 100.0;
                ring(Some(share), [c.line, c.signs[1].bar], 16.0, 2.0, space())
            }
            _ => ring(Some(0.0), [c.mark, c.mark], 15.0, 1.2, space()),
        };
        let title = if next {
            strong(self.title(task), BODY)
        } else if self.progress.solved(&task.id) {
            text(self.title(task)).size(BODY).color(c.soft)
        } else {
            text(self.title(task)).size(BODY)
        };
        let line = row![container(sign).center_x(18), title.width(Fill)]
            .push(container(effort(c, task.level, w.level(task.level))).width(86))
            .push(
                small(format!("{} {}", task.minutes, w.minutes), c.soft)
                    .size(SMALL)
                    .width(52)
                    .align_x(iced::alignment::Horizontal::Right),
            )
            .spacing(GAP)
            .align_y(Center);
        let look = if next { Look::Picked } else { Look::Quiet };
        let line = smooth::press(c, look, line)
            .padding([10.0, 8.0])
            .width(Fill)
            .on_press(Message::Open(task.id.clone()));
        if self.marked.as_ref() != Some(&task.id) {
            return line.into();
        }
        let edge = container(space().width(Fill).height(Fill)).style(theme::outline(c.accent));
        container(stack![line, edge]).id(MARKED).into()
    }
}
