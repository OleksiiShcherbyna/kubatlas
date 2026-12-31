//! The lesson that is open: its tree and its words, and the list of all lessons.

use iced::widget::{column, container, markdown, row, scrollable};
use iced::{Center, Fill, Task, padding};
use kubatlas_content::Lesson;
use kubatlas_content::picture::Row;

use crate::app::{App, Message};
use crate::board::{self, Board};
use crate::code::{self, Kind};
use crate::icon::{Icon, icon};
use crate::page;
use crate::sketch::sketch;
use crate::smooth;
use crate::theme::{self, BODY, CODE, GAP, LARGE, Look, NEAR, ROOM, SMALL, TITLE, WIDE};
use crate::view::{
    MARGIN, View, apart, code_line, loud, pick, press_with, prose, scrolling, small, strong, text,
};

const MORE: [&str; 3] = [
    "Every lesson is in the program, with a real cluster beside it.",
    "Усі уроки є в програмі, а поруч справжній кластер.",
    "Все уроки есть в программе, а рядом настоящий кластер.",
];

#[derive(Debug, Clone)]
pub enum Event {
    Open(usize),
    /// On to the next one.
    Read,
    Board(board::Event),
}

#[derive(Debug)]
pub struct Open {
    /// Its place among all lessons.
    pub which: usize,
    parts: Vec<Part>,
    board: Option<Board>,
}

#[derive(Debug)]
struct Part {
    reading: Vec<markdown::Item>,
    code: Vec<Vec<(Kind, String)>>,
    prints: String,
    picture: Vec<Row>,
}

impl Open {
    pub fn board(&self) -> Option<&Board> {
        self.board.as_ref()
    }

    pub fn board_mut(&mut self) -> Option<&mut Board> {
        self.board.as_mut()
    }
}

impl App {
    pub fn lessons_here(&self) -> impl Iterator<Item = (usize, &Lesson)> {
        let here = self.lesson.as_ref().and_then(|o| self.lessons.get(o.which));
        let course = here.map(|l| l.exam.as_str());
        let all = self.lessons.iter().enumerate();
        all.filter(move |(_, l)| Some(l.exam.as_str()) == course)
    }

    pub fn show_lesson(&mut self, which: usize) {
        let Some(lesson) = self.lessons.get(which) else {
            return;
        };
        let language = self.language;
        let part = |part: &kubatlas_content::lesson::Part| {
            let mut lines = if part.code.is_empty() {
                Vec::new()
            } else {
                code::file(&part.file, &part.code)
            };
            if part.prints.is_some() {
                lines.extend(code::block(part.command()));
            }
            Part {
                reading: markdown::parse(&apart(part.words(language))).collect(),
                code: lines,
                prints: part.prints.as_deref().unwrap_or("").trim_end().to_owned(),
                picture: part
                    .picture
                    .as_ref()
                    .map_or(Vec::new(), |p| p.rows(language)),
            }
        };
        let parts = lesson.pieces().map(part).collect();
        // The tree stays as it is when only the language changes.
        let before = self.lesson.take().filter(|o| o.which == which);
        let before_is_new = before.is_none();
        let board = match before.and_then(|o| o.board) {
            Some(mut board) => {
                board.read(language);
                Some(board)
            }
            None => {
                let new = lesson.tree.as_ref();
                let mut new = new.and_then(|t| Board::new(t, language));
                if let (Some(board), Some(step)) = (&mut new, self.kept.steps.get(&lesson.id)) {
                    board.go_on(*step, language);
                }
                new
            }
        };
        if before_is_new {
            self.began = page::now();
            self.took = None;
        }
        self.lesson = Some(Open {
            which,
            parts,
            board,
        });
    }

    pub fn read_lesson(&mut self) {
        if let Some(which) = self.lesson.as_ref().map(|o| o.which) {
            self.show_lesson(which);
        }
    }

    pub fn update_book(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Board(board::Event::Share) => {
                let copied = self.result().is_some_and(|r| page::copy(&r));
                if let Some(board) = self.lesson.as_mut().and_then(Open::board_mut) {
                    board.copied = copied;
                }
            }
            Event::Board(event) => {
                let language = self.language;
                let board = self.lesson.as_mut().and_then(|o| o.board.as_mut());
                let task = board.map_or_else(Task::none, |b| b.update(event, language));
                self.tell();
                return task;
            }
            Event::Open(which) => {
                // Chosen in the list once more it begins from the beginning.
                if self.lesson.as_ref().is_some_and(|o| o.which == which) {
                    self.lesson = None;
                    if let Some(lesson) = self.lessons.get(which) {
                        self.kept.steps.remove(&lesson.id);
                    }
                }
                self.show_lesson(which);
                self.tell();
            }
            // After the last one of a course the next course begins, and after all the first.
            Event::Read => {
                let here = self.lesson.as_ref().map_or(0, |o| o.which);
                self.show_lesson((here + 1) % self.lessons.len().max(1));
                self.tell();
            }
        }
        Task::none()
    }

    /// All lessons of the course.
    pub fn lesson_list(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let here = self.lesson.as_ref().map(|o| o.which);
        let mut names = column![].spacing(1);
        for (nth, (i, lesson)) in self.lessons_here().enumerate() {
            let look = if here == Some(i) {
                Look::Here
            } else {
                Look::Quiet
            };
            let line = row![
                small((nth + 1).to_string(), c.soft).width(24),
                text(lesson.title(self.language)).size(SMALL).width(Fill)
            ]
            .push(
                self.kept
                    .done
                    .contains(&lesson.id)
                    .then(|| icon(Icon::Check, c.good, 15.0)),
            )
            .spacing(NEAR)
            .align_y(Center);
            names = names.push(
                smooth::press(c, look, line)
                    .padding([6.0, GAP])
                    .width(Fill)
                    .on_press(Message::Lesson(Event::Open(i))),
            );
        }
        let done = self
            .lessons_here()
            .filter(|(_, l)| self.kept.done.contains(&l.id));
        let count = format!("{} / {}", done.count(), self.lessons_here().count());
        let head = row![strong(w.lessons, LARGE).width(Fill), small(count, c.soft)];
        let head = container(head.align_y(Center)).padding(padding::horizontal(GAP));
        let more =
            container(small(pick(self.language, MORE), c.soft)).padding(padding::horizontal(GAP));
        column![head, more, scrolling(c, names)]
            .spacing(NEAR)
            .into()
    }

    /// The words of the lesson, with the examples.
    pub fn lesson_page<'a>(&'a self, open: &'a Open) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let lesson = self.lessons.get(open.which);
        let id = lesson.map_or("", |l| l.id.as_str());
        let title = lesson.map(|l| loud(l.title(self.language), TITLE));
        let mut content = column![].push(title).spacing(WIDE);
        for (nth, part) in open.parts.iter().enumerate() {
            let mut one = column![prose(c, &part.reading)].spacing(GAP);
            if !part.picture.is_empty() {
                let key = (open.which * 100 + nth) as u64;
                one = one.push(sketch(c, key, id, part.picture.clone()));
            }
            if !part.code.is_empty() {
                let mut lines = column(part.code.iter().map(|l| code_line(c, l)));
                if !part.prints.is_empty() {
                    let said = text(&part.prints).font(CODE).size(BODY - 1.0).color(c.soft);
                    lines = lines.push(container(said).padding(padding::top(NEAR)));
                }
                let field = container(lines).padding([GAP, ROOM]).width(Fill);
                one = one.push(field.style(theme::field(c.code.back, theme::RADIUS)));
            }
            content = content.push(one);
        }
        let done = Some(Message::Lesson(Event::Read));
        content = content.push(press_with(
            c,
            Look::Primary,
            Icon::Check,
            w.tree_level_next,
            done,
        ));
        let column = container(content).width(Fill).max_width(780);
        let middle = container(column)
            .padding(padding::horizontal(MARGIN).top(WIDE).bottom(MARGIN))
            .center_x(Fill)
            .align_y(Center);
        scrollable(middle)
            .style(theme::scroll(c))
            .width(Fill)
            .height(Fill)
            .into()
    }
}
