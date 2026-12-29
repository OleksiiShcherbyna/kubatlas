//! What has been done so far: numbers, exams, and the practice exams one after another.

use std::time::Duration;

use iced::widget::{canvas, column, container, row, space};
use iced::{Center, Fill, Length};
use kubatlas_exam::clock_face;

use crate::app::{App, Message};
use crate::sitting::NUMBER;
use crate::smooth::{self, Columns, meter};
use crate::theme::{BODY, GAP, LARGE, Look, NEAR, ROOM, TITLE};
use crate::view::{MARGIN, View, loud, page, section, small, strong, tag, text};
use kubatlas_content::Land;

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

        // Every exam with its chart, three in a row.
        let mut exams = column![].spacing(ROOM);
        let all: Vec<_> = self.exams().collect();
        for part in all.chunks(3) {
            let mut line = row![].spacing(ROOM);
            for exam in part {
                let (all, done) = self.standing(&exam.id);
                let name = row![
                    strong(&exam.short, BODY).width(Fill),
                    small(format!("{done} / {all}"), c.soft),
                ]
                .align_y(Center);
                let chart = container(self.chart(exam, 0.0)).height(128);
                line = line.push(
                    smooth::press(c, Look::Quiet, column![chart, name].spacing(NEAR))
                        .padding(NEAR)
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
            section(
                c,
                if self.land() == Land::Sea {
                    w.logbook
                } else {
                    w.journal
                },
                self.logbook()
            ),
            numbers,
            section(c, w.tasks_solved, exams),
            section(c, w.topics, self.topic_table()),
            section(c, w.history, self.past_exams()),
        ];
        page(c, 960.0, content.spacing(MARGIN))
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
