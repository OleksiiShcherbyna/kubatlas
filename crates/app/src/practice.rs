//! The first page: the exams as covers, their topics and their tasks.

use iced::widget::text::Wrapping;
use iced::widget::{column, container, row, scrollable, space, stack, text_input, tooltip};
use iced::{Center, Color, Fill, Length, Size, padding};
use kubatlas_content::{Domain, Exam, ExamKind, Level, Task as Exercise};

use crate::app::{App, Filter, LIST, Message};
use crate::icon::{Icon, icon};
use crate::smooth::{self, Mark, choice, meter};
use crate::theme::{self, BODY, GAP, Look, NEAR, ROOM, SMALL, TIGHT, WIDE};
use crate::view::{
    View, disc, effort, explained, loud, press, press_with, ring, segments, small, strong, text,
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
            .padding(padding::right(ROOM))
            .into()
    }

    /// All exams in a row; the one that is chosen lies open. When another one is chosen, one
    /// cover opens as far as the other one closes.
    fn covers(&self, low: bool, slim: bool) -> View<'_> {
        let height = if low { 148.0 } else { 176.0 };
        let mut line = row![].spacing(GAP).height(height);
        for exam in self.exams() {
            let all = &self.curriculum.exams;
            let i = all.iter().position(|e| e.id == exam.id).unwrap_or(0);
            let open = self.open_cover_of(i);
            let part = 1300.0 + 3300.0 * open;
            let card = self.cover_of(exam, open, low, slim);
            line = line.push(container(card).width(Length::FillPortion(part as u16)));
        }
        line.into()
    }

    fn cover_of<'a>(&'a self, exam: &'a Exam, open: f32, low: bool, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let hue = self.tone(&exam.id);
        let (all, solved) = self.standing(&exam.id);
        let share = solved as f32 / all.max(1) as f32;
        let room = if slim || low { 18.0 } else { 22.0 };
        // What is only there when it is closed goes first, then the rest comes.
        let (gone, come) = ((1.0 - open * 2.5).max(0.0), (open * 2.0 - 1.0).max(0.0));

        let choose = (open < 0.5).then(|| Message::Exam(exam.id.clone()));
        let ground = smooth::press(c, Look::Card, space().width(Fill).height(Fill))
            .padding(0)
            .radius(theme::CARD)
            .width(Fill)
            .height(Fill)
            .on_press(choose);
        // It comes out of the colour of a card.
        let colors =
            c.covers[self.place_of(&exam.id) % 5].map(|color| theme::mix(c.panel, color, open));
        let color: View<'_> = if open > 0.0 {
            container(self.emblem(exam, open.min(self.arrived()), open))
                .width(Fill)
                .height(Fill)
                .clip(true)
                .style(theme::cover(colors))
                .into()
        } else {
            space().into()
        };
        let name = loud(&exam.short, if slim { 21.0 } else { 24.0 })
            .color(theme::mix(hue.ink, c.text, open))
            .wrapping(Wrapping::None);
        let closed: View<'_> = if gone > 0.0 {
            let ink = |color| theme::with_alpha(color, gone);
            let kind = match exam.kind {
                ExamKind::Tasks => w.kind_tasks,
                ExamKind::Questions => w.kind_questions,
            };
            column![
                space().height(if slim { 30 } else { 34 }),
                small(kind, ink(c.soft)).wrapping(Wrapping::None),
                space::vertical(),
                row![
                    disc(
                        ink(hue.wash),
                        34.0,
                        icon(Icon::named(&exam.icon), ink(hue.ink), 18.0)
                    ),
                    strong(format!("{solved} / {all}"), 14.0)
                        .color(ink(c.text))
                        .wrapping(Wrapping::None),
                ]
                .spacing(NEAR)
                .align_y(Center),
                space().height(GAP),
                meter(share, ink(c.raised), ink(hue.bar), 6.0),
            ]
            .into()
        } else {
            space().into()
        };
        let opened: View<'_> = if come > 0.0 {
            self.cover_inside(exam, come, low, slim)
        } else {
            space().into()
        };
        let layers = stack![
            ground,
            color,
            container(name).padding(room),
            container(closed).padding(room).height(Fill).clip(true),
            container(opened).padding(room).height(Fill).clip(true),
        ];
        layers.width(Fill).height(Fill).into()
    }

    /// What an open cover shows. `come` says how much of it is seen already.
    fn cover_inside<'a>(&'a self, exam: &'a Exam, come: f32, low: bool, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let hue = self.tone(&exam.id);
        let seen = |color: Color| theme::with_alpha(color, color.a * come);
        let mut facts = exam.name.clone();
        if let Some(version) = exam.version.as_ref().filter(|_| !slim) {
            let subject = self.subject().map_or("", |s| s.name.as_str());
            facts.push_str(&format!(", {subject} {version}"));
        }
        let button = |look, which, name: Option<&'a str>, message| {
            let ink = theme::paint(c, look, true, false, false).text;
            let ink = theme::with_alpha(ink, ink.a * come);
            let mut line = row![icon(which, ink, 17.0)].spacing(NEAR).align_y(Center);
            if let Some(name) = name {
                line = line.push(strong(name, BODY).wrapping(Wrapping::None));
            }
            smooth::press(c, look, line)
                .padding(if name.is_some() { [10, 18] } else { [11, 11] })
                .seen(come)
                .on_press(Some(message))
        };
        let below = tooltip::Position::Bottom;
        let mut buttons = row![].spacing(NEAR).align_y(Center);
        let (all, solved) = self.standing(&exam.id);
        if let Some(task) = self.ahead() {
            // Who has not begun has nothing to continue.
            let first = !self.progress.tasks.contains_key(&task.id) && solved == 0;
            let name = if first { w.exam_start } else { w.go_on };
            let go = Message::Open(task.id.clone());
            let go = button(Look::Primary, Icon::Start, Some(name), go);
            buttons = buttons.push(explained(c, go, self.title(task), below));
        }
        let random = match exam.kind {
            ExamKind::Tasks => w.random_task,
            ExamKind::Questions => w.random_question,
        };
        buttons = buttons.push(if slim {
            let go = button(Look::Glass, Icon::Random, None, Message::Random);
            explained(c, go, random, below)
        } else {
            button(Look::Glass, Icon::Random, Some(random), Message::Random).into()
        });
        let words = column![
            space().height(34),
            text(facts)
                .size(14.0)
                .color(seen(c.soft))
                .wrapping(Wrapping::None),
            space::vertical(),
            buttons,
        ]
        .width(Fill);
        let size = if low { 92.0 } else { 116.0 };
        let share = solved as f32 / all.max(1) as f32;
        let number = column![
            loud(solved.to_string(), if low { 24.0 } else { 30.0 }).color(seen(c.text)),
            small(format!("/ {all}"), seen(c.soft)),
        ]
        .align_x(Center);
        let gauge = ring(
            Some(share),
            [seen(c.glass), seen(hue.bar)],
            size,
            9.0,
            number,
        );
        row![container(words).clip(true).height(Fill), gauge]
            .align_y(Center)
            .spacing(ROOM)
            .into()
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
        let groups = column![].push(self.repeat_card()).push(groups).spacing(GAP);
        let groups = scrollable(container(groups).padding(padding::right(ROOM).bottom(ROOM)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(8).scroller_width(6),
            ))
            .id(LIST)
            .style(theme::scroll(c))
            .height(Fill);
        let inside = column![self.filters(slim), self.soft(c.panel, groups)].spacing(GAP);
        let card = container(inside)
            .padding(padding::all(GAP).right(TIGHT).bottom(0))
            .width(Fill)
            .style(theme::card(c));
        container(card).padding(padding::bottom(ROOM)).into()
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
            .padding(padding::vertical(10).left(40).right(16))
            .style(theme::entry(c));
        let sign = container(icon(Icon::Find, c.faint, 16.0)).padding(padding::left(15));
        let find = stack![find, sign.center_y(Fill)];
        row![
            segments(c, here, names),
            container(container(find).max_width(if slim { 170 } else { 280 })).align_right(Fill),
        ]
        .spacing(GAP)
        .padding(padding::right(GAP))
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
        let warn = c.signs[1];
        let words = column![
            strong(format!("{}: {count}", w.repeat_due), BODY),
            small(w.repeat_why, c.soft),
        ]
        .width(Fill);
        let filter = if only { Filter::All } else { Filter::Again };
        let name = if only { w.repeat_all } else { w.repeat_show };
        let go = (count > 0).then_some(Message::Repeat);
        let line = row![
            disc(warn.wash, 38.0, icon(Icon::Again, warn.ink, 18.0)),
            words,
            press(c, Look::Plain, name, Some(Message::Filter(filter))),
            press_with(c, Look::Primary, Icon::Start, w.repeat, go),
        ]
        .spacing(GAP)
        .align_y(Center);
        let card = container(line)
            .padding([GAP, ROOM])
            .width(Fill)
            .style(theme::field(c.hover, ROOM));
        Some(card.into())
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
        if self.filter == Filter::Again {
            let mut again = self.to_repeat().into_iter();
            if let Some(next) = again.find(|t| now != Some(&t.id)) {
                return Some(next);
            }
        }
        let begun = |t: &&&Exercise| self.progress.tasks.contains_key(&t.id);
        open.iter().find(begun).or(open.first()).copied()
    }

    /// One topic with its tasks, or nothing when none of them is wanted now.
    fn group<'a>(
        &'a self,
        exam: &'a Exam,
        domain: &'a Domain,
        next: Option<&str>,
    ) -> Option<View<'a>> {
        let c = self.colors();
        if self.part.as_ref().is_some_and(|p| *p != domain.id) {
            return None;
        }
        let wanted = self.find.trim().to_lowercase();
        let mut tasks = self.tasks_of(exam, domain);
        tasks.retain(|t| match self.filter {
            Filter::All => true,
            Filter::ToDo => !self.progress.solved(&t.id),
            Filter::Again => self.progress.to_repeat(&t.id, self.now),
            Filter::Only(level) => t.level == level,
        });
        tasks.retain(|t| self.title(t).to_lowercase().contains(&wanted));
        if tasks.is_empty() {
            return None;
        }
        let head = row![
            strong(domain.title(self.language), 17.0),
            small(tasks.len().to_string(), c.soft)
        ]
        .spacing(NEAR)
        .align_y(Center);
        let mut rows = column![];
        for (i, task) in tasks.into_iter().enumerate() {
            if i > 0 {
                let line = container(space()).width(Fill).height(1);
                let line = line.style(theme::plain(c.line));
                rows = rows.push(container(line).padding(padding::horizontal(GAP)));
            }
            rows = rows.push(self.task_row(task, next == Some(&task.id)));
        }
        Some(
            column![container(head).padding(padding::left(GAP)), rows]
                .spacing(NEAR)
                .into(),
        )
    }

    /// `next` is the one the button on the cover starts.
    fn task_row<'a>(&'a self, task: &'a Exercise, next: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, _] = c.signs;
        let empty = theme::with_alpha(c.mark, 0.35);
        let mark = match self.progress.tasks.get(&task.id) {
            Some(r) if r.best >= 100 => disc(good.wash, 28.0, icon(Icon::Check, good.ink, 16.0)),
            Some(r) if r.tries > 0 => {
                let share = r.best as f32 / 100.0;
                ring(Some(share), [warn.wash, warn.bar], 28.0, 3.5, space())
            }
            _ => ring(Some(0.0), [empty, empty], 28.0, 3.0, space()),
        };
        let play = next.then(|| disc(c.hue.fill, 26.0, icon(Icon::Start, c.on_accent, 13.0)));
        let line = row![mark, text(self.title(task)).size(BODY).width(Fill)]
            .push(play)
            .push(effort(c, task.level, w.level(task.level)))
            .push(
                small(format!("{} {}", task.minutes, w.minutes), c.soft)
                    .size(SMALL)
                    .width(52)
                    .align_x(iced::alignment::Horizontal::Right),
            )
            .spacing(GAP)
            .align_y(Center);
        smooth::press(c, if next { Look::Next } else { Look::Quiet }, line)
            .padding([9.0, GAP])
            .radius(theme::RADIUS + 2.0)
            .width(Fill)
            .on_press(Message::Open(task.id.clone()))
            .into()
    }
}
