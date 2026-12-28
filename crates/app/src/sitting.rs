//! The practice exam: before it, during it and after it.

use std::collections::BTreeMap;
use std::time::Duration;

use iced::widget::{column, container, row, space, text as fragment};
use iced::{Center, Color, Fill, Length, Size, padding};
use kubatlas_content::{Exam, ExamKind, Kind};
use kubatlas_exam::{Score, clock_face};

use crate::app::{App, LabState, Message, Phase, Ready, Sitting, Work};
use crate::icon::{Icon, icon};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, TIGHT, WIDE};
use crate::view::{
    View, disc, dot, loud, page, press, press_with, ring, scrolling, section, segments, small,
    strong, text,
};
use crate::words;

impl App {
    pub fn exam_intro(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let exams = &self.curriculum.exams;
        let here = exams.iter().position(|e| e.id == self.exam);
        let names = exams
            .iter()
            .map(|e| (e.short.as_str(), Message::ExamFor(e.id.clone())));
        let picks = container(segments(c, here, names)).center_x(Fill);
        let mut content = column![].spacing(ROOM);
        if let (Some(exam), Some((count, minutes))) = (self.current_exam(), self.exam_plan()) {
            content = content.push(self.exam_cover(exam, count, minutes));
            let weights = section(c, w.weights, self.weights(exam));
            let tips = section(c, w.good_to_know, self.prose(&self.tips));
            content = if size.width >= 1000.0 {
                content.push(row![weights, tips].spacing(ROOM))
            } else {
                content.push(weights).push(tips)
            };
        }
        let content = column![picks, self.soft(Color::TRANSPARENT, content)].spacing(ROOM);
        page(c, 1080.0, content)
    }

    fn exam_cover<'a>(&'a self, exam: &'a Exam, count: usize, minutes: u32) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let white = Color::WHITE;
        let quiet = Color {
            a: 0.88,
            ..Color::WHITE
        };
        let title = column![
            loud(format!("{} {}", w.exam, exam.short), 32.0).color(white),
            text(&exam.name).size(BODY).color(quiet),
        ]
        .spacing(TIGHT);
        if count == 0 {
            let none = text(w.exam_none).size(BODY).color(white);
            return self.cover(exam, column![title, none].spacing(ROOM), 32.0);
        }
        let fact = |number: String, name: &'a str| {
            column![
                loud(number, 38.0).color(white),
                text(name).size(14.0).color(quiet)
            ]
        };
        let facts = row![
            fact(count.to_string(), words::tasks(self.language, count)),
            fact(
                minutes.to_string(),
                words::minutes(self.language, minutes as usize)
            ),
            fact(format!("{}%", exam.passing), w.needed),
        ]
        .spacing(48);
        // One button, whatever state the cluster is in: it brings about what is missing.
        let hands_on = exam.kind == ExamKind::Tasks;
        let coming = matches!(self.lab_state, LabState::Busy(_)) || self.installing;
        let (note, ready) = match self.lab_state {
            _ if !hands_on => (w.exam_text, true),
            _ if coming => (w.waiting, false),
            LabState::Running => (w.exam_text, true),
            LabState::Stopped => (w.start_off, true),
            LabState::Absent => (w.start_none, true),
            LabState::Missing => (w.start_missing, true),
            _ => (self.lab_words().1, false),
        };
        let begin = (ready && !self.busy).then_some(Message::Begin);
        let button = press_with(c, Look::OnCover, Icon::Start, w.exam_start, begin);
        let mut words = column![
            title,
            facts,
            row![
                button,
                container(text(note).size(14.0).color(quiet)).max_width(520)
            ]
            .spacing(ROOM)
            .align_y(Center),
        ]
        .spacing(WIDE);
        if count < exam.length {
            words = words.push(small(w.exam_short, quiet));
        }
        let cover = self.cover(exam, words, 32.0);
        let below: View<'a> = match self.lab_state {
            LabState::Busy(step) if hands_on => self.lab_steps(step),
            LabState::Missing if hands_on && self.installing => self.installing_card(),
            _ => return cover,
        };
        column![cover, section(c, w.lab, below)]
            .spacing(ROOM)
            .into()
    }

    /// The parts of an exam as one bar, each as wide as its share of the points.
    fn weights<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let hue = self.tone(&exam.id);
        let shade = |i: usize| theme::with_alpha(hue.bar, 1.0 - 0.16 * i.min(5) as f32);
        let mut bar = row![].spacing(3).height(16);
        let mut names = column![].spacing(GAP);
        let mut domains: Vec<_> = exam.domains.iter().collect();
        domains.sort_by_key(|d| std::cmp::Reverse(d.weight));
        for (i, domain) in domains.into_iter().enumerate() {
            let piece = container(space())
                .height(Fill)
                .width(Length::FillPortion(domain.weight as u16))
                .style(theme::field(shade(i), 5.0));
            bar = bar.push(piece);
            names = names.push(
                row![
                    dot(shade(i), 10.0),
                    text(domain.title(self.language)).size(BODY).width(Fill),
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
                strong(clock_face(left), 24.0).font(theme::CODE).color(ink),
                small(w.left, c.soft)
            ]
            .spacing(NEAR)
            .align_y(Center),
            meter(share, c.raised, tone, 5.0),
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
            finish
        ]
        .spacing(WIDE)
        .align_y(Center);
        let bar = container(bar).padding([GAP, 20.0]).style(theme::card(c));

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
        let title = loud(format!("{}. {}", sitting.at + 1, work.reading.title), 21.0);
        let words = column![title, content].spacing(ROOM);
        let words = container(self.soft(c.panel, words)).height(Fill);
        let side = column![words, foot].spacing(ROOM);
        let below: View<'_> = match work.task.kind() {
            Kind::Task => self.beside_terminal(side.into()),
            Kind::Question => {
                let card = container(side)
                    .padding(padding::all(WIDE).right(NEAR))
                    .max_width(820)
                    .style(theme::card(c));
                container(card).center_x(Fill).height(Fill).into()
            }
        };
        column![bar, below]
            .spacing(ROOM)
            .padding(padding::horizontal(ROOM).bottom(ROOM))
            .into()
    }

    /// The number of a task of the exam, with what is known about it.
    fn number<'a>(&'a self, sitting: &'a Sitting, i: usize, work: &'a Work) -> View<'a> {
        let c = self.colors();
        let hands_on = work.task.kind() == Kind::Task;
        let look = if i == sitting.at {
            Look::Primary
        } else if work.picked.is_empty() && !hands_on {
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
        let number = strong((i + 1).to_string(), 14.0)
            .color(ink)
            .wrapping(fragment::Wrapping::None);
        smooth::press(
            c,
            look,
            column![number, dot(mark, 4.0)].width(Fill).align_x(Center),
        )
        .padding([5, 0])
        .width(34)
        .radius(10.0)
        .on_press(Message::Turn(i))
        .into()
    }

    /// While the first tasks are prepared, or all of them are looked at.
    fn exam_wait<'a>(&'a self, sitting: &'a Sitting, words: &'a str) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let wheel = ring(
            None,
            [c.raised, c.hue.bar],
            84.0,
            8.0,
            icon(Icon::Exam, c.accent, 30.0),
        );
        let mut card = column![wheel, strong(words, 20.0)]
            .spacing(20)
            .align_x(Center);
        if sitting.phase == Phase::Preparing {
            card = card.push(
                text(w.exam_preparing_why)
                    .size(BODY)
                    .color(c.soft)
                    .align_x(Center),
            );
        }
        let card = container(card)
            .padding(40)
            .max_width(460)
            .style(theme::card(c));
        container(card).center(Fill).into()
    }

    pub fn finish_question(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let answers = row![
            press(c, Look::Primary, w.exam_finish, Some(Message::Grade)),
            press(c, Look::Plain, w.exam_go_on, Some(Message::Finish(false))),
        ]
        .spacing(NEAR);
        let content = column![strong(w.exam_sure, 20.0), answers].spacing(20);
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
        let shown = share * self.arrived() * 100.0;
        let number = loud(format!("{shown:.0}%"), 40.0).color(sign.ink);
        let gauge = ring(Some(share), [c.raised, sign.bar], 150.0, 14.0, number);
        let mark = self.curriculum.exam(&sitting.exam);
        let mark = mark.map_or(String::new(), |e| format!("{}: {}%", w.needed, e.passing));
        let verdict = column![
            gauge,
            strong(words, 22.0).color(sign.ink),
            small(mark, c.soft)
        ]
        .spacing(GAP)
        .align_x(Center);
        let verdict = container(verdict)
            .padding(WIDE)
            .center_x(if size.width >= 1000.0 { 300 } else { 240 })
            .height(Fill)
            .style(theme::card(c));
        let topics = section(c, w.by_topic, self.domains(&sitting.exam, &score.domains));
        let head = row![verdict, topics].spacing(ROOM);
        let mut tasks = column![].spacing(ROOM);
        for work in &sitting.works {
            tasks = tasks.push(self.exam_task(work));
        }
        let tasks = section(c, w.by_task, tasks);
        page(c, 1000.0, column![head, tasks].spacing(ROOM))
    }

    /// How one task of the exam went.
    fn exam_task<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, bad] = c.signs;
        let share = work.points().share();
        let hands_on = work.task.kind() == Kind::Task;
        let left_out = hands_on && work.ready == Ready::Failed;
        let untouched = if hands_on {
            work.untouched() || work.report.is_none()
        } else {
            work.picked.is_empty()
        };
        let (mark, back, ink) = if share >= 1.0 {
            (Icon::Check, good.wash, good.ink)
        } else if untouched {
            (Icon::Untouched, c.raised, c.soft)
        } else if share > 0.0 {
            (Icon::Begun, warn.wash, warn.ink)
        } else {
            (Icon::Close, bad.wash, bad.ink)
        };
        let mut name = column![strong(&work.reading.title, BODY)].width(Fill);
        if left_out {
            name = name.push(small(w.exam_left_out, c.soft));
        } else if untouched {
            name = name.push(small(w.untouched, c.soft));
        }
        let open = Some(Message::Open(work.task.id.clone()));
        let line = row![
            disc(back, 34.0, icon(mark, ink, 17.0)),
            name,
            press(c, Look::Quiet, w.open, open),
        ]
        .spacing(GAP)
        .align_y(Center);
        let mut entry = column![line].spacing(GAP);
        let under = padding::left(34.0 + GAP);
        if let Some(report) = work.report.as_ref().filter(|r| !r.passed() && !untouched) {
            entry = entry.push(container(self.report(work, report, false)).padding(under));
        }
        if !hands_on && share < 1.0 {
            // What one learns from is the mistake.
            let mut right = column![
                self.prose(&work.reading.question),
                strong(w.right_answer, 14.0).color(good.ink)
            ]
            .spacing(NEAR);
            for i in work.right_answers() {
                right = right.push(self.prose(&work.reading.choices[i]));
            }
            right = right.push(self.prose(&work.reading.explanation));
            entry = entry.push(container(right).padding(under));
        }
        entry.into()
    }

    fn domains<'a>(&'a self, exam: &str, percents: &'a BTreeMap<String, u32>) -> View<'a> {
        let c = self.colors();
        let mut list = column![].spacing(20);
        let known = self.curriculum.exam(exam);
        // What still needs work is seen at once.
        let mark = known.map_or(66, |e| e.passing);
        for domain in known.iter().flat_map(|e| &e.domains) {
            if let Some(percent) = percents.get(&domain.id) {
                let share = *percent as f32 / 100.0 * self.arrived();
                let hue = c.signs[usize::from(*percent < mark)];
                let name = row![
                    text(domain.title(self.language)).size(BODY).width(Fill),
                    strong(format!("{percent}%"), BODY).color(hue.ink)
                ];
                list = list.push(column![name, meter(share, c.raised, hue.bar, 8.0)].spacing(6));
            }
        }
        list.into()
    }
}

/// The size of the words in a card of numbers.
pub const NUMBER: f32 = LARGE + 16.0;
