//! The first start: three short pages.

use iced::widget::{column, container, row, scrollable, space};
use iced::{Center, Fill, Length, Size};
use kubatlas_content::{ExamKind, Language};

use crate::app::{App, LabState, Message};
use crate::icon::{Icon, icon};
use crate::smooth;
use crate::theme::{BODY, GAP, LARGE, Look, NEAR, ROOM, TIGHT, WIDE};
use crate::view::{
    MARGIN, View, disc, dot, grip, loud, name_of, narrow, press, press_with, segments, small,
    strong, text,
};

impl App {
    /// How many pages there are.
    pub const PAGES: usize = 3;

    pub fn welcome(&self, at: usize, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let content = match at {
            0 => self.welcome_look(),
            1 => self.welcome_exam(size),
            _ => self.welcome_way(),
        };
        let mut dots = row![].spacing(NEAR).align_y(Center);
        for i in 0..Self::PAGES {
            let tone = if i == at { c.hue.bar } else { c.mark };
            dots = dots.push(dot(tone, if i == at { 9.0 } else { 7.0 }));
        }
        let last = at + 1 == Self::PAGES;
        let name = if last { w.welcome_go } else { w.welcome_next };
        let mut foot = row![container(dots).width(Fill)]
            .spacing(NEAR)
            .align_y(Center);
        if at > 0 {
            let back = Some(Message::Welcome(Some(at - 1)));
            foot = foot.push(press(c, Look::Quiet, w.welcome_back, back));
        }
        let next = Message::Welcome((!last).then_some(at + 1));
        foot = foot.push(press(c, Look::Primary, name, Some(next)));
        // The courses to choose from need the room more than the picture does.
        let picture = at != 1 || size.height >= 900.0;
        let map = self.current_exam().filter(|_| picture).map(|e| {
            let low = size.height < 700.0;
            container(self.outline(e)).height(if low { 130 } else { 190 })
        });
        let whole = column![]
            .push(map)
            .push(self.soft(c.ground, content))
            .push(foot)
            .spacing(MARGIN)
            .width(Fill)
            .max_width(if at == 1 { 1040 } else { 820 });
        let page = container(whole).center(Fill).padding([0.0, MARGIN]);
        column![grip(space().width(Fill).height(30)), page].into()
    }

    /// Whether a course has lessons to read.
    fn taught(&self, exam: &str) -> bool {
        self.lessons.iter().any(|l| l.domain_in(exam).is_some())
    }

    fn welcome_look(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let here = Language::ALL.iter().position(|l| *l == self.language);
        let languages = Language::ALL.map(|l| (name_of(l), Message::Language(l)));
        let looks = [
            (w.night, Message::Theme(true)),
            (w.day, Message::Theme(false)),
        ];
        column![
            loud(w.welcome, crate::theme::HUGE),
            text(w.welcome_why).size(BODY).color(c.soft),
            row![
                segments(c, here, languages),
                segments(c, Some(usize::from(!self.dark)), looks)
            ]
            .spacing(ROOM),
        ]
        .spacing(ROOM)
        .into()
    }

    fn welcome_exam(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![].spacing(NEAR);
        let all: Vec<_> = self.curriculum.exams.iter().collect();
        let across = if size.width < 700.0 { 2 } else { 4 };
        for part in all.chunks(across) {
            let mut line = row![].spacing(NEAR);
            for exam in part {
                let look = if exam.id == self.exam {
                    Look::Picked
                } else {
                    Look::Answer
                };
                let how = match exam.kind {
                    _ if exam.own && self.taught(&exam.id) => w.by_lessons,
                    _ if exam.own => w.by_doing,
                    ExamKind::Tasks => w.by_hand,
                    ExamKind::Questions => w.by_questions,
                };
                let words = column![strong(exam.label(self.language), LARGE), small(how, c.soft)]
                    .spacing(TIGHT);
                line = line.push(
                    smooth::press(c, look, words)
                        .padding([NEAR, ROOM])
                        .width(Length::FillPortion(1))
                        .on_press(Message::ExamFor(exam.id.clone())),
                );
            }
            for _ in part.len()..across {
                line = line.push(space().width(Length::FillPortion(1)));
            }
            list = list.push(line);
        }
        // What is around the list: the heading, the day, the buttons and the picture.
        let around = if size.height >= 900.0 { 520.0 } else { 268.0 };
        let list = scrollable(list)
            .direction(narrow())
            .style(crate::theme::scroll(c));
        let list = container(list).max_height((size.height - around).max(160.0));
        let day = self.progress.settings.days.get(&self.exam);
        let day = day.map_or(w.pick_day.to_owned(), |d| {
            let days = d.saturating_sub(self.now / (24 * 60 * 60));
            crate::words::days_left(self.language, days as usize)
        });
        let ask = Some(Message::Calendar(true));
        let day = row![
            press_with(c, Look::Plain, Icon::Calendar, day, ask),
            small(w.day_later, c.soft)
        ];
        let own = self.current_exam().is_some_and(|e| e.own);
        column![loud(w.welcome_exam, crate::theme::TITLE), list]
            .push((!own).then(|| day.spacing(GAP).align_y(Center)))
            .spacing(ROOM)
            .into()
    }

    fn welcome_way(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        // A course of our own begins with lessons, and has work for the hands too.
        let own = self.current_exam().is_some_and(|e| e.own);
        let tasks = |e: &kubatlas_content::Exam| e.kind == ExamKind::Tasks;
        let hands_on = own || self.current_exam().is_some_and(tasks);
        let steps = if own && self.taught(&self.exam) {
            [
                (w.lessons, w.way_lesson),
                (w.hands_on, w.way_own),
                (w.step_check, w.way_check),
            ]
        } else if hands_on {
            [
                (w.step_start, w.way_prepare),
                (w.step_solve, w.way_solve),
                (w.step_check, w.way_check),
            ]
        } else {
            [
                (w.way_read, w.way_read_why),
                (w.way_answer, w.way_answer_why),
                (w.repeat, w.repeat_why),
            ]
        };
        let mut list = column![].spacing(WIDE);
        for (i, (name, why)) in steps.into_iter().enumerate() {
            let number = strong((i + 1).to_string(), BODY).color(c.on_accent);
            let words = column![
                strong(name, crate::theme::LARGE),
                text(why).size(BODY).color(c.soft)
            ];
            list = list.push(
                row![
                    disc(c.hue.fill, 28.0, number),
                    words.spacing(TIGHT).width(Fill)
                ]
                .spacing(ROOM),
            );
        }
        let note = (hands_on && self.lab_state == LabState::Missing).then(|| {
            row![
                icon(Icon::Hint, c.warn, 18.0),
                small(self.missing().start, c.soft)
            ]
            .spacing(NEAR)
        });
        column![loud(w.welcome_way, crate::theme::TITLE), list]
            .push(note)
            .spacing(WIDE)
            .into()
    }
}
