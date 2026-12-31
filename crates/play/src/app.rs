//! What stands around the board: the bar at the top, and which lesson is open.

use iced::widget::{canvas, column, container, markdown, responsive, row, space};
use iced::{Center, Fill, Task, Theme, padding};
use kubatlas_content::{Language, Lesson, Task as Exercise};

use crate::board::Stand;
use crate::book::{Event as Reading, Open};
use crate::daily;
use crate::icon::Icon;
use crate::kept::Kept;
use crate::logo::Logo;
use crate::page;
use crate::say::{self, Words};
use crate::theme::{self, Colors, GAP, LARGE, Look, NEAR, ROOM};
use crate::view::{View, loud, pick, press, press_with, prose, round, segments};

const HOME: &str = "https://github.com/Pitchfork-us/kubatlas/releases/latest";
/// How high the bar is.
const BAR: f32 = 56.0;
/// The courses that have living lessons, as their folders are called, and their names.
const COURSES: [(&str, &str); 4] = [
    ("git", "Git"),
    ("linux", "Linux"),
    ("docker", "Docker"),
    ("cka", "Kubernetes"),
];

const GET: [&str; 3] = [
    "Get the program",
    "Завантажити програму",
    "Скачать программу",
];

/// The board of the program also stands in a practice and in an exam. Here it never does, and
/// these are the names it asks for.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum Page {
    Practice,
}

#[derive(Debug)]
pub struct Work {
    pub task: Exercise,
    pub reading: Told,
}

#[derive(Debug)]
pub struct Told {
    pub explanation: Vec<markdown::Item>,
}

#[derive(Debug)]
pub struct Sitting {
    pub at: usize,
    pub works: Vec<Work>,
    pub flags: Vec<usize>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    Lesson(Reading),
    Course(usize),
    Speak(Language),
    Turned,
    Link(String),
    Home,
    // Of the practice and the exam.
    Go(Page),
    Open(String),
    Turn(usize),
    Flag,
    Finish(bool),
}

pub struct App {
    pub language: Language,
    pub dark: bool,
    pub lessons: Vec<Lesson>,
    pub lesson: Option<Open>,
    pub kept: Kept,
    /// When the breakage was opened, and how many seconds it took.
    pub began: f64,
    pub took: Option<u32>,
}

impl App {
    pub fn boot() -> (Self, Task<Message>) {
        let address = page::address();
        let (language, lesson) = page::read(&address);
        let tongue = page::tongue();
        let own = Language::ALL
            .into_iter()
            .find(|l| tongue.starts_with(l.code()));
        let kept = Kept::read(&page::kept());
        // What the address says comes first: somebody sent it.
        let language = language.or(kept.language).or(own);
        let mut app = Self::again(language.unwrap_or(Language::English), lesson, kept);
        app.dark = app.kept.dark.unwrap_or_else(page::dark);
        app.tell();
        (app, Task::none())
    }

    /// The first visit.
    #[cfg(test)]
    pub fn with(language: Language, asked: &str) -> Self {
        Self::again(language, asked, Kept::default())
    }

    /// Opens the lesson of this name, or the one that was open last, or the first.
    pub fn again(language: Language, asked: &str, kept: Kept) -> Self {
        let mut lessons = Lesson::built_in();
        lessons.retain(|l| l.tree.is_some());
        lessons.sort_by_key(|l| COURSES.iter().position(|(id, _)| *id == l.exam));
        lessons.extend(daily::lessons(page::today()));
        // `daily` is that of today, and so is one that is long gone.
        let place = |id: &str| {
            let old = id.starts_with(daily::COURSE) && lessons.iter().all(|l| l.id != id);
            let place = |l: &Lesson| {
                if old {
                    l.exam == daily::COURSE
                } else {
                    l.id == id
                }
            };
            lessons.iter().position(place)
        };
        let which = place(asked).or_else(|| place(&kept.last));
        let mut app = Self {
            language,
            dark: false,
            lessons,
            lesson: None,
            kept,
            began: 0.0,
            took: None,
        };
        app.show_lesson(which.unwrap_or_default());
        app
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Lesson(event) => return self.update_book(event),
            Message::Course(nth) => {
                let name = COURSES.get(nth).map(|(id, _)| *id);
                let first = self
                    .lessons
                    .iter()
                    .position(|l| Some(l.exam.as_str()) == name);
                if let Some(first) = first {
                    self.show_lesson(first);
                    self.tell();
                }
            }
            Message::Speak(language) => {
                self.language = language;
                self.kept.language = Some(language);
                self.read_lesson();
                self.tell();
            }
            Message::Turned => {
                self.dark = !self.dark;
                self.kept.dark = Some(self.dark);
                self.tell();
            }
            Message::Link(link) => page::open(&link),
            Message::Home => page::open(HOME),
            Message::Go(_)
            | Message::Open(_)
            | Message::Turn(_)
            | Message::Flag
            | Message::Finish(_) => {}
        }
        Task::none()
    }

    /// Tells the page around it which lesson is open, and what is to be kept.
    pub fn tell(&mut self) {
        let here = self.lesson.as_ref();
        let here = here.and_then(|o| Some((self.lessons.get(o.which)?, o.board()?)));
        if let Some((lesson, board)) = here {
            self.kept.last.clone_from(&lesson.id);
            if board.won {
                self.kept.done.insert(lesson.id.clone());
                if board.alarm() && self.took.is_none() {
                    self.took = Some(((page::now() - self.began) / 1000.0).max(0.0) as u32);
                }
            }
            let all = lesson.tree.as_ref().map_or(0, |t| t.steps.len());
            // Whoever did all of it begins from the beginning next time.
            match board.step() {
                0 => self.kept.steps.remove(&lesson.id),
                step if step >= all => self.kept.steps.remove(&lesson.id),
                step => self.kept.steps.insert(lesson.id.clone(), step),
            };
            page::keep(&self.kept.written());
        }
        let (language, took) = (self.language, self.took);
        if let Some(board) = self.lesson.as_mut().and_then(|o| o.board_mut()) {
            board.score = daily::score(language, board, took, &self.lessons, &self.kept.done);
        }
        page::tell(&self.address(), &self.title_of_window());
    }

    /// The result of the breakage that is open, for others.
    pub fn result(&self) -> Option<String> {
        let open = self.lesson.as_ref()?;
        let day = daily::number_of(self.lessons.get(open.which)?)?;
        let link = page::link(&page::written(self.language, &format!("daily-{day}")));
        Some(daily::result(self.language, day, open.board()?, &link))
    }

    /// Where that of today stands among the lessons.
    pub fn today(&self) -> Option<usize> {
        self.lessons.iter().position(|l| l.exam == daily::COURSE)
    }

    /// The address of the lesson that is open.
    pub fn address(&self) -> String {
        let here = self.lesson.as_ref().and_then(|o| self.lessons.get(o.which));
        page::written(self.language, here.map_or("", |l| &l.id))
    }

    pub fn view(&self) -> View<'_> {
        let below: View<'_> = match &self.lesson {
            Some(open) => responsive(move |size| match open.board() {
                Some(board) => self.workshop(Stand::Lesson(open), board, size),
                None => self.lesson_page(open),
            })
            .into(),
            None => space().into(),
        };
        let bar = responsive(|size| self.bar(size.width));
        column![container(bar).height(BAR), below].into()
    }

    /// On a phone the bar holds only what one cannot do without.
    fn bar(&self, wide: f32) -> View<'_> {
        let slim = wide < 860.0;
        let phone = wide < 560.0;
        let c = self.colors();
        let sign = (!phone).then(|| canvas(Logo { tile: false }).width(26).height(26));
        let name = (!slim).then(|| loud("Kubatlas", LARGE));
        let here = self.lesson.as_ref().and_then(|o| self.lessons.get(o.which));
        let here = here.and_then(|l| COURSES.iter().position(|(id, _)| *id == l.exam));
        let courses = COURSES.iter().enumerate();
        let courses = courses.map(|(nth, (id, name))| {
            let name = if phone && *id == "cka" { "K8s" } else { name };
            (name, Message::Course(nth))
        });
        let tongue = Language::ALL.iter().position(|l| *l == self.language);
        let tongues = Language::ALL.map(|l| (short(l), Message::Speak(l)));
        let today = self.today();
        let open = self.lesson.as_ref().map(|o| o.which);
        let on = open.is_some_and(|w| self.lessons[w].exam == daily::COURSE);
        let look = if on { Look::Picked } else { Look::Plain };
        // Pressed once more it must not begin anew.
        let go = today.filter(|t| open != Some(*t));
        let go = go.map(|t| Message::Lesson(Reading::Open(t)));
        let daily: View<'_> = if phone {
            round(c, look, Icon::Alarm, go)
        } else {
            press_with(c, look, Icon::Alarm, self.words().alarm, go)
        };
        let turn = if self.dark { Icon::Sun } else { Icon::Moon };
        let turn = round(c, Look::Quiet, turn, Some(Message::Turned));
        let end = if slim {
            // One language after the other.
            let next = Language::ALL
                .iter()
                .cycle()
                .skip(tongue.unwrap_or_default() + 1);
            let next = next.copied().next().unwrap_or(self.language);
            let turn = (wide >= 380.0).then_some(turn);
            row![press(
                c,
                Look::Quiet,
                short(next),
                Some(Message::Speak(next))
            )]
            .push(turn)
        } else {
            let get = pick(self.language, GET);
            row![
                segments(c, tongue, tongues),
                turn,
                press(c, Look::Primary, get, Some(Message::Home)),
            ]
            .spacing(GAP)
        };
        let line = row![]
            .push(sign)
            .push(name)
            .push(segments(c, here, courses))
            .push(daily)
            .push(space().width(Fill))
            .push(end.align_y(Center))
            .spacing(if slim { NEAR } else { GAP })
            .align_y(Center);
        container(line)
            .padding(padding::horizontal(if slim { GAP } else { ROOM }))
            .center_y(Fill)
            .width(Fill)
            .style(theme::plain(c.side))
            .into()
    }

    pub fn colors(&self) -> Colors {
        theme::colors(self.dark)
    }

    pub fn words(&self) -> &'static Words {
        say::of(self.language)
    }

    pub fn theme(&self) -> Theme {
        theme::theme(self.dark)
    }

    pub fn title_of_window(&self) -> String {
        let here = self.lesson.as_ref().and_then(|o| self.lessons.get(o.which));
        let title = here.map_or("Kubatlas", |l| l.title(self.language));
        format!("{title} · Kubatlas")
    }

    pub fn style(&self, _: &Theme) -> iced::theme::Style {
        let c = self.colors();
        iced::theme::Style {
            background_color: c.ground,
            text_color: c.text,
        }
    }

    pub fn prose<'a>(&self, items: &'a [markdown::Item]) -> View<'a> {
        prose(self.colors(), items)
    }

    pub fn title<'a>(&self, task: &'a Exercise) -> &'a str {
        &task.title
    }

    pub fn next_trial(&self, _: &str) -> Option<String> {
        None
    }
}

fn short(language: Language) -> &'static str {
    match language {
        Language::English => "EN",
        Language::Ukrainian => "УК",
        Language::Russian => "РУ",
    }
}
