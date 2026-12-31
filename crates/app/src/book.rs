//! Lessons to read: the words, the code they are about, and what it prints. They have a page of
//! their own, and stand beside a task that needs them.

use std::collections::BTreeSet;

use iced::widget::{column, container, markdown, row, scrollable, space, tooltip};
use iced::{Center, Fill, Size, Task, padding};
use kubatlas_content::{Kind, Lesson, Task as Exercise};

use crate::app::{App, LIST, Message, Page, Stage, Tab, Work, to_the_top};
use crate::board::{self, Board};
use crate::code::{self, Kind as Ink};
use crate::daily;
use crate::icon::{Icon, icon};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE};
use crate::view::{
    MARGIN, View, code_line, explained, link, loud, press, press_with, round, rule, scrolling,
    small, strong, text,
};

/// The same lessons in a browser, for those who get a result sent.
const PLAY: &str = "https://pitchfork-us.github.io/kubatlas/play/";

type Lines = Vec<Vec<(Ink, String)>>;

/// The lesson that is open, taken apart once and not at every frame.
#[derive(Debug)]
pub struct Open {
    /// Its place among all lessons.
    pub which: usize,
    parts: Vec<Part>,
    /// The answers that were asked for, by their place among the parts.
    shown: BTreeSet<usize>,
    /// The living tree, if the lesson has one.
    board: Option<Board>,
    /// When it was opened, and how many seconds it took to mend. Only the breakage of the day asks.
    began: u64,
    took: Option<u32>,
}

#[derive(Debug)]
struct Part {
    reading: Vec<markdown::Item>,
    code: Lines,
    command: Lines,
    prints: String,
    script: Option<String>,
    picture: Vec<kubatlas_content::picture::Row>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Open(usize),
    /// It was read; the next one follows, or the task it was opened for.
    Read,
    /// The answer to one of the small things at the end is shown or hidden.
    Answer(usize),
    /// Something in the living tree.
    Board(board::Event),
}

impl App {
    /// The lessons of the course that is chosen, or the last breakages while one of them is open.
    pub fn lessons_here(&self) -> impl Iterator<Item = (usize, &Lesson)> {
        let course = if self.on_alarm() {
            daily::COURSE
        } else {
            &self.exam
        };
        self.lessons_of(course)
    }

    fn lessons_of(&self, course: &str) -> impl Iterator<Item = (usize, &Lesson)> {
        let all = self.lessons.iter().enumerate();
        all.filter(move |(_, l)| l.domain_in(course).is_some())
    }

    /// Whether the open lesson is a breakage of the day.
    fn on_alarm(&self) -> bool {
        let here = self.lesson.as_ref().and_then(|o| self.lessons.get(o.which));
        here.is_some_and(|l| l.exam == daily::COURSE)
    }

    /// Opens the breakage of today. Whoever leaves the window open over night gets the new one.
    pub fn open_alarm(&mut self) -> Task<Message> {
        let today = daily::lessons(crate::date::today(crate::app::seconds()) as usize);
        let first = self.lessons.iter().find(|l| l.exam == daily::COURSE);
        if first.map(|l| &l.id) != today.first().map(|l| &l.id) {
            self.lessons.retain(|l| l.exam != daily::COURSE);
            self.lessons.extend(today);
        }
        let place = self.lessons.iter().position(|l| l.exam == daily::COURSE);
        place.map_or_else(Task::none, |i| self.update_book(Event::Open(i)))
    }

    /// Whether that of today is mended.
    pub fn alarm_done(&self) -> bool {
        let today = daily::lessons(crate::date::today(self.now) as usize);
        today.first().is_some_and(|l| self.was_read(l))
    }

    /// What is written down when a breakage is mended.
    fn mended(&mut self) {
        if !self.on_alarm() {
            return;
        }
        let now = crate::app::seconds();
        let Some(open) = &mut self.lesson else { return };
        let Some(board) = open.board.as_mut().filter(|b| b.won) else {
            return;
        };
        if open.took.is_none() {
            open.took = Some(now.saturating_sub(open.began) as u32);
            if let Some(lesson) = self.lessons.get(open.which) {
                self.progress.read.insert(lesson.id.clone());
                self.progress.seen_on(crate::date::here(now));
            }
        }
        let (took, done) = (open.took, &self.progress.read);
        board.score = daily::score(self.language, board, took, &self.lessons, done);
        self.save();
    }

    /// The result for others, with the address of the same breakage in a browser.
    fn alarm_result(&self) -> Option<String> {
        let open = self.lesson.as_ref()?;
        let day = daily::number_of(self.lessons.get(open.which)?)?;
        let language = self.language;
        let link = format!("{PLAY}#{}/daily-{day}", language.code());
        Some(daily::result(language, day, open.board.as_ref()?, &link))
    }

    /// The lessons that show what a task asks for.
    pub fn lessons_for(&self, task: &Exercise) -> impl Iterator<Item = (usize, &Lesson)> {
        let all = self.lessons.iter().enumerate();
        all.filter(|(_, l)| l.prepares(task))
    }

    fn was_read(&self, lesson: &Lesson) -> bool {
        self.progress.read.contains(&lesson.id)
    }

    /// The page is opened: with the first lesson that was not read yet, or with the one before.
    pub fn open_book(&mut self) {
        let here = self.lesson.as_ref().map(|o| o.which);
        if self.lessons_of(&self.exam).any(|(i, _)| Some(i) == here) {
            return;
        }
        let new = self.lessons_of(&self.exam).find(|(_, l)| !self.was_read(l));
        let first = new.or_else(|| self.lessons_of(&self.exam).next());
        if let Some(first) = first.map(|(i, _)| i) {
            self.show_lesson(first);
        }
    }

    /// Lays the lesson beside the task that was opened.
    pub fn lesson_for_work(&mut self) {
        let which = self.work.as_ref().and_then(|work| {
            let mut fit = self.lessons_for(&work.task);
            let new = fit.find(|(_, l)| !self.was_read(l));
            let first = new.or_else(|| self.lessons_for(&work.task).next());
            first.map(|(i, _)| i)
        });
        if let Some(which) = which {
            self.show_lesson(which);
        }
    }

    fn show_lesson(&mut self, which: usize) {
        let Some(lesson) = self.lessons.get(which) else {
            return;
        };
        let language = self.language;
        let part = |(at, part): (usize, &kubatlas_content::lesson::Part)| Part {
            reading: markdown::parse(&crate::view::apart(part.words(language))).collect(),
            code: if part.code.is_empty() {
                Vec::new()
            } else {
                code::file(&part.file, &part.code)
            },
            command: code::block(part.command()),
            prints: part.prints.as_deref().unwrap_or("").trim_end().to_owned(),
            script: part.prints.is_some().then(|| lesson.script(at)),
            picture: part
                .picture
                .as_ref()
                .map_or(Vec::new(), |p| p.rows(language)),
        };
        let parts = lesson.pieces().enumerate().map(part).collect();
        let before = self.lesson.take().filter(|o| o.which == which);
        let (began, took) = before
            .as_ref()
            .map_or((crate::app::seconds(), None), |o| (o.began, o.took));
        let (shown, board) = before.map(|o| (o.shown, o.board)).unwrap_or_default();
        // The tree stays as it is when only the language changes.
        let board = match board {
            Some(mut board) => {
                board.read(language);
                Some(board)
            }
            None => lesson
                .tree
                .as_ref()
                .and_then(|tree| Board::new(tree, language)),
        };
        self.lesson = Some(Open {
            which,
            parts,
            shown,
            board,
            began,
            took,
        });
        self.mended();
    }

    /// The same lesson in the language of the window.
    pub fn read_lesson(&mut self) {
        if let Some(which) = self.lesson.as_ref().map(|o| o.which) {
            self.show_lesson(which);
        }
    }

    pub fn update_book(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Answer(which) => {
                if let Some(open) = &mut self.lesson
                    && !open.shown.remove(&which)
                {
                    open.shown.insert(which);
                }
                // The page stays where it is.
                return Task::none();
            }
            Event::Board(board::Event::Share) => {
                let Some(result) = self.alarm_result() else {
                    return Task::none();
                };
                if let Some(board) = self.lesson.as_mut().and_then(|o| o.board.as_mut()) {
                    board.copied = true;
                }
                return iced::clipboard::write(result);
            }
            Event::Board(event) => {
                let language = self.language;
                let shown = matches!(event, board::Event::Show);
                if matches!(self.page, Page::Task | Page::Exam) {
                    let Some(work) = self.open_work_mut() else {
                        return Task::none();
                    };
                    work.solution_shown |= shown;
                    let Some(board) = &mut work.trial else {
                        return Task::none();
                    };
                    let done = board.update(event, language);
                    if board.won && work.answered.is_none() {
                        work.answered = Some(true);
                        self.won();
                    }
                    return done;
                }
                let board = self.lesson.as_mut().and_then(|o| o.board.as_mut());
                let done = board.map_or_else(Task::none, |b| b.update(event, language));
                self.mended();
                return done;
            }
            Event::Open(which) => {
                self.show_lesson(which);
                // A question has no room for a lesson beside it.
                let beside = self.page == Page::Task
                    && self
                        .work
                        .as_ref()
                        .is_some_and(|w| w.task.kind() == Kind::Task);
                if beside {
                    return self.update(Message::Tab(Tab::Lesson));
                }
                if self.page != Page::Book {
                    // The page opens a lesson of the course by itself; this one was asked for.
                    let there = self.update(Message::Go(Page::Book));
                    self.show_lesson(which);
                    return there;
                }
            }
            Event::Read => {
                let Some(here) = self.lesson.as_ref().map(|o| o.which) else {
                    return Task::none();
                };
                if let Some(lesson) = self.lessons.get(here) {
                    self.progress.read.insert(lesson.id.clone());
                    self.progress
                        .seen_on(crate::date::here(crate::app::seconds()));
                    self.save();
                }
                if self.page == Page::Task {
                    return match self.lesson_after(here) {
                        Some(next) => self.update_book(Event::Open(next)),
                        None => self.update(Message::Tab(Tab::Task)),
                    };
                }
                if let Some(next) = self.lesson_after(here) {
                    self.show_lesson(next);
                }
            }
        }
        to_the_top()
    }

    /// The task on the tree is solved. In an exam it is only counted at the end.
    fn won(&mut self) {
        let Some(work) = self.work.as_mut().filter(|_| self.page == Page::Task) else {
            return;
        };
        let now = crate::app::seconds();
        work.took = work.began.map(|began| now.saturating_sub(began));
        let id = work.task.id.clone();
        let how = Self::how(work);
        self.take_down(&[(id, 100, how)], now);
        self.save();
    }

    /// The lesson after this one: of the task that is open, or of the course.
    fn lesson_after(&self, here: usize) -> Option<usize> {
        let work = self.work.as_ref().filter(|_| self.page == Page::Task);
        let mut all: Vec<usize> = match work {
            Some(work) => self.lessons_for(&work.task).map(|(i, _)| i).collect(),
            None => self.lessons_here().map(|(i, _)| i).collect(),
        };
        all.retain(|i| *i > here);
        all.first().copied()
    }

    pub fn book_page(&self, size: Size) -> View<'_> {
        if let Some(open) = &self.lesson
            && let Some(board) = &open.board
        {
            return self.workshop(board::Stand::Lesson(open), board, size);
        }
        let c = self.colors();
        let side = container(self.lesson_list())
            .width(if size.width < 1100.0 { 250 } else { 290 })
            .height(Fill)
            .padding(padding::top(WIDE).left(ROOM).right(TIGHT));
        let page = self.lesson.as_ref().map(|open| self.lesson_page(open));
        let edge = container(space()).width(1).height(Fill);
        row![side, edge.style(theme::plain(c.line))]
            .push(page)
            .into()
    }

    /// All lessons of the course by their chapters.
    pub fn lesson_list(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let all = self.lessons_here().count();
        let read = self.lessons_here().filter(|(_, l)| self.was_read(l));
        let read = read.count();
        let head = column![
            row![
                strong(if self.on_alarm() { w.alarm } else { w.lessons }, LARGE).width(Fill),
                small(format!("{read} / {all}"), c.soft)
            ]
            .align_y(Center),
            meter(read as f32 / all.max(1) as f32, c.line, c.hue.bar, 4.0),
        ]
        .spacing(NEAR)
        .padding(padding::horizontal(GAP));
        let mut list = column![].spacing(20);
        if self.on_alarm() {
            let all = self.lessons_here().collect();
            return column![head, scrolling(c, self.lesson_names(all))]
                .spacing(ROOM)
                .into();
        }
        let domains = self.current_exam().map_or(&[][..], |e| &e.domains);
        // In the order in which they are read, which is not always that of the exam.
        let first = |id: &str| {
            self.lessons_here()
                .position(|(_, l)| l.domain_in(&self.exam) == Some(id))
        };
        let mut domains: Vec<_> = domains.iter().enumerate().collect();
        domains.retain(|(_, d)| first(&d.id).is_some());
        domains.sort_by_key(|(_, d)| first(&d.id));
        for (nth, domain) in domains {
            let own = self
                .lessons_here()
                .filter(|(_, l)| l.domain_in(&self.exam) == Some(&*domain.id));
            let own: Vec<_> = own.collect();
            let done = own.iter().filter(|(_, l)| self.was_read(l)).count();
            // The chapter stands out by size, weight and its colour; its lessons are quieter.
            let title = loud(domain.title(self.language), BODY).width(Fill);
            let count = small(format!("{done} / {}", own.len()), c.soft);
            let chapter = row![title, count].spacing(NEAR).align_y(Center);
            let ground = theme::mix(c.track(nth), c.ground, 0.76);
            let chapter = container(chapter)
                .padding([NEAR, GAP])
                .width(Fill)
                .style(theme::field(ground, theme::RADIUS));
            let names = column![chapter, self.lesson_names(own)].spacing(1);
            list = list.push(names);
        }
        column![head, scrolling(c, list)].spacing(ROOM).into()
    }

    /// The names of these lessons, each with a tick when it was read.
    fn lesson_names<'a>(&'a self, own: Vec<(usize, &'a Lesson)>) -> View<'a> {
        let c = self.colors();
        let here = self.lesson.as_ref().map(|o| o.which);
        let mut names = column![].spacing(1);
        for (i, lesson) in own {
            let chosen = here == Some(i);
            let mark: View<'_> = if self.was_read(lesson) {
                icon(Icon::Check, c.good, 15.0)
            } else {
                space().width(15).into()
            };
            let title = text(lesson.title(self.language)).size(SMALL);
            let title = if chosen {
                title.font(theme::STRONG)
            } else {
                title
            };
            let look = if chosen { Look::Here } else { Look::Quiet };
            let line = row![title.width(Fill), mark].spacing(NEAR).align_y(Center);
            names = names.push(
                smooth::press(c, look, line)
                    .padding(padding::vertical(6.0).left(WIDE).right(GAP))
                    .width(Fill)
                    .on_press(Message::Lesson(Event::Open(i))),
            );
        }
        names.into()
    }

    pub fn lesson_page<'a>(&'a self, open: &'a Open) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let Some(lesson) = self.lessons.get(open.which) else {
            return space().into();
        };
        let first = self.lessons_here().next().map(|(i, _)| i) == Some(open.which);
        let about = match lesson.exam.as_str() {
            "docker" => w.lessons_docker,
            "go" => w.lessons_why,
            "git" => w.lessons_git,
            "linux" => w.lessons_linux,
            "helm" | "postgres" | "cicd" | "terraform" | "observability" => w.lessons_tools,
            _ => w.lessons_kube,
        };
        let why = first.then(|| text(about).size(BODY).color(c.soft));
        let title = column![loud(lesson.title(self.language), TITLE)]
            .push(why)
            .spacing(NEAR);
        let more = self.lesson_after(open.which).is_some();
        let name = if more { w.lesson_got } else { w.lesson_last };
        let done = Some(Message::Lesson(Event::Read));
        let mut content = column![title]
            .push(self.lesson_parts(open, false))
            .push(self.papers(lesson))
            .push(press_with(c, Look::Primary, Icon::Check, name, done))
            .spacing(WIDE);
        // What was just read is best tried at once.
        let mut own = column![];
        let tasks = self.library.tasks.iter();
        for task in tasks.filter(|t| self.by_hand(t) && lesson.prepares(t)) {
            let line = row![
                icon(Icon::Terminal, c.hue.bar, 18.0),
                text(self.title(task)).size(BODY).width(Fill),
                small(format!("{} {}", task.minutes, w.minutes), c.soft),
                icon(Icon::Next, c.soft, 16.0),
            ]
            .spacing(GAP)
            .align_y(Center);
            let line = smooth::press(c, Look::Plain, line)
                .padding([GAP, ROOM])
                .width(Fill)
                .on_press(Message::Open(task.id.clone()));
            own = own.push(line);
        }
        if lesson.domain_in(&self.exam).is_some() && self.has_practice(lesson) {
            let own = column![strong(w.lesson_now, LARGE), rule(c), own.spacing(NEAR)];
            content = content.push(own.spacing(GAP));
        }
        let column = container(content).width(Fill).max_width(780);
        let middle = container(column)
            .padding(padding::horizontal(MARGIN).top(WIDE).bottom(MARGIN))
            .center_x(Fill);
        scrollable(middle)
            .id(LIST)
            .style(theme::scroll(c))
            .width(Fill)
            .height(Fill)
            .into()
    }

    /// Where the makers of the thing explain it themselves.
    fn papers<'a>(&'a self, lesson: &'a Lesson) -> View<'a> {
        let c = self.colors();
        let mut list = column![small(self.words().papers, c.soft)].spacing(2);
        for doc in &lesson.docs {
            list = list.push(link(c, &doc.label, Message::Link(doc.url.clone())));
        }
        list.into()
    }

    fn by_hand(&self, task: &Exercise) -> bool {
        task.kind() == Kind::Task || self.trials.contains_key(&task.id)
    }

    fn has_practice(&self, lesson: &Lesson) -> bool {
        let mut tasks = self.library.tasks.iter();
        tasks.any(|t| self.by_hand(t) && lesson.prepares(t))
    }

    /// The lessons of a task, beside its terminal.
    pub fn lesson_beside<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let Some(open) = &self.lesson else {
            return space().into();
        };
        let mut names = row![].spacing(NEAR);
        let mut count = 0;
        for (i, lesson) in self.lessons_for(&work.task) {
            count += 1;
            let look = if i == open.which {
                Look::Picked
            } else {
                Look::Plain
            };
            let title = text(lesson.title(self.language)).size(SMALL);
            names = names.push(
                smooth::press(c, look, title)
                    .padding([5.0, GAP])
                    .on_press(Message::Lesson(Event::Open(i))),
            );
        }
        let names = (count > 1).then(|| names.wrap().vertical_spacing(NEAR));
        let last = self.lesson_after(open.which).is_none();
        let name = if last { w.lesson_to_task } else { w.lesson_got };
        let done = Some(Message::Lesson(Event::Read));
        // Before the task is prepared there is no Go in the lab.
        let ready = matches!(work.stage, Stage::Working | Stage::Checking);
        let there = ready && self.terminal.as_ref().is_some_and(|t| !t.ended);
        let content = column![]
            .push(names)
            .push(self.lesson_parts(open, there))
            .push(self.lessons.get(open.which).map(|l| self.papers(l)))
            .push(press(c, Look::Plain, name, done))
            .spacing(WIDE);
        scrolling(c, content)
    }

    /// The way from a task to the lesson that shows how it is written.
    pub fn lesson_card<'a>(&'a self, work: &'a Work) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        let mut names = row![].spacing(NEAR);
        for (i, lesson) in self.lessons_for(&work.task) {
            let mark = if self.was_read(lesson) {
                icon(Icon::Check, c.good, 15.0)
            } else {
                icon(Icon::Book, c.hue.ink, 15.0)
            };
            let name = text(lesson.title(self.language)).size(theme::LABEL);
            let name = row![mark, name].spacing(NEAR).align_y(Center);
            names = names.push(
                smooth::press(c, Look::Plain, name)
                    .padding([7.0, GAP])
                    .on_press(Message::Lesson(Event::Open(i))),
            );
        }
        self.lessons_for(&work.task).next()?;
        let card = column![
            column![strong(w.lesson_new, BODY), small(w.lesson_look, c.soft)],
            names.wrap().vertical_spacing(NEAR)
        ]
        .spacing(GAP);
        let card = container(card)
            .padding(ROOM)
            .width(Fill)
            .style(theme::field(c.hue.wash, theme::RADIUS));
        Some(card.into())
    }

    /// The parts of a lesson: words, the file, how it is run and what it prints.
    fn lesson_parts<'a>(&'a self, open: &'a Open, there: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let Some(lesson) = self.lessons.get(open.which) else {
            return space().into();
        };
        let mut list = column![].spacing(MARGIN);
        for (at, (part, source)) in open.parts.iter().zip(lesson.pieces()).enumerate() {
            let mut block = column![self.prose(&part.reading)].spacing(GAP);
            if !part.picture.is_empty() {
                let key = (open.which * 100 + at) as u64;
                block = block.push(crate::sketch::sketch(
                    c,
                    key,
                    &lesson.id,
                    part.picture.clone(),
                ));
            }
            if let Some(nth) = at.checked_sub(lesson.parts.len()) {
                if nth == 0 {
                    list = list.push(column![strong(w.lesson_try, LARGE), rule(c)].spacing(NEAR));
                }
                let open = open.shown.contains(&at);
                let name = if open { w.lesson_hide } else { w.lesson_answer };
                let button = Some(Message::Lesson(Event::Answer(at)));
                block = block.push(press(c, Look::Plain, name, button));
                if !open {
                    list = list.push(block);
                    continue;
                }
            }
            let mut sheet = column![];
            let copied = |code: &str| {
                let last = self.copied.as_ref();
                last.is_some_and(|(what, _)| what.trim() == code.trim())
            };
            let copy = |code: &str| {
                let (which, name) = if copied(code) {
                    (Icon::Check, w.copied)
                } else {
                    (Icon::Copy, w.copy)
                };
                let button = round(c, Look::Quiet, which, Some(Message::Copy(code.into())));
                explained(c, button, name, tooltip::Position::Top)
            };
            let into = || {
                part.script.as_ref().filter(|_| there).map(|script| {
                    let run = Some(Message::Type(script.clone()));
                    let run = round(c, Look::Quiet, Icon::Start, run);
                    explained(c, run, w.lesson_run, tooltip::Position::Top)
                })
            };
            if !part.code.is_empty() {
                let head = row![small(&source.file, c.soft).font(theme::CODE).width(Fill)]
                    .push(into())
                    .push(copy(&source.code))
                    .align_y(Center)
                    .padding(padding::left(ROOM).right(TIGHT));
                let mut lines = column![];
                for line in &part.code {
                    lines = lines.push(code_line(c, line));
                }
                let lines = container(lines).padding(padding::all(ROOM).top(NEAR));
                sheet = sheet.push(head).push(rule(c)).push(lines);
            }
            if !part.command.is_empty() {
                let mut lines = column![];
                let mut goes_on = false;
                for line in &part.command {
                    // What belongs to the command above has no sign of its own.
                    let said: String = line.iter().map(|(_, word)| word.as_str()).collect();
                    let sign = if goes_on || said.starts_with(' ') {
                        " "
                    } else {
                        "$"
                    };
                    goes_on = said.trim_end().ends_with('\\');
                    let sign = text(sign).size(14.0).line_height(1.6).font(theme::CODE);
                    lines = lines.push(row![sign.color(c.good), code_line(c, line)].spacing(NEAR));
                }
                let lines = row![lines.width(Fill)]
                    .push(if part.code.is_empty() { into() } else { None })
                    .push(part.code.is_empty().then(|| copy(&source.run)))
                    .align_y(Center);
                let mut shell = column![lines].spacing(TIGHT);
                if !part.prints.is_empty() {
                    shell = shell.push(small(w.lesson_prints, c.faint)).push(
                        text(&part.prints)
                            .size(14.0)
                            .line_height(1.6)
                            .font(theme::CODE)
                            .color(c.text),
                    );
                }
                sheet = sheet.push((!part.code.is_empty()).then(|| rule(c)));
                sheet = sheet.push(container(shell).padding([GAP, ROOM]).width(Fill));
            }
            let sheet = container(sheet)
                .width(Fill)
                .style(theme::field(c.code.back, theme::RADIUS));
            // Some parts only say something.
            let shows = !part.code.is_empty() || !part.command.is_empty();
            block = block.push(shows.then_some(sheet));
            list = list.push(smooth::rise(c.ground, open.which as u64, block));
        }
        list.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::{found, fresh};

    #[test]
    fn a_task_leads_to_its_lessons_and_back() {
        let mut app = fresh();
        drop(app.update(Message::Exam("go".into())));
        drop(app.update(Message::Open("go-hello-from-an-empty-folder".into())));
        assert!(found(&app, "How is this written?"));
        drop(app.update(Message::Tab(Tab::Lesson)));
        assert!(found(&app, "main.go"));
        let count = app.lessons_for(&app.work.as_ref().unwrap().task).count();
        assert!(count > 2);
        for _ in 0..count {
            assert_eq!(app.work.as_ref().unwrap().tab, Tab::Lesson);
            drop(app.update(Message::Lesson(Event::Read)));
        }
        assert_eq!(app.work.as_ref().unwrap().tab, Tab::Task);
        assert_eq!(app.progress.read.len(), count);
        // The page goes on with the first one that is new.
        drop(app.update(Message::Go(Page::Book)));
        drop(app.update(Message::Lesson(Event::Read)));
        assert!(app.lesson.is_some());
        // In a course without lessons there is no way to them.
        drop(app.update(Message::Exam("review".into())));
        assert!(!found(&app, "Lessons"));
    }

    #[test]
    fn the_breakage_of_the_day_is_mended_and_told_to_others() {
        let mut app = fresh();
        drop(app.update(Message::Go(Page::Practice)));
        assert!(found(&app, "Breakage of the day"));
        assert!(!app.alarm_done());
        drop(app.update(Message::Alarm));
        assert!(app.on_alarm() && app.page == Page::Book);
        assert!(app.alarm_result().is_some());
        let which = app.lesson.as_ref().unwrap().which;
        let tree = app.lessons[which].tree.clone().unwrap();
        for line in &tree.steps[0].way {
            let hand = |event| Message::Lesson(Event::Board(event));
            drop(app.update(hand(board::Event::Do(line.clone()))));
            for _ in 0..60 {
                drop(app.update(hand(board::Event::Tick)));
            }
        }
        assert!(app.alarm_done());
        let told = app.alarm_result().unwrap();
        assert!(
            told.contains("Kubatlas, breakage of the day") && told.contains("/play/#en/daily-")
        );
        drop(app.update(Message::Lesson(Event::Board(board::Event::Share))));
        assert!(app.lesson.as_ref().unwrap().board.as_ref().unwrap().copied);
        // The page of the lessons belongs to the course again.
        drop(app.update(Message::Go(Page::Practice)));
        drop(app.update(Message::Go(Page::Book)));
        assert!(!app.on_alarm());
    }
}
