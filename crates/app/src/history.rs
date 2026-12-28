//! What has been done so far: numbers, exams, and the practice exams one after another.

use std::time::Duration;

use iced::widget::{canvas, column, container, row};
use iced::{Center, Fill, Length};
use kubatlas_exam::clock_face;

use crate::app::{App, Message};
use crate::sitting::NUMBER;
use crate::smooth::{self, Columns, meter};
use crate::theme::{BODY, GAP, LARGE, Look, NEAR, ROOM, TITLE};
use crate::view::{MARGIN, View, loud, page, rule, section, small, strong, tag, text};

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
        let best = best.map_or("0%".into(), |p| format!("{p}%"));
        let taken = progress.exams.len().to_string();
        let numbers = row![
            tile(solved.to_string(), w.tasks_solved),
            tile(taken, w.exams_taken),
            tile(best, w.best),
        ]
        .spacing(ROOM);

        let mut exams = column![];
        let first = self.exams().next().map_or("", |e| e.id.as_str());
        for exam in self.exams() {
            let (all, done) = self.standing(&exam.id);
            let share = done as f32 / all.max(1) as f32;
            let line = row![
                strong(&exam.short, BODY).width(64),
                text(&exam.name)
                    .size(14.0)
                    .color(c.soft)
                    .width(Length::FillPortion(3)),
                container(meter(share, c.line, c.chart.course, 3.0)).width(Length::FillPortion(2)),
                small(format!("{done} / {all}"), c.soft)
                    .width(56)
                    .align_x(iced::alignment::Horizontal::Right),
            ]
            .spacing(ROOM)
            .align_y(Center);
            if exam.id != first {
                exams = exams.push(rule(c));
            }
            exams = exams.push(
                smooth::press(c, Look::Quiet, line)
                    .padding([11, 0])
                    .width(Fill)
                    .on_press(Message::Exam(exam.id.clone())),
            );
        }
        let content = column![
            loud(w.progress, TITLE),
            numbers,
            section(c, w.tasks_solved, exams),
            section(c, w.topics, self.topic_table()),
            section(c, w.history, self.past_exams()),
        ];
        page(c, 860.0, content.spacing(MARGIN))
    }

    /// The topics of the exam that is chosen, with how much of each is done.
    fn topic_table(&self) -> View<'_> {
        let c = self.colors();
        let Some(exam) = self.current_exam() else {
            return column![].into();
        };
        let mut list = column![strong(&exam.short, BODY)].spacing(GAP);
        for domain in &exam.domains {
            let tasks = self.tasks_of(exam, domain);
            let done = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            let share = done as f32 / tasks.len().max(1) as f32;
            list = list.push(
                row![
                    text(domain.title(self.language))
                        .size(BODY)
                        .width(Length::FillPortion(3)),
                    container(meter(share, c.line, c.chart.course, 3.0))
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

    fn past_exams(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let records = &self.progress.exams;
        let Some(last) = records.last() else {
            return text(w.no_history).size(BODY).color(c.soft).into();
        };
        let tone = |passed| if passed { c.signs[0] } else { c.signs[1] };
        let first = records.len().saturating_sub(24);
        let mark = self.curriculum.exam(&last.exam).map_or(66, |e| e.passing);
        let chart = canvas(Columns {
            all: records[first..]
                .iter()
                .map(|r| (r.percent as f32, tone(r.passed).bar))
                .collect(),
            mark: mark as f32,
            line: c.mark,
            back: c.hover,
            t: self.arrived(),
        });
        let mut list = column![
            chart.width(Fill).height(120),
            small(format!("{}: {mark}%", w.needed), c.soft)
        ]
        .spacing(NEAR);
        for record in records.iter().rev().take(30) {
            let hue = tone(record.passed);
            let words = if record.passed { w.passed } else { w.failed };
            let took = clock_face(Duration::from_secs(record.took));
            list = list.push(
                row![
                    strong(record.exam.to_uppercase(), BODY).width(64),
                    strong(format!("{}%", record.percent), LARGE).width(72),
                    container(tag(hue, words)).width(Fill),
                    small(took, c.soft),
                ]
                .spacing(GAP)
                .align_y(Center)
                .height(34),
            );
        }
        list.into()
    }
}
