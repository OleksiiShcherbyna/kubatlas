//! What has been done so far: numbers, exams, and the practice exams one after another.

use std::time::Duration;

use iced::widget::{canvas, column, container, row, space};
use iced::{Center, Fill, Length};
use kubatlas_exam::clock_face;

use crate::app::{App, Message};
use crate::date;
use crate::sitting::NUMBER;
use crate::smooth::{self, Columns, meter};
use crate::theme::{BODY, GAP, LARGE, Look, NEAR, ROOM, TIGHT, TITLE, WIDE, mix};
use crate::view::{MARGIN, View, bullet, loud, page, section, small, strong, tabs, tag, text};
use kubatlas_store::ExamRecord;

impl App {
    pub fn history(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let progress = &self.progress;
        let tile = |number: String, name| {
            let words = column![loud(number, NUMBER), small(name, c.soft)];
            container(words).width(Length::FillPortion(1))
        };
        let solved = progress.tasks.values().filter(|t| t.best >= 100).count();
        let best = progress.exams.iter().map(|e| e.percent).max();
        let best = best.unwrap_or(0);
        let up = |number: usize| (number as f32 * self.counted()).round();
        let taken = progress.exams.len();
        let numbers = row![
            tile(up(solved).to_string(), w.tasks_solved),
            tile(up(taken).to_string(), w.exams_taken),
            tile(format!("{}%", up(best as usize)), w.best),
        ]
        .spacing(ROOM);

        // Every exam with its lines, three in a row.
        let mut exams = column![].spacing(ROOM);
        let all: Vec<_> = self.exams().collect();
        for part in all.chunks(3) {
            let mut line = row![].spacing(ROOM);
            for exam in part {
                let (all, done) = self.standing(&exam.id);
                let name = row![
                    strong(exam.label(self.language), BODY).width(Fill),
                    small(format!("{done} / {all}"), c.soft),
                ]
                .align_y(Center);
                line = line.push(
                    smooth::press(
                        c,
                        Look::Plain,
                        column![name, self.stripes(exam)].spacing(NEAR),
                    )
                    .padding(GAP)
                    .width(Length::FillPortion(1))
                    .on_press(Message::Exam(exam.id.clone())),
                );
            }
            for _ in part.len()..3 {
                line = line.push(space().width(Length::FillPortion(1)));
            }
            exams = exams.push(line);
        }
        let content = column![
            loud(w.progress, TITLE),
            section(c, w.journal, self.logbook()),
            numbers,
            section(c, w.history, self.past_exams()),
            section(c, w.tasks_solved, exams),
            section(c, w.topics, self.topic_table()),
            section(c, w.carry, self.share_line()),
        ];
        page(c, 960.0, content.spacing(MARGIN))
    }

    /// The topics of the exam that is chosen, with how much of each is done.
    fn topic_table(&self) -> View<'_> {
        let c = self.colors();
        let Some(exam) = self.current_exam() else {
            return column![].into();
        };
        let mut list = column![strong(exam.label(self.language), BODY)].spacing(GAP);
        for (i, domain) in exam.domains.iter().enumerate() {
            let tasks = self.tasks_of(exam, domain);
            let done = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            let share = done as f32 / tasks.len().max(1) as f32;
            list = list.push(
                row![
                    bullet(c, i, 22.0),
                    text(domain.title(self.language))
                        .size(BODY)
                        .width(Length::FillPortion(3)),
                    container(meter(
                        share,
                        mix(c.track(i), c.ground, 0.78),
                        c.track(i),
                        4.0
                    ))
                    .width(Length::FillPortion(2)),
                    small(format!("{done} / {}", tasks.len()), c.soft)
                        .width(56)
                        .align_x(iced::alignment::Horizontal::Right),
                ]
                .spacing(ROOM)
                .align_y(Center),
            );
        }
        list.into()
    }

    /// The practice exams, one kind at a time: how they went one after another, and where the
    /// time went.
    fn past_exams(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let all = &self.progress.exams;
        let Some(last) = all.last() else {
            return text(w.no_history).size(BODY).color(c.soft).into();
        };
        let taken = |id: &str| all.iter().any(|r| r.exam == id);
        // The chosen exam, or else the last one that was taken.
        let shown = if taken(&self.exam) {
            &self.exam
        } else {
            &last.exam
        };
        let kinds = self.curriculum.exams.iter();
        let kinds: Vec<_> = kinds.filter(|e| taken(&e.id)).collect();
        let records: Vec<&ExamRecord> = all.iter().filter(|r| r.exam == *shown).collect();
        let tone = |passed| if passed { c.signs[0] } else { c.signs[1] };
        let first = records.len().saturating_sub(24);
        let mark = self.curriculum.exam(shown).map_or(66, |e| e.passing);
        let chart = canvas(Columns {
            all: records[first..]
                .iter()
                .map(|r| (r.percent as f32, tone(r.passed).fill))
                .collect(),
            mark: mark as f32,
            line: c.mark,
            back: c.hover,
            t: self.arrived(),
        });
        let mut list = column![].spacing(NEAR);
        for (i, record) in records.iter().enumerate().rev().take(30) {
            let hue = tone(record.passed);
            let words = if record.passed { w.passed } else { w.failed };
            let took = clock_face(Duration::from_secs(record.took));
            let (_, month, day) = date::date_of(date::today(record.finished) as i64);
            // Against the one before.
            let before = i.checked_sub(1).map(|i| records[i].percent);
            let change = before.map(|b| i64::from(record.percent) - i64::from(b));
            let change = change.filter(|by| *by != 0);
            let better = change.is_some_and(|by| by > 0);
            let change = change.map_or(String::new(), |by| format!("{by:+}"));
            list = list.push(
                row![
                    small(format!("{day:02}.{month:02}"), c.soft).width(52),
                    strong(format!("{}%", record.percent), LARGE).width(64),
                    small(change, if better { c.signs[0].ink } else { c.soft }).width(40),
                    container(tag(hue, words)).width(Fill),
                    small(took, c.soft),
                ]
                .spacing(GAP)
                .align_y(Center)
                .height(34),
            );
        }
        let names = kinds.iter().map(|e| {
            let go = Message::ExamFor(e.id.clone());
            (e.label(self.language), go)
        });
        let here = kinds.iter().position(|e| e.id == *shown);
        let head = (kinds.len() > 1).then(|| tabs(c, here, names));
        let chart = column![
            chart.width(Fill).height(120),
            small(format!("{}: {mark}%", w.needed), c.soft)
        ]
        .spacing(NEAR);
        column![]
            .push(head)
            .push(chart)
            .push(self.time_by_topic(shown, &records))
            .push(list)
            .spacing(WIDE)
            .into()
    }

    /// Of the last few exams: what each topic took against what it was given.
    fn time_by_topic<'a>(&'a self, exam: &str, records: &[&'a ExamRecord]) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        let exam = self.curriculum.exam(exam)?;
        let last = &records[records.len().saturating_sub(LAST)..];
        let mut list = column![
            strong(w.time_by_topic, BODY),
            small(w.time_by_topic_why, c.soft)
        ]
        .spacing(TIGHT);
        let mut any = false;
        for domain in &exam.domains {
            let times = last.iter().filter_map(|r| r.times.get(&domain.id));
            let [spent, given] =
                times.fold([0, 0], |[a, b], [spent, given]| [a + spent, b + given]);
            if given == 0 {
                continue;
            }
            any = true;
            let share = spent as f32 / given as f32;
            let sign = c.signs[usize::from(spent > given)];
            // The end of the bar is one and a half times what was planned.
            let bar = meter((share / 1.5).min(1.0), c.line, sign.bar, 3.0);
            let numbers = [spent, given].map(|s| s.div_ceil(60));
            let numbers = format!("{} / {} {}", numbers[0], numbers[1], w.minutes);
            list = list.push(
                row![
                    text(domain.title(self.language))
                        .size(BODY)
                        .width(Length::FillPortion(3)),
                    container(bar).width(Length::FillPortion(2)),
                    small(numbers, if spent > given { sign.ink } else { c.soft })
                        .width(110)
                        .align_x(iced::alignment::Horizontal::Right),
                ]
                .height(30)
                .spacing(ROOM)
                .align_y(Center),
            );
        }
        any.then(|| list.into())
    }
}

/// So many exams say where the time goes now, and not where it went long ago.
const LAST: usize = 5;
