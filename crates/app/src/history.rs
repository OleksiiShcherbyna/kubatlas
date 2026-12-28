//! What has been done so far: numbers, exams, and the practice exams one after another.

use std::time::Duration;

use iced::widget::{canvas, column, container, row};
use iced::{Center, Fill, Length};
use kubatlas_exam::clock_face;

use crate::app::{App, Message};
use crate::icon::{Icon, icon};
use crate::sitting::NUMBER;
use crate::smooth::{self, Columns, meter};
use crate::theme::{self, BODY, GAP, Hue, LARGE, Look, NEAR, ROOM, TITLE};
use crate::view::{View, disc, loud, page, ring, section, small, strong, tag, text};

impl App {
    pub fn history(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let progress = &self.progress;
        let tile = |which: Icon, hue: Hue, number: String, name| {
            let words = column![loud(number, NUMBER), small(name, c.soft)];
            let line = row![disc(hue.wash, 52.0, icon(which, hue.ink, 24.0)), words];
            container(line.spacing(ROOM).align_y(Center))
                .padding(20)
                .width(Length::FillPortion(1))
                .style(theme::card(c))
        };
        let solved = progress.tasks.values().filter(|t| t.best >= 100).count();
        let best = progress.exams.iter().map(|e| e.percent).max();
        let best = best.map_or("0%".into(), |p| format!("{p}%"));
        let taken = progress.exams.len().to_string();
        let numbers = row![
            tile(Icon::Check, c.signs[0], solved.to_string(), w.tasks_solved),
            tile(Icon::Exam, c.hue, taken, w.exams_taken),
            tile(Icon::Progress, c.signs[1], best, w.best),
        ]
        .spacing(ROOM);

        let mut exams = row![].spacing(NEAR);
        for exam in &self.curriculum.exams {
            let (all, done) = self.standing(&exam.id);
            let hue = self.tone(&exam.id);
            let share = done as f32 / all.max(1) as f32;
            let percent = strong(format!("{:.0}%", share * 100.0), 17.0);
            let card = column![
                ring(Some(share), [c.raised, hue.bar], 88.0, 9.0, percent),
                strong(&exam.short, LARGE).color(hue.ink),
                small(format!("{done} / {all}"), c.soft),
            ]
            .spacing(NEAR)
            .align_x(Center)
            .width(Fill);
            exams = exams.push(
                smooth::press(c, Look::Quiet, card)
                    .padding([ROOM, NEAR])
                    .radius(ROOM)
                    .width(Length::FillPortion(1))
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
        page(c, 1000.0, content.spacing(ROOM))
    }

    /// The topics of the exam that is chosen, with how much of each is done.
    fn topic_table(&self) -> View<'_> {
        let c = self.colors();
        let Some(exam) = self.current_exam() else {
            return column![].into();
        };
        let hue = self.tone(&exam.id);
        let mut list = column![tag(hue, &exam.short)].spacing(GAP);
        for domain in &exam.domains {
            let tasks = self.tasks_of(exam, domain);
            let done = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            let share = done as f32 / tasks.len().max(1) as f32;
            list = list.push(
                row![
                    text(domain.title(self.language))
                        .size(BODY)
                        .width(Length::FillPortion(3)),
                    container(meter(share, c.raised, hue.bar, 8.0)).width(Length::FillPortion(2)),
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
            back: c.raised,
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
