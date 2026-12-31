//! The first page: the map of the exam, its topics and its tasks.

use iced::widget::{column, container, row, scrollable, space, stack, text_input, tooltip};
use iced::{Center, Fill, Size, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Kind, Level, Seed, Task as Exercise};

use crate::app::{App, Filter, LIST, MARKED, Message, Page};
use crate::date;
use crate::icon::{Icon, icon};
use crate::smooth::{self, Mark, choice, meter};
use crate::theme::{self, BODY, GAP, Look, NEAR, ROOM, SMALL, TIGHT, WIDE};
use crate::view::{
    MARGIN, View, bullet, dot, effort, explained, loud, press, press_with, round, rule, small,
    strong, tabs, text,
};

/// So narrow there is no column for the exam and its topics.
const NARROW: f32 = 860.0;
/// How high one line of the list is. The line of the topic runs through all of them.
const ROW: f32 = 42.0;
/// What that line takes at the left.
const RAIL: f32 = 34.0;

impl App {
    pub fn practice(&self, size: Size) -> View<'_> {
        let Some(exam) = self.current_exam() else {
            return space().into();
        };
        let c = self.colors();
        let low = size.height < 660.0;
        let slim = size.width < NARROW;
        let high = match size.height {
            // Each line needs room for its sign.
            _ if low => (44.0 + 24.0 * (exam.domains.len().max(2) - 1) as f32).max(150.0),
            h if h > 900.0 => 300.0,
            _ => 236.0,
        };
        let map = container(self.scene(exam))
            .height(high)
            .padding(padding::top(GAP).right(GAP));
        // In a low window they scroll with the list.
        let tight = slim || size.width < 1100.0;
        let cards = self.standing_cards(exam, tight).filter(|_| !low);
        let cards = cards.map(|c| container(c).padding(padding::right(GAP)));
        let right = column![]
            .push(self.path_line().filter(|_| !low))
            .push((!(slim && low)).then_some(map))
            .push(cards)
            .push(self.list(exam, tight, low))
            .spacing(ROOM);
        if slim {
            return column![self.brief(exam), right]
                .spacing(NEAR)
                .padding(padding::left(WIDE).right(WIDE - GAP).top(ROOM))
                .into();
        }
        let wide = if size.width < 1100.0 { 292.0 } else { 336.0 };
        let left = container(self.course_side(exam, size.height < 720.0))
            .width(wide)
            .height(Fill)
            .style(theme::plain(c.side));
        let edge = if size.width < 1100.0 { WIDE } else { MARGIN };
        let right = container(right)
            .width(Fill)
            .padding(padding::left(edge).right(edge - GAP));
        row![left, right].into()
    }

    /// The buttons that go on, and the task it goes on with.
    fn onward<'a>(&'a self, exam: &'a Exam, wide: bool) -> (Option<View<'a>>, View<'a>) {
        let (c, w) = (self.colors(), self.words());
        let (all, solved) = self.standing(&exam.id);
        let next = self.ahead();
        let mut buttons = row![].spacing(NEAR).align_y(Center);
        if let Some(task) = next {
            // Who has not begun has nothing to continue.
            let first = !self.progress.tasks.contains_key(&task.id) && solved == 0;
            // A course teaches before it asks.
            let (read, lessons) = self.lessons_read(&exam.id);
            let teach = first && read == 0 && lessons > 0;
            let name = match first {
                _ if teach => w.start_lessons,
                true => w.exam_start,
                false => w.go_on,
            };
            let words = strong(name, theme::BODY);
            let words = if wide {
                words.width(Fill).align_x(Center)
            } else {
                words
            };
            let to = if teach {
                Message::Go(Page::Book)
            } else {
                Message::Open(task.id.clone())
            };
            let mut go = smooth::press(c, Look::Primary, words).on_press(to);
            if wide {
                go = go.width(Fill);
            }
            buttons = buttons.push(go);
        }
        let random = match exam.kind {
            ExamKind::Tasks => w.random_task,
            ExamKind::Questions => w.random_question,
        };
        if all > 0 {
            let go = round(c, Look::Plain, Icon::Random, Some(Message::Random));
            buttons = buttons.push(explained(c, go, random, tooltip::Position::Bottom));
        }
        let next = next.map(|task| {
            let sign = self.track_of(task).map(|(nth, _)| bullet(c, nth, 22.0));
            let title = strong(self.title(task), theme::LARGE).line_height(1.25);
            let title = row![].push(sign).push(title.width(Fill)).spacing(10);
            column![small(w.up_next, c.soft), title].spacing(6).into()
        });
        (next, buttons.into())
    }

    /// The exam, how far one is, what comes next, and the topics.
    fn course_side<'a>(&'a self, exam: &'a Exam, low: bool) -> View<'a> {
        let c = self.colors();
        let (all, solved) = self.standing(&exam.id);
        let full = if exam.name == exam.short {
            ""
        } else {
            &exam.name
        };
        let version = small(self.freshness(exam), c.faint);
        let count = strong(format!("{solved} / {all}"), theme::LARGE);
        let title = row![
            // Long names give way, the count never breaks in two.
            loud(
                exam.label(self.language),
                if exam.label(self.language).chars().count() > 8 {
                    theme::TITLE
                } else {
                    theme::HUGE
                }
            )
            .line_height(1.0)
            .width(Fill),
            count.wrapping(iced::widget::text::Wrapping::None)
        ]
        .spacing(NEAR)
        .align_y(iced::Bottom);
        let share = solved as f32 / all.max(1) as f32;
        let head = column![title]
            .push(
                column![]
                    .push((!full.is_empty()).then(|| small(full, c.soft)))
                    .push(version),
            )
            .push(container(meter(share, c.line, c.text, 4.0)).padding(padding::top(TIGHT)))
            .spacing(NEAR);
        let (next, buttons) = self.onward(exam, true);
        let days = column![]
            .push(self.fresh_line(exam))
            .push(self.alarm_line())
            .spacing(2);
        let buttons = column![buttons].push((!low).then_some(days)).spacing(NEAR);
        let top = column![head].push(next).push(buttons).spacing(20);
        let top = container(top).padding(padding::all(WIDE).bottom(ROOM));
        column![top, container(rule(c)).padding([0.0, WIDE]),]
            .push((!low).then(|| container(self.rank_card()).padding([GAP, ROOM])))
            .push((!low).then(|| container(rule(c)).padding([0.0, WIDE])))
            .push(self.topics(exam))
            .into()
    }

    /// Whether a course has an incident of the week in place of a small task for each day.
    fn weekly(exam: &Exam) -> bool {
        exam.id == "oncall"
    }

    /// The first moment of the present day or week, as the clock on the wall has it.
    fn since(&self, exam: &Exam) -> u64 {
        let today = date::today(self.now);
        if Self::weekly(exam) {
            today.saturating_sub(date::weekday(today as i64) as u64)
        } else {
            today
        }
    }

    /// The task of the day, or the incident of the week. It is the same one from morning to
    /// evening, also when it is solved, and the same for everybody who has solved nothing yet.
    pub fn of_the_day<'a>(&'a self, exam: &'a Exam) -> Option<&'a Exercise> {
        let since = self.since(exam);
        let seed = Seed(since.to_string());
        let before = |t: &&Exercise| {
            let record = self.progress.tasks.get(&t.id);
            record.is_some_and(|r| r.solved > 0 && date::today(r.solved) < since)
        };
        let all: Vec<&Exercise> = self.library.of(&exam.id).collect();
        // Five minutes a day. Where hardly anything is that short, the shorter half will do.
        let mut minutes: Vec<u32> = all.iter().map(|t| t.minutes).collect();
        minutes.sort_unstable();
        let most = if Self::weekly(exam) {
            u32::MAX
        } else {
            (*minutes.get(minutes.len() / 2)?).max(5)
        };
        let short = |t: &&Exercise| t.minutes <= most;
        // What was solved before stands behind all that was not.
        all.into_iter()
            .filter(short)
            .min_by_key(|t| (before(t), seed.number(&t.id)))
    }

    /// It in one line, with a tick when it is done.
    fn fresh_line<'a>(&'a self, exam: &'a Exam) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        let task = self.of_the_day(exam)?;
        let done = self.progress.tasks.get(&task.id);
        let done = done.is_some_and(|r| date::today(r.solved) >= self.since(exam));
        let name = if Self::weekly(exam) {
            w.of_the_week
        } else {
            w.of_the_day
        };
        let state: View<'a> = if done {
            icon(Icon::Right, c.good, 18.0)
        } else {
            small(format!("{} {}", task.minutes, w.minutes), c.soft).into()
        };
        let line = row![
            icon(Icon::Calendar, c.soft, 18.0),
            text(name).size(theme::LABEL).width(Fill),
            state
        ]
        .spacing(10)
        .align_y(Center);
        let line = smooth::press(c, Look::Quiet, line)
            .padding([8, 10])
            .width(Fill)
            .on_press(Message::Open(task.id.clone()));
        Some(line.into())
    }

    /// The breakage of the day, in all courses about Kubernetes.
    fn alarm_line(&self) -> Option<View<'_>> {
        if !self.needs_cluster() {
            return None;
        }
        let (c, w) = (self.colors(), self.words());
        let state: Option<View<'_>> = self.alarm_done().then(|| icon(Icon::Right, c.good, 18.0));
        let line = row![
            icon(Icon::Alarm, c.warn, 18.0),
            text(w.alarm).size(theme::LABEL).width(Fill),
        ]
        .push(state)
        .spacing(10)
        .align_y(Center);
        let line = smooth::press(c, Look::Quiet, line)
            .padding([8, 10])
            .width(Fill)
            .on_press(Message::Alarm);
        Some(line.into())
    }

    /// The same in one line, for a narrow window.
    fn brief<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let (all, solved) = self.standing(&exam.id);
        let (next, buttons) = self.onward(exam, false);
        let title = column![
            loud(exam.label(self.language), theme::TITLE).line_height(1.1),
            small(format!("{solved} / {all}"), self.colors().soft)
        ];
        row![
            title,
            container(next.unwrap_or_else(|| space().into())).width(Fill),
        ]
        .push(self.needs_cluster().then(|| {
            let go = round(
                self.colors(),
                Look::Plain,
                Icon::Alarm,
                Some(Message::Alarm),
            );
            let name = self.words().alarm;
            explained(self.colors(), go, name, tooltip::Position::Bottom)
        }))
        .push(buttons)
        .spacing(WIDE)
        .align_y(Center)
        .padding(padding::right(GAP))
        .into()
    }

    /// The topics with their share of the points, numbered as on the map. One that is pressed is
    /// shown alone.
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
            let tone = c.track(i);
            let name = row![
                text(domain.title(self.language))
                    .size(theme::LABEL)
                    .width(Fill),
                small(format!("{}%", domain.weight), c.soft),
            ]
            .spacing(NEAR);
            let state = row![
                meter(share, theme::mix(tone, c.side, 0.78), tone, 4.0),
                // As wide everywhere, so that all bars end at the same line.
                small(format!("{solved} / {}", tasks.len()), c.soft)
                    .width(50)
                    .align_x(iced::alignment::Horizontal::Right),
            ]
            .spacing(NEAR)
            .align_y(Center);
            let line = row![
                bullet(c, i, 22.0),
                column![name, state].spacing(TIGHT).width(Fill)
            ]
            .spacing(10);
            list = list.push(
                smooth::press(c, Look::Chosen, line)
                    .padding([8, 10])
                    .width(Fill)
                    .on_press(Message::Part(Some(domain.id.clone()))),
            );
        }
        let list = choice(c, here, Mark::Field, list);
        scrollable(container(list).padding(padding::all(ROOM).left(14).right(14)))
            .style(theme::scroll(c))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .into()
    }

    fn list<'a>(&'a self, exam: &'a Exam, slim: bool, low: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut groups = column![].spacing(ROOM);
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

    /// Whether practice and questions stand side by side here, as in a course of our own.
    fn mixed(&self) -> bool {
        let has = |kind| self.library.of(&self.exam).any(|t| t.kind() == kind);
        let own = self.current_exam().is_some_and(|e| e.own);
        // On a tree everything is done by hand.
        let mut all = self.library.of(&self.exam);
        let trees = all.all(|t| self.trials.contains_key(&t.id));
        own && !trees && has(Kind::Task) && has(Kind::Question)
    }

    /// Where all tasks are equally hard there is nothing to choose by.
    pub fn levels_differ(&self) -> bool {
        let mut levels = self.library.of(&self.exam).map(|t| t.level);
        let first = levels.next();
        levels.any(|l| Some(l) != first)
    }

    fn filters(&self, slim: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut all = vec![(w.all, Filter::All), (w.to_do, Filter::ToDo)];
        if self.mixed() {
            all.push((w.hands_on, Filter::Kind(Kind::Task)));
            all.push((w.questions, Filter::Kind(Kind::Question)));
        } else if self.levels_differ() {
            all.push((w.easy, Filter::Only(Level::Easy)));
            all.push((w.medium, Filter::Only(Level::Medium)));
            all.push((w.hard, Filter::Only(Level::Hard)));
        }
        let here = all.iter().position(|(_, f)| *f == self.filter);
        let names = all
            .into_iter()
            .map(|(name, filter)| (name, Message::Filter(filter)));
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

    /// The tasks of one topic: practice before questions, and the easy ones first.
    pub fn tasks_of(&self, exam: &Exam, domain: &Domain) -> Vec<&Exercise> {
        let place = format!("{}/{}/", exam.id, domain.id);
        let ours = |t: &&Exercise| t.topics.iter().any(|topic| topic.starts_with(&place));
        let mut tasks: Vec<&Exercise> = self.library.tasks.iter().filter(ours).collect();
        // What is done with one's own hands comes first.
        tasks.sort_by_key(|t| (t.kind() != Kind::Task, t.level, &t.id));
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
        // On its own page a task is not what comes next. In the list it may well be.
        let elsewhere = |t: &Exercise| self.page != crate::app::Page::Task || now != Some(&t.id);
        let open: Vec<&Exercise> = all
            .filter(|t| !self.progress.solved(&t.id) && elsewhere(t))
            .collect();
        if self.filter == Filter::Again {
            let mut again = self.to_repeat().into_iter();
            if let Some(next) = again.find(|t| elsewhere(t)) {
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
            Filter::Kind(kind) => t.kind() == kind,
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
        let place = exam.domains.iter().position(|d| d.id == domain.id)?;
        let last = tasks.len() - 1;
        // The line of the topic begins at its sign and runs through all its tasks.
        let sign = stack![
            container(rail(c.track(place), THIN)).padding(padding::top(ROW / 2.0)),
            container(bullet(c, place, 26.0)).center(Fill)
        ]
        .width(RAIL)
        .height(ROW);
        let head = row![
            sign,
            strong(domain.title(self.language), theme::LARGE),
            small(tasks.len().to_string(), c.faint)
        ]
        .spacing(10)
        .align_y(Center);
        let head = smooth::press(c, Look::Chosen, head)
            .padding(0)
            .on_press(Message::Part(Some(domain.id.clone())));
        let mixed = self.mixed();
        let mut rows = column![];
        for (i, task) in tasks.into_iter().enumerate() {
            let row = self.task_row(task, place, next == Some(&task.id), [i == last, mixed]);
            rows = rows.push(smooth::rise(c.ground, 0, row));
        }
        Some(column![head, rows].into())
    }

    /// `next` is the one the button beside the map starts.
    fn task_row<'a>(
        &'a self,
        task: &'a Exercise,
        track: usize,
        next: bool,
        [last, mixed]: [bool; 2],
    ) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let tone = c.track(track);
        let done = self.progress.solved(&task.id);
        let begun = self
            .progress
            .tasks
            .get(&task.id)
            .is_some_and(|r| r.tries > 0);
        // A bead: filled when it is solved, half when it was tried.
        let stop: View<'a> = if next {
            bead(c.text, tone, 19.0, 9.0)
        } else if done {
            bead(tone, c.ground, 17.0, 6.0)
        } else if begun {
            bead(tone, c.signs[1].wash, 15.0, 10.0)
        } else {
            bead(tone, c.ground, 13.0, 8.0)
        };
        let thick = if done { THICK } else { THIN };
        // At the last bead the string ends.
        let below = if last { ROW / 2.0 } else { 0.0 };
        let sign = stack![
            container(rail(tone, thick)).padding(padding::bottom(below)),
            container(stop).center(Fill)
        ]
        .width(RAIL)
        .height(ROW);
        let title = if next {
            strong(self.title(task), BODY)
        } else if done {
            text(self.title(task)).size(BODY).color(c.soft)
        } else {
            text(self.title(task)).size(BODY)
        };
        let title = container(title.wrapping(iced::widget::text::Wrapping::None))
            .width(Fill)
            .clip(true);
        // Among questions it is worth knowing where a terminal waits.
        let hands_on = (mixed && task.kind() == Kind::Task).then(|| {
            explained(
                c,
                icon(Icon::Terminal, c.hue.bar, 17.0),
                w.hands_on,
                tooltip::Position::Top,
            )
        });
        let line = row![sign, title]
            .push(hands_on)
            .push(done.then(|| icon(Icon::Check, c.good, 17.0)))
            .push(container(effort(c, task.level, w.level(task.level))).width(86))
            .push(
                small(format!("{} {}", task.minutes, w.minutes), c.soft)
                    .size(SMALL)
                    .width(52)
                    .align_x(iced::alignment::Horizontal::Right),
            )
            .spacing(10)
            .align_y(Center);
        let look = if next { Look::Here } else { Look::Quiet };
        let line = smooth::press(c, look, line)
            .padding(padding::right(GAP))
            .width(Fill)
            .on_press(Message::Open(task.id.clone()));
        if self.marked.as_ref() != Some(&task.id) {
            return line.into();
        }
        let edge = container(space().width(Fill).height(Fill)).style(theme::outline(c.accent));
        container(stack![line, edge]).id(MARKED).into()
    }
}

/// How wide a line is that is only marked out, and one that is built.
const THIN: f32 = 3.0;
const THICK: f32 = 8.0;

/// A piece of a line, as high as there is room.
fn rail<'a>(tone: iced::Color, wide: f32) -> View<'a> {
    let line = container(space()).width(wide).height(Fill);
    container(line.style(theme::plain(tone)))
        .center_x(Fill)
        .height(Fill)
        .into()
}

/// A bead on it.
fn bead<'a>(edge: iced::Color, inside: iced::Color, size: f32, hole: f32) -> View<'a> {
    container(dot(inside, hole))
        .center(size)
        .style(theme::field(edge, size / 2.0))
        .into()
}
