//! The practice exam: before it, during it and after it.

use std::collections::BTreeMap;
use std::time::Duration;

use iced::widget::{column, container, row, space, text as fragment, tooltip};
use iced::{Center, Color, Fill, Length, Size, padding};
use kubatlas_content::{Exam, ExamKind, Kind};
use kubatlas_exam::{Score, clock_face};

use crate::app::{App, LabState, Message, Phase, Ready, Sitting, Work};
use crate::icon::{Icon, icon};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, TIGHT, WIDE};
use crate::view::{
    MARGIN, View, bullet, dot, explained, loud, page, press, press_with, ring, rule, scrolling,
    section, segments, small, strong, text,
};
use crate::words;

impl App {
    pub fn exam_intro(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut content = column![].spacing(MARGIN);
        if let (Some(exam), Some((count, minutes))) = (self.exam_to_sit(), self.exam_plan()) {
            content = content.push(self.exam_head(&exam, count, minutes));
            let weights = section(c, w.weights, self.weights(&exam));
            let tips = section(c, w.good_to_know, self.prose(&self.tips));
            content = if size.width >= 1000.0 {
                content.push(row![weights, tips].spacing(MARGIN))
            } else {
                content.push(weights).push(tips)
            };
        }
        page(c, 1120.0, self.soft(c.ground, content))
    }

    /// What the exam that is chosen is called: a course of our own ends with a test.
    pub fn exam_word(&self) -> &'static str {
        let w = self.words();
        if self.current_exam().is_some_and(|e| e.own) {
            w.own_exam
        } else {
            w.exam
        }
    }

    fn exam_head<'a>(&'a self, exam: &Exam, count: usize, minutes: u32) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let name = format!("{} {}", self.exam_word(), exam.label(self.language));
        // A name that says no more than the title is left out.
        let full =
            (exam.name != exam.short).then(|| text(exam.name.clone()).size(BODY).color(c.soft));
        let title = column![loud(name, theme::HUGE)].push(full).spacing(TIGHT);
        if count == 0 {
            return column![title, text(w.exam_none).size(BODY)]
                .spacing(ROOM)
                .into();
        }
        let fact = |number: String, name: &'a str| {
            column![loud(number, theme::TITLE), small(name, c.soft)]
        };
        let facts = row![
            fact(count.to_string(), words::tasks(self.language, count)),
            fact(
                minutes.to_string(),
                words::minutes(self.language, minutes as usize)
            ),
            fact(format!("{}%", exam.passing), w.needed),
        ]
        .spacing(32);
        // One button, whatever state the cluster is in: it brings about what is missing.
        let hands_on = exam.kind == ExamKind::Tasks;
        let coming = matches!(self.lab_state, LabState::Busy(_)) || self.installing;
        let (note, ready) = match self.lab_state {
            _ if self.on_station() => (w.station_text, true),
            _ if exam.own && !hands_on => (w.own_exam_text, true),
            _ if !hands_on => (w.exam_text, true),
            _ if coming => (w.waiting, false),
            LabState::Running => (w.exam_text, true),
            LabState::Stopped => (w.start_off, true),
            LabState::Absent => (w.start_none, true),
            LabState::Missing => (self.missing().start, true),
            _ => (self.lab_words().1, false),
        };
        let begin = (ready && !self.busy).then_some(Message::Begin);
        let button = press_with(c, Look::Primary, Icon::Start, w.exam_start, begin);
        let differ = self.levels_differ();
        let harder = self.progress.settings.harder && differ;
        let measure = segments(
            c,
            Some(usize::from(harder)),
            [
                (w.exam_usual, Message::Harder(false)),
                (w.exam_harder, Message::Harder(true)),
            ],
        );
        let note = if harder && ready {
            w.exam_harder_text
        } else {
            note
        };
        let place = (exam.station.is_some() && !self.tries_again()).then(|| {
            let real = self.progress.settings.real;
            segments(
                c,
                Some(usize::from(real)),
                [
                    (w.on_station, Message::Real(false)),
                    (w.on_machine, Message::Real(true)),
                ],
            )
        });
        let mut words = column![title, facts]
            .push(place)
            .push(differ.then_some(measure))
            .push(button)
            .push(small(note, c.soft))
            .spacing(ROOM);
        if count < exam.length {
            words = words.push(small(w.exam_short, c.soft));
        }
        let head = row![
            container(words).width(Length::FillPortion(5)),
            container(self.outline(exam))
                .height(230)
                .width(Length::FillPortion(6)),
        ]
        .spacing(WIDE);
        let below: View<'a> = match self.lab_state {
            LabState::Busy(step) if hands_on => self.lab_steps(step),
            LabState::Missing if hands_on && self.installing => self.installing_card(),
            _ => return head.into(),
        };
        column![head, section(c, w.lab, below)]
            .spacing(MARGIN)
            .into()
    }

    /// The parts of an exam as one bar, each as wide as its share of the points.
    fn weights<'a>(&'a self, exam: &Exam) -> View<'a> {
        let c = self.colors();
        let mut bar = row![].spacing(2).height(10);
        let mut names = column![].spacing(GAP);
        let mut domains: Vec<_> = exam.domains.iter().enumerate().collect();
        domains.sort_by_key(|(_, d)| std::cmp::Reverse(d.weight));
        for (i, domain) in domains {
            let piece = container(space())
                .height(Fill)
                .width(Length::FillPortion(domain.weight as u16))
                .style(theme::plain(c.area(i)));
            bar = bar.push(piece);
            names = names.push(
                row![
                    bullet(c, i, 22.0),
                    text(domain.title(self.language).to_owned())
                        .size(BODY)
                        .width(Fill),
                    strong(format!("{}%", domain.weight), BODY),
                ]
                .spacing(GAP)
                .align_y(Center),
            );
        }
        column![bar, names].spacing(20).into()
    }

    pub fn sitting(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let Some(sitting) = &self.sitting else {
            return space().into();
        };
        match &sitting.phase {
            Phase::Preparing => return self.exam_wait(sitting, w.exam_preparing),
            Phase::Ready => return self.exam_ready(sitting),
            Phase::Grading => return self.exam_wait(sitting, w.exam_grading),
            Phase::Done(score) => return self.exam_result(sitting, score, size),
            Phase::Running | Phase::Asking => {}
        }
        let Some(work) = sitting.works.get(sitting.at) else {
            return space().into();
        };
        let left = sitting.clock.left(self.now);
        let hurry = left < Duration::from_secs(300);
        let (ink, tone) = if hurry {
            (c.bad, c.signs[2].bar)
        } else {
            (c.text, c.hue.bar)
        };
        let share = left.as_secs_f32() / sitting.clock.seconds.max(1) as f32;
        let time = column![
            row![
                strong(clock_face(left), theme::HEAD)
                    .font(theme::CODE)
                    .color(ink),
                small(w.left, c.soft)
            ]
            .spacing(NEAR)
            .align_y(Center),
            meter(share, c.line, tone, 3.0),
        ]
        .spacing(TIGHT)
        .width(190);
        let mut numbers = row![].spacing(TIGHT);
        for (i, other) in sitting.works.iter().enumerate() {
            numbers = numbers.push(self.number(sitting, i, other));
        }
        let finish = press(c, Look::Plain, w.exam_finish, Some(Message::Finish(true)));
        let bar = row![
            time,
            container(numbers.wrap().vertical_spacing(TIGHT)).width(Fill),
        ]
        .push(self.widen().filter(|_| work.task.kind() == Kind::Task))
        .push(finish)
        .spacing(ROOM)
        .align_y(Center);
        let bar = container(bar).padding(padding::horizontal(WIDE).top(GAP).bottom(GAP));

        let flagged = sitting.flags.contains(&sitting.at);
        let turn = |which, to: Option<usize>| {
            crate::view::round(c, Look::Plain, which, to.map(Message::Turn))
        };
        let last = sitting.at + 1 >= sitting.works.len();
        let flag = if flagged { Look::Picked } else { Look::Quiet };
        let foot = row![
            turn(Icon::Back, sitting.at.checked_sub(1)),
            turn(Icon::Forward, (!last).then_some(sitting.at + 1)),
            press_with(c, flag, Icon::Flag, w.flag, Some(Message::Flag)),
        ]
        .spacing(NEAR);
        let waits = match work.ready {
            _ if work.task.kind() == Kind::Question => None,
            Ready::Yes => None,
            Ready::Not => Some(w.exam_setting),
            Ready::Failed => Some(w.exam_left_out),
        };
        let content = match waits {
            None => self.question(work),
            Some(words) => {
                let mark: View<'_> = if work.ready == Ready::Not {
                    ring(None, [c.raised, c.hue.bar], 26.0, 3.5, space())
                } else {
                    icon(Icon::Wrong, c.warn, 26.0)
                };
                let line = row![mark, text(words).size(BODY).width(Fill)];
                scrolling(c, line.spacing(GAP).align_y(Center))
            }
        };
        // As on the day itself: a number and no name that would remind of something practised.
        let what = match work.task.kind() {
            Kind::Task => w.exam_task,
            Kind::Question => w.exam_question,
        };
        let title = loud(format!("{what} {}", sitting.at + 1), theme::HEAD);
        let of = small(format!("/ {}", sitting.works.len()), c.soft);
        let title = row![title, of].spacing(NEAR).align_y(iced::Bottom);
        // The first thing to do at every task.
        let host = (work.task.kind() == Kind::Task).then(|| self.host_line(sitting));
        let words = column![title].push(host).push(content).spacing(ROOM);
        let words = container(self.soft(c.ground, words)).height(Fill);
        let side = column![words, foot].spacing(ROOM);
        if let Some(board) = &work.trial {
            let stand = crate::board::Stand::Exam(sitting);
            return column![bar, rule(c), self.workshop(stand, board, size)].into();
        }
        let below: View<'_> = match work.task.kind() {
            Kind::Task => self.beside_terminal(side.into(), size),
            Kind::Question => {
                let page = container(side).max_width(800);
                container(page)
                    .padding(WIDE)
                    .center_x(Fill)
                    .height(Fill)
                    .into()
            }
        };
        column![bar, rule(c), below].into()
    }

    /// On which host a task is solved, and the command that leads there.
    fn host_line<'a>(&'a self, sitting: &Sitting) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let command = format!("ssh {}-{:02}", sitting.exam, sitting.at + 1);
        let copied = self
            .copied
            .as_ref()
            .is_some_and(|(code, _)| *code == command);
        let (which, name) = if copied {
            (Icon::Check, w.copied)
        } else {
            (Icon::Copy, w.copy)
        };
        let copy = Some(Message::Copy(command.clone()));
        let copy = crate::view::round(c, Look::Quiet, which, copy);
        let line = row![
            small(w.exam_host, c.soft),
            text(command).size(BODY).font(theme::TERM).width(Fill),
            explained(c, copy, name, tooltip::Position::Bottom),
        ]
        .spacing(GAP)
        .align_y(Center);
        container(line)
            .padding(padding::left(GAP).right(TIGHT))
            .width(Fill)
            .style(theme::field(c.code.back, theme::RADIUS))
            .into()
    }

    /// The number of a task of the exam, with what is known about it.
    fn number<'a>(&'a self, sitting: &'a Sitting, i: usize, work: &'a Work) -> View<'a> {
        let c = self.colors();
        let hands_on = work.task.kind() == Kind::Task && work.trial.is_none();
        let begun = work.trial.as_ref().is_some_and(|b| b.won);
        let look = if i == sitting.at {
            Look::Primary
        } else if work.picked.is_empty() && !hands_on && !begun {
            Look::Quiet
        } else {
            Look::Plain
        };
        let flagged = sitting.flags.contains(&i);
        let ink = match work.ready {
            _ if i == sitting.at => c.on_accent,
            _ if flagged => c.warn,
            Ready::Failed if hands_on => c.bad,
            Ready::Not if hands_on => c.faint,
            _ => c.text,
        };
        let mark = if flagged {
            c.signs[1].bar
        } else if hands_on && work.ready == Ready::Not {
            c.mark
        } else {
            Color::TRANSPARENT
        };
        let number = strong((i + 1).to_string(), theme::LABEL)
            .color(ink)
            .wrapping(fragment::Wrapping::None);
        smooth::press(
            c,
            look,
            column![number, dot(mark, 4.0)].width(Fill).align_x(Center),
        )
        .padding([5, 0])
        .width(34)
        .on_press(Message::Turn(i))
        .into()
    }

    /// The first task is there. How much time there is, and the button that starts the clock.
    fn exam_ready<'a>(&'a self, sitting: &'a Sitting) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let whole = Duration::from_secs(sitting.clock.seconds);
        let count = sitting.works.len();
        let there = sitting.works.iter().filter(|w| w.ready != Ready::Not);
        let there = there.count();
        let answers = row![
            press_with(
                c,
                Look::Primary,
                Icon::Start,
                w.exam_clock,
                Some(Message::Clock)
            ),
            press(c, Look::Quiet, w.exam_call_off, Some(Message::CallOff)),
        ]
        .spacing(NEAR);
        let hands_on = sitting.works.iter().any(|w| w.task.kind() == Kind::Task);
        let exam = self.curriculum.exam(&sitting.exam);
        let fact = |number: String, name: &'a str| {
            column![loud(number, theme::TITLE), small(name, c.soft)].spacing(2)
        };
        let mark = exam.map_or(66, |e| e.passing);
        let facts = row![
            fact(count.to_string(), words::tasks(self.language, count)),
            fact(format!("{mark}%"), w.needed),
        ]
        .spacing(32);
        let book = if hands_on {
            w.exam_open_book
        } else {
            w.exam_closed_book
        };
        let left = column![
            loud(w.exam_ready, theme::HUGE),
            text(w.exam_ready_why).size(BODY).color(c.soft),
            space().height(NEAR),
            answers,
        ]
        .spacing(GAP)
        .width(Fill);
        let clock = strong(clock_face(whole), 52.0)
            .font(theme::CODE)
            .line_height(1.1);
        let right = column![clock, facts, small(book, c.soft)]
            .spacing(GAP)
            .width(300);
        let mut card = column![].spacing(WIDE);
        if let Some(exam) = exam {
            card = card.push(container(self.outline(exam)).height(220));
        }
        card = card.push(row![left, right].spacing(MARGIN));
        if hands_on {
            let share = there as f32 / count.max(1) as f32;
            let words = small(format!("{}: {there} / {count}", w.exam_prepared), c.soft);
            let bar = meter(share, c.line, c.hue.bar, 3.0);
            card = card.push(column![words, bar].spacing(NEAR));
        }
        container(container(card).padding(MARGIN).max_width(920))
            .center(Fill)
            .into()
    }

    /// While the first tasks are prepared, or all of them are looked at.
    fn exam_wait<'a>(&'a self, sitting: &'a Sitting, words: &'a str) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let wheel = ring(None, [c.line, c.hue.bar], 32.0, 3.0, space());
        let mut card = column![wheel, strong(words, theme::HEAD)]
            .spacing(20)
            .align_x(Center);
        if sitting.phase == Phase::Preparing {
            card = card.push(
                text(w.exam_preparing_why)
                    .size(BODY)
                    .color(c.soft)
                    .align_x(Center),
            );
            let away = Some(Message::CallOff);
            card = card.push(press(c, Look::Quiet, w.exam_call_off, away));
        }
        let card = container(card).padding(40).max_width(460);
        container(card).center(Fill).into()
    }

    pub fn finish_question(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let answers = row![
            press(c, Look::Primary, w.exam_finish, Some(Message::Grade)),
            press(c, Look::Plain, w.exam_go_on, Some(Message::Finish(false))),
        ]
        .spacing(NEAR);
        let content = column![strong(w.exam_sure, theme::HEAD), answers].spacing(20);
        self.dialog(content, Message::Finish(false))
    }

    fn exam_result<'a>(&'a self, sitting: &'a Sitting, score: &'a Score, size: Size) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let (words, sign) = if score.passed {
            (w.passed, c.signs[0])
        } else {
            (w.failed, c.signs[1])
        };
        let share = score.percent as f32 / 100.0;
        let shown = share * self.counted() * 100.0;
        let number = loud(format!("{shown:.0}%"), 64.0).line_height(1.1);
        let mark = self.curriculum.exam(&sitting.exam);
        let mark = mark.map_or(String::new(), |e| format!("{}: {}%", w.needed, e.passing));
        let verdict = column![
            strong(words, theme::HEAD).color(sign.ink),
            number,
            meter(share, c.line, sign.bar, 4.0),
            small(mark, c.soft)
        ]
        .spacing(NEAR)
        .width(if size.width >= 900.0 { 260 } else { 200 });
        let topics = section(c, w.by_topic, self.domains(&sitting.exam, &score.domains));
        let head = row![verdict, topics].spacing(MARGIN + GAP);
        let mut tasks = column![].spacing(NEAR);
        for work in &sitting.works {
            tasks = tasks.push(self.exam_task(work));
        }
        let tasks = section(c, w.by_task, tasks);
        let missed = self.missed().len();
        let again = (missed > 0).then(|| {
            let words = format!("{} ({missed})", w.exam_again);
            let button = press_with(
                c,
                Look::Primary,
                Icon::Again,
                words,
                Some(Message::BeginAgain),
            );
            let why = small(w.exam_again_why, c.soft).width(Fill);
            row![button, why].spacing(ROOM).align_y(Center)
        });
        let all = column![head].push(self.gain_card()).push(again).push(tasks);
        page(c, 940.0, all.spacing(MARGIN))
    }

    /// How one task of the exam went.
    fn exam_task<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, bad] = c.signs;
        let share = work.points().share();
        let hands_on = work.task.kind() == Kind::Task && work.trial.is_none();
        let left_out = hands_on && work.ready == Ready::Failed;
        let untouched = if hands_on {
            work.untouched() || work.report.is_none()
        } else if let Some(board) = &work.trial {
            !board.touched()
        } else {
            work.picked.is_empty()
        };
        let (mark, ink) = if share >= 1.0 {
            (Icon::Check, good.ink)
        } else if untouched {
            (Icon::Untouched, c.soft)
        } else if share > 0.0 {
            (Icon::Begun, warn.ink)
        } else {
            (Icon::Close, bad.ink)
        };
        let number = |w: &Sitting| w.works.iter().position(|o| o.task.id == work.task.id);
        let number = self.sitting.as_ref().and_then(number).unwrap_or(0) + 1;
        let title = format!("{number}. {}", work.reading.title);
        let mut name = column![strong(title, BODY)].width(Fill);
        if left_out {
            name = name.push(small(w.exam_left_out, c.soft));
        } else if untouched {
            name = name.push(small(w.untouched, c.soft));
        }
        let open = Some(Message::Open(work.task.id.clone()));
        let limit = u64::from(work.task.minutes) * 60;
        let over = work.spent > limit;
        let time = clock_face(Duration::from_secs(work.spent));
        let time = small(
            format!("{time} / {} {}", work.task.minutes, w.minutes),
            if over { warn.ink } else { c.soft },
        );
        let time = (hands_on && work.spent > 0)
            .then(|| explained(c, time, w.own_time, tooltip::Position::Top));
        let fold = if work.unfolded { w.fold } else { w.solution };
        let fold = (hands_on && !work.solution.is_empty())
            .then(|| press(c, Look::Quiet, fold, Some(Message::Unfold(number - 1))));
        let line = row![icon(mark, ink, 18.0), name,]
            .push(time)
            .push(fold)
            .push(press(c, Look::Quiet, w.open, open))
            .spacing(GAP)
            .align_y(Center);
        let mut entry = column![line].spacing(GAP);
        let under = padding::left(18.0 + GAP);
        if let Some(report) = work.report.as_ref().filter(|r| !r.passed() && !untouched) {
            entry = entry.push(container(self.report(work, report, false)).padding(under));
        }
        if work.trial.is_some() && share < 1.0 {
            let why = self.prose(&work.reading.explanation);
            entry = entry.push(container(why).padding(under));
        } else if !hands_on && share < 1.0 {
            // What one learns from is the mistake.
            let mut right = column![
                self.prose(&work.reading.question),
                strong(w.right_answer, theme::LABEL).color(good.ink)
            ]
            .spacing(NEAR);
            for i in work.right_answers() {
                right = right.push(self.prose(&work.reading.choices[i]));
            }
            right = right.push(self.prose(&work.reading.explanation));
            entry = entry.push(container(right).padding(under));
        }
        if work.unfolded {
            let all = column![
                self.steps(&work.solution),
                self.prose(&work.reading.explanation)
            ]
            .spacing(ROOM);
            let all = smooth::rise(c.ground, 0, all).at_once();
            entry = entry.push(container(all).padding(under));
        }
        entry.into()
    }

    fn domains<'a>(&'a self, exam: &str, percents: &'a BTreeMap<String, u32>) -> View<'a> {
        let c = self.colors();
        let mut list = column![].spacing(20);
        let known = self.curriculum.exam(exam);
        // What still needs work is seen at once.
        let mark = known.map_or(66, |e| e.passing);
        for (i, domain) in known.iter().flat_map(|e| &e.domains).enumerate() {
            if let Some(percent) = percents.get(&domain.id) {
                let share = *percent as f32 / 100.0 * self.arrived();
                let hue = c.signs[usize::from(*percent < mark)];
                let name = row![
                    bullet(c, i, 20.0),
                    text(domain.title(self.language)).size(BODY).width(Fill),
                    strong(format!("{percent}%"), BODY).color(hue.ink)
                ]
                .spacing(10)
                .align_y(Center);
                list = list.push(column![name, meter(share, c.line, hue.bar, 3.0)].spacing(6));
            }
        }
        list.into()
    }
}

/// The size of the words in a card of numbers.
pub const NUMBER: f32 = LARGE + 16.0;
