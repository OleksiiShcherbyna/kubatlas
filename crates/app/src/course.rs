//! What to do next, and why: how ready one is for the exam, a training out of the weak topics,
//! and a plan up to the day of the exam.

use std::collections::BTreeSet;

use iced::widget::{column, container, row, space, tooltip};
use iced::{Center, Fill, Length, Task};
use kubatlas_content::{Domain, Exam, ExamKind, Task as Exercise};

use crate::app::{App, Filter, Message, Page};
use crate::date;
use crate::icon::Icon;
use crate::smooth;
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, TIGHT};
use crate::view::{View, explained, one_line, press, ring, round, small, strong, text};
use crate::words;

/// Why these tasks were put together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    /// They are where most points are missing.
    Weak,
    /// They are due today.
    Today,
}

/// Tasks put together, one after the other.
#[derive(Debug, Clone)]
pub struct Course {
    pub leg: Leg,
    pub exam: String,
    pub ids: Vec<String>,
}

/// How it stands with the day of the exam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// No day is named, or it is over.
    Open,
    /// It is today.
    Now,
    /// So many tasks are left for today, of so many.
    Sail { days: u64, left: usize, of: usize },
    /// Everything is solved, or these are the last days: time for a practice exam.
    Rehearse { days: u64 },
}

impl App {
    /// Solved, and not waiting to be repeated.
    fn sits(&self, task: &Exercise) -> bool {
        self.progress.solved(&task.id) && !self.progress.to_repeat(&task.id, self.now)
    }

    /// The topics of an exam that have tasks, each with how much of it is done.
    fn shares<'a>(&self, exam: &'a Exam) -> Vec<(&'a Domain, f32)> {
        let share = |d: &'a Domain| {
            let tasks = self.tasks_of(exam, d);
            let done = tasks.iter().filter(|t| self.sits(t)).count();
            (!tasks.is_empty()).then_some((d, done as f32 / tasks.len() as f32))
        };
        exam.domains.iter().filter_map(share).collect()
    }

    /// How ready one is, in percent, and the topic with the most points still to be had.
    ///
    /// Each topic counts as much as in the exam. A practice exam says more than single tasks, so
    /// the last one is worth half.
    pub fn readiness<'a>(&self, exam: &'a Exam) -> Option<(u32, Option<&'a Domain>)> {
        let shares = self.shares(exam);
        let whole: u32 = shares.iter().map(|(d, _)| d.weight).sum();
        if whole == 0 {
            return None;
        }
        let done: f32 = shares.iter().map(|(d, s)| d.weight as f32 * s).sum();
        let solved = done * 100.0 / whole as f32;
        let mut exams = self.progress.exams.iter().rev();
        let last = exams.find(|e| e.exam == exam.id);
        let percent = last.map_or(solved, |e| f32::midpoint(solved, e.percent as f32));
        let missing = |(d, s): &(&Domain, f32)| d.weight as f32 * (1.0 - s);
        let weak = shares
            .iter()
            .max_by(|a, b| missing(a).total_cmp(&missing(b)))
            .filter(|t| missing(t) > 0.0);
        // Rounded down: whoever reads 100 has done it all.
        Some((percent as u32, weak.map(|(d, _)| *d)))
    }

    /// So many tasks from where most points are missing. What went wrong comes first, then what is
    /// easy.
    fn weak_tasks(&self, exam: &Exam, count: usize) -> Vec<String> {
        let mut topics: Vec<(f32, usize, std::vec::IntoIter<&Exercise>)> = Vec::new();
        for domain in &exam.domains {
            let all = self.tasks_of(exam, domain);
            let mut open: Vec<_> = all.iter().copied().filter(|t| !self.sits(t)).collect();
            open.sort_by_key(|t| !self.progress.to_repeat(&t.id, self.now));
            let each = domain.weight as f32 / all.len().max(1) as f32;
            topics.push((each, open.len(), open.into_iter()));
        }
        let mut out: Vec<String> = Vec::new();
        while out.len() < count {
            // With every task that is taken less is missing there, and the next topic has its turn.
            let missing = |t: &&mut (f32, usize, _)| t.0 * t.1 as f32;
            let Some(topic) = topics
                .iter_mut()
                .filter(|t| t.1 > 0)
                .max_by(|a, b| missing(a).total_cmp(&missing(b)))
            else {
                break;
            };
            topic.1 -= 1;
            if let Some(task) = topic.2.next()
                && !out.contains(&task.id)
            {
                out.push(task.id.clone());
            }
        }
        out
    }

    /// How it stands with the day of the exam.
    pub fn plan(&self, exam: &Exam) -> Plan {
        let today = date::today(self.now);
        let days = match self.progress.settings.days.get(&exam.id) {
            Some(day) if *day == today => return Plan::Now,
            Some(day) if *day > today => day - today,
            _ => return Plan::Open,
        };
        let tasks: BTreeSet<&str> = self.library.of(&exam.id).map(|t| t.id.as_str()).collect();
        let done = |id: &&&str| {
            let record = self.progress.tasks.get(**id);
            record.is_some_and(|r| r.solved > 0 && date::today(r.solved) == today)
        };
        let done = tasks.iter().filter(done).count();
        let open = self.library.of(&exam.id).filter(|t| !self.sits(t)).count();
        // The last two days are for practice exams, when there is time for that.
        let study = if days > 6 { days - 2 } else { days };
        if open == 0 || (days <= 2 && done == 0 && self.shares(exam).iter().all(|(_, s)| *s > 0.7))
        {
            return Plan::Rehearse { days };
        }
        let of = (open + done).div_ceil(study as usize);
        Plan::Sail {
            days,
            left: of.saturating_sub(done).min(open),
            of,
        }
    }

    /// Puts tasks together and opens the first one.
    pub fn set_out(&mut self, leg: Leg) -> Task<Message> {
        let Some(exam) = self.current_exam() else {
            return Task::none();
        };
        let count = match (leg, self.plan(exam)) {
            (Leg::Today, Plan::Sail { left, .. }) => left,
            _ if exam.kind == ExamKind::Questions => 12,
            _ => 6,
        };
        let ids = self.weak_tasks(exam, count);
        let Some(first) = ids.first().cloned() else {
            return Task::none();
        };
        self.course = Some(Course {
            leg,
            exam: exam.id.clone(),
            ids,
        });
        self.filter = Filter::Course;
        self.part = None;
        self.find.clear();
        self.update(Message::Open(first))
    }

    /// The tasks that were put together, if they are for the exam that is chosen.
    pub fn course(&self) -> Option<&Course> {
        let here = |c: &&Course| c.exam == self.exam && self.filter == Filter::Course;
        self.course.as_ref().filter(here)
    }

    /// The next of them that is not solved.
    pub fn next_of_course(&self) -> Option<&Exercise> {
        let now = self.work.as_ref().map(|w| w.task.id.as_str());
        let on_page = |id: &str| self.page == Page::Task && now == Some(id);
        let ids = &self.course()?.ids;
        let mut tasks = ids.iter().filter_map(|id| self.library.get(id));
        tasks.find(|t| !self.sits(t) && !on_page(&t.id))
    }

    /// Readiness and plan, side by side.
    pub fn standing_cards<'a>(&'a self, exam: &'a Exam, slim: bool) -> Option<View<'a>> {
        let ready = self.ready_card(exam, slim)?;
        // There is no day to plan for where nobody holds an exam.
        let plan = (!exam.own).then(|| self.plan_card(exam, slim));
        let cards = row![ready].push(plan).spacing(GAP);
        Some(cards.into())
    }

    fn standing_card<'a>(
        &self,
        sign: Option<View<'a>>,
        title: String,
        words: String,
        tools: iced::widget::Row<'a, Message>,
    ) -> View<'a> {
        let c = self.colors();
        // One line, whatever the topic is called: its full name stands in the list.
        let words = one_line(words, c.soft);
        let title = strong(title, BODY).wrapping(iced::widget::text::Wrapping::None);
        let words = column![title, words].width(Fill).clip(true);
        let line = row![]
            .push(sign)
            .push(words)
            .push(tools.spacing(TIGHT).align_y(Center))
            .spacing(GAP)
            .align_y(Center);
        container(line)
            .padding([NEAR, GAP])
            .width(Length::FillPortion(1))
            .height(66)
            .align_y(Center)
            .style(theme::card(c))
            .into()
    }

    fn ready_card<'a>(&'a self, exam: &'a Exam, slim: bool) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        let (percent, weak) = self.readiness(exam)?;
        let share = percent as f32 / 100.0;
        let tone = c.signs[usize::from(percent < exam.passing)];
        // The number stands beside it.
        // In a narrow window the words need the room.
        let sign = (!slim).then(|| ring(Some(share), [c.line, tone.bar], 34.0, 5.0, space()));
        let words = match weak {
            // A name that finds no room is known by its number: it stands at the left.
            Some(d) if slim || d.title(self.language).chars().count() > 26 => {
                let nth = exam.domains.iter().position(|o| o.id == d.id);
                format!("{} {}", w.weak_short, nth.unwrap_or(0) + 1)
            }
            Some(d) => format!("{}: {}", w.most_to_gain, d.title(self.language)),
            None => w.all_topics_done.to_owned(),
        };
        let go = weak.map(|_| Message::SetOut(Leg::Weak));
        let tools = row![press(c, Look::Plain, w.train, go)];
        let title = format!("{} {percent}%", w.readiness);
        let card = self.standing_card(sign, title, words, tools);
        Some(explained(
            c,
            card,
            w.readiness_why,
            tooltip::Position::Bottom,
        ))
    }

    fn plan_card<'a>(&'a self, exam: &'a Exam, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let button = round(
            c,
            Look::Quiet,
            Icon::Calendar,
            Some(Message::Calendar(true)),
        );
        let sign = explained(c, button, w.pick_day, tooltip::Position::Bottom);
        let title = |days: u64| words::days_left(self.language, days as usize);
        let (title, said, tools) = match self.plan(exam) {
            Plan::Open => {
                let pick = press(c, Look::Plain, w.pick_day, Some(Message::Calendar(true)));
                let why = if slim { w.day_open } else { w.when_exam_why };
                (w.when_exam.into(), why.into(), row![pick])
            }
            Plan::Now => (w.exam_today.into(), w.exam_today_why.into(), row![]),
            Plan::Sail { days, left: 0, of } => {
                (title(days), format!("{} ({of})", w.today_done), row![])
            }
            Plan::Sail { days, left, of } => {
                let go = press(
                    c,
                    Look::Plain,
                    w.for_today,
                    Some(Message::SetOut(Leg::Today)),
                );
                let name = words::tasks(self.language, left);
                let said = if left == of {
                    format!("{}: {left} {name}", w.today)
                } else {
                    format!("{}: {left} / {of} {}", w.today, w.left_over)
                };
                (title(days), said, row![go])
            }
            Plan::Rehearse { days } => {
                let go = press(c, Look::Plain, w.exam, Some(Message::Go(Page::ExamIntro)));
                (title(days), w.time_for_exam.into(), row![go])
            }
        };
        // Without a day the button opens the calendar already.
        let known = !matches!(self.plan(exam), Plan::Open);
        self.standing_card((known || !slim).then_some(sign), title, said, tools)
    }

    /// Says over the list what is shown there.
    pub fn course_card(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let course = self.course()?;
        let tasks = course.ids.iter().filter_map(|id| self.library.get(id));
        let done = tasks.filter(|t| self.sits(t)).count();
        let all = course.ids.len();
        let name = match course.leg {
            Leg::Weak => w.training,
            Leg::Today => w.plan_today,
        };
        let title = strong(format!("{name}: {done} / {all}"), BODY);
        let why = if done == all { w.leg_done } else { w.leg_why };
        let line = row![
            ring(
                Some(done as f32 / all.max(1) as f32),
                [c.line, c.hue.bar],
                20.0,
                3.0,
                space()
            ),
            column![title, small(why, c.soft)].width(Fill),
            press(
                c,
                Look::Quiet,
                w.repeat_all,
                Some(Message::Filter(Filter::All))
            ),
        ]
        .spacing(GAP)
        .align_y(Center);
        let card = container(line).padding([10.0, GAP]).width(Fill);
        Some(card.style(theme::card(c)).into())
    }

    /// The first day of the month that is looked at in the calendar.
    pub fn first_month(&self) -> (i32, u32) {
        let day = self.progress.settings.days.get(&self.exam);
        let today = date::today(self.now);
        let day = day.copied().filter(|d| *d >= today).unwrap_or(today);
        let (year, month, _) = date::date_of(day as i64);
        (year, month)
    }

    /// A month, to pick the day of the exam from.
    pub fn calendar_card(&self, (year, month): (i32, u32)) -> View<'_> {
        const CELL: f32 = 40.0;
        let (c, w) = (self.colors(), self.words());
        let today = date::today(self.now) as i64;
        let chosen = self.progress.settings.days.get(&self.exam);
        let chosen = chosen.map(|d| *d as i64);
        let first = date::day_of(year, month, 1);
        let next = date::day_of(year, month + 1, 1);
        let back = (first > today).then_some(Message::Month(-1));
        let name = format!("{} {year}", date::month(self.language, month));
        let head = row![
            round(c, Look::Quiet, Icon::Back, back),
            strong(name, LARGE).width(Fill).align_x(Center),
            round(c, Look::Quiet, Icon::Forward, Some(Message::Month(1))),
        ]
        .align_y(Center);
        let mut grid = column![].spacing(2);
        let mut names = row![].spacing(2);
        for name in date::weekdays(self.language) {
            names = names.push(small(name, c.faint).width(CELL).align_x(Center));
        }
        grid = grid.push(names);
        let start = first - date::weekday(first) as i64;
        for week in 0..6 {
            let mut line = row![].spacing(2);
            for i in 0..7 {
                let day = start + week * 7 + i;
                if day < first || day >= next {
                    line = line.push(space().width(CELL).height(CELL - 4.0));
                    continue;
                }
                let (_, _, date) = date::date_of(day);
                let past = day < today;
                let look = if chosen == Some(day) {
                    Look::Primary
                } else if day == today {
                    Look::Plain
                } else {
                    Look::Quiet
                };
                let number = text(date.to_string())
                    .size(BODY)
                    .width(Fill)
                    .align_x(Center);
                let number = if past { number.color(c.mark) } else { number };
                let go = (!past).then_some(Message::ExamDay(Some(day as u64)));
                line = line.push(
                    smooth::press(c, look, number)
                        .padding([7, 0])
                        .width(CELL)
                        .on_press(go),
                );
            }
            grid = grid.push(line);
        }
        let title = strong(w.when_exam, theme::HEAD);
        let mut foot = row![].spacing(NEAR);
        if chosen.is_some() {
            let none = Some(Message::ExamDay(None));
            foot = foot.push(press(c, Look::Quiet, w.no_day, none));
        }
        let foot = foot.push(space().width(Fill)).push(press(
            c,
            Look::Quiet,
            w.close,
            Some(Message::Calendar(false)),
        ));
        let all = column![title, head, grid, foot]
            .spacing(GAP)
            .width(CELL * 7.0 + 12.0);
        self.dialog(all, Message::Calendar(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::fresh;

    fn solve(app: &mut App, ids: &[String]) {
        for id in ids {
            app.progress.checked(id, 100, app.now);
        }
    }

    #[test]
    fn readiness_grows_with_what_is_solved_and_what_went_wrong_does_not_count() {
        let mut app = fresh();
        let exam = app.current_exam().unwrap().clone();
        let (percent, weak) = app.readiness(&exam).unwrap();
        assert_eq!((percent, weak.unwrap().weight), (0, 30));
        let ids = app.weak_tasks(&exam, 20);
        assert_eq!(ids.len(), 20);
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), 20);
        solve(&mut app, &ids);
        let some = app.readiness(&exam).unwrap().0;
        assert!((15..60).contains(&some), "{some}");
        app.progress.checked(&ids[0], 0, app.now);
        assert!(app.readiness(&exam).unwrap().0 <= some);
        assert_eq!(app.weak_tasks(&exam, 1).len(), 1);
        let all: Vec<_> = app.library.of("cka").map(|t| t.id.clone()).collect();
        solve(&mut app, &all);
        // The one that went wrong waits until tomorrow, and then it is to be done again.
        assert!(app.readiness(&exam).unwrap().0 >= 98);
    }

    #[test]
    fn the_task_of_the_day_stays_for_the_day() {
        let mut app = fresh();
        for exam in app.curriculum.exams.clone() {
            let first = app.of_the_day(&exam).expect(&exam.id).id.clone();
            let mut seen = BTreeSet::from([first.clone()]);
            for _ in 0..60 {
                app.now += 86_400;
                seen.insert(app.of_the_day(&exam).unwrap().id.clone());
            }
            // Nine weeks for the incidents, sixty days for the others.
            let least = if exam.id == "oncall" { 5 } else { 8 };
            assert!(seen.len() >= least, "{}: {}", exam.id, seen.len());
        }
        let exam = app.current_exam().unwrap().clone();
        let id = app.of_the_day(&exam).unwrap().id.clone();
        solve(&mut app, std::slice::from_ref(&id));
        assert_eq!(app.of_the_day(&exam).unwrap().id, id);
        app.now += 86_400;
        assert_ne!(app.of_the_day(&exam).unwrap().id, id);
    }

    #[test]
    fn the_plan_spreads_the_tasks_over_the_days() {
        let mut app = fresh();
        let exam = app.current_exam().unwrap().clone();
        assert_eq!(app.plan(&exam), Plan::Open);
        let today = date::today(app.now);
        drop(app.update(Message::ExamDay(Some(today + 22))));
        let Plan::Sail { days, left, of } = app.plan(&exam) else {
            panic!("{:?}", app.plan(&exam));
        };
        let all = app.library.of("cka").count();
        assert_eq!((days, left, of), (22, all.div_ceil(20), all.div_ceil(20)));
        drop(app.set_out(Leg::Today));
        assert_eq!(app.course().unwrap().ids.len(), left);
        assert_eq!(app.page, Page::Task);
        let first = app.course().unwrap().ids[0].clone();
        solve(&mut app, &[first]);
        // What is done today does not make the day any longer.
        assert_eq!(
            app.plan(&exam),
            Plan::Sail {
                days,
                left: left - 1,
                of
            }
        );
        assert_ne!(
            app.next_of_course().unwrap().id,
            app.course().unwrap().ids[0]
        );
        app.progress.settings.days.insert("cka".into(), today);
        assert_eq!(app.plan(&exam), Plan::Now);
        app.progress.settings.days.insert("cka".into(), today - 1);
        assert_eq!(app.plan(&exam), Plan::Open);
    }
}
