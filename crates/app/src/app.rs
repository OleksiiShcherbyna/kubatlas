//! What the window knows and what happens in it.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::markdown;
use iced::{Animation, Subscription, Task, Theme, Vector, animation};
use kubatlas_content::{
    Curriculum, Exam, ExamKind, Kind, Language, Level, Library, Seed, Task as Exercise, Translation,
};
use kubatlas_exam::{Clock, Points, Score, draw, score};
use kubatlas_grader::{Report, grade};
use kubatlas_lab::{Host, Lab, Multipass, State, Step, Supply};
use kubatlas_store::{ExamRecord, Progress, Store};
use kubatlas_update::Release;
use tokio::sync::mpsc::Sender;

use crate::shell::{self, Terminal};
use crate::words::{self, Words};

/// How long a check waits for pods that are still starting.
const PATIENCE: Duration = Duration::from_secs(20);

/// Where Multipass can be had.
pub const MULTIPASS: &str = "https://canonical.com/multipass/install";

/// What is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Practice,
    Task,
    ExamIntro,
    Exam,
    Progress,
    Settings,
}

impl Page {
    /// Where it lies from left to right: a task lies behind the list it is opened from.
    fn place(self) -> u8 {
        match self {
            Self::Practice => 0,
            Self::Task => 1,
            Self::ExamIntro => 2,
            Self::Exam => 3,
            Self::Progress => 4,
            Self::Settings => 5,
        }
    }
}

const AHEAD: Vector = Vector::new(36.0, 0.0);
const BELOW: Vector = Vector::new(0.0, 14.0);

/// What lies further on comes from the right, what lies before from the left.
fn sideways(order: Ordering) -> Vector {
    match order {
        Ordering::Greater => AHEAD,
        Ordering::Less => AHEAD * -1.0,
        Ordering::Equal => BELOW,
    }
}

/// How the lab is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabState {
    /// Being found out.
    Unknown,
    /// Multipass is not installed.
    Missing,
    Absent,
    Stopped,
    Running,
    Busy(Step),
}

/// The pages beside a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Task,
    Hints,
    Solution,
    Result,
}

/// How it stands with a new version.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    Unknown,
    Looking,
    /// This is the latest one.
    Latest,
    Found(Release),
    /// On its way, from 0 to 1.
    Coming(f32),
    /// In place; it is there after a restart.
    Ready,
    Failed(String),
}

/// What is asked about twice, because it cannot be undone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sure {
    DeleteLab,
    ForgetProgress,
}

/// How far the work on a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fresh,
    Preparing,
    Working,
    Checking,
}

/// Text in which code and the signs beside it are told apart. A word of Latin letters and signs
/// alone is drawn in one font, so without this the full stop after code would look like code. The
/// character between them is not seen and does not let the line break.
fn apart(text: &str) -> String {
    const JOIN: char = '\u{2060}';
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            let mut parts = line.split('`').enumerate().peekable();
            while let Some((i, part)) = parts.next() {
                // Every second part is code.
                let words = i % 2 == 0;
                if words && i > 0 && part.starts_with(|c: char| c.is_ascii_punctuation()) {
                    out.push(JOIN);
                }
                out.push_str(part);
                if parts.peek().is_some() {
                    if words && part.ends_with(|c: char| c.is_ascii_punctuation()) {
                        out.push(JOIN);
                    }
                    out.push('`');
                }
            }
            continue;
        }
        out.push_str(line);
    }
    out
}

/// The words of a task, ready to be drawn.
pub struct Reading {
    pub title: String,
    pub question: Vec<markdown::Item>,
    pub explanation: Vec<markdown::Item>,
    pub choices: Vec<Vec<markdown::Item>>,
    pub hints: Vec<Vec<markdown::Item>>,
    pub checks: Vec<(String, String)>,
}

impl Reading {
    fn of(words: &Translation) -> Self {
        let read = |text: &str| markdown::parse(&apart(text)).collect();
        Self {
            title: words.title.clone(),
            question: read(&words.question),
            explanation: read(&words.explanation),
            choices: words.choices.iter().map(|c| read(c)).collect(),
            hints: words.hints.iter().map(|h| read(h)).collect(),
            checks: words.checks.clone(),
        }
    }
}

/// A task that is open.
pub struct Work {
    pub task: Exercise,
    pub reading: Reading,
    pub solution: Vec<markdown::Item>,
    pub tab: Tab,
    pub hints: usize,
    pub solution_shown: bool,
    pub stage: Stage,
    pub report: Option<Report>,
    pub picked: BTreeSet<usize>,
    pub answered: Option<bool>,
}

impl Work {
    pub fn new(task: &Exercise, seed: &Seed, language: Language) -> Self {
        let task = task.drawn(seed);
        Self {
            reading: Reading::of(&task.words(language)),
            solution: markdown::parse(&format!("```bash\n{}\n```", task.solution.trim())).collect(),
            tab: Tab::Task,
            hints: 0,
            solution_shown: false,
            stage: Stage::Fresh,
            report: None,
            picked: BTreeSet::new(),
            answered: None,
            task,
        }
    }

    pub fn right_answers(&self) -> BTreeSet<usize> {
        let right = self.task.choices.iter().enumerate();
        right.filter(|(_, c)| c.correct).map(|(i, _)| i).collect()
    }

    pub fn points(&self) -> Points {
        match self.task.kind() {
            Kind::Question => Points {
                earned: u32::from(self.picked == self.right_answers()),
                total: 1,
            },
            Kind::Task => Points {
                earned: self.report.as_ref().map_or(0, Report::earned),
                total: self.task.points(),
            },
        }
    }

    fn pick(&mut self, choice: usize) {
        if self.right_answers().len() < 2 {
            self.picked = BTreeSet::from([choice]);
        } else if !self.picked.remove(&choice) {
            self.picked.insert(choice);
        }
    }
}

/// How far a practice exam is.
#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Preparing,
    Running,
    /// Asked whether to finish.
    Asking,
    Grading,
    Done(Score),
}

/// A practice exam.
pub struct Sitting {
    pub exam: String,
    pub seed: Seed,
    pub clock: Clock,
    pub works: Vec<Work>,
    pub at: usize,
    pub flags: BTreeSet<usize>,
    pub phase: Phase,
}

/// Everything the window knows.
pub struct App {
    pub library: Arc<Library>,
    pub curriculum: Curriculum,
    pub progress: Progress,
    store: Option<Store>,
    pub language: Language,
    pub dark: bool,
    pub page: Page,
    pub exam: String,
    lab: Arc<Lab<Multipass>>,
    pub lab_state: LabState,
    pub terminal: Option<Terminal>,
    terminals: u64,
    pub work: Option<Work>,
    pub sitting: Option<Sitting>,
    pub notice: Option<String>,
    /// The cluster is being prepared or looked at; two at once would disturb each other.
    pub busy: bool,
    pub now: u64,
    pub frame: Instant,
    pub updates: Update,
    pub sure: Option<Sure>,
    /// Questions and tasks that came up at random since the program was opened.
    asked: BTreeSet<String>,
    /// When the current step of the lab began.
    pub lab_since: Instant,
    /// Multipass is being installed; as soon as it is there the lab is made.
    pub installing: bool,
    /// From a page that is just coming to one that is there.
    pub arrival: Animation<bool>,
    /// From where it comes, in points.
    pub way: Vector,
    pub filter: Filter,
    /// Parts of exams that are closed.
    pub folded: BTreeSet<String>,
    /// The part of the exam that is shown alone.
    pub part: Option<String>,
    /// What is good to know before the exam that is chosen.
    pub tips: Vec<markdown::Item>,
    /// What the titles of the tasks are searched for.
    pub find: String,
}

/// Which tasks of an exam are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    ToDo,
    Only(Level),
}

/// What happens.
#[derive(Debug, Clone)]
pub enum Message {
    Go(Page),
    Filter(Filter),
    /// Opens or closes the part of an exam with this name.
    Fold(String),
    /// Shows this part of the exam alone, or all of them again.
    Part(String),
    Find(String),
    /// The window is to follow the pointer.
    Drag,
    /// The window is to fill the screen, or no longer.
    Zoom,
    /// Its tasks are to be shown.
    Exam(String),
    /// A practice exam of this kind is to be prepared.
    ExamFor(String),
    Open(String),
    /// Any task of the chosen exam that is not solved yet.
    Random,
    /// Another question after this one.
    Next,
    /// The key for the answer with this number, or for going on.
    Number(usize),
    Enter,
    Language(Language),
    /// Dark colours or light ones.
    Theme(bool),
    Scale(u16),
    TerminalSize(u16),
    Calm(bool),
    Quiet(bool),
    /// Asks whether that is meant, or takes the question back.
    Ask(Option<Sure>),
    /// It is meant.
    Do(Sure),
    // A new version
    UpdateLook,
    UpdateFound(Result<Release, String>),
    UpdateGet,
    UpdateShare(f32),
    UpdateDone(Result<(), String>),
    Restart,
    Link(String),
    Dismiss,
    Trouble(String),
    Frame(Instant),
    Tick,
    // The lab
    LabFound(LabState),
    /// Multipass is to be installed.
    LabInstall,
    LabPoll,
    LabUp,
    LabStep(Step),
    LabReady(Result<(), String>),
    LabStop,
    LabLook,
    Terminal(shell::Message),
    TerminalOpen,
    // A task
    Tab(Tab),
    Hint,
    Peek,
    Start,
    /// Which task it was: another one may be open by now.
    Prepared(String, Result<(), String>),
    Check,
    Checked(String, Result<Report, String>),
    Pick(usize),
    Answer,
    Retry,
    // An exam
    Begin,
    ExamReady(Result<(), String>),
    Turn(usize),
    Flag,
    Finish(bool),
    Grade,
    Graded(Result<Vec<Option<Report>>, String>),
}

/// Runs something slow on a thread of its own. It may tell as much as it wants along the way.
fn on_thread(work: impl FnOnce(&Sender<Message>) + Send + 'static) -> Task<Message> {
    let (tell, told) = tokio::sync::mpsc::channel(8);
    std::thread::spawn(move || work(&tell));
    Task::stream(iced::futures::stream::unfold(told, |mut told| async {
        told.recv().await.map(|message| (message, told))
    }))
}

/// Tells the window something; when the window is gone, nobody needs to know.
fn say(tell: &Sender<Message>, message: Message) {
    let _ = tell.blocking_send(message);
}

/// Starts the version that is in place now.
fn restart() -> std::io::Result<()> {
    let target = kubatlas_update::installed().ok_or(std::io::ErrorKind::NotFound)?;
    if cfg!(target_os = "macos") {
        // `-n`: this one is still running.
        let open = std::process::Command::new("/usr/bin/open");
        { open }.arg("-n").arg(target).spawn()?;
    } else {
        let name = if cfg!(windows) {
            "kubatlas.exe"
        } else {
            "kubatlas"
        };
        std::process::Command::new(target.join(name)).spawn()?;
    }
    Ok(())
}

/// What a key does where there is a question and no terminal.
fn key(event: iced::keyboard::Event) -> Option<Message> {
    use iced::keyboard::{Event, Key, key::Named};
    let Event::KeyPressed { key, .. } = event else {
        return None;
    };
    match key.as_ref() {
        Key::Named(Named::Enter) => Some(Message::Enter),
        Key::Character(c) => {
            let n: usize = c.parse().ok()?;
            n.checked_sub(1).map(Message::Number)
        }
        _ => None,
    }
}

fn seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn percent(points: Points) -> u32 {
    (points.share() * 100.0).floor() as u32
}

impl App {
    /// Opens the window and looks for the lab.
    pub fn boot() -> (Self, Task<Message>) {
        let store = dirs::data_dir().map(|d| Store::at(d.join("kubatlas/progress.json")));
        let (library, problem) = match Library::built_in() {
            Ok(library) => (library, None),
            Err(e) => (Library::default(), Some(e.to_string())),
        };
        let mut app = Self::with(library);
        app.notice = problem;
        match store.as_ref().map(Store::read) {
            Some(Ok(progress)) => {
                app.dark = !progress.settings.light;
                app.language = Language::ALL
                    .into_iter()
                    .find(|l| l.code() == progress.settings.language)
                    .unwrap_or_else(words::system);
                crate::smooth::keep_still(progress.settings.calm);
                app.progress = progress;
                app.store = store;
            }
            // Not written to either: what is in the damaged file may still be saved.
            Some(Err(e)) => app.notice = Some(e.to_string()),
            None => {}
        }
        kubatlas_update::clean_up();
        let look = if app.progress.settings.quiet || kubatlas_update::installed().is_none() {
            Task::none()
        } else {
            app.update_version(Message::UpdateLook)
        };
        (app, Task::batch([look_for_lab(), look]))
    }

    /// How large everything is.
    pub fn scale(&self) -> f32 {
        f32::from(self.progress.settings.scale.clamp(80, 160)) / 100.0
    }

    /// A window with these tasks that knows nothing of this computer.
    pub fn with(library: Library) -> Self {
        let now = Instant::now();
        Self {
            library: Arc::new(library),
            curriculum: Curriculum::official(),
            progress: Progress::default(),
            store: None,
            language: Language::English,
            dark: true,
            page: Page::Practice,
            exam: "cka".into(),
            lab: Arc::new(Lab::new(Multipass::default()).with(Supply::found())),
            lab_state: LabState::Unknown,
            terminal: None,
            terminals: 0,
            work: None,
            sitting: None,
            notice: None,
            busy: false,
            now: seconds(),
            frame: now,
            updates: Update::Unknown,
            sure: None,
            asked: BTreeSet::new(),
            lab_since: now,
            installing: false,
            arrival: Animation::new(false)
                .quick()
                .easing(animation::Easing::EaseOutCubic)
                .go(true, now),
            way: BELOW,
            filter: Filter::All,
            folded: BTreeSet::new(),
            part: None,
            tips: Vec::new(),
            find: String::new(),
        }
    }

    pub fn words(&self) -> &'static Words {
        words::of(self.language)
    }

    pub fn theme(&self) -> Theme {
        crate::theme::theme(self.dark)
    }

    /// The ground of the window, and the text that has no colour of its own.
    pub fn style(&self, _: &Theme) -> iced::theme::Style {
        let c = self.colors();
        iced::theme::Style {
            background_color: c.ground,
            text_color: c.text,
        }
    }

    /// The exam that is chosen.
    pub fn current_exam(&self) -> Option<&Exam> {
        self.curriculum.exam(&self.exam)
    }

    #[cfg(test)]
    fn open_work(&self) -> Option<&Work> {
        match self.page {
            Page::Exam => self.sitting.as_ref().and_then(|s| s.works.get(s.at)),
            _ => self.work.as_ref(),
        }
    }

    /// The task on screen, on its own or in an exam.
    fn open_work_mut(&mut self) -> Option<&mut Work> {
        match self.page {
            Page::Exam => self.sitting.as_mut().and_then(|s| s.works.get_mut(s.at)),
            _ => self.work.as_mut(),
        }
    }

    /// An exam is on: nothing else may touch the cluster or show answers.
    pub fn sitting_now(&self) -> bool {
        self.sitting
            .as_ref()
            .is_some_and(|s| !matches!(s.phase, Phase::Done(_)))
    }

    /// The tasks an exam would have now, and its minutes.
    pub fn exam_plan(&self) -> Option<(usize, u32)> {
        let exam = self.current_exam()?;
        let count = draw(&self.library, exam, &Seed("plan".into())).len();
        Some((count, minutes_for(exam, count)))
    }

    fn save(&mut self) {
        if let Some(store) = &self.store
            && let Err(e) = store.write(&self.progress)
        {
            self.notice = Some(e.to_string());
        }
    }

    /// Lets what is new glide in from there.
    fn arrive(&mut self, way: Vector) {
        let now = Instant::now();
        self.way = way;
        self.frame = now;
        self.arrival = Animation::new(self.progress.settings.calm)
            .duration(Duration::from_millis(280))
            .easing(animation::Easing::EaseOutCubic)
            .go(true, now);
    }

    fn go(&mut self, page: Page) {
        if self.page != page {
            let way = sideways(page.place().cmp(&self.page.place()));
            self.page = page;
            self.arrive(way);
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut all = Vec::new();
        // Frames are asked for only while something moves.
        if self.arrival.is_animating(self.frame) {
            all.push(iced::window::frames().map(Message::Frame));
        }
        if self
            .sitting
            .as_ref()
            .is_some_and(|s| matches!(s.phase, Phase::Running | Phase::Asking))
        {
            all.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        }
        // The bar of the lab moves on by itself.
        if matches!(self.lab_state, LabState::Busy(_)) {
            all.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        }
        if self.installing {
            all.push(iced::time::every(Duration::from_secs(3)).map(|_| Message::LabPoll));
        }
        let open = match self.page {
            Page::Exam => self.sitting.as_ref().and_then(|s| s.works.get(s.at)),
            Page::Task => self.work.as_ref(),
            _ => None,
        };
        // A task with a terminal needs the keys for the terminal.
        if open.is_some_and(|w| w.task.kind() == Kind::Question) {
            all.push(iced::keyboard::listen().filter_map(key));
        }
        if let Some(terminal) = &self.terminal {
            all.push(terminal.subscription().map(Message::Terminal));
        }
        Subscription::batch(all)
    }

    /// Reads the tips for the exam that is chosen, in the language of the window.
    fn read_tips(&mut self) {
        let words = crate::tips::of(&self.exam, self.language);
        self.tips = markdown::parse(&apart(&words)).collect();
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => {
                if page == Page::ExamIntro {
                    self.read_tips();
                }
                self.go(page);
            }
            Message::Exam(id) => {
                let place = |id: &str| self.curriculum.exams.iter().position(|e| e.id == id);
                let way = sideways(place(&id).cmp(&place(&self.exam)));
                self.exam = id;
                self.part = None;
                self.find.clear();
                self.page = Page::Practice;
                self.arrive(way);
            }
            Message::ExamFor(id) => {
                self.exam = id;
                self.read_tips();
                self.part = None;
                self.find.clear();
            }
            Message::Part(part) => {
                self.part = Some(part).filter(|p| self.part.as_ref() != Some(p));
            }
            Message::Find(words) => self.find = words,
            Message::Filter(filter) => self.filter = filter,
            Message::Fold(part) => {
                if !self.folded.remove(&part) {
                    self.folded.insert(part);
                }
            }
            Message::Drag => return iced::window::oldest().and_then(iced::window::drag),
            Message::Zoom => {
                return iced::window::oldest().and_then(iced::window::toggle_maximize);
            }
            Message::Open(id) => {
                if let Some(task) = self.library.get(&id) {
                    self.work = Some(Work::new(task, &Seed::fresh(), self.language));
                    self.go(Page::Task);
                }
            }
            Message::Random => {
                if let Some(id) = self.any(&self.exam, None, None) {
                    self.asked.insert(id.clone());
                    return self.update(Message::Open(id));
                }
            }
            Message::Next => {
                if let Some(id) = self.work.as_ref().and_then(|w| self.another(w)) {
                    self.asked.insert(id.clone());
                    // The next page comes in like any other.
                    self.arrive(AHEAD);
                    return self.update(Message::Open(id));
                }
            }
            Message::Number(n) => {
                let known = self.open_work_mut().map_or(0, |w| w.task.choices.len());
                if n < known {
                    return self.update(Message::Pick(n));
                }
            }
            Message::Enter if self.page == Page::Task => {
                let answered = self.work.as_ref().is_some_and(|w| w.answered.is_some());
                return self.update(if answered {
                    Message::Next
                } else {
                    Message::Answer
                });
            }
            Message::Enter => {}
            Message::Language(language) => {
                self.language = language;
                self.read_tips();
                let sitting = self.sitting.iter_mut().flat_map(|s| &mut s.works);
                for work in self.work.iter_mut().chain(sitting) {
                    work.reading = Reading::of(&work.task.words(language));
                }
                language
                    .code()
                    .clone_into(&mut self.progress.settings.language);
                self.save();
            }
            Message::Theme(dark) => {
                self.dark = dark;
                self.progress.settings.light = !self.dark;
                self.save();
            }
            Message::Scale(_)
            | Message::TerminalSize(_)
            | Message::Calm(_)
            | Message::Quiet(_)
            | Message::Ask(_)
            | Message::Do(_) => return self.update_settings(message),
            Message::UpdateLook
            | Message::UpdateFound(_)
            | Message::UpdateGet
            | Message::UpdateShare(_)
            | Message::UpdateDone(_)
            | Message::Restart => return self.update_version(message),
            Message::Link(url) => {
                // Only pages: a task must not be able to open anything else.
                if url.starts_with("https://")
                    && let Err(e) = open::that_detached(&url)
                {
                    self.notice = Some(e.to_string());
                }
            }
            Message::Dismiss => self.notice = None,
            Message::Trouble(what) => self.notice = Some(what),
            Message::Frame(at) => self.frame = at,
            Message::Tick => {
                self.now = seconds();
                if self
                    .sitting
                    .as_ref()
                    .is_some_and(|s| s.clock.over(self.now))
                {
                    return self.update(Message::Grade);
                }
            }
            Message::Terminal(message) => {
                if let Some(terminal) = &mut self.terminal {
                    return terminal.update(message).map(Message::Terminal);
                }
            }
            Message::TerminalOpen => self.open_terminal(),
            Message::LabFound(_)
            | Message::LabInstall
            | Message::LabPoll
            | Message::LabUp
            | Message::LabStep(_)
            | Message::LabReady(_)
            | Message::LabStop
            | Message::LabLook => return self.update_lab(message),
            Message::Begin
            | Message::ExamReady(_)
            | Message::Turn(_)
            | Message::Flag
            | Message::Finish(_)
            | Message::Grade
            | Message::Graded(_) => return self.update_exam(message),
            Message::Tab(_)
            | Message::Hint
            | Message::Peek
            | Message::Start
            | Message::Prepared(..)
            | Message::Check
            | Message::Checked(..)
            | Message::Pick(_)
            | Message::Answer
            | Message::Retry => return self.update_task(message),
        }
        Task::none()
    }

    fn open_terminal(&mut self) {
        self.terminals += 1;
        match Terminal::open(
            self.terminals,
            self.lab.shell(),
            self.progress.settings.terminal,
        ) {
            Ok(terminal) => self.terminal = Some(terminal),
            Err(e) => self.notice = Some(e),
        }
    }

    /// Another question of the same exam, drawn at random.
    pub fn another(&self, work: &Work) -> Option<String> {
        let exam = work.task.topics.first()?.split('/').next()?;
        self.any(exam, Some(Kind::Question), Some(&work.task.id))
    }

    /// A finished task drawn at random. Those that did not come up yet go first, then those that
    /// are not solved, and only then all of them.
    fn any(&self, exam: &str, kind: Option<Kind>, but: Option<&str>) -> Option<String> {
        let all: Vec<&Exercise> = self
            .library
            .of(exam)
            .filter(|t| t.needs.is_empty())
            .filter(|t| kind.is_none_or(|k| t.kind() == k) && but != Some(t.id.as_str()))
            .collect();
        let open = |t: &&Exercise| !self.progress.solved(&t.id);
        let fresh = |t: &&Exercise| open(t) && !self.asked.contains(&t.id);
        let seed = Seed::fresh();
        let least = |some: &mut dyn Iterator<Item = &Exercise>| {
            some.min_by_key(|t| seed.number(&t.id))
                .map(|t| t.id.clone())
        };
        least(&mut all.iter().copied().filter(fresh))
            .or_else(|| least(&mut all.iter().copied().filter(open)))
            .or_else(|| least(&mut all.iter().copied()))
    }

    fn update_settings(&mut self, message: Message) -> Task<Message> {
        let settings = &mut self.progress.settings;
        match message {
            Message::Scale(percent) => settings.scale = percent,
            Message::Quiet(quiet) => settings.quiet = quiet,
            Message::Calm(calm) => {
                settings.calm = calm;
                crate::smooth::keep_still(calm);
            }
            Message::TerminalSize(size) => {
                settings.terminal = size;
                if let Some(terminal) = &mut self.terminal {
                    terminal.resize(size);
                }
            }
            Message::Ask(sure) => {
                self.sure = sure;
                return Task::none();
            }
            Message::Do(Sure::ForgetProgress) => {
                self.sure = None;
                self.progress.tasks.clear();
                self.progress.exams.clear();
                self.asked.clear();
            }
            Message::Do(Sure::DeleteLab) => {
                self.sure = None;
                self.terminal = None;
                self.lab_state = LabState::Unknown;
                let lab = Arc::clone(&self.lab);
                let w = self.words();
                return on_thread(move |tell| {
                    if let Err(e) = lab.delete() {
                        say(tell, Message::Trouble(w.trouble(&e)));
                    }
                    say(tell, Message::LabFound(find_lab()));
                });
            }
            _ => {}
        }
        self.save();
        Task::none()
    }

    fn update_version(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UpdateLook => {
                self.updates = Update::Looking;
                return on_thread(|tell| {
                    let found = kubatlas_update::find(kubatlas_update::LATEST);
                    say(tell, Message::UpdateFound(found.map_err(|e| e.to_string())));
                });
            }
            Message::UpdateFound(Ok(release)) => {
                self.updates = if release.newer_than(env!("CARGO_PKG_VERSION")) {
                    Update::Found(release)
                } else {
                    Update::Latest
                };
            }
            Message::UpdateFound(Err(e)) => self.updates = Update::Failed(e),
            Message::UpdateGet => {
                let Update::Found(release) = &self.updates else {
                    return Task::none();
                };
                let release = release.clone();
                let Some(target) = kubatlas_update::installed() else {
                    self.updates = Update::Failed(kubatlas_update::Error::NotOurs.to_string());
                    return Task::none();
                };
                self.updates = Update::Coming(0.0);
                return on_thread(move |tell| {
                    let from = kubatlas_update::LATEST;
                    let done = kubatlas_update::install(from, &release, &target, &mut |share| {
                        say(tell, Message::UpdateShare(share));
                    });
                    say(tell, Message::UpdateDone(done.map_err(|e| e.to_string())));
                });
            }
            Message::UpdateShare(share) => self.updates = Update::Coming(share),
            Message::UpdateDone(Ok(())) => self.updates = Update::Ready,
            Message::UpdateDone(Err(e)) => self.updates = Update::Failed(e),
            Message::Restart => match restart() {
                Ok(()) => return iced::exit(),
                Err(e) => self.notice = Some(e.to_string()),
            },
            _ => {}
        }
        Task::none()
    }

    fn update_lab(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        match message {
            Message::LabFound(state) => {
                self.lab_state = state;
                if self.installing && state != LabState::Missing {
                    self.installing = false;
                    return self.update_lab(Message::LabUp);
                }
                if state == LabState::Running && self.terminal.is_none() {
                    // It may have been made by an older version, or not have come up fully.
                    return self.update_lab(Message::LabUp);
                }
            }
            Message::LabPoll if self.installing => return look_for_lab(),
            Message::LabInstall => return self.install(),
            Message::LabLook => {
                self.lab_state = LabState::Unknown;
                return look_for_lab();
            }
            Message::LabUp => {
                self.lab_state = LabState::Busy(Step::Machine);
                self.lab_since = Instant::now();
                let lab = Arc::clone(&self.lab);
                return on_thread(move |tell| {
                    let done = lab.up(&mut |step| say(tell, Message::LabStep(step)));
                    say(tell, Message::LabReady(done.map_err(|e| w.trouble(&e))));
                });
            }
            Message::LabStep(step) => {
                self.lab_state = LabState::Busy(step);
                self.lab_since = Instant::now();
            }
            Message::LabReady(Ok(())) => {
                self.lab_state = LabState::Running;
                self.open_terminal();
            }
            Message::LabReady(Err(e)) => {
                self.notice = Some(e);
                return self.update_lab(Message::LabLook);
            }
            Message::LabStop => {
                self.terminal = None;
                self.lab_state = LabState::Unknown;
                let lab = Arc::clone(&self.lab);
                return on_thread(move |tell| {
                    let state = match lab.host().stop() {
                        Ok(()) => LabState::Stopped,
                        Err(_) => find_lab(),
                    };
                    say(tell, Message::LabFound(state));
                });
            }
            _ => {}
        }
        Task::none()
    }

    /// Whether the files of a lab came with the program.
    pub fn lab_inside(&self) -> bool {
        self.lab.supply().is_some()
    }

    /// Starts the installer of Multipass that came with the program, or opens the page to get it.
    fn install(&mut self) -> Task<Message> {
        self.installing = true;
        if cfg!(target_os = "linux") {
            // The system asks for the password in a window of its own.
            return on_thread(|tell| {
                let time = Duration::from_secs(15 * 60);
                let done = kubatlas_lab::run("snap", &["install", "multipass"], "", time);
                if !done.is_ok_and(|out| out.code == 0) {
                    say(tell, Message::Link(MULTIPASS.into()));
                }
            });
        }
        let opened = match self.lab.supply().and_then(Supply::installer) {
            Some(file) => open::that_detached(file),
            None => open::that_detached(MULTIPASS),
        };
        if let Err(e) = opened {
            self.installing = false;
            self.notice = Some(e.to_string());
        }
        Task::none()
    }

    /// How far the making of the lab is, from 0 to 1. Within a step nobody knows, so it goes on
    /// ever more slowly.
    pub fn lab_share(&self, step: Step) -> f32 {
        let (from, to, usual) = match step {
            Step::Machine => (0.0, 0.55, 60.0),
            Step::Kubernetes => (0.55, 0.8, 30.0),
            Step::Settling => (0.8, 0.98, 30.0),
            Step::Ready => (1.0, 1.0, 1.0),
        };
        let gone = self.lab_since.elapsed().as_secs_f32() / usual;
        from + (to - from) * (1.0 - (-gone).exp())
    }

    fn update_task(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        let sitting = self.page == Page::Exam;
        let lab = Arc::clone(&self.lab);
        match &message {
            Message::Start | Message::Check if self.busy => return Task::none(),
            Message::Start | Message::Check => self.busy = true,
            Message::Prepared(id, _) | Message::Checked(id, _) => {
                self.busy = false;
                if self.work.as_ref().is_none_or(|w| w.task.id != *id) {
                    return Task::none();
                }
            }
            _ => {}
        }
        let Some(work) = self.open_work_mut() else {
            return Task::none();
        };
        match message {
            Message::Pick(choice) if work.answered.is_none() => work.pick(choice),
            // The rest would help, and an exam gives no help.
            _ if sitting => {}
            Message::Tab(tab) => work.tab = tab,
            Message::Hint => work.hints = (work.hints + 1).min(work.reading.hints.len()),
            Message::Peek => {
                work.solution_shown = true;
                let id = work.task.id.clone();
                self.progress.peeked(&id);
                self.save();
            }
            Message::Start => {
                work.stage = Stage::Preparing;
                work.report = None;
                work.tab = Tab::Task;
                let task = &work.task;
                let (id, setup, cleanup) =
                    (task.id.clone(), task.setup.clone(), task.cleanup.clone());
                return on_thread(move |tell| {
                    let done = lab.prepare(&setup, &cleanup).map_err(|e| w.trouble(&e));
                    say(tell, Message::Prepared(id, done));
                });
            }
            Message::Prepared(_, done) => {
                work.stage = if done.is_ok() {
                    Stage::Working
                } else {
                    Stage::Fresh
                };
                self.notice = done.err();
            }
            Message::Check => {
                work.stage = Stage::Checking;
                let task = work.task.clone();
                return on_thread(move |tell| {
                    let report = grade(&lab, &task, PATIENCE).map_err(|e| w.trouble(&e));
                    say(tell, Message::Checked(task.id, report));
                });
            }
            Message::Checked(_, Ok(report)) => {
                work.stage = Stage::Working;
                let unsure = report.unsure();
                work.report = Some(report);
                work.tab = Tab::Result;
                let (id, points) = (work.task.id.clone(), work.points());
                // A cluster that did not answer is no attempt of the learner.
                if !unsure {
                    self.progress.checked(&id, percent(points), seconds());
                    self.save();
                }
                self.arrive(BELOW);
            }
            Message::Checked(_, Err(e)) => {
                work.stage = Stage::Working;
                self.notice = Some(e);
            }
            Message::Answer if !work.picked.is_empty() => {
                let points = work.points();
                work.answered = Some(points.earned == points.total);
                let id = work.task.id.clone();
                self.progress.checked(&id, percent(points), seconds());
                self.save();
                self.arrive(BELOW);
            }
            Message::Retry => {
                work.answered = None;
                work.picked.clear();
            }
            _ => {}
        }
        Task::none()
    }

    fn update_exam(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        let lab = Arc::clone(&self.lab);
        if matches!(message, Message::Begin) {
            return self.begin();
        }
        let Some(sitting) = &mut self.sitting else {
            return Task::none();
        };
        match message {
            Message::Turn(to) if to < sitting.works.len() => {
                let way = sideways(to.cmp(&sitting.at));
                sitting.at = to;
                self.arrive(way);
            }
            Message::Flag => {
                if !sitting.flags.remove(&sitting.at) {
                    sitting.flags.insert(sitting.at);
                }
            }
            Message::Finish(ask) if matches!(sitting.phase, Phase::Running | Phase::Asking) => {
                sitting.phase = if ask { Phase::Asking } else { Phase::Running };
            }
            Message::Grade if matches!(sitting.phase, Phase::Running | Phase::Asking) => {
                sitting.phase = Phase::Grading;
                let tasks: Vec<Exercise> = sitting.works.iter().map(|w| w.task.clone()).collect();
                return on_thread(move |tell| {
                    let reports: Result<Vec<_>, _> = tasks
                        .iter()
                        .map(|t| match t.kind() {
                            Kind::Question => Ok(None),
                            Kind::Task => grade(&lab, t, Duration::ZERO).map(Some),
                        })
                        .collect();
                    say(tell, Message::Graded(reports.map_err(|e| w.trouble(&e))));
                });
            }
            Message::Graded(Ok(reports)) => {
                for (work, report) in sitting.works.iter_mut().zip(reports) {
                    work.report = report;
                }
                self.close_exam();
            }
            Message::Graded(Err(e)) => {
                // The work is still in the cluster: it can be checked again.
                sitting.phase = Phase::Asking;
                self.notice = Some(e);
            }
            Message::ExamReady(done) => match done {
                Ok(()) => {
                    sitting.phase = Phase::Running;
                    self.now = seconds();
                    sitting.clock.started = self.now;
                }
                Err(e) => {
                    self.sitting = None;
                    self.notice = Some(e);
                    self.go(Page::ExamIntro);
                }
            },
            _ => {}
        }
        Task::none()
    }

    fn begin(&mut self) -> Task<Message> {
        let w = self.words();
        let Some(exam) = self.current_exam() else {
            return Task::none();
        };
        let seed = Seed::fresh();
        let works: Vec<Work> = draw(&self.library, exam, &seed)
            .into_iter()
            .map(|t| Work::new(t, &seed, self.language))
            .collect();
        if works.is_empty() {
            return Task::none();
        }
        let setups: Vec<(String, String)> = works
            .iter()
            .map(|w| (w.task.setup.clone(), w.task.cleanup.clone()))
            .collect();
        let tasks = exam.kind == ExamKind::Tasks;
        self.sitting = Some(Sitting {
            exam: exam.id.clone(),
            clock: Clock {
                started: seconds(),
                seconds: u64::from(minutes_for(exam, works.len())) * 60,
            },
            seed,
            works,
            at: 0,
            flags: BTreeSet::new(),
            phase: Phase::Preparing,
        });
        // An exam starts in a cluster of its own; an open task is over.
        self.work = None;
        self.go(Page::Exam);
        let lab = Arc::clone(&self.lab);
        on_thread(move |tell| {
            let done = if tasks {
                lab.prepare_all(setups.iter().map(|(s, c)| (s.as_str(), c.as_str())))
                    .map_err(|e| w.trouble(&e))
            } else {
                Ok(())
            };
            say(tell, Message::ExamReady(done));
        })
    }

    fn close_exam(&mut self) {
        let Some(sitting) = &mut self.sitting else {
            return;
        };
        let Some(exam) = self.curriculum.exam(&sitting.exam) else {
            return;
        };
        let results: Vec<(&Exercise, Points)> = sitting
            .works
            .iter()
            .map(|w| (&w.task, w.points()))
            .collect();
        let result = score(exam, &results);
        let now = seconds();
        for work in &sitting.works {
            if work.report.is_some() || !work.picked.is_empty() {
                self.progress
                    .checked(&work.task.id, percent(work.points()), now);
            }
        }
        self.progress.exams.push(ExamRecord {
            exam: sitting.exam.clone(),
            seed: sitting.seed.0.clone(),
            finished: now,
            took: now
                .saturating_sub(sitting.clock.started)
                .min(sitting.clock.seconds),
            percent: result.percent,
            passed: result.passed,
            domains: result.domains.clone(),
        });
        sitting.phase = Phase::Done(result);
        self.save();
        self.arrive(BELOW);
    }

    /// Finished tasks of an exam: how many there are and how many are solved.
    pub fn standing(&self, exam: &str) -> (usize, usize) {
        self.library.of(exam).fold((0, 0), |(all, solved), t| {
            (all + 1, solved + usize::from(self.progress.solved(&t.id)))
        })
    }
}

/// A shorter exam has less time, in the proportion of the real one.
fn minutes_for(exam: &Exam, count: usize) -> u32 {
    if count >= exam.length {
        exam.minutes
    } else {
        (exam.minutes * u32::try_from(count).unwrap_or(0))
            .div_ceil(u32::try_from(exam.length).unwrap_or(1).max(1))
    }
}

fn find_lab() -> LabState {
    match Multipass::default().state() {
        Ok(State::Absent) => LabState::Absent,
        Ok(State::Stopped) => LabState::Stopped,
        Ok(State::Running) => LabState::Running,
        Err(_) => LabState::Missing,
    }
}

fn look_for_lab() -> Task<Message> {
    on_thread(|tell| say(tell, Message::LabFound(find_lab())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::with(Library::built_in().unwrap())
    }

    fn send(app: &mut App, message: Message) {
        // What would run on a thread is not run: tests say themselves how it ended.
        drop(app.update(message));
    }

    #[test]
    fn a_question_is_answered_once() {
        let mut app = app();
        send(&mut app, Message::Open("kcna-memory-of-the-cluster".into()));
        send(&mut app, Message::Answer);
        assert_eq!(
            app.work.as_ref().unwrap().answered,
            None,
            "nothing was picked"
        );
        // The answers stand in another order every time.
        let right = *app.work.as_ref().unwrap().right_answers().first().unwrap();
        let other = (right + 1) % 4;
        send(&mut app, Message::Pick(other));
        send(&mut app, Message::Pick(right));
        send(&mut app, Message::Answer);
        assert_eq!(app.work.as_ref().unwrap().answered, Some(true));
        send(&mut app, Message::Pick(other));
        assert!(
            app.work.as_ref().unwrap().picked.contains(&right),
            "it is answered already"
        );
        send(&mut app, Message::Enter);
        let next = app.work.as_ref().unwrap();
        assert!(next.task.id.starts_with("kcna-") && next.task.id != "kcna-memory-of-the-cluster");
        assert_eq!(next.answered, None);
        assert!(app.progress.solved("kcna-memory-of-the-cluster"));
    }

    #[test]
    fn every_question_comes_up_once_before_any_comes_again() {
        let mut app = app();
        app.exam = "kcsa".into();
        send(&mut app, Message::Random);
        let all = app.library.of("kcsa").count();
        let mut order = vec![app.work.as_ref().unwrap().task.id.clone()];
        for _ in 1..all {
            send(&mut app, Message::Next);
            order.push(app.work.as_ref().unwrap().task.id.clone());
        }
        let seen: BTreeSet<_> = order.iter().collect();
        assert_eq!(seen.len(), all, "{order:?}");
        let mut listed: Vec<_> = app.library.of("kcsa").map(|t| t.id.clone()).collect();
        listed.retain(|id| seen.contains(id));
        assert_ne!(order, listed, "not in the order of the list");
        // When all have come up, it goes on.
        send(&mut app, Message::Next);
        assert_ne!(app.work.as_ref().unwrap().task.id, order[all - 1]);
    }

    #[test]
    fn signs_beside_code_are_told_apart_from_it() {
        assert_eq!(apart("a (`b`), c"), "a (\u{2060}`b`\u{2060}), c");
        assert_eq!(apart("a `b` c\n"), "a `b` c\n");
        let code = "```bash\necho `x`.\n```\n";
        assert_eq!(apart(code), code);
    }

    #[test]
    fn a_dead_cluster_is_no_attempt() {
        use kubatlas_grader::{Outcome, Verdict};
        let mut app = app();
        send(&mut app, Message::Open("cka-quiet-storefront".into()));
        let report = |verdict| Report {
            outcomes: vec![Outcome {
                name: "x".into(),
                points: 1,
                verdict,
            }],
        };
        send(
            &mut app,
            Message::Checked(
                "cka-quiet-storefront".into(),
                Ok(report(Verdict::Unknown("no".into()))),
            ),
        );
        assert!(app.progress.tasks.is_empty());
        send(
            &mut app,
            Message::Checked("another".into(), Ok(report(Verdict::Passed))),
        );
        assert!(app.progress.tasks.is_empty());
        send(
            &mut app,
            Message::Checked("cka-quiet-storefront".into(), Ok(report(Verdict::Passed))),
        );
        assert_eq!(app.progress.tasks["cka-quiet-storefront"].tries, 1);
    }

    #[test]
    fn an_exam_gives_no_help_and_ends_by_itself() {
        let mut app = app();
        send(&mut app, Message::Begin);
        assert!(app.sitting_now());
        send(&mut app, Message::ExamReady(Ok(())));
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Running);
        send(&mut app, Message::Peek);
        send(&mut app, Message::Hint);
        let work = app.open_work().unwrap();
        assert!(!work.solution_shown && work.hints == 0);
        app.sitting.as_mut().unwrap().clock.started = 0;
        send(&mut app, Message::Tick);
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Grading);
        let count = app.sitting.as_ref().unwrap().works.len();
        send(&mut app, Message::Graded(Ok(vec![None; count])));
        assert!(matches!(
            app.sitting.as_ref().unwrap().phase,
            Phase::Done(_)
        ));
        assert_eq!(app.progress.exams.len(), 1);
        assert!(!app.progress.exams[0].passed);
    }

    #[test]
    fn a_short_exam_has_less_time() {
        let app = app();
        let exam = app.curriculum.exam("cka").unwrap();
        assert_eq!(minutes_for(exam, 17), 120);
        assert_eq!(minutes_for(exam, 8), 57);
        assert_eq!(minutes_for(exam, 0), 0);
    }
}
