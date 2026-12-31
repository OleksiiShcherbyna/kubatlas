//! What the window knows and what happens in it.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as Order};
use std::time::{Duration, Instant};

use iced::widget::markdown;
use iced::{Animation, Rectangle, Subscription, Task, Theme, Vector, animation};
use kubatlas_content::{
    Curriculum, Exam, ExamKind, Kind, Language, Level, Library, Need, Seed, Subject,
    Task as Exercise, Translation, own,
};
use kubatlas_exam::{Clock, Measure, Points, Score, draw, namespaces, score, sit};
use kubatlas_grader::{Report, grade, grade_before, grade_telling};
#[cfg(test)]
use kubatlas_lab::Local as Machine;
#[cfg(not(test))]
use kubatlas_lab::Machine;
use kubatlas_lab::{Extra, Host, Lab, State, Step, Supply};
use kubatlas_store::{Closing, ExamRecord, Progress, Store};
use kubatlas_update::Release;
use tokio::sync::mpsc::Sender;

use crate::course::{Course, Leg};
use crate::shell::{self, Terminal};
use crate::words::{self, Words};

/// How long a check waits for pods that are still starting.
const PATIENCE: Duration = Duration::from_secs(20);
/// The same at the end of an exam, where many tasks are looked at.
const LAST_MINUTE: Duration = Duration::from_secs(8);

/// Where Multipass can be had.
pub const MULTIPASS: &str = "https://canonical.com/multipass/install";

/// What is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Lessons to read.
    Book,
    Practice,
    Task,
    ExamIntro,
    Exam,
    /// Short commands from memory.
    Drill,
    /// Lessons to watch.
    Videos,
    Progress,
    Settings,
}

impl Page {
    /// Where it lies from left to right: a task lies behind the list it is opened from.
    fn place(self) -> u8 {
        match self {
            Self::Book => 0,
            Self::Practice => 1,
            Self::Task => 2,
            Self::ExamIntro => 3,
            Self::Exam => 4,
            Self::Drill => 5,
            Self::Videos => 6,
            Self::Progress => 7,
            Self::Settings => 8,
        }
    }
}

const AHEAD: Vector = Vector::new(18.0, 0.0);
const BELOW: Vector = Vector::new(0.0, 8.0);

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
    /// It is being switched off.
    Leaving,
    /// It is being deleted.
    Going,
}

/// Docker and Go for the tasks about them, fetched before they are asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stock {
    Unknown,
    Coming,
    There,
}

/// What goes on by itself as soon as the lab is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Then {
    /// This task.
    Task(String),
    Exam,
}

/// How far the preparation of a task of an exam is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ready {
    Not,
    Yes,
    /// It could not be prepared and does not count.
    Failed,
}

/// The pages beside a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Lesson,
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

/// How far the closing of the window is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    No,
    /// Whether the cluster is to be turned off as well; `true`: and every time from now on.
    Asking(bool),
    /// It closes as soon as the cluster is off.
    Stopping,
}

/// How far the work on a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fresh,
    Preparing,
    Working,
    Checking,
}

/// How long day takes to turn into night, and a number to count up.
const TURN: Duration = Duration::from_millis(180);
const COUNT: Duration = Duration::from_millis(400);

fn part_of(since: Instant, now: Instant, whole: Duration) -> f32 {
    let gone = now.saturating_duration_since(since).as_secs_f32();
    (gone / whole.as_secs_f32()).min(1.0)
}

/// Gives commands lines of their own where a line of text ends with them, as in "Rights: `a`, `b`."
/// Within a sentence something this long cannot be read.
fn lifted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        match commands_at_end(line).filter(|_| !fenced) {
            Some((words, commands)) => {
                // What belongs to a point of a list stands as far in as its words.
                let start = line.trim_start();
                let sign = start.split_once(' ').map_or("", |(s, _)| s);
                let number = sign
                    .strip_suffix('.')
                    .is_some_and(|n| n.parse::<u8>().is_ok());
                let point = matches!(sign, "-" | "*") || number;
                let inner = if point { sign.len() + 1 } else { 0 };
                let room = " ".repeat(line.len() - start.len() + inner);
                out.push_str(words);
                out.push_str(&format!("\n{room}```\n"));
                for command in commands {
                    out.push_str(&format!("{room}{command}\n"));
                }
                out.push_str(&format!("{room}```\n"));
            }
            None => out.push_str(line),
        }
    }
    out
}

/// The words up to a colon and the commands after it, when nothing else follows and they are long.
fn commands_at_end(line: &str) -> Option<(&str, Vec<&str>)> {
    if line.starts_with('|') {
        return None;
    }
    let end = line.trim_end();
    let mut rest = end.strip_suffix('.').unwrap_or(end);
    let mut commands = Vec::new();
    loop {
        let (before, command) = rest.strip_suffix('`')?.rsplit_once('`')?;
        commands.insert(0, command);
        rest = before.trim_end();
        if rest.ends_with(':') {
            break;
        }
        rest = rest.strip_suffix(',')?;
    }
    let long = |c: &&str| c.contains(' ') && c.chars().count() > 24;
    // An odd number of marks before them means that the colon was within code.
    let whole = rest.matches('`').count().is_multiple_of(2);
    (whole && commands.iter().any(long)).then_some((rest, commands))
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
        let read = |text: &str| markdown::parse(&crate::view::apart(&lifted(text))).collect();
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
    /// The tree it is done on, where it has one.
    pub trial: Option<crate::board::Board>,
    pub reading: Reading,
    pub solution: Vec<crate::code::Step>,
    /// What the learner typed, once it was right. Empty until then.
    pub typed: Vec<crate::code::Step>,
    /// What the lines tell about it.
    pub review: crate::review::Review,
    pub tab: Tab,
    pub hints: usize,
    pub solution_shown: bool,
    pub stage: Stage,
    pub report: Option<Report>,
    /// What the checks said before anything was done.
    pub before: Option<Report>,
    /// The objects of the cluster before the work, and what has become of them since.
    pub shot: Option<kubatlas_lab::Shot>,
    pub changes: Vec<kubatlas_lab::Change>,
    pub moment: Moment,
    pub ready: Ready,
    /// When the work on it began, in seconds since 1970, and how long it took.
    pub began: Option<u64>,
    pub took: Option<u64>,
    pub picked: BTreeSet<usize>,
    pub answered: Option<bool>,
    /// In an exam: how many seconds it was on screen, and whether its solution is shown afterwards.
    pub spent: u64,
    pub unfolded: bool,
}

impl Work {
    pub fn new(task: &Exercise, seed: &Seed, language: Language) -> Self {
        Self::of(task.drawn(seed), language)
    }

    /// A task whose names and numbers are drawn already.
    pub fn of(task: Exercise, language: Language) -> Self {
        Self {
            reading: Reading::of(&task.words(language)),
            solution: crate::code::steps(&task.solution_in(language)),
            typed: Vec::new(),
            review: crate::review::Review::default(),
            tab: Tab::Task,
            hints: 0,
            solution_shown: false,
            stage: Stage::Fresh,
            report: None,
            before: None,
            shot: None,
            changes: Vec::new(),
            moment: Moment::Not,
            ready: Ready::Not,
            began: None,
            took: None,
            picked: BTreeSet::new(),
            answered: None,
            spent: 0,
            unfolded: false,
            trial: None,
            task,
        }
    }

    /// The same on its tree, if it has one.
    pub fn on_tree(
        mut self,
        trials: &BTreeMap<String, kubatlas_content::lesson::Tree>,
        language: Language,
    ) -> Self {
        let tree = trials.get(&self.task.id);
        self.trial = tree.and_then(|t| crate::board::Board::new(t, language));
        self
    }

    /// It is prepared, or is being prepared, and not solved yet.
    fn in_the_cluster(&self) -> bool {
        self.trial.is_none()
            && self.task.kind() == Kind::Task
            && match self.stage {
                Stage::Fresh => false,
                Stage::Working => self.took.is_none(),
                Stage::Preparing | Stage::Checking => true,
            }
    }

    pub fn right_answers(&self) -> BTreeSet<usize> {
        let right = self.task.choices.iter().enumerate();
        right.filter(|(_, c)| c.correct).map(|(i, _)| i).collect()
    }

    /// The cluster was looked at, and nothing is better than it was at the start.
    pub fn untouched(&self) -> bool {
        match (&self.before, &self.report) {
            (Some(before), Some(now)) => !now.beyond(before),
            _ => false,
        }
    }

    pub fn points(&self) -> Points {
        if let Some(board) = &self.trial {
            return Points {
                earned: u32::from(board.won),
                total: 1,
            };
        }
        match self.task.kind() {
            Kind::Question => Points {
                earned: u32::from(self.picked == self.right_answers()),
                total: 1,
            },
            Kind::Task if self.untouched() => Points {
                earned: 0,
                total: self.task.points(),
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
    /// The first task is there. The clock stands still until somebody starts it.
    Ready,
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
    /// Only the mistakes of another one: it does not count as an exam.
    pub again: bool,
    /// Set when no more tasks need to be prepared.
    stop: Arc<AtomicBool>,
}

impl Drop for Sitting {
    fn drop(&mut self) {
        self.stop.store(true, Order::Relaxed);
    }
}

/// Whether the cluster of a task was kept as it was at some moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    Not,
    Keeping,
    Kept,
    Returning,
}

/// How far looking after the lab has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Care {
    Not,
    Looking,
    Done(Vec<(kubatlas_lab::Part, kubatlas_lab::Condition)>),
}

/// Whether an example types a command of OpenTofu, which comes to the lab only when it is wanted.
fn asks_for_tofu(code: &str) -> bool {
    code.lines().any(|l| l.trim_start().starts_with("tofu "))
}

/// What the lab calls the thing a task needs.
pub fn extra(need: &Need) -> Extra {
    match need {
        Need::Docker => Extra::Docker,
        Need::Go => Extra::Go,
        Need::Istio => Extra::Istio,
        Need::Kyverno => Extra::Kyverno,
        Need::CertManager => Extra::CertManager,
        Need::Falco => Extra::Falco,
        Need::Prometheus => Extra::Prometheus,
        Need::Grafana => Extra::Grafana,
        Need::Cilium => Extra::Cilium,
        Need::Argo => Extra::Argo,
        Need::Kueue => Extra::Kueue,
        Need::Tofu => Extra::Tofu,
    }
}

/// Everything the window knows.
pub struct App {
    pub library: Arc<Library>,
    pub curriculum: Curriculum,
    pub progress: Progress,
    store: Option<Store>,
    /// A task from a file, before it is taken in.
    pub offered: Option<Box<Exercise>>,
    pub language: Language,
    pub dark: bool,
    pub page: Page,
    pub exam: String,
    lab: Arc<Lab<Machine>>,
    pub lab_state: LabState,
    pub terminal: Option<Terminal>,
    terminals: u64,
    pub work: Option<Work>,
    pub sitting: Option<Sitting>,
    pub notice: Option<String>,
    /// The cluster is being prepared or looked at; two at once would disturb each other.
    pub busy: bool,
    /// What tasks need besides the cluster is being fetched, or is there.
    pub stock: Stock,
    /// Whether OpenTofu is in the lab for certain.
    pub tofu: bool,
    pub now: u64,
    pub frame: Instant,
    pub updates: Update,
    pub sure: Option<Sure>,
    pub leave: Leave,
    /// What became of the file with the progress.
    pub carried: Option<&'static str>,
    /// Why the folder of several computers cannot be used just now.
    pub apart: Option<String>,
    /// The task in the list that the keys are at.
    pub marked: Option<String>,
    /// Questions and tasks that came up at random since the program was opened.
    asked: BTreeSet<String>,
    /// When the current step of the lab began.
    pub lab_since: Instant,
    /// What waits for the lab.
    pub then: Option<Then>,
    /// The card about the lab is open.
    pub lab_card: bool,
    /// The list of languages is open.
    pub languages: bool,
    /// The list of everything that can be learned is open.
    pub courses: bool,
    /// The documentation that is allowed at the exam is listed.
    pub books: bool,
    /// The piece of code that has just been copied, and when.
    pub copied: Option<(String, u64)>,
    /// Multipass is being installed; as soon as it is there the lab is made.
    pub installing: bool,
    /// The cluster did not come up just now.
    tired: bool,
    /// The task that stands in the cluster while another one is looked at.
    aside: Option<Work>,
    pub care: Care,
    /// Docker could be used, and Multipass is not there.
    pub docker_there: bool,
    /// How much memory the lab has, in gigabytes, where that can be chosen.
    pub memory: Option<u32>,
    /// What is to be tried again when the cluster is there.
    again: Vec<String>,
    /// From a page that is just coming to one that is there.
    pub arrival: Animation<bool>,
    /// From where it comes, in points.
    pub way: Vector,
    /// Not the page comes, only a part of it.
    pub within: bool,
    /// The line between the words and the terminal is being moved.
    pub grabbed: bool,
    /// The terminal has the whole page.
    pub wide: bool,
    /// What is in the cluster, as far as the last look has shown.
    pub sight: Option<kubatlas_lab::Sight>,
    /// So many looks in a row brought nothing.
    pub blind: u32,
    looking: bool,
    /// When it was looked last, and when something was new.
    looked: Instant,
    stirred: Instant,
    /// There is a new rank that has not been looked at.
    pub cheer: bool,
    pub settings_tab: usize,
    /// Tasks that were put together.
    pub course: Option<Course>,
    /// The month that is looked at, while the day of the exam is picked.
    pub calendar: Option<(i32, u32)>,
    /// Every short command, and the round that is on.
    pub drill_book: Vec<kubatlas_content::Drill>,
    /// The topics of the commands, by subject.
    pub drill_topics: BTreeMap<String, Vec<kubatlas_content::drill::Topic>>,
    /// The page of the commands shows all answers instead of the keys.
    pub drill_answers: bool,
    /// The lessons to read, and the one that is open.
    pub lessons: Vec<kubatlas_content::Lesson>,
    /// The tasks that are done on a tree of commits instead of in a terminal.
    pub trials: BTreeMap<String, kubatlas_content::lesson::Tree>,
    pub lesson: Option<crate::book::Open>,
    pub run: Option<crate::drill::Run>,
    /// Which of the first pages is seen.
    pub welcome: Option<usize>,
    /// What the last success has brought.
    pub gain: crate::voyage::Gain,
    /// Since when the numbers of a page count up.
    counting: Instant,
    /// When day turned into night, or the other way.
    turned: Option<Instant>,
    pub filter: Filter,
    /// The part of the exam that is shown alone.
    pub part: Option<String>,
    /// What is good to know before the exam that is chosen.
    pub tips: Vec<markdown::Item>,
    /// What the titles of the tasks are searched for.
    pub find: String,
    /// The lesson that plays, and whether it is large.
    pub film: Option<(kubatlas_content::Video, bool)>,
}

/// Which tasks of an exam are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    ToDo,
    /// What went wrong and is to be done once more.
    Again,
    /// Those that were put together.
    Course,
    Only(Level),
    /// Where practice and questions stand together: one of the two.
    Kind(kubatlas_content::Kind),
}

/// What happens.
#[derive(Debug, Clone)]
pub enum Message {
    /// The breakage of the day.
    Alarm,
    /// The whole way from Linux to the exam, or one course.
    Path(bool),
    Go(Page),
    Filter(Filter),
    /// The first of what is to be done once more.
    Repeat,
    /// Shows this part of the exam alone, or all of them again.
    Part(Option<String>),
    Find(String),
    /// The mark in the list goes this many tasks on.
    Step(i32),
    /// The cross of the window was pressed.
    Close,
    /// Yes or no, or the question is taken back. With the tick for every time.
    Leave(Leave),
    /// The cluster is turned off before, or left on.
    CloseWith(Closing),
    /// What is to happen from now on.
    Closing(Closing),
    /// Progress goes to a file, or comes from one.
    CarryOut,
    CarryIn,
    /// A folder for several computers is to be picked, was picked, or is given up.
    Share,
    Shared(Option<std::path::PathBuf>),
    Unshare,
    /// What the others have done is fetched, and what was done here laid down.
    Meet,
    Met(Result<Box<Progress>, String>),
    /// A task of one's own: chosen, read, taken in or not, deleted; and one to begin with.
    OwnOpen,
    OwnRead(Result<Option<Box<Exercise>>, String>),
    OwnTake(bool),
    OwnDrop(String),
    OwnSample,
    OwnSaved(Result<(), String>),
    /// Where it went, if a file was picked at all.
    CarriedOut(Result<bool, String>),
    CarriedIn(Result<Option<Box<Progress>>, String>),
    /// A lesson is to play in the window, or none any more.
    Film(Option<Box<kubatlas_content::Video>>),
    /// The view of the system is there, or there is none.
    Filmed(Result<(), String>),
    /// Large in the middle, or small in the corner.
    FilmLarge(bool),
    /// It goes on in the browser.
    FilmOutside,
    /// It is written down how far it is.
    FilmKeep,
    /// The window is there, or has another size.
    Resized,
    /// The window has been there for a while and still answers.
    Stands,
    /// The window is to follow the pointer.
    Drag,
    /// The line between the words and the terminal is taken, or let go.
    Grab(bool),
    /// It is moved to this part of the width.
    Split(f32),
    /// The terminal alone, or with the words again.
    Widen,
    /// The live map: there or not, the time to look again, and what was seen.
    Map,
    Look,
    Seen(Result<kubatlas_lab::Sight, String>),
    /// Tasks are to be put together, and the first of them opened.
    SetOut(Leg),
    /// The calendar is opened or closed, turned, and a day in it chosen.
    Calendar(bool),
    Month(i32),
    ExamDay(Option<u64>),
    Drill(crate::drill::Event),
    Lesson(crate::book::Event),
    /// This one of the first pages, or none any more.
    Welcome(Option<usize>),
    /// The solution of a task of a finished exam is shown or hidden.
    Unfold(usize),
    /// A new rank has been seen.
    Cheered,
    /// Another page of the settings.
    SettingsTab(usize),
    /// A shortcut for the task that is open.
    Shortcut(char),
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
    Harder(bool),
    /// The final test on a real machine, or without one.
    Real(bool),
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
    /// Fetches what some tasks need, before they need it.
    Stock,
    Stocked(Result<(), String>),
    /// OpenTofu is there for the example of a lesson that is to be typed.
    TofuThere(String, Result<(), String>),
    /// Find out what is wrong with the lab, and mend it.
    Care,
    Cared(Result<Vec<(kubatlas_lab::Part, kubatlas_lab::Condition)>, String>),
    /// Docker is on this computer and answers.
    DockerThere(bool),
    /// The cluster is to be a container, or a virtual machine.
    InDocker(bool),
    /// How much memory it has, and how much it is to have.
    Memory(Option<u32>),
    GiveMemory(u32),
    LabLook,
    /// Opens or closes the card about the lab.
    LabCard,
    /// Opens or closes the list of everything that can be learned.
    Courses,
    /// Opens or closes the list of the allowed documentation.
    Books,
    /// Opens or closes the list of languages.
    Languages,
    Terminal(shell::Message),
    /// Puts code into the clipboard, or into the terminal.
    Copy(String),
    Type(String),
    TerminalOpen,
    // A task
    Tab(Tab),
    Hint,
    Peek,
    Start,
    /// Which task it was: another one may be open by now.
    Prepared(String, Result<(), String>),
    /// What the checks say before anything is done.
    Before(String, Report),
    /// The objects of the cluster before anything is done, and later what became of them.
    Shot(String, kubatlas_lab::Shot),
    Changes(String, Vec<kubatlas_lab::Change>),
    /// What was typed on the way to a solved task.
    Typed(String, Vec<kubatlas_lab::Typed>),
    /// The cluster is to be kept as it is now, or to become again what was kept.
    Keep,
    Return,
    /// Which task it was, and whether that worked.
    Moved(String, Result<(), String>),
    Check,
    /// What was found so far; it is going to be looked at again.
    Looked(String, Report),
    Checked(String, Result<Report, String>),
    Pick(usize),
    Answer,
    Retry,
    // An exam
    Begin,
    /// Only what went wrong in the exam that is over, with other names.
    BeginAgain,
    ExamReady(Result<(), String>),
    /// The clock of the exam is to run.
    Clock,
    /// The exam is called off before it has begun.
    CallOff,
    /// This task of the exam is prepared, or cannot be.
    Set(String, usize, Option<Report>),
    Turn(usize),
    Flag,
    Finish(bool),
    Grade,
    Graded(Result<Vec<Option<Report>>, String>),
}

/// Runs something slow on a thread of its own. It may tell as much as it wants along the way.
fn on_thread(work: impl FnOnce(&Sender<Message>) + Send + 'static) -> Task<Message> {
    // A test must never reach the cluster of whoever runs it. Only the one that sits a whole exam
    // on a machine made for it listens here.
    #[cfg(test)]
    {
        let live = LIVE.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(tell) = live {
            std::thread::spawn(move || work(&tell));
        }
        Task::none()
    }
    #[cfg(not(test))]
    {
        let (tell, told) = tokio::sync::mpsc::channel(8);
        std::thread::spawn(move || work(&tell));
        Task::stream(iced::futures::stream::unfold(told, |mut told| async {
            told.recv().await.map(|message| (message, told))
        }))
    }
}

/// Where threads report to in the test on a machine of its own.
#[cfg(test)]
pub static LIVE: std::sync::Mutex<Option<Sender<Message>>> = std::sync::Mutex::new(None);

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

/// Cmd on a Mac and Ctrl+Shift elsewhere, with one of these letters whatever the layout.
fn shortcut(event: &iced::Event) -> Option<Message> {
    use iced::keyboard::{Event, Modifiers};
    let iced::Event::Keyboard(Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        repeat: false,
        ..
    }) = event
    else {
        return None;
    };
    let wanted = if cfg!(target_os = "macos") {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL | Modifiers::SHIFT
    };
    let letter = key.to_latin(*physical_key)?.to_ascii_lowercase();
    (*modifiers == wanted && "kineg".contains(letter)).then_some(Message::Shortcut(letter))
}

/// What the keys do in the list of tasks. What is written in the field is not lost: it takes the
/// keys it needs for itself.
fn list_key(event: iced::keyboard::Event) -> Option<Message> {
    use iced::keyboard::{Event, Key, key::Named};
    let Event::KeyPressed { key, .. } = event else {
        return None;
    };
    match key.as_ref() {
        Key::Named(Named::ArrowDown) => Some(Message::Step(1)),
        Key::Named(Named::ArrowUp) => Some(Message::Step(-1)),
        Key::Named(Named::Enter) => Some(Message::Enter),
        _ => None,
    }
}

pub fn seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn percent(points: Points) -> u32 {
    // In whole numbers: 0.29 * 100 is a little less than 29.
    points.earned * 100 / points.total.max(1)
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
        let mut read = store.as_ref().map(Store::read);
        // A damaged file is kept beside, and the work goes on with a new one.
        if let (Some(store), Some(Err(kubatlas_store::Error::Damaged(..)))) = (&store, &read)
            && let Ok(kept) = store.set_aside(seconds())
        {
            let words = words::of(words::system());
            app.notice = Some(words.damaged.replace("{file}", &kept.display().to_string()));
            read = Some(Ok(Progress::default()));
        }
        match read {
            Some(Ok(mut progress)) => {
                progress.tidy();
                app.dark = !progress.settings.light;
                app.language = Language::ALL
                    .into_iter()
                    .find(|l| l.code() == progress.settings.language)
                    .unwrap_or_else(words::system);
                crate::smooth::keep_still(progress.settings.calm);
                app.progress = progress;
                // What was done before there was a logbook counts too.
                app.progress.tidy_days(crate::date::today);
                app.stamp(seconds());
                // Who has worked with it before knows it.
                let new = !app.progress.settings.welcomed && app.progress.tasks.is_empty();
                app.welcome = new.then_some(0);
                if let Some(store) = &store {
                    let theirs = own::all(&store.beside("tasks"), &app.curriculum);
                    let library = Arc::make_mut(&mut app.library);
                    theirs.into_iter().for_each(|task| library.add(task));
                }
                app.store = store;
                app.move_house();
            }
            // Not written to either: what is in there may still be saved.
            Some(Err(e)) => app.notice = Some(e.to_string()),
            None => {}
        }
        kubatlas_update::clean_up();
        let look = if app.progress.settings.quiet || kubatlas_update::installed().is_none() {
            Task::none()
        } else {
            app.update_version(Message::UpdateLook)
        };
        let stands = on_thread(|tell| {
            std::thread::sleep(Duration::from_secs(3));
            say(tell, Message::Stands);
        });
        let meet = app.meet();
        (app, Task::batch([look_for_lab(), look, stands, meet]))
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
            offered: None,
            language: Language::English,
            dark: true,
            page: Page::Practice,
            exam: "cka".into(),
            lab: Arc::new(Lab::new(machine()).with(Supply::found())),
            lab_state: LabState::Unknown,
            terminal: None,
            terminals: 0,
            work: None,
            sitting: None,
            notice: None,
            busy: false,
            stock: Stock::Unknown,
            tofu: false,
            now: seconds(),
            frame: now,
            updates: Update::Unknown,
            sure: None,
            leave: Leave::No,
            carried: None,
            apart: None,
            marked: None,
            asked: BTreeSet::new(),
            lab_since: now,
            then: None,
            lab_card: false,
            languages: false,
            courses: false,
            books: false,
            copied: None,
            installing: false,
            tired: false,
            aside: None,
            again: Vec::new(),
            care: Care::Not,
            docker_there: false,
            memory: None,
            arrival: Animation::new(false)
                .quick()
                .easing(animation::Easing::EaseOutCubic)
                .go(true, now),
            way: BELOW,
            within: false,
            grabbed: false,
            wide: false,
            sight: None,
            blind: 0,
            looking: false,
            looked: Instant::now(),
            stirred: Instant::now(),
            cheer: false,
            settings_tab: 0,
            course: None,
            calendar: None,
            drill_book: kubatlas_content::Drill::built_in(),
            drill_topics: kubatlas_content::drill::topics(),
            drill_answers: false,
            lessons: {
                let today = crate::date::today(seconds()) as usize;
                let mut all = kubatlas_content::Lesson::built_in();
                all.extend(crate::daily::lessons(today));
                all
            },
            trials: kubatlas_content::lesson::Tree::of_tasks()
                .into_iter()
                .map(|t| (t.task.clone(), t))
                .collect(),
            lesson: None,
            run: None,
            welcome: None,
            gain: crate::voyage::Gain::default(),
            counting: now,
            turned: None,
            filter: Filter::All,
            part: None,
            tips: Vec::new(),
            find: String::new(),
            film: None,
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

    /// The subject that is chosen: the one of the exam.
    pub fn subject(&self) -> Option<&Subject> {
        self.curriculum.subject_of(&self.exam)
    }

    /// The exams of this subject.
    pub fn exams(&self) -> impl Iterator<Item = &Exam> {
        let subject = self.subject().map_or("", |s| s.id.as_str());
        self.curriculum.exams_of(subject)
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
    pub fn open_work_mut(&mut self) -> Option<&mut Work> {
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
        let exam = self.exam_to_sit()?;
        let library = self.library_to_sit();
        let count = draw(&library, &exam, &Seed("plan".into()), Measure::Usual).len();
        Some((count, minutes_for(&exam, count)))
    }

    /// Whether the exam that is chosen would be sat in the program itself, without a machine.
    pub fn on_station(&self) -> bool {
        let there = self.current_exam().is_some_and(|e| e.station.is_some());
        // What went wrong is tried again where it went wrong.
        let again = self.again.first();
        there
            && again.map_or(!self.progress.settings.real, |id| {
                self.trials.contains_key(id)
            })
    }

    /// Whether only what went wrong is tried once more.
    pub fn tries_again(&self) -> bool {
        !self.again.is_empty()
    }

    /// The exam that is chosen, as it is sat now: on a machine or on a station.
    pub fn exam_to_sit(&self) -> Option<Exam> {
        let mut exam = self.current_exam()?.clone();
        if let Some(station) = exam.station.filter(|_| self.on_station()) {
            exam.kind = ExamKind::Questions;
            exam.minutes = station.minutes;
            exam.length = station.length;
        }
        Some(exam)
    }

    /// What an exam is drawn from.
    fn library_to_sit(&self) -> Cow<'_, Library> {
        if self.on_station() {
            let tasks = self.library.tasks.iter();
            let boards = tasks.filter(|t| self.trials.contains_key(&t.id));
            Cow::Owned(Library {
                tasks: boards.cloned().collect(),
            })
        } else if self.progress.settings.docker {
            Cow::Owned(self.library.for_container())
        } else {
            Cow::Borrowed(&self.library)
        }
    }

    pub fn save(&mut self) {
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
        self.within = false;
        self.counting = now;
        self.frame = now;
        self.arrival = Animation::new(self.progress.settings.calm)
            .duration(Duration::from_millis(180))
            .easing(animation::Easing::EaseOutCubic)
            .go(true, now);
    }

    /// A part of the page changes, and the rest stays where it is.
    fn arrive_within(&mut self, way: Vector) {
        self.arrive(way);
        self.within = true;
    }

    /// How far day has turned into night, or the other way: from 0 to 1.
    pub fn turning(&self) -> f32 {
        self.turned
            .map_or(1.0, |since| part_of(since, self.frame, TURN))
    }

    /// How far the numbers of a page have counted up, from 0 to 1.
    pub fn counted(&self) -> f32 {
        if self.progress.settings.calm {
            return 1.0;
        }
        crate::smooth::ease(part_of(self.counting, self.frame, COUNT))
    }

    /// Whether a page is seen whose numbers have not come to their end.
    fn counts(&self) -> bool {
        let numbers = match self.page {
            Page::Progress | Page::Exam => true,
            Page::Task => self.work.as_ref().is_some_and(|w| w.tab == Tab::Result),
            _ => false,
        };
        numbers && self.counted() < 1.0
    }

    fn go(&mut self, page: Page) {
        self.again.clear();
        // A window that was open over night shows the new day.
        if !self.sitting_now() {
            self.now = seconds();
        }
        if self.page != page {
            let way = sideways(page.place().cmp(&self.page.place()));
            self.page = page;
            self.arrive(way);
        }
    }

    /// Looks at the cluster on a thread of its own, one look at a time.
    fn look(&mut self) -> Task<Message> {
        if self.looking || !self.may_look() {
            return Task::none();
        }
        self.looking = true;
        let lab = Arc::clone(&self.lab);
        on_thread(move |tell| {
            let seen = lab.look().map_err(|e| e.to_string());
            say(tell, Message::Seen(seen));
        })
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut all = Vec::new();
        // Frames are asked for only while something moves.
        if self.arrival.is_animating(self.frame) || self.counts() || self.turning() < 1.0 {
            all.push(iced::window::frames().map(Message::Frame));
        }
        if self
            .sitting
            .as_ref()
            .is_some_and(|s| matches!(s.phase, Phase::Running | Phase::Asking))
        {
            all.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        }
        // The bar of the lab moves on by itself, and so does the clock of a task.
        let working = self.page == Page::Task
            && self
                .work
                .as_ref()
                .is_some_and(|w| w.began.is_some() && w.took.is_none());
        if matches!(self.lab_state, LabState::Busy(_)) || working || self.drilling() {
            all.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        }
        if self.mapped() {
            all.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Look));
        }
        if self.shared().is_some() {
            all.push(iced::time::every(Duration::from_secs(60)).map(|_| Message::Meet));
        }
        if self.film.is_some() {
            all.push(iced::time::every(Duration::from_secs(20)).map(|_| Message::FilmKeep));
        }
        if self.installing {
            all.push(iced::time::every(Duration::from_secs(3)).map(|_| Message::LabPoll));
        }
        let open = match self.page {
            Page::Exam => self.sitting.as_ref().and_then(|s| s.works.get(s.at)),
            Page::Task => self.work.as_ref(),
            _ => None,
        };
        if cfg!(target_os = "macos") {
            all.push(iced::window::resize_events().map(|_| Message::Resized));
            all.push(iced::window::open_events().map(|_| Message::Resized));
        }
        all.push(iced::window::close_requests().map(|_| Message::Close));
        if self.page == Page::Practice && !self.covered() {
            all.push(iced::keyboard::listen().filter_map(list_key));
        }
        // A task with a terminal needs the keys for the terminal.
        // On a tree they belong to the line for the commands.
        let open = open.filter(|w| w.trial.is_none());
        if open.is_some_and(|w| w.task.kind() == Kind::Question) {
            all.push(iced::keyboard::listen().filter_map(key));
        }
        if open.is_some_and(|w| w.task.kind() == Kind::Task) {
            // The terminal does not send these on to the shell.
            all.push(iced::event::listen_with(|event, _, _| shortcut(&event)));
        }
        if let Some(terminal) = &self.terminal {
            all.push(terminal.subscription().map(Message::Terminal));
        }
        Subscription::batch(all)
    }

    /// Something lies above the page.
    pub fn covered(&self) -> bool {
        self.leave != Leave::No
            || self.welcome.is_some()
            || self.cheer
            || self.calendar.is_some()
            || self.lab_card
            || self.languages
            || self.courses
            || self.books
    }

    /// The window goes, now or when the cluster is off.
    fn close(&mut self, closing: Closing) -> Task<Message> {
        if closing == Closing::Stop && self.lab_state == LabState::Running {
            self.leave = Leave::Stopping;
            return self.update_lab(Message::LabStop);
        }
        self.end_film();
        iced::exit()
    }

    /// The mark in the list goes on, and the list goes with it.
    fn step(&mut self, by: i32) -> Task<Message> {
        let shown = self.shown();
        let place = |id: &str| shown.iter().position(|t| t.id == id);
        let last = shown.len().saturating_sub(1);
        let to = match self.marked.as_deref().and_then(place) {
            Some(at) => at.saturating_add_signed(by as isize).min(last),
            // The first press shows where one is.
            None => self.ahead().and_then(|t| place(&t.id)).unwrap_or(0),
        };
        self.marked = shown.get(to).map(|t| t.id.clone());
        to_the_mark()
    }

    fn shared(&self) -> Option<kubatlas_store::Shared> {
        let settings = &self.progress.settings;
        let there = !settings.folder.is_empty();
        there.then(|| kubatlas_store::Shared::new(&settings.folder, &settings.here))
    }

    /// Beside the window: a folder of a cloud may take its time.
    fn meet(&self) -> Task<Message> {
        let Some(shared) = self.shared() else {
            return Task::none();
        };
        let mine = self.progress.clone();
        on_thread(move |tell| {
            let met = shared.meet(&mine).map(Box::new).map_err(|e| e.to_string());
            say(tell, Message::Met(met));
        })
    }

    fn carry(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        self.carried = None;
        match message {
            // A test must not open the dialogs of whoever runs it.
            Message::CarryOut if !cfg!(test) => {
                let progress = self.progress.clone();
                let file = rfd::AsyncFileDialog::new()
                    .set_file_name("kubatlas.json")
                    .add_filter("Kubatlas", &["json"])
                    .save_file();
                return Task::perform(
                    async move {
                        let Some(file) = file.await else {
                            return Ok(false);
                        };
                        let written = Store::at(file.path()).write(&progress);
                        written.map(|()| true).map_err(|e| e.to_string())
                    },
                    Message::CarriedOut,
                );
            }
            Message::CarryIn if !cfg!(test) => {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("Kubatlas", &["json"])
                    .pick_file();
                return Task::perform(
                    async move {
                        let Some(file) = file.await else {
                            return Ok(None);
                        };
                        let read = Store::at(file.path()).read().map_err(|e| e.to_string())?;
                        Ok(Some(Box::new(read)))
                    },
                    Message::CarriedIn,
                );
            }
            Message::Share if !cfg!(test) => {
                let folder = rfd::AsyncFileDialog::new().pick_folder();
                return Task::perform(
                    async move { folder.await.map(|f| f.path().to_owned()) },
                    Message::Shared,
                );
            }
            Message::Shared(Some(folder)) => {
                let settings = &mut self.progress.settings;
                settings.folder = folder.display().to_string();
                if settings.here.is_empty() {
                    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
                    settings.here = format!("{:x}", now.as_nanos());
                }
                self.save();
                return self.meet();
            }
            Message::Unshare => {
                self.progress.settings.folder.clear();
                self.apart = None;
                self.save();
            }
            Message::Meet => return self.meet(),
            // It may have been given up in the meantime.
            Message::Met(_) if self.shared().is_none() => {}
            Message::Met(Ok(whole)) => {
                self.apart = None;
                let before = self.progress.clone();
                self.progress.join(*whole);
                if self.progress != before {
                    self.progress.tidy_days(crate::date::today);
                    self.stamp(seconds());
                    self.save();
                }
            }
            Message::Met(Err(e)) => self.apart = Some(e),
            Message::OwnOpen if !cfg!(test) => {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("TOML", &["toml"])
                    .pick_file();
                return Task::perform(
                    async move {
                        let Some(file) = file.await else {
                            return Ok(None);
                        };
                        let read = own::open(file.path(), &Curriculum::official());
                        read.map(|t| Some(Box::new(t))).map_err(|e| e.to_string())
                    },
                    Message::OwnRead,
                );
            }
            Message::OwnRead(Ok(read)) => self.offered = read,
            Message::OwnRead(Err(e)) => self.notice = Some(format!("{} {e}", w.own_broken)),
            Message::OwnTake(yes) => {
                let Some(task) = self.offered.take().filter(|_| yes) else {
                    return Task::none();
                };
                if let Some(store) = &self.store
                    && let Err(e) = own::keep(&store.beside("tasks"), &task)
                {
                    self.notice = Some(e.to_string());
                    return Task::none();
                }
                Arc::make_mut(&mut self.library).add(*task);
            }
            Message::OwnDrop(id) if !self.busy => {
                let Some(task) = self.library.get(&id).filter(|t| t.own()) else {
                    return Task::none();
                };
                if let Some(store) = &self.store
                    && let Err(e) = own::drop(&store.beside("tasks"), task)
                {
                    self.notice = Some(e.to_string());
                    return Task::none();
                }
                Arc::make_mut(&mut self.library)
                    .tasks
                    .retain(|t| t.id != id);
                if self.work.as_ref().is_some_and(|w| w.task.id == id) {
                    self.work = None;
                }
            }
            Message::OwnSample if !cfg!(test) => {
                let file = rfd::AsyncFileDialog::new()
                    .set_file_name("my-task.toml")
                    .add_filter("TOML", &["toml"])
                    .save_file();
                return Task::perform(
                    async move {
                        let Some(file) = file.await else {
                            return Ok(());
                        };
                        std::fs::write(file.path(), own::SAMPLE).map_err(|e| e.to_string())
                    },
                    Message::OwnSaved,
                );
            }
            Message::OwnSaved(done) => self.notice = done.err(),
            Message::CarriedOut(Ok(done)) => self.carried = done.then_some(w.carry_saved),
            Message::CarriedIn(Ok(Some(read))) if read.is_empty() => {
                self.notice = Some(w.carry_empty.into());
            }
            Message::CarriedIn(Ok(Some(read))) => {
                self.progress.join(*read);
                self.progress.tidy_days(crate::date::today);
                self.stamp(seconds());
                self.save();
                self.carried = Some(w.carry_added);
            }
            Message::CarriedOut(Err(e)) => self.notice = Some(e),
            // Not JSON, or not ours.
            Message::CarriedIn(Err(_)) => self.notice = Some(w.carry_empty.into()),
            _ => {}
        }
        Task::none()
    }

    /// Reads the tips for the exam that is chosen, in the language of the window.
    fn read_tips(&mut self) {
        let exam = self.current_exam();
        let words = exam.and_then(|e| e.tips.get(self.language.code()));
        let words = words.map(|w| crate::view::apart(w)).unwrap_or_default();
        self.tips = markdown::parse(&words).collect();
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => {
                if page == Page::ExamIntro {
                    self.read_tips();
                }
                self.go(page);
                if page == Page::Drill {
                    return self.open_drills();
                }
                if page == Page::Book {
                    self.open_book();
                }
            }
            Message::Alarm => return self.open_alarm(),
            Message::Path(whole) => self.set_path(whole),
            Message::Exam(id) => {
                self.courses = false;
                let place = |id: &str| self.curriculum.exams.iter().position(|e| e.id == id);
                let way = sideways(place(&id).cmp(&place(&self.exam)));
                self.exam = id;
                self.part = None;
                self.find.clear();
                if self.page == Page::Practice {
                    self.arrive_within(way);
                    return to_the_top();
                }
                self.go(Page::Practice);
            }
            Message::ExamFor(id) => {
                self.courses = false;
                let place = |id: &str| self.curriculum.exams.iter().position(|e| e.id == id);
                let way = sideways(place(&id).cmp(&place(&self.exam)));
                self.arrive_within(way);
                self.exam = id;
                self.read_tips();
                self.part = None;
                self.find.clear();
            }
            Message::Part(part) => {
                // Pressed once more, all of them are shown again.
                self.part = part.filter(|p| self.part.as_ref() != Some(p));
                self.arrive_within(BELOW);
                return to_the_top();
            }
            Message::Find(words) => self.find = words,
            Message::Filter(filter) => {
                self.filter = filter;
                self.arrive_within(BELOW);
                return to_the_top();
            }
            Message::Repeat => {
                self.filter = Filter::Again;
                self.part = None;
                self.find.clear();
                if let Some(id) = self.to_repeat().first().map(|t| t.id.clone()) {
                    return self.update(Message::Open(id));
                }
            }
            Message::Grab(on) => {
                self.grabbed = on;
                if !on {
                    self.save();
                }
            }
            Message::Split(share) => {
                self.progress.settings.split = (share * 100.0).round().clamp(28.0, 70.0) as u16;
            }
            Message::Widen => self.wide = !self.wide,
            Message::Map => {
                self.progress.settings.map = !self.progress.settings.map;
                self.save();
                if self.mapped() {
                    self.stirred = Instant::now();
                    return self.look();
                }
            }
            Message::Look => {
                // Where nothing happens a look now and then is enough.
                let busy = self.stirred.elapsed() < Duration::from_secs(25);
                let pause = Duration::from_secs(if busy { 2 } else { 6 });
                if self.mapped() && self.looked.elapsed() >= pause {
                    return self.look();
                }
            }
            Message::Seen(seen) => {
                self.looking = false;
                self.looked = Instant::now();
                match seen {
                    Ok(sight) => {
                        self.blind = 0;
                        if self.sight.as_ref() != Some(&sight) {
                            self.stirred = Instant::now();
                            self.sight = Some(sight);
                        }
                    }
                    Err(_) => self.blind += 1,
                }
            }
            Message::Cheered => self.cheer = false,
            Message::SetOut(leg) => return self.set_out(leg),
            Message::Calendar(open) => self.calendar = open.then(|| self.first_month()),
            Message::Month(by) => {
                if let Some((year, month)) = self.calendar {
                    let first = crate::date::day_of(year, month, 1) + i64::from(by) * 28;
                    // Four weeks on from the first is the same month in most cases.
                    let first = if by > 0 { first + 4 } else { first + 27 };
                    let (year, month, _) = crate::date::date_of(first);
                    self.calendar = Some((year, month));
                }
            }
            Message::ExamDay(day) => {
                let days = &mut self.progress.settings.days;
                match day {
                    Some(day) => drop(days.insert(self.exam.clone(), day)),
                    None => drop(days.remove(&self.exam)),
                }
                self.calendar = None;
                self.save();
            }
            Message::Lesson(event) => return self.update_book(event),
            Message::Drill(event) => {
                let begins = matches!(
                    event,
                    crate::drill::Event::Start | crate::drill::Event::Stop
                );
                let done = self.update_drill(event);
                if begins {
                    self.arrive(BELOW);
                }
                return done;
            }
            Message::Welcome(page) => {
                self.end_film();
                let way = sideways(page.unwrap_or(Self::PAGES).cmp(&self.welcome.unwrap_or(0)));
                self.welcome = page;
                if page.is_some() {
                    self.arrive_within(way);
                } else {
                    self.progress.settings.welcomed = true;
                    self.save();
                    self.arrive(way);
                }
            }
            Message::Unfold(i) => {
                if let Some(work) = self.sitting.as_mut().and_then(|s| s.works.get_mut(i)) {
                    work.unfolded = !work.unfolded;
                }
            }
            Message::SettingsTab(tab) => {
                let way = sideways(tab.cmp(&self.settings_tab));
                self.settings_tab = tab;
                self.arrive_within(way);
                let there = matches!(self.lab_state, LabState::Running | LabState::Stopped);
                if tab == 1 && there && self.memory.is_none() {
                    let lab = Arc::clone(&self.lab);
                    return on_thread(move |tell| {
                        say(tell, Message::Memory(lab.host().memory()));
                    });
                }
            }
            Message::Shortcut(key) => return self.shortcut(key),
            Message::Step(by) => return self.step(by),
            Message::Close => {
                // The last minute belongs to it too. What goes wrong now is made good next time.
                if let Some(shared) = self.shared().filter(|_| self.leave == Leave::No) {
                    let _ = shared.meet(&self.progress);
                }
                // Pressed once more it is meant.
                if self.leave != Leave::No {
                    self.end_film();
                    return iced::exit();
                }
                match self.progress.settings.closing {
                    Closing::Ask if self.lab_state == LabState::Running => {
                        self.leave = Leave::Asking(false);
                    }
                    closing => return self.close(closing),
                }
            }
            Message::Leave(leave) => self.leave = leave,
            Message::CloseWith(closing) => {
                if self.leave == Leave::Asking(true) {
                    self.progress.settings.closing = closing;
                    self.save();
                }
                return self.close(closing);
            }
            Message::Closing(closing) => {
                self.progress.settings.closing = closing;
                self.save();
            }
            Message::CarryOut
            | Message::CarryIn
            | Message::Share
            | Message::Shared(_)
            | Message::Unshare
            | Message::Meet
            | Message::Met(_)
            | Message::OwnOpen
            | Message::OwnRead(_)
            | Message::OwnTake(_)
            | Message::OwnDrop(_)
            | Message::OwnSample
            | Message::OwnSaved(_)
            | Message::CarriedOut(_)
            | Message::CarriedIn(_) => return self.carry(message),
            Message::Film(_)
            | Message::Filmed(_)
            | Message::FilmLarge(_)
            | Message::FilmOutside
            | Message::FilmKeep => return self.update_film(message),
            Message::Resized => {
                #[cfg(target_os = "macos")]
                return iced::window::oldest()
                    .and_then(|id| iced::window::run(id, |_| crate::mac::center_buttons()))
                    .discard();
            }
            Message::Stands => crate::start::stands(),
            Message::Drag => return iced::window::oldest().and_then(iced::window::drag),
            Message::Zoom => {
                return iced::window::oldest().and_then(iced::window::toggle_maximize);
            }
            Message::Open(id) => {
                if let Some(task) = self.library.get(&id) {
                    // What stands in the cluster waits there: its names must stay as they are.
                    let left = self.work.take();
                    if let Some(work) = left.filter(Work::in_the_cluster) {
                        self.aside = Some(work);
                    }
                    self.work = match self.aside.take() {
                        Some(work) if work.task.id == id => Some(work),
                        other => {
                            self.aside = other;
                            Some(
                                Work::new(task, &Seed::fresh(), self.language)
                                    .on_tree(&self.trials, self.language),
                            )
                        }
                    };
                    if let Some(work) = self.work.as_mut().filter(|w| w.trial.is_some()) {
                        work.began.get_or_insert_with(seconds);
                    }
                    self.lesson_for_work();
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
                let work = self.open_work_mut().filter(|w| w.trial.is_none());
                let known = work.map_or(0, |w| w.task.choices.len());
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
            Message::Enter if self.page == Page::Practice => {
                let shown = self.shown();
                let marked = shown.iter().find(|t| self.marked.as_ref() == Some(&t.id));
                if let Some(id) = marked.map(|t| t.id.clone()) {
                    return self.update(Message::Open(id));
                }
            }
            Message::Enter => {}
            Message::Language(language) => {
                self.language = language;
                self.languages = false;
                self.read_tips();
                self.read_drill();
                self.read_lesson();
                let sitting = self.sitting.iter_mut().flat_map(|s| &mut s.works);
                for work in self.work.iter_mut().chain(sitting) {
                    work.reading = Reading::of(&work.task.words(language));
                    work.solution = crate::code::steps(&work.task.solution_in(language));
                    if let Some(board) = &mut work.trial {
                        board.read(language);
                    }
                }
                language
                    .code()
                    .clone_into(&mut self.progress.settings.language);
                self.save();
            }
            Message::Theme(dark) => {
                if self.dark != dark && !self.progress.settings.calm {
                    self.frame = Instant::now();
                    self.turned = Some(self.frame);
                }
                self.dark = dark;
                self.progress.settings.light = !self.dark;
                self.save();
            }
            Message::Scale(_)
            | Message::TerminalSize(_)
            | Message::Calm(_)
            | Message::Harder(_)
            | Message::Real(_)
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
                if !cfg!(test)
                    && url.starts_with("https://")
                    && let Err(e) = open::that_detached(&url)
                {
                    self.notice = Some(e.to_string());
                }
            }
            Message::Dismiss => self.notice = None,
            Message::Trouble(what) => self.notice = Some(what),
            Message::Frame(at) => self.frame = at,
            Message::Tick => {
                let before = std::mem::replace(&mut self.now, seconds());
                if let Some(sitting) = &mut self.sitting
                    && matches!(sitting.phase, Phase::Running | Phase::Asking)
                    && let Some(work) = sitting.works.get_mut(sitting.at)
                {
                    work.spent += self.now.saturating_sub(before);
                }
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
            Message::LabCard => {
                self.lab_card = !self.lab_card;
                self.languages = false;
                self.books = false;
                self.courses = false;
            }
            Message::Languages => {
                self.languages = !self.languages;
                self.lab_card = false;
                self.books = false;
                self.courses = false;
            }
            Message::Books => {
                self.books = !self.books;
                self.lab_card = false;
                self.languages = false;
            }
            Message::Courses => {
                self.courses = !self.courses;
                self.lab_card = false;
                self.languages = false;
            }
            Message::Copy(code) => {
                self.copied = Some((code.clone(), seconds()));
                return iced::clipboard::write(code);
            }
            Message::Type(code) => {
                if !self.tofu && self.lab_state == LabState::Running && asks_for_tofu(&code) {
                    let w = self.words();
                    if self.busy {
                        self.notice = Some(w.tofu_busy.to_owned());
                        return Task::none();
                    }
                    self.busy = true;
                    self.notice = Some(w.tofu_coming.to_owned());
                    let lab = Arc::clone(&self.lab);
                    return on_thread(move |tell| {
                        let done = lab.fetch(&[Extra::Tofu]).map_err(|e| w.trouble(&e));
                        say(tell, Message::TofuThere(code, done));
                    });
                }
                if let Some(terminal) = &mut self.terminal {
                    let paste = shell::Message::Paste(Some(code));
                    return terminal.update(paste).map(Message::Terminal);
                }
            }
            Message::TofuThere(code, done) => {
                self.busy = false;
                self.tofu = done.is_ok();
                self.notice = done.err();
                if self.tofu {
                    return self.update(Message::Type(code));
                }
            }
            Message::LabFound(_)
            | Message::LabInstall
            | Message::LabPoll
            | Message::LabUp
            | Message::LabStep(_)
            | Message::LabReady(_)
            | Message::LabStop
            | Message::Stock
            | Message::Stocked(_)
            | Message::Care
            | Message::Cared(_)
            | Message::DockerThere(_)
            | Message::InDocker(_)
            | Message::Memory(_)
            | Message::GiveMemory(_)
            | Message::LabLook => return self.update_lab(message),
            Message::Begin
            | Message::BeginAgain
            | Message::ExamReady(_)
            | Message::Clock
            | Message::CallOff
            | Message::Set(..)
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
            | Message::Before(..)
            | Message::Check
            | Message::Looked(..)
            | Message::Checked(..)
            | Message::Shot(..)
            | Message::Changes(..)
            | Message::Typed(..)
            | Message::Keep
            | Message::Return
            | Message::Moved(..)
            | Message::Pick(_)
            | Message::Answer
            | Message::Retry => return self.update_task(message),
        }
        Task::none()
    }

    fn open_terminal(&mut self) {
        if cfg!(test) {
            return;
        }
        self.terminals += 1;
        // The terminal of an exam opens on `base`, from where one goes to the host of the task.
        let exam = |s: &Sitting| matches!(s.phase, Phase::Running | Phase::Asking);
        let shell = if self.sitting.as_ref().is_some_and(exam) {
            self.lab.exam_shell()
        } else {
            self.lab.shell()
        };
        match Terminal::open(self.terminals, shell, self.progress.settings.terminal) {
            Ok(terminal) => self.terminal = Some(terminal),
            Err(e) => self.notice = Some(e),
        }
    }

    /// What a shortcut does now. Where its button is not there, nothing.
    fn shortcut(&mut self, key: char) -> Task<Message> {
        if key == 'e' {
            return self.update(Message::Widen);
        }
        if key == 'g' && self.may_look() {
            return self.update(Message::Map);
        }
        // In an exam there is nothing to check and no hint.
        let work = self.work.as_ref().filter(|w| w.trial.is_none());
        let Some(work) = work.filter(|_| self.page == Page::Task) else {
            return Task::none();
        };
        let ready = self.lab_state == LabState::Running && !self.busy;
        let message = match (key, work.stage) {
            ('k', Stage::Fresh) if ready => Message::Start,
            ('k', Stage::Working) if ready => Message::Check,
            ('i', _) if work.hints < work.reading.hints.len() => {
                drop(self.update(Message::Tab(Tab::Hints)));
                Message::Hint
            }
            ('n', Stage::Working) if work.report.as_ref().is_some_and(Report::passed) => {
                match self.ahead() {
                    Some(next) => Message::Open(next.id.clone()),
                    None => return Task::none(),
                }
            }
            _ => return Task::none(),
        };
        self.update(message)
    }

    /// The exam a task counts for just now. Who learns for the KCSA stays there, even if a question
    /// is asked at two exams and was written for the other.
    pub fn exam_here<'a>(&'a self, task: &'a Exercise) -> &'a str {
        if task.exams().any(|e| e == self.exam) {
            &self.exam
        } else {
            crate::view::exam_of(task)
        }
    }

    /// Another question of the same exam, drawn at random.
    pub fn another(&self, work: &Work) -> Option<String> {
        if matches!(self.filter, Filter::Again | Filter::Course)
            && let Some(next) = self.ahead().filter(|t| t.kind() == Kind::Question)
        {
            return Some(next.id.clone());
        }
        let exam = self.exam_here(&work.task);
        self.any(exam, Some(Kind::Question), Some(&work.task.id))
    }

    /// The next task on a tree: in the order of the list the first that is not solved.
    pub fn next_trial(&self, here: &str) -> Option<String> {
        let shown = self.shown();
        let all = shown.iter().filter(|t| self.trials.contains_key(&t.id));
        let all: Vec<&str> = all.map(|t| t.id.as_str()).collect();
        let at = all.iter().position(|id| *id == here).map_or(0, |at| at + 1);
        let on = all.iter().skip(at).chain(all.iter().take(at));
        let mut on = on.filter(|id| **id != here && !self.progress.solved(id));
        on.next().map(|id| (*id).to_owned())
    }

    /// A finished task drawn at random. Those that did not come up yet go first, then those that
    /// are not solved, and only then all of them.
    fn any(&self, exam: &str, kind: Option<Kind>, but: Option<&str>) -> Option<String> {
        let all: Vec<&Exercise> = self
            .library
            .of(exam)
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
            Message::Harder(harder) => settings.harder = harder,
            Message::Real(real) => settings.real = real,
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
                self.progress.days.clear();
                self.progress.seals.clear();
                self.progress.drills.clear();
                self.progress.read.clear();
                self.progress.lessons.clear();
                self.progress.best_round.clear();
                self.course = None;
                self.asked.clear();
            }
            Message::Do(Sure::DeleteLab) => {
                self.sure = None;
                self.terminal = None;
                self.forget_the_cluster();
                self.lab_state = LabState::Going;
                self.stock = Stock::Unknown;
                self.tofu = false;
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
                Ok(()) => {
                    self.end_film();
                    return iced::exit();
                }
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
                // The machine is on, but what is in it did not come up just now. Beginning again
                // by itself would never end: whoever learns decides, with the button to start it.
                let tired = std::mem::take(&mut self.tired);
                let state = match state {
                    LabState::Running if tired => LabState::Stopped,
                    state => state,
                };
                self.lab_state = state;
                if matches!(state, LabState::Absent | LabState::Stopped) {
                    // Switched off or deleted from outside: nothing is prepared any more.
                    self.forget_the_cluster();
                }
                if self.leave == Leave::Stopping {
                    if state != LabState::Running {
                        self.end_film();
                        return iced::exit();
                    }
                    self.leave = Leave::No;
                    self.notice = Some(w.leave_failed.into());
                }
                if self.then.is_some() && matches!(state, LabState::Absent | LabState::Stopped) {
                    self.installing = false;
                    return self.update_lab(Message::LabUp);
                }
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
            Message::LabInstall if self.progress.settings.docker => {
                self.notice = Some(w.docker_silent.into());
                return self.update_lab(Message::LabLook);
            }
            Message::LabInstall => return self.install(),
            Message::LabLook => {
                self.lab_state = LabState::Unknown;
                return look_for_lab();
            }
            Message::LabUp if matches!(self.lab_state, LabState::Busy(_)) => {}
            Message::LabUp => {
                self.lab_card = false;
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
                return match self.then.take() {
                    Some(Then::Task(id))
                        if self.page == Page::Task
                            && self.work.as_ref().is_some_and(|w| w.task.id == id) =>
                    {
                        self.update(Message::Start)
                    }
                    Some(Then::Exam) if self.page == Page::ExamIntro => self.update(Message::Begin),
                    _ => Task::none(),
                };
            }
            Message::LabReady(Err(e)) => {
                self.again.clear();
                self.notice = Some(e);
                self.tired = true;
                self.then = None;
                return self.update_lab(Message::LabLook);
            }
            Message::Stock if self.lab_state == LabState::Running && !self.busy => {
                self.stock = Stock::Coming;
                // No task is prepared meanwhile, for it might want the same.
                self.busy = true;
                let lab = Arc::clone(&self.lab);
                let w = self.words();
                return on_thread(move |tell| {
                    let done = lab.fetch(&[Extra::Docker, Extra::Go, Extra::Tofu]);
                    say(tell, Message::Stocked(done.map_err(|e| w.trouble(&e))));
                });
            }
            Message::Care if self.lab_state == LabState::Running && !self.busy => {
                self.care = Care::Looking;
                self.busy = true;
                let lab = Arc::clone(&self.lab);
                return on_thread(move |tell| {
                    say(tell, Message::Cared(lab.care().map_err(|e| w.trouble(&e))));
                });
            }
            Message::Cared(done) => {
                self.busy = false;
                self.care = match done {
                    Ok(all) => Care::Done(all),
                    Err(e) => {
                        self.notice = Some(e);
                        Care::Not
                    }
                };
            }
            Message::DockerThere(there) => self.docker_there = there,
            Message::InDocker(yes)
                if !self.busy
                    && !matches!(self.lab_state, LabState::Busy(_))
                    && self.progress.settings.docker != yes =>
            {
                self.progress.settings.docker = yes;
                self.save();
                self.installing = false;
                self.terminal = None;
                self.forget_the_cluster();
                self.memory = None;
                self.care = Care::Not;
                self.move_house();
                return self.update_lab(Message::LabLook);
            }
            Message::Memory(size) => self.memory = size,
            Message::GiveMemory(size) if !self.busy && self.memory != Some(size) => {
                self.memory = Some(size);
                self.terminal = None;
                self.forget_the_cluster();
                self.lab_state = LabState::Busy(Step::Machine);
                self.lab_since = Instant::now();
                let lab = Arc::clone(&self.lab);
                return on_thread(move |tell| {
                    let given = lab.host().stop().and_then(|()| lab.host().set_memory(size));
                    if let Err(e) = given {
                        say(tell, Message::Trouble(w.trouble(&e)));
                    }
                    say(tell, Message::Memory(lab.host().memory()));
                    let done = lab.up(&mut |step| say(tell, Message::LabStep(step)));
                    say(tell, Message::LabReady(done.map_err(|e| w.trouble(&e))));
                });
            }
            Message::Stocked(done) => {
                self.busy = false;
                self.stock = if done.is_ok() {
                    Stock::There
                } else {
                    Stock::Unknown
                };
                if let Err(e) = done {
                    self.notice = Some(e);
                }
            }
            Message::LabStop => {
                self.terminal = None;
                self.forget_the_cluster();
                self.lab_state = LabState::Leaving;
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

    /// From now on the cluster is where the settings say.
    fn move_house(&mut self) {
        IN_DOCKER.store(self.progress.settings.docker, Order::Relaxed);
        self.lab = Arc::new(Lab::new(machine()).with(Supply::found()));
    }

    /// The cluster goes, and with it what was prepared in it.
    fn forget_the_cluster(&mut self) {
        if let Some(work) = &mut self.work {
            work.stage = Stage::Fresh;
            work.began = None;
        }
        self.aside = None;
    }

    /// Whether the lab has to be made or switched on first. Then that is done, and what was asked
    /// for goes on by itself.
    fn lab_first(&mut self, then: Then) -> Option<Task<Message>> {
        if self.lab_state == LabState::Running {
            return None;
        }
        self.then = Some(then);
        Some(match self.lab_state {
            LabState::Missing if !self.installing => self.install(),
            LabState::Absent | LabState::Stopped => self.update_lab(Message::LabUp),
            // Something is on its way already; it goes on from there.
            _ => Task::none(),
        })
    }

    /// Whether the files of a lab came with the program.
    pub fn lab_inside(&self) -> bool {
        let supply = self.lab.supply();
        supply.is_some_and(|s| s.file(Supply::UBUNTU).is_some())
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
        let here = self.lab.supply().and_then(Supply::installer);
        on_thread(move |tell| {
            // Where even the page cannot be opened there is nothing left to try.
            let opened = match here.or_else(Supply::fetch_installer) {
                Some(file) => open::that_detached(file),
                None => open::that_detached(MULTIPASS),
            };
            if let Err(e) = opened {
                say(tell, Message::Trouble(e.to_string()));
            }
        })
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
        if matches!(message, Message::Start)
            && let Some(id) = self.work.as_ref().map(|w| w.task.id.clone())
            && let Some(first) = self.lab_first(Then::Task(id))
        {
            return first;
        }
        // Somebody looks at another task meanwhile. What comes is for the one that was left.
        if let Message::Prepared(id, _)
        | Message::Before(id, _)
        | Message::Shot(id, _)
        | Message::Changes(id, _)
        | Message::Typed(id, _)
        | Message::Moved(id, _)
        | Message::Looked(id, _)
        | Message::Checked(id, _) = &message
            && self.work.as_ref().is_none_or(|w| w.task.id != *id)
            && self.aside.as_ref().is_some_and(|w| w.task.id == *id)
        {
            std::mem::swap(&mut self.work, &mut self.aside);
            let done = self.update_task(message);
            std::mem::swap(&mut self.work, &mut self.aside);
            return done;
        }
        let lab = Arc::clone(&self.lab);
        match &message {
            Message::Start | Message::Check | Message::Keep | Message::Return if self.busy => {
                return Task::none();
            }
            Message::Start => {
                self.busy = true;
                // The cluster is made clean for this one.
                self.aside = None;
            }
            Message::Check => self.busy = true,
            Message::Prepared(id, _) | Message::Checked(id, _) | Message::Moved(id, _) => {
                self.busy = false;
                if self.work.as_ref().is_none_or(|w| w.task.id != *id) {
                    return Task::none();
                }
            }
            _ => {}
        }
        let shared_kernel = self.progress.settings.docker;
        if matches!(message, Message::Start) && !sitting {
            self.break_something_else();
        }
        let Some(work) = self.open_work_mut() else {
            return Task::none();
        };
        match message {
            Message::Pick(choice) if work.answered.is_none() => work.pick(choice),
            // The rest would help, and an exam gives no help.
            _ if sitting => {}
            Message::Tab(tab) => {
                work.tab = tab;
                self.arrive_within(BELOW);
            }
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
                work.before = None;
                work.shot = None;
                work.changes.clear();
                work.moment = Moment::Not;
                work.began = None;
                work.took = None;
                work.tab = Tab::Task;
                let task = &work.task;
                let task = task.clone();
                if task.machine && shared_kernel {
                    let why = w.needs_machine.to_owned();
                    return Task::done(Message::Prepared(task.id, Err(why)));
                }
                return on_thread(move |tell| {
                    let _alone = alone();
                    let done = if !task.needs.is_empty() {
                        let extras: Vec<Extra> = task.needs.iter().map(extra).collect();
                        lab.prepare_with(&extras, &task.setup, &task.cleanup)
                    } else {
                        lab.prepare(&task.setup, &task.cleanup)
                    };
                    let good = done.is_ok();
                    let done = done.map_err(|e| w.trouble(&e));
                    say(tell, Message::Prepared(task.id.clone(), done));
                    // Quicker than anybody can type the first command.
                    if good
                        && task.in_cluster()
                        && let Ok(shot) = lab.shot()
                    {
                        say(tell, Message::Shot(task.id.clone(), shot));
                    }
                    // Nobody has to wait for this one.
                    if good && let Ok(before) = grade_before(&lab, &task) {
                        say(tell, Message::Before(task.id, before));
                    }
                });
            }
            Message::Prepared(_, done) => {
                if done.is_ok() {
                    work.stage = Stage::Working;
                    work.began = Some(seconds());
                    self.now = seconds();
                    self.sight = None;
                    self.blind = 0;
                    self.stirred = Instant::now();
                    self.notice = None;
                    return self.look();
                } else {
                    work.stage = Stage::Fresh;
                }
                self.notice = done.err();
                if self.notice.is_some() {
                    // The cluster may have been deleted or switched off from outside.
                    return look_for_lab();
                }
            }
            // Who was quicker than the second look is not told that it was right from the start.
            Message::Before(id, report)
                if work.task.id == id && !report.unsure() && !report.passed() =>
            {
                work.before = Some(report);
            }
            Message::Keep | Message::Return if work.stage == Stage::Working => {
                let back = matches!(message, Message::Return);
                if back && work.moment != Moment::Kept {
                    return Task::none();
                }
                work.moment = if back {
                    Moment::Returning
                } else {
                    Moment::Keeping
                };
                if back {
                    work.report = None;
                    work.changes.clear();
                    work.tab = Tab::Task;
                }
                let id = work.task.id.clone();
                self.busy = true;
                return on_thread(move |tell| {
                    let done = if back { lab.back() } else { lab.keep() };
                    say(tell, Message::Moved(id, done.map_err(|e| w.trouble(&e))));
                });
            }
            Message::Moved(_, done) => {
                let was = work.moment;
                work.moment = match (&done, was) {
                    (Err(_), Moment::Keeping) => Moment::Not,
                    _ => Moment::Kept,
                };
                self.notice = done.err();
                return self.look();
            }
            Message::Shot(id, shot) if work.task.id == id => work.shot = Some(shot),
            Message::Changes(id, changes) if work.task.id == id => work.changes = changes,
            Message::Typed(id, lines) if work.task.id == id => {
                work.review = crate::review::review(&lines);
                let lines: Vec<_> = lines.into_iter().map(|t| t.line).collect();
                work.typed = crate::code::whole(&lines.join("\n"));
            }
            Message::Check => {
                work.stage = Stage::Checking;
                // At once: the list of what is being looked at.
                work.report = None;
                work.tab = Tab::Result;
                let (task, before) = (work.task.clone(), work.before.clone());
                let shot = work.shot.clone();
                self.arrive_within(BELOW);
                return on_thread(move |tell| {
                    let first = grade(&lab, &task, Duration::ZERO);
                    // Where nothing was done there is nothing to wait for.
                    let wait = match (&first, &before) {
                        (Ok(now), _) if now.passed() => false,
                        (Ok(now), Some(before)) => now != before,
                        (first, _) => first.is_ok(),
                    };
                    let report = if wait {
                        if let Ok(now) = &first {
                            say(tell, Message::Looked(task.id.clone(), now.clone()));
                        }
                        grade_telling(&lab, &task, PATIENCE, &mut |now| {
                            say(tell, Message::Looked(task.id.clone(), now.clone()));
                        })
                    } else {
                        first
                    };
                    let id = task.id.clone();
                    let solved = report.as_ref().is_ok_and(Report::passed);
                    say(
                        tell,
                        Message::Checked(task.id, report.map_err(|e| w.trouble(&e))),
                    );
                    if let Some(shot) = shot
                        && let Ok(now) = lab.shot()
                    {
                        say(tell, Message::Changes(id.clone(), shot.until(&now)));
                    }
                    if solved && let Ok(lines) = lab.typed() {
                        say(tell, Message::Typed(id, lines));
                    }
                });
            }
            Message::Looked(id, report) if work.task.id == id && work.stage == Stage::Checking => {
                work.report = Some(report);
            }
            Message::Checked(_, Ok(report)) => {
                work.stage = Stage::Working;
                let unsure = report.unsure();
                work.report = Some(report);
                work.tab = Tab::Result;
                let (id, points) = (work.task.id.clone(), work.points());
                if points.earned == points.total
                    && let Some(began) = work.began
                {
                    work.took.get_or_insert(seconds().saturating_sub(began));
                }
                let untouched = work.untouched();
                // A cluster that did not answer is no attempt of the learner, and neither is a
                // look at one in which nothing was done.
                let how = Self::how(work);
                self.gain = crate::voyage::Gain::default();
                if !unsure && !untouched {
                    self.take_down(&[(id, percent(points), how)], seconds());
                    self.save();
                }
                self.arrive(BELOW);
                // Where the way ends is told from how it is now, also without the map.
                return self.look();
            }
            Message::Checked(_, Err(e)) => {
                work.stage = Stage::Working;
                self.notice = Some(e);
            }
            Message::Answer if !work.picked.is_empty() => {
                let points = work.points();
                work.answered = Some(points.earned == points.total);
                let id = work.task.id.clone();
                let how = Self::how(work);
                self.take_down(&[(id, percent(points), how)], seconds());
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

    /// Where the fault is drawn at random, starting over brings another one.
    fn break_something_else(&mut self) {
        let Some(work) = self.work.as_ref().filter(|w| w.stage != Stage::Fresh) else {
            return;
        };
        let known = self.library.get(&work.task.id);
        let Some(task) = known.filter(|t| t.params.contains_key("fault")) else {
            return;
        };
        let other = (0..20)
            .map(|_| Work::new(task, &Seed::fresh(), self.language))
            .find(|new| new.task.setup != work.task.setup);
        if let Some(other) = other {
            self.work = Some(other);
        }
    }

    fn update_exam(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        let lab = Arc::clone(&self.lab);
        if matches!(message, Message::Begin) {
            return self.begin();
        }
        if matches!(message, Message::BeginAgain) {
            let missed = self.missed();
            if missed.is_empty() {
                return Task::none();
            }
            self.go(Page::ExamIntro);
            self.again = missed;
            return self.begin();
        }
        let Some(sitting) = &mut self.sitting else {
            return Task::none();
        };
        match message {
            Message::Turn(to) if to < sitting.works.len() => {
                let way = sideways(to.cmp(&sitting.at));
                sitting.at = to;
                self.arrive_within(way);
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
                sitting.stop.store(true, Order::Relaxed);
                let looked_at = |w: &Work| w.task.kind() == Kind::Task && w.ready == Ready::Yes;
                let tasks: Vec<Option<(Exercise, Option<Report>)>> = sitting
                    .works
                    .iter()
                    .map(|w| looked_at(w).then(|| (w.task.clone(), w.before.clone())))
                    .collect();
                return on_thread(move |tell| {
                    let reports = side_by_side(tasks.len(), |i| {
                        let (task, before) = tasks.get(i)?.as_ref()?;
                        let first = grade(&lab, task, Duration::ZERO);
                        // What was made in the last minute may still be starting.
                        let wait = first
                            .as_ref()
                            .is_ok_and(|now| !now.passed() && before.as_ref() != Some(now));
                        Some(if wait {
                            grade(&lab, task, LAST_MINUTE)
                        } else {
                            first
                        })
                    });
                    let reports: Result<Vec<_>, _> =
                        reports.into_iter().map(Option::transpose).collect();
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
            Message::Set(seed, i, before) if seed == sitting.seed.0 && i < sitting.works.len() => {
                let work = &mut sitting.works[i];
                work.ready = if before.is_some() {
                    Ready::Yes
                } else {
                    Ready::Failed
                };
                work.before = before;
                let whole = |w: &Work| w.ready != Ready::Failed;
                let none = sitting.works.iter().all(|w| w.ready == Ready::Failed);
                if sitting.phase == Phase::Preparing {
                    // An exam begins with its first task, also when another one is there earlier.
                    let first = sitting.works.iter().position(whole);
                    if let Some(first) = first.filter(|i| sitting.works[*i].ready == Ready::Yes) {
                        sitting.at = first;
                        sitting.phase = Phase::Ready;
                        self.arrive(BELOW);
                    } else if none {
                        self.sitting = None;
                        self.notice = Some(w.exam_broken.into());
                        self.go(Page::ExamIntro);
                    }
                }
            }
            Message::Clock if sitting.phase == Phase::Ready => {
                sitting.phase = Phase::Running;
                self.now = seconds();
                sitting.clock.started = self.now;
                let hands_on = sitting.works.iter().any(|w| w.task.kind() == Kind::Task);
                // What was typed before the exam does not belong to it.
                if hands_on {
                    self.open_terminal();
                }
                self.arrive(AHEAD);
            }
            Message::CallOff if matches!(sitting.phase, Phase::Preparing | Phase::Ready) => {
                sitting.stop.store(true, Order::Relaxed);
                self.sitting = None;
                self.go(Page::ExamIntro);
            }
            Message::ExamReady(done) => match done {
                Ok(()) => {
                    for work in &mut sitting.works {
                        work.ready = Ready::Yes;
                    }
                    sitting.phase = Phase::Ready;
                    self.arrive(BELOW);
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

    /// The tasks of the exam that is over which were not solved fully.
    pub fn missed(&self) -> Vec<String> {
        let over = |s: &&Sitting| matches!(s.phase, Phase::Done(_));
        let works = self.sitting.as_ref().filter(over).map(|s| &s.works);
        works
            .into_iter()
            .flatten()
            .filter(|w| w.points().share() < 1.0)
            .map(|w| w.task.id.clone())
            .collect()
    }

    fn begin(&mut self) -> Task<Message> {
        let w = self.words();
        let Some(exam) = self.exam_to_sit() else {
            return Task::none();
        };
        let hands_on = exam.kind == ExamKind::Tasks;
        if hands_on && let Some(first) = self.lab_first(Then::Exam) {
            return first;
        }
        let seed = Seed::fresh();
        let measure = if self.progress.settings.harder {
            Measure::Harder
        } else {
            Measure::Usual
        };
        let drawn = if self.again.is_empty() {
            sit(&self.library_to_sit(), &exam, &seed, measure)
        } else {
            kubatlas_exam::sit_again(&self.library, &self.again, &seed)
        };
        let again = !self.again.is_empty();
        let works: Vec<Work> = drawn
            .into_iter()
            .map(|t| Work::of(t, self.language).on_tree(&self.trials, self.language))
            .collect();
        if works.is_empty() {
            return Task::none();
        }
        let setups: Vec<Exercise> = works.iter().map(|w| w.task.clone()).collect();
        let tasks = exam.kind == ExamKind::Tasks;
        let stop = Arc::new(AtomicBool::new(false));
        let name = seed.0.clone();
        self.sitting = Some(Sitting {
            exam: exam.id.clone(),
            clock: Clock {
                started: seconds(),
                seconds: u64::from(minutes_for(&exam, works.len())) * 60,
            },
            seed,
            works,
            at: 0,
            flags: BTreeSet::new(),
            phase: Phase::Preparing,
            again,
            stop: Arc::clone(&stop),
        });
        // At an exam nobody explains anything.
        self.end_film();
        // An exam starts in a cluster of its own; an open task is over.
        self.work = None;
        self.aside = None;
        self.go(Page::Exam);
        let lab = Arc::clone(&self.lab);
        on_thread(move |tell| {
            if !tasks {
                return say(tell, Message::ExamReady(Ok(())));
            }
            let _alone = alone();
            if let Err(e) = lab.reset().and_then(|()| lab.dress_exam()) {
                return say(tell, Message::ExamReady(Err(w.trouble(&e))));
            }
            side_by_side(setups.len(), |i| {
                if let Some(task) = setups.get(i)
                    && !stop.load(Order::Relaxed)
                {
                    say(tell, Message::Set(name.clone(), i, set(&lab, task)));
                }
            });
        })
    }

    fn close_exam(&mut self) {
        let before = self.miles();
        let Some(sitting) = &mut self.sitting else {
            return;
        };
        let Some(exam) = self.curriculum.exam(&sitting.exam) else {
            return;
        };
        let counted = |w: &&Work| w.task.kind() == Kind::Question || w.ready == Ready::Yes;
        let results: Vec<(&Exercise, Points)> = sitting
            .works
            .iter()
            .filter(counted)
            .map(|w| (&w.task, w.points()))
            .collect();
        let result = score(exam, &results);
        let now = seconds();
        let mut times: BTreeMap<String, [u64; 2]> = BTreeMap::new();
        for work in sitting.works.iter().filter(|w| w.spent > 0) {
            if let Some(domain) = kubatlas_exam::domain_of(exam, &work.task) {
                let [spent, given] = times.entry(domain.to_owned()).or_default();
                *spent += work.spent;
                *given += u64::from(work.task.minutes) * 60;
            }
        }
        let record = ExamRecord {
            exam: sitting.exam.clone(),
            seed: sitting.seed.0.clone(),
            finished: now,
            took: now
                .saturating_sub(sitting.clock.started)
                .min(sitting.clock.seconds),
            percent: result.percent,
            passed: result.passed,
            domains: result.domains.clone(),
            times,
        };
        if !sitting.again {
            self.progress.exams.push(record);
        }
        let hands_on = sitting.works.iter().any(|w| w.task.kind() == Kind::Task);
        sitting.phase = Phase::Done(result);
        self.books = false;
        if hands_on {
            // From `base` there is no way back to practising.
            self.open_terminal();
        }
        // The tasks of an exam do not count as practised, neither solved nor to be repeated.
        self.progress.seen_on(crate::date::here(now));
        self.gained(before, now);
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

/// Held by who prepares the cluster. The last tasks of an exam that was given up may still be on
/// their way; whatever comes next begins after them.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Does this for every number below `count`, three at a time: as much as a small cluster takes
/// without getting slower.
fn side_by_side<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let one = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Order::Relaxed);
            if i >= count {
                return done;
            }
            done.push((i, work(i)));
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..3).map(|_| scope.spawn(one)).collect();
        let done = workers.into_iter().filter_map(|w| w.join().ok());
        done.flatten().collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, done)| done).collect()
}

/// Prepares one task of an exam and says how it stands before anything is done. What does not work
/// at once is tried a second time from the beginning.
fn set<H: Host>(lab: &Lab<H>, task: &Exercise) -> Option<Report> {
    let again = || {
        lab.forget(&namespaces(&task.setup)).ok()?;
        lab.add(&task.setup, &task.cleanup).ok()
    };
    lab.add(&task.setup, &task.cleanup).ok().or_else(again)?;
    grade_before(lab, task).ok()
}

/// The list of tasks begins at its top again.
pub fn to_the_top() -> Task<Message> {
    let top = iced::widget::scrollable::AbsoluteOffset { x: 0.0, y: 0.0 };
    iced::widget::operation::scroll_to(LIST, top)
}

/// The list of tasks.
pub const LIST: &str = "tasks";

/// And the task in it that the keys are at.
pub const MARKED: &str = "marked";

/// Scrolls the list so far that the marked task is seen, and no further.
fn to_the_mark() -> Task<Message> {
    iced::advanced::widget::operate(Seek::default()).then(|y| {
        let top = iced::widget::scrollable::AbsoluteOffset { x: 0.0, y };
        iced::widget::operation::scroll_to(LIST, top)
    })
}

/// Finds out how far that is.
#[derive(Default)]
struct Seek {
    list: Option<(Rectangle, Rectangle, Vector)>,
    marked: Option<Rectangle>,
}

impl iced::advanced::widget::Operation<f32> for Seek {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<f32>),
    ) {
        operate(self);
    }

    fn container(&mut self, id: Option<&iced::advanced::widget::Id>, bounds: Rectangle) {
        if id == Some(&MARKED.into()) {
            self.marked.get_or_insert(bounds);
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::advanced::widget::Id>,
        bounds: Rectangle,
        content: Rectangle,
        by: Vector,
        _: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&LIST.into()) {
            self.list = Some((bounds, content, by));
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<f32> {
        use iced::advanced::widget::operation::Outcome;
        // So much of what lies before and after it is seen too.
        const ROOM: f32 = 56.0;
        let (Some((bounds, content, by)), Some(marked)) = (self.list, self.marked) else {
            return Outcome::None;
        };
        let top = marked.y - content.y;
        let (highest, lowest) = (top + marked.height + ROOM - bounds.height, top - ROOM);
        let end = (content.height - bounds.height).max(0.0);
        Outcome::Some(by.y.max(highest).min(lowest).clamp(0.0, end))
    }
}

/// Whether the cluster is a container. Threads that look for it ask here.
static IN_DOCKER: AtomicBool = AtomicBool::new(false);

fn machine() -> Machine {
    #[cfg(test)]
    return Machine;
    #[cfg(not(test))]
    if IN_DOCKER.load(Order::Relaxed) {
        Machine::Container(kubatlas_lab::Container::default())
    } else {
        Machine::Virtual(kubatlas_lab::Multipass::default())
    }
}

fn find_lab() -> LabState {
    match machine().state() {
        Ok(State::Absent) => LabState::Absent,
        Ok(State::Stopped) => LabState::Stopped,
        Ok(State::Running) => LabState::Running,
        Err(kubatlas_lab::Error::Missing(_)) => LabState::Missing,
        // Multipass is there but busy, for example just after the computer was started.
        Err(_) => match machine().state() {
            Ok(State::Running) => LabState::Running,
            Ok(State::Stopped) => LabState::Stopped,
            Ok(State::Absent) => LabState::Absent,
            Err(_) => LabState::Missing,
        },
    }
}

fn look_for_lab() -> Task<Message> {
    on_thread(|tell| {
        let found = find_lab();
        say(tell, Message::LabFound(found));
        // Whoever has Docker need not install anything.
        if found == LabState::Missing && !cfg!(test) && !IN_DOCKER.load(Order::Relaxed) {
            say(
                tell,
                Message::DockerThere(kubatlas_lab::Container::possible()),
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::with(Library::built_in().unwrap())
    }

    #[test]
    fn a_task_waits_while_another_one_is_looked_at() {
        let mut app = app();
        app.lab_state = LabState::Running;
        let other = "cka-three-sockets-in-the-wall";
        let send = |app: &mut App, m| drop(app.update(m));
        send(&mut app, Message::Open(SHOP.into()));
        let setup = app.work.as_ref().unwrap().task.setup.clone();
        send(&mut app, Message::Start);
        // While the cluster is being prepared somebody looks elsewhere and comes back.
        send(&mut app, Message::Open(other.into()));
        send(&mut app, Message::Prepared(SHOP.into(), Ok(())));
        assert_eq!(app.work.as_ref().unwrap().task.id, other);
        assert!(!app.busy);
        send(&mut app, Message::Open(SHOP.into()));
        let work = app.work.as_ref().unwrap();
        assert_eq!((work.stage, &work.task.setup), (Stage::Working, &setup));
        assert!(app.aside.is_none());
        // Without the cluster there is nothing to come back to.
        send(&mut app, Message::Open(other.into()));
        send(&mut app, Message::LabStop);
        send(&mut app, Message::Open(SHOP.into()));
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Fresh);
    }

    #[test]
    fn a_lab_that_does_not_come_up_is_not_started_for_ever() {
        let mut app = app();
        drop(app.update(Message::LabFound(LabState::Running)));
        assert!(matches!(app.lab_state, LabState::Busy(_)));
        drop(app.update(Message::LabReady(Err("broken".into()))));
        drop(app.update(Message::LabFound(LabState::Running)));
        assert_eq!(app.lab_state, LabState::Stopped);
        // Whoever presses the button tries once more.
        drop(app.update(Message::LabUp));
        assert!(matches!(app.lab_state, LabState::Busy(_)));
    }

    #[test]
    fn percent_are_counted_in_whole_numbers() {
        for earned in 0..=100 {
            assert_eq!(percent(Points { earned, total: 100 }), earned);
        }
        assert_eq!(
            percent(Points {
                earned: 2,
                total: 3
            }),
            66
        );
        assert_eq!(percent(Points::default()), 0);
    }

    fn send(app: &mut App, message: Message) {
        // What would run on a thread is not run: tests say themselves how it ended.
        drop(app.update(message));
    }

    #[test]
    fn closing_asks_about_the_cluster_only_when_it_is_on() {
        let mut app = app();
        app.lab_state = LabState::Stopped;
        send(&mut app, Message::Close);
        assert_eq!(app.leave, Leave::No);
        app.lab_state = LabState::Running;
        send(&mut app, Message::Close);
        assert_eq!(app.leave, Leave::Asking(false));
        send(&mut app, Message::Leave(Leave::No));
        assert_eq!(app.progress.settings.closing, Closing::Ask);
        // With the tick it is not asked again.
        send(&mut app, Message::Close);
        send(&mut app, Message::Leave(Leave::Asking(true)));
        send(&mut app, Message::CloseWith(Closing::Stop));
        assert_eq!(app.progress.settings.closing, Closing::Stop);
        assert_eq!(
            (app.leave, app.lab_state),
            (Leave::Stopping, LabState::Leaving)
        );
        // It did not work: that is said, and the window stays.
        send(&mut app, Message::LabFound(LabState::Running));
        assert_eq!(app.leave, Leave::No);
        assert!(app.notice.is_some());
        app.lab_state = LabState::Running;
        send(&mut app, Message::Close);
        assert_eq!(app.leave, Leave::Stopping);
    }

    #[test]
    fn the_keys_go_through_the_list_as_it_is_shown() {
        let mut app = app();
        send(&mut app, Message::Enter);
        assert_eq!(app.page, Page::Practice, "nothing is marked yet");
        app.filter = Filter::Only(Level::Hard);
        let shown: Vec<String> = app.shown().iter().map(|t| t.id.clone()).collect();
        assert!(shown.len() > 3);
        app.marked = Some(shown[0].clone());
        send(&mut app, Message::Step(-1));
        assert_eq!(app.marked.as_ref(), Some(&shown[0]));
        send(&mut app, Message::Step(1));
        assert_eq!(app.marked.as_ref(), Some(&shown[1]));
        for _ in 0..shown.len() {
            send(&mut app, Message::Step(1));
        }
        assert_eq!(app.marked.as_ref(), shown.last());
        // What is not shown any more cannot be opened.
        app.filter = Filter::Only(Level::Easy);
        send(&mut app, Message::Enter);
        assert!(app.work.is_none());
        app.filter = Filter::Only(Level::Hard);
        send(&mut app, Message::Enter);
        assert_eq!(app.work.as_ref().map(|w| &w.task.id), shown.last());
    }

    #[test]
    fn progress_of_another_computer_is_added() {
        let mut app = app();
        let mut other = Progress::default();
        send(&mut app, Message::CarriedIn(Ok(Some(Box::default()))));
        assert!(app.notice.take().is_some() && app.carried.is_none());
        other.checked("cka-quiet-storefront", 100, 5);
        send(&mut app, Message::CarriedIn(Ok(Some(Box::new(other)))));
        assert!(app.progress.solved("cka-quiet-storefront"));
        assert!(app.carried.is_some() && app.notice.is_none());
        // Nobody picked a file.
        send(&mut app, Message::CarriedOut(Ok(false)));
        assert!(app.carried.is_none());
    }

    #[test]
    fn a_folder_keeps_two_computers_together() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app();
        send(&mut app, Message::Shared(None));
        assert!(app.shared().is_none());
        send(&mut app, Message::Shared(Some(dir.path().to_owned())));
        assert!(app.shared().is_some() && !app.progress.settings.here.is_empty());
        let mut other = Progress::default();
        other.checked("cka-quiet-storefront", 100, 5);
        send(&mut app, Message::Met(Ok(Box::new(other.clone()))));
        assert!(app.progress.solved("cka-quiet-storefront"));
        send(&mut app, Message::Met(Err("gone".into())));
        assert!(app.apart.is_some());
        // Given up while somebody was still on the way.
        send(&mut app, Message::Unshare);
        other.checked("cka-lantern", 100, 6);
        send(&mut app, Message::Met(Ok(Box::new(other))));
        assert!(app.apart.is_none() && !app.progress.solved("cka-lantern"));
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
        assert_eq!(
            crate::view::apart("a (`b`), c"),
            "a (\u{2060}`b`\u{2060}), c"
        );
        assert_eq!(crate::view::apart("a `b` c\n"), "a `b` c\n");
        assert_eq!(crate::view::apart("`k -n b`"), "`k -\u{2060}n b`");
        let code = "```bash\necho `x`.\n```\n";
        assert_eq!(crate::view::apart(code), code);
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
        app.lab_state = LabState::Running;
        send(&mut app, Message::Begin);
        assert!(app.sitting_now());
        send(&mut app, Message::ExamReady(Ok(())));
        // The clock waits for the one who sits the exam.
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Ready);
        send(&mut app, Message::Clock);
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

    /// All checks of a task with this many of them right.
    fn report(work: &Work, right: usize) -> Report {
        use kubatlas_grader::{Outcome, Said, Verdict};
        let one = |(i, check): (usize, &kubatlas_content::Check)| Outcome {
            name: check.name.clone(),
            points: check.points,
            verdict: if i < right {
                Verdict::Passed
            } else {
                Verdict::Failed {
                    wanted: Said::Raw("a".into()),
                    found: Said::Raw("b".into()),
                    why: String::new(),
                }
            },
        };
        Report {
            outcomes: work.task.checks.iter().enumerate().map(one).collect(),
        }
    }

    const SHOP: &str = "cka-quiet-storefront";

    #[test]
    fn a_task_nobody_worked_on_earns_nothing_and_is_no_attempt() {
        let mut app = app();
        app.lab_state = LabState::Running;
        send(&mut app, Message::Open(SHOP.into()));
        send(&mut app, Message::Start);
        send(&mut app, Message::Prepared(SHOP.into(), Ok(())));
        let start = report(app.work.as_ref().unwrap(), 1);
        send(&mut app, Message::Before(SHOP.into(), start.clone()));
        send(&mut app, Message::Check);
        let work = app.work.as_ref().unwrap();
        assert_eq!((work.stage, work.tab), (Stage::Checking, Tab::Result));
        send(&mut app, Message::Checked(SHOP.into(), Ok(start)));
        let work = app.work.as_ref().unwrap();
        assert!(work.untouched() && work.points().earned == 0);
        assert!(app.progress.tasks.is_empty());
        // One thing more is right now: that counts.
        let better = report(work, 2);
        send(&mut app, Message::Check);
        send(&mut app, Message::Looked(SHOP.into(), better.clone()));
        assert!(app.work.as_ref().unwrap().report.is_some(), "shown at once");
        send(&mut app, Message::Checked(SHOP.into(), Ok(better)));
        assert!(app.work.as_ref().unwrap().points().earned > 0);
        assert_eq!(app.progress.tasks[SHOP].tries, 1);
    }

    #[test]
    fn a_task_waits_for_the_cluster_and_begins_by_itself() {
        let mut app = app();
        app.lab_state = LabState::Stopped;
        send(&mut app, Message::Open(SHOP.into()));
        send(&mut app, Message::Start);
        assert!(matches!(app.lab_state, LabState::Busy(_)), "switched on");
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Fresh);
        send(&mut app, Message::LabReady(Ok(())));
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Preparing);
        // Nothing starts behind the back of who went elsewhere meanwhile.
        app.busy = false;
        send(&mut app, Message::LabFound(LabState::Stopped));
        send(&mut app, Message::Open(SHOP.into()));
        send(&mut app, Message::Start);
        send(&mut app, Message::Go(Page::Progress));
        send(&mut app, Message::LabReady(Ok(())));
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Fresh);
    }

    #[test]
    fn another_language_reaches_every_word_of_an_open_task() {
        let mut app = app();
        send(&mut app, Message::Open(SHOP.into()));
        send(&mut app, Message::Languages);
        send(&mut app, Message::Language(Language::Ukrainian));
        assert!(!app.languages, "the list closes");
        let work = app.work.as_ref().unwrap();
        let ours = &work.task.translation["uk"];
        assert_eq!(work.reading.title, ours.title);
        assert_eq!(work.solution[0].note, ours.notes[0]);
    }

    /// Goes the way that is known to lead to the end.
    fn play(app: &mut App) {
        let send_to = |app: &mut App, event| {
            send(app, Message::Lesson(crate::book::Event::Board(event)));
        };
        for _ in 0..40 {
            if app.open_work_mut().unwrap().trial.as_ref().unwrap().won {
                return;
            }
            send_to(app, crate::board::Event::Next);
            send_to(app, crate::board::Event::Show);
            send_to(app, crate::board::Event::Enter);
        }
    }

    #[test]
    fn a_task_on_a_tree_counts_when_the_tree_is_right() {
        let mut app = app();
        app.exam = "git".into();
        let all: Vec<String> = app.library.of("git").map(|t| t.id.clone()).collect();
        assert!(all.iter().all(|id| app.trials.contains_key(id)));
        for id in &all {
            send(&mut app, Message::Open(id.clone()));
            assert!(!app.progress.solved(id));
            // The keys for answers have nothing to say here.
            send(&mut app, Message::Number(0));
            send(&mut app, Message::Enter);
            assert!(app.work.as_ref().unwrap().picked.is_empty());
            play(&mut app);
            assert!(app.progress.solved(id), "{id}");
        }
        assert_eq!(app.next_trial(&all[0]), None);
    }

    #[test]
    fn the_final_test_of_git_is_done_on_trees() {
        let mut app = app();
        app.exam = "git".into();
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::Clock);
        let sitting = app.sitting.as_ref().unwrap();
        assert!(sitting.works.iter().all(|w| w.trial.is_some()));
        play(&mut app);
        let sitting = app.sitting.as_ref().unwrap();
        assert_eq!(sitting.works[0].points().share(), 1.0);
        assert_eq!(sitting.works[1].points().share(), 0.0);
    }

    #[test]
    fn the_final_test_of_linux_needs_no_machine() {
        let mut app = app();
        app.exam = "linux".into();
        app.lab_state = LabState::Missing;
        assert_eq!(app.exam_plan(), Some((8, 25)));
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::Clock);
        let sitting = app.sitting.as_ref().unwrap();
        assert_eq!(sitting.works.len(), 8);
        assert!(sitting.works.iter().all(|w| w.trial.is_some()));
        play(&mut app);
        let sitting = app.sitting.as_ref().unwrap();
        assert_eq!(sitting.works[0].points().share(), 1.0);
        app.sitting = None;
        // Whoever wants the real thing still gets it.
        send(&mut app, Message::Real(true));
        assert_eq!(app.exam_plan(), Some((4, 35)));
        assert_eq!(app.exam_to_sit().unwrap().kind, ExamKind::Tasks);
    }

    #[test]
    fn switching_off_and_deleting_are_called_so() {
        let mut app = app();
        app.lab_state = LabState::Running;
        send(&mut app, Message::LabStop);
        assert_eq!(app.lab_state, LabState::Leaving);
        app.lab_state = LabState::Running;
        send(&mut app, Message::Do(Sure::DeleteLab));
        assert_eq!(app.lab_state, LabState::Going);
    }

    #[test]
    fn an_exam_begins_with_its_first_task_and_survives_a_broken_one() {
        let mut app = app();
        app.lab_state = LabState::Running;
        app.exam = "cka".into();
        send(&mut app, Message::Begin);
        let sitting = app.sitting.as_ref().unwrap();
        let (seed, count) = (sitting.seed.0.clone(), sitting.works.len());
        let starts: Vec<Report> = sitting.works.iter().map(|w| report(w, 1)).collect();
        // What an exam that was given up still had on its way is not for this one.
        let old = Message::Set("old".into(), 0, Some(starts[0].clone()));
        send(&mut app, old);
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Preparing);
        send(&mut app, Message::Set(seed.clone(), 0, None));
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Preparing);
        // The third is there before the second: the exam waits all the same.
        for i in (2..count).chain([1]) {
            assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Preparing);
            let start = Some(starts[i].clone());
            send(&mut app, Message::Set(seed.clone(), i, start));
        }
        assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Ready);
        send(&mut app, Message::Clock);
        assert_eq!(app.sitting.as_ref().unwrap().at, 1, "one that is ready");
        // Only the second one is worked on, and it is solved.
        let mut ends: Vec<_> = starts.into_iter().map(Some).collect();
        ends[0] = None;
        ends[1] = Some(report(&app.sitting.as_ref().unwrap().works[1], 99));
        let solved = app.sitting.as_ref().unwrap().works[1].task.id.clone();
        send(&mut app, Message::Grade);
        send(&mut app, Message::Graded(Ok(ends)));
        // An exam is an exam: it changes nothing about what was practised.
        assert!(app.progress.tasks.is_empty(), "{solved}");
        let percent = app.progress.exams[0].percent;
        assert!(percent > 0 && percent <= 200 / count as u32, "{percent}");
    }

    #[test]
    fn a_line_that_ends_with_commands_gives_them_room() {
        assert_eq!(
            lifted("- Rights: `k create role r --verb=get --resource=pods`, `k get role`.\nMore."),
            "- Rights:\n  ```\n  k create role r --verb=get --resource=pods\n  k get role\n  ```\nMore."
        );
        for as_it_is in [
            "It says: `short one`.",
            "`kubectl replace --force -f file.yaml` deletes and creates.",
            "```\nnote: `kubectl replace --force -f file.yaml`\n```",
        ] {
            assert_eq!(lifted(as_it_is), as_it_is);
        }
    }

    #[test]
    fn a_shortcut_does_what_its_button_does() {
        let mut app = app();
        send(&mut app, Message::Shortcut('k'));
        assert!(app.work.is_none(), "without a task there is nothing to do");
        send(&mut app, Message::Open("cka-quiet-storefront".into()));
        send(&mut app, Message::Shortcut('k'));
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Fresh, "no cluster");
        app.lab_state = LabState::Running;
        send(&mut app, Message::Shortcut('i'));
        assert_eq!(app.work.as_ref().unwrap().hints, 1);
        assert_eq!(app.work.as_ref().unwrap().tab, Tab::Hints);
        send(&mut app, Message::Shortcut('k'));
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Preparing);
        send(&mut app, Message::Shortcut('e'));
        assert!(app.wide);
    }

    #[test]
    fn the_map_helps_with_a_task_and_never_in_an_exam() {
        let mut app = app();
        app.lab_state = LabState::Running;
        let id = "cka-quiet-storefront".to_owned();
        send(&mut app, Message::Open(id.clone()));
        send(&mut app, Message::Start);
        assert!(!app.mapped(), "what is being prepared is not shown");
        send(&mut app, Message::Prepared(id, Ok(())));
        assert!(app.mapped() && app.looking);
        let sight = kubatlas_lab::Sight::default();
        send(&mut app, Message::Seen(Ok(sight)));
        assert!(app.sight.is_some() && !app.looking);
        // One look without an answer is no reason to take the picture away.
        send(&mut app, Message::Seen(Err("timeout".into())));
        assert!(app.sight.is_some() && app.blind == 1);
        send(&mut app, Message::Shortcut('g'));
        assert!(!app.mapped() && !app.progress.settings.map);
        send(&mut app, Message::Shortcut('g'));
        assert!(app.mapped());
        send(&mut app, Message::Go(Page::Exam));
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        assert!(!app.may_look());
        send(&mut app, Message::Shortcut('g'));
        assert!(app.progress.settings.map, "the key does nothing there");
    }

    #[test]
    fn the_line_beside_the_terminal_keeps_room_for_both() {
        let mut app = app();
        send(&mut app, Message::Grab(true));
        for (to, is) in [(0.5, 50), (0.01, 28), (0.99, 70)] {
            send(&mut app, Message::Split(to));
            assert_eq!(app.progress.settings.split, is);
        }
        send(&mut app, Message::Grab(false));
        assert!(!app.grabbed);
    }

    #[test]
    fn every_exam_is_another_one() {
        let mut app = app();
        app.lab_state = LabState::Running;
        let mut sit = || {
            send(&mut app, Message::Begin);
            send(&mut app, Message::ExamReady(Ok(())));
            send(&mut app, Message::Clock);
            let works = &app.sitting.as_ref().unwrap().works;
            let tasks: BTreeSet<String> = works.iter().map(|w| w.task.id.clone()).collect();
            let count = tasks.len();
            send(&mut app, Message::Grade);
            send(&mut app, Message::Graded(Ok(vec![None; count])));
            tasks
        };
        assert_ne!(sit(), sit(), "drawn at random every time");
    }

    #[test]
    fn the_mistakes_of_an_exam_can_be_tried_again() {
        let mut app = app();
        app.lab_state = LabState::Running;
        send(&mut app, Message::BeginAgain);
        assert!(app.sitting.is_none(), "there was no exam yet");
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::Clock);
        let count = app.sitting.as_ref().unwrap().works.len();
        assert!(app.missed().is_empty(), "it is not over");
        send(&mut app, Message::Grade);
        send(&mut app, Message::Graded(Ok(vec![None; count])));
        let missed = app.missed();
        assert_eq!((missed.len(), app.progress.exams.len()), (count, 1));
        send(&mut app, Message::BeginAgain);
        let again = app.sitting.as_ref().unwrap();
        let ids: Vec<_> = again.works.iter().map(|w| w.task.id.clone()).collect();
        assert!(again.again && ids == missed);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::Clock);
        send(&mut app, Message::Grade);
        send(&mut app, Message::Graded(Ok(vec![None; count])));
        assert_eq!(app.progress.exams.len(), 1, "it is no exam of its own");
        send(&mut app, Message::Begin);
        assert!(!app.sitting.as_ref().unwrap().again);
    }

    #[test]
    fn a_moment_of_the_work_is_kept_and_comes_back() {
        let mut app = app();
        app.lab_state = LabState::Running;
        let id = "cka-quiet-storefront".to_owned();
        send(&mut app, Message::Open(id.clone()));
        send(&mut app, Message::Keep);
        let moment = |app: &App| app.work.as_ref().unwrap().moment;
        assert_eq!(
            (moment(&app), app.busy),
            (Moment::Not, false),
            "nothing is there yet"
        );
        send(&mut app, Message::Start);
        send(&mut app, Message::Prepared(id.clone(), Ok(())));
        send(&mut app, Message::Return);
        assert_eq!(moment(&app), Moment::Not, "nothing was kept");
        send(&mut app, Message::Keep);
        assert_eq!((moment(&app), app.busy), (Moment::Keeping, true));
        send(&mut app, Message::Moved(id.clone(), Ok(())));
        assert_eq!((moment(&app), app.busy), (Moment::Kept, false));
        send(&mut app, Message::Return);
        assert_eq!(moment(&app), Moment::Returning);
        send(&mut app, Message::Moved(id, Err("no".into())));
        assert!(moment(&app) == Moment::Kept && app.notice.is_some());
        send(&mut app, Message::Start);
        assert_eq!(moment(&app), Moment::Not, "a new cluster has no past");
    }

    #[test]
    fn a_task_from_a_file_is_asked_about_first() {
        let mut app = app();
        let task = own::parse(own::SAMPLE, &app.curriculum).unwrap();
        let id = task.id.clone();
        let there = |app: &App| app.library.get(&id).is_some();
        send(&mut app, Message::OwnRead(Ok(Some(Box::new(task.clone())))));
        assert!(app.offered.is_some() && !there(&app));
        send(&mut app, Message::OwnTake(false));
        assert!(app.offered.is_none() && !there(&app));
        send(&mut app, Message::OwnRead(Ok(Some(Box::new(task)))));
        send(&mut app, Message::OwnTake(true));
        assert!(there(&app));
        send(&mut app, Message::Open(id.clone()));
        assert_eq!(app.work.as_ref().unwrap().task.id, id);
        send(&mut app, Message::OwnDrop(id.clone()));
        assert!(!there(&app) && app.work.is_none());
        send(&mut app, Message::OwnDrop("cka-quiet-storefront".into()));
        assert!(
            app.library.get("cka-quiet-storefront").is_some(),
            "ours stay"
        );
    }

    #[test]
    fn a_surprise_is_another_one_each_time() {
        let mut app = app();
        app.lab_state = LabState::Running;
        let id = "oncall-surprise".to_owned();
        send(&mut app, Message::Open(id.clone()));
        let setup = |app: &App| app.work.as_ref().unwrap().task.setup.clone();
        let first = setup(&app);
        send(&mut app, Message::Start);
        assert_eq!(setup(&app), first, "the one that was read about");
        send(&mut app, Message::Prepared(id, Ok(())));
        send(&mut app, Message::Start);
        assert_ne!(setup(&app), first);
        assert_eq!(app.work.as_ref().unwrap().stage, Stage::Preparing);
    }

    #[test]
    fn a_lesson_brings_opentofu_when_it_is_missing() {
        let mut app = app();
        let code = "cd ~/lesson\ntofu plan".to_owned();
        app.lab_state = LabState::Running;
        send(&mut app, Message::Type("ls".into()));
        assert!(!app.busy, "nothing to fetch for this");
        send(&mut app, Message::Type(code.clone()));
        assert!(app.busy && app.notice.is_some());
        let lost = Err("no internet".to_owned());
        send(&mut app, Message::TofuThere(code.clone(), lost));
        assert!(!app.busy && !app.tofu && app.notice.is_some());
        send(&mut app, Message::TofuThere(code.clone(), Ok(())));
        assert!(app.tofu && app.notice.is_none());
        send(&mut app, Message::Type(code));
        assert!(!app.busy, "it is there now");
    }

    #[test]
    fn what_tasks_need_can_be_fetched_ahead() {
        let mut app = app();
        send(&mut app, Message::Stock);
        assert!(app.stock == Stock::Unknown && !app.busy, "no cluster yet");
        app.lab_state = LabState::Running;
        send(&mut app, Message::Stock);
        assert!(app.stock == Stock::Coming && app.busy);
        send(&mut app, Message::Stocked(Err("no internet".into())));
        assert!(app.stock == Stock::Unknown && !app.busy && app.notice.is_some());
        send(&mut app, Message::Stock);
        send(&mut app, Message::Stocked(Ok(())));
        assert!(app.stock == Stock::There && !app.busy);
    }

    #[test]
    fn an_exam_can_be_called_off_before_the_clock_runs() {
        let mut app = app();
        app.lab_state = LabState::Running;
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::CallOff);
        assert!(!app.sitting_now() && app.page == Page::ExamIntro);
        assert!(app.progress.exams.is_empty());
        send(&mut app, Message::Begin);
        send(&mut app, Message::ExamReady(Ok(())));
        send(&mut app, Message::Clock);
        send(&mut app, Message::CallOff);
        assert!(
            app.sitting_now(),
            "a running exam is finished, not forgotten"
        );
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
