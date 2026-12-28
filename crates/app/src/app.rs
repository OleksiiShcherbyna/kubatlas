//! What the window knows and what happens in it.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::markdown;
use iced::{Animation, Subscription, Task, Theme, animation};
use kubatlas_content::{
    Curriculum, Exam, ExamKind, Kind, Language, Library, Seed, Status, Task as Exercise,
    Translation,
};
use kubatlas_exam::{Clock, Points, Score, draw, score};
use kubatlas_grader::{Report, grade};
use kubatlas_lab::{Host, Lab, Multipass, State, Step};
use kubatlas_store::{ExamRecord, Progress, Store};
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

/// How far the work on a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fresh,
    Preparing,
    Working,
    Checking,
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
        let read = |text: &str| markdown::parse(text).collect();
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
    pub drafts: bool,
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
    /// From a page that is just coming to one that is there.
    pub arrival: Animation<bool>,
}

/// What happens.
#[derive(Debug, Clone)]
pub enum Message {
    Go(Page),
    /// Its tasks are to be shown.
    Exam(String),
    /// A practice exam of this kind is to be prepared.
    ExamFor(String),
    Open(String),
    Language(Language),
    Theme,
    Drafts(bool),
    Link(String),
    Dismiss,
    Frame(Instant),
    Tick,
    // The lab
    LabFound(LabState),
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
                app.progress = progress;
                app.store = store;
            }
            // Not written to either: what is in the damaged file may still be saved.
            Some(Err(e)) => app.notice = Some(e.to_string()),
            None => {}
        }
        (app, look_for_lab())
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
            drafts: false,
            lab: Arc::new(Lab::new(Multipass::default())),
            lab_state: LabState::Unknown,
            terminal: None,
            terminals: 0,
            work: None,
            sitting: None,
            notice: None,
            busy: false,
            now: seconds(),
            frame: now,
            arrival: Animation::new(false)
                .quick()
                .easing(animation::Easing::EaseOutCubic)
                .go(true, now),
        }
    }

    pub fn words(&self) -> &'static Words {
        words::of(self.language)
    }

    pub fn theme(&self) -> Theme {
        crate::theme::theme(self.dark)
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

    fn arrive(&mut self) {
        let now = Instant::now();
        self.frame = now;
        self.arrival = Animation::new(false)
            .quick()
            .easing(animation::Easing::EaseOutCubic)
            .go(true, now);
    }

    fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.arrive();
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
        if let Some(terminal) = &self.terminal {
            all.push(terminal.subscription().map(Message::Terminal));
        }
        Subscription::batch(all)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.go(page),
            Message::Exam(id) => {
                self.exam = id;
                self.page = Page::Practice;
                self.arrive();
            }
            Message::ExamFor(id) => self.exam = id,
            Message::Open(id) => {
                if let Some(task) = self.library.get(&id) {
                    self.work = Some(Work::new(task, &Seed::fresh(), self.language));
                    self.go(Page::Task);
                }
            }
            Message::Language(language) => {
                self.language = language;
                let sitting = self.sitting.iter_mut().flat_map(|s| &mut s.works);
                for work in self.work.iter_mut().chain(sitting) {
                    work.reading = Reading::of(&work.task.words(language));
                }
                language
                    .code()
                    .clone_into(&mut self.progress.settings.language);
                self.save();
            }
            Message::Theme => {
                self.dark = !self.dark;
                self.progress.settings.light = !self.dark;
                self.save();
            }
            Message::Drafts(on) => self.drafts = on,
            Message::Link(url) => {
                // Only pages: a task must not be able to open anything else.
                if url.starts_with("https://")
                    && let Err(e) = open::that_detached(&url)
                {
                    self.notice = Some(e.to_string());
                }
            }
            Message::Dismiss => self.notice = None,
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
        match Terminal::open(self.terminals, self.lab.shell()) {
            Ok(terminal) => self.terminal = Some(terminal),
            Err(e) => self.notice = Some(e),
        }
    }

    /// The next question of the same exam that is not solved yet, going round from this one.
    pub fn next_question(&self, work: &Work) -> Option<&Exercise> {
        let exam = work.task.topics.first()?.split('/').next()?;
        let all = &self.library.tasks;
        let here = all.iter().position(|t| t.id == work.task.id)?;
        all[here + 1..].iter().chain(&all[..here]).find(|t| {
            t.kind() == Kind::Question
                && t.status == Status::Ready
                && t.needs.is_empty()
                && !self.progress.solved(&t.id)
                && t.topics.iter().any(|x| x.split('/').next() == Some(exam))
        })
    }

    fn update_lab(&mut self, message: Message) -> Task<Message> {
        let w = self.words();
        match message {
            Message::LabFound(state) => {
                self.lab_state = state;
                if state == LabState::Running && self.terminal.is_none() {
                    // It may have been made by an older version, or not have come up fully.
                    return self.update_lab(Message::LabUp);
                }
            }
            Message::LabLook => {
                self.lab_state = LabState::Unknown;
                return look_for_lab();
            }
            Message::LabUp => {
                self.lab_state = LabState::Busy(Step::Machine);
                let lab = Arc::clone(&self.lab);
                return on_thread(move |tell| {
                    let done = lab.up(&mut |step| say(tell, Message::LabStep(step)));
                    say(tell, Message::LabReady(done.map_err(|e| w.trouble(&e))));
                });
            }
            Message::LabStep(step) => self.lab_state = LabState::Busy(step),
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
                let (id, setup) = (work.task.id.clone(), work.task.setup.clone());
                return on_thread(move |tell| {
                    let done = lab.prepare(&setup).map_err(|e| w.trouble(&e));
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
                self.arrive();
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
                self.arrive();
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
                sitting.at = to;
                self.arrive();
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
        let setups: Vec<String> = works.iter().map(|w| w.task.setup.clone()).collect();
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
                lab.prepare_all(setups.iter().map(String::as_str))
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
        self.arrive();
    }

    /// Finished tasks of an exam: how many there are and how many are solved.
    pub fn standing(&self, exam: &str) -> (usize, usize) {
        let ready = self.library.of(exam).filter(|t| t.status == Status::Ready);
        ready.fold((0, 0), |(all, solved), t| {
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
        let next = app.next_question(app.work.as_ref().unwrap()).unwrap();
        assert!(next.id.starts_with("kcna-") && next.id != "kcna-memory-of-the-cluster");
        assert!(app.progress.solved("kcna-memory-of-the-cluster"));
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
