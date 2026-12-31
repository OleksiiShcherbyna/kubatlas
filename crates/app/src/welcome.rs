//! The first start: a few short pages. Whoever is new to all of it gets a way through the courses.

use iced::widget::{column, container, row, scrollable, space, tooltip};
use iced::{Center, Fill, Length, Size, padding};
use kubatlas_content::{ExamKind, Language};

use crate::app::{App, LabState, Message};
use crate::icon::{Icon, icon};
use crate::smooth;
use crate::theme::{BODY, GAP, LARGE, Look, NEAR, ROOM, TIGHT, WIDE};
use crate::view::{
    MARGIN, View, disc, dot, explained, grip, loud, name_of, narrow, press, press_with, round,
    segments, small, strong, text,
};

impl App {
    /// How many pages there are.
    pub const PAGES: usize = 4;
    /// The courses for somebody who begins from nothing, in this order.
    pub const PATH: [&str; 4] = ["linux", "docker", "kcna", "cka"];

    /// The page after this one. Whoever goes the whole way has no exam to choose.
    fn page_after(&self, at: usize) -> Option<usize> {
        let next = match at {
            1 if self.progress.settings.path => 3,
            _ => at + 1,
        };
        (next < Self::PAGES).then_some(next)
    }

    fn page_before(&self, at: usize) -> Option<usize> {
        match at {
            0 => None,
            3 if self.progress.settings.path => Some(1),
            _ => Some(at - 1),
        }
    }

    /// Chooses between the whole way and one course.
    pub fn set_path(&mut self, whole: bool) {
        self.progress.settings.path = whole;
        if whole && let Some(first) = self.on_path() {
            Self::PATH[first].clone_into(&mut self.exam);
        } else if !whole && self.welcome.is_some() && self.exam == Self::PATH[0] {
            "cka".clone_into(&mut self.exam);
        }
        self.save();
    }

    /// How many lessons of a course were read, of how many.
    pub fn lessons_read(&self, exam: &str) -> (usize, usize) {
        let own = self.lessons.iter().filter(|l| l.domain_in(exam).is_some());
        own.fold((0, 0), |(read, all), l| {
            let here = usize::from(self.progress.read.contains(&l.id));
            (read + here, all + 1)
        })
    }

    /// Whether so much of a course is read that one may go on to the next.
    fn walked(&self, exam: &str) -> bool {
        let (read, all) = self.lessons_read(exam);
        read * 5 >= all * 4
    }

    /// The step of the way that comes next, or nothing when all of it is done.
    pub fn on_path(&self) -> Option<usize> {
        Self::PATH.iter().position(|id| !self.walked(id))
    }

    /// The way in one line, for the first page.
    pub fn path_line(&self) -> Option<View<'_>> {
        if !self.progress.settings.path || !Self::PATH.contains(&self.exam.as_str()) {
            return None;
        }
        let (c, w) = (self.colors(), self.words());
        let next = self.on_path();
        let mut line = row![].spacing(TIGHT).align_y(Center);
        for (i, id) in Self::PATH.iter().enumerate() {
            let exam = self.curriculum.exam(id)?;
            if i > 0 {
                line = line.push(icon(Icon::Forward, c.faint, 14.0));
            }
            let mark: View<'_> = if self.walked(id) {
                icon(Icon::Check, c.good, 15.0)
            } else {
                let tone = if next == Some(i) { c.hue.bar } else { c.mark };
                dot(tone, 8.0)
            };
            let (read, all) = self.lessons_read(id);
            let name = text(exam.label(self.language)).size(crate::theme::LABEL);
            let words = row![mark, name, small(format!("{read} / {all}"), c.soft)]
                .spacing(6)
                .align_y(Center);
            let look = if *id == self.exam {
                Look::Picked
            } else {
                Look::Quiet
            };
            line = line.push(
                smooth::press(c, look, words)
                    .padding([6.0, 10.0])
                    .on_press(Message::ExamFor((*id).to_owned())),
            );
        }
        let away = round(c, Look::Quiet, Icon::Close, Some(Message::Path(false)));
        let line = row![
            small(w.path, c.soft),
            container(line.wrap().vertical_spacing(2)).width(Fill),
            explained(c, away, w.path_away, tooltip::Position::Bottom)
        ];
        let line = line.spacing(GAP).align_y(Center);
        Some(
            container(line)
                .padding(padding::top(ROOM).right(GAP))
                .into(),
        )
    }

    pub fn welcome(&self, at: usize, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let content = match at {
            0 => self.welcome_look(),
            1 => self.welcome_from(),
            2 => self.welcome_exam(size),
            _ => self.welcome_way(),
        };
        let mut dots = row![].spacing(NEAR).align_y(Center);
        for i in 0..Self::PAGES {
            let tone = if i == at { c.hue.bar } else { c.mark };
            dots = dots.push(dot(tone, if i == at { 9.0 } else { 7.0 }));
        }
        let next = self.page_after(at);
        let last = next.is_none();
        let name = if last { w.welcome_go } else { w.welcome_next };
        let mut foot = row![container(dots).width(Fill)]
            .spacing(NEAR)
            .align_y(Center);
        if let Some(before) = self.page_before(at) {
            let back = Some(Message::Welcome(Some(before)));
            foot = foot.push(press(c, Look::Quiet, w.welcome_back, back));
        }
        let next = Message::Welcome(next);
        foot = foot.push(press(c, Look::Primary, name, Some(next)));
        // The courses to choose from need the room more than the picture does.
        let picture = at != 2 || size.height >= 900.0;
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
            .max_width(if at == 2 { 1040 } else { 820 });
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

    /// Where somebody begins: from nothing, or with one exam or course.
    fn welcome_from(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let whole = self.progress.settings.path;
        let ways = [
            (true, w.from_zero, w.from_zero_why),
            (false, w.from_exam, w.from_exam_why),
        ];
        let ways = ways.map(|(is, name, why)| {
            let look = if is == whole {
                Look::Picked
            } else {
                Look::Answer
            };
            let words = column![strong(name, LARGE), text(why).size(BODY).color(c.soft)];
            smooth::press(c, look, words.spacing(TIGHT))
                .padding(ROOM)
                .width(Fill)
                .on_press(Message::Path(is))
                .into()
        });
        column![
            loud(w.welcome_from, crate::theme::TITLE),
            column(ways).spacing(GAP)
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
        if self.progress.settings.path {
            return self.welcome_steps(&[
                (w.path_linux, w.path_linux_why),
                (w.path_docker, w.path_docker_why),
                (w.path_kube, w.path_kube_why),
                (w.path_exam, w.path_exam_why),
            ]);
        }
        let steps = if hands_on && self.taught(&self.exam) {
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
        let note = (hands_on && self.lab_state == LabState::Missing).then(|| {
            row![
                icon(Icon::Hint, c.warn, 18.0),
                small(self.missing().start, c.soft)
            ]
            .spacing(NEAR)
        });
        column![self.welcome_steps(&steps)]
            .push(note)
            .spacing(WIDE)
            .into()
    }

    /// Numbered steps under the heading of the last page.
    fn welcome_steps(&self, steps: &[(&'static str, &'static str)]) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![].spacing(WIDE);
        for (i, (name, why)) in steps.iter().enumerate() {
            let number = strong((i + 1).to_string(), BODY).color(c.on_accent);
            let words = column![
                strong(*name, crate::theme::LARGE),
                text(*why).size(BODY).color(c.soft)
            ];
            list = list.push(
                row![
                    disc(c.hue.fill, 28.0, number),
                    words.spacing(TIGHT).width(Fill)
                ]
                .spacing(ROOM),
            );
        }
        column![loud(w.welcome_way, crate::theme::TITLE), list]
            .spacing(WIDE)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_way_leads_from_linux_to_the_exam() {
        let mut app = crate::pictures::fresh();
        assert_eq!(app.page_after(1), Some(2));
        assert!(app.path_line().is_none());
        drop(app.update(Message::Path(true)));
        assert_eq!(app.exam, "linux");
        // There is no exam to choose on it.
        assert_eq!((app.page_after(1), app.page_before(3)), (Some(3), Some(1)));
        assert!(app.path_line().is_some());
        let linux = app.lessons.iter().filter(|l| l.exam == "linux");
        let linux: Vec<_> = linux.map(|l| l.id.clone()).collect();
        app.progress.read.extend(linux);
        assert_eq!(app.on_path(), Some(1));
        for exam in App::PATH {
            assert!(app.taught(exam), "{exam}");
        }
        drop(app.update(Message::Path(false)));
        assert!(app.path_line().is_none());
    }
}
