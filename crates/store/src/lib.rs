//! Progress and history, in one file that can be read and copied.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod shared;

pub use shared::Shared;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What can go wrong with the file.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// It could not be read or written.
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
    /// It is damaged. It is left as it is, so nothing in it is lost.
    #[error("{0} is damaged: {1}")]
    Damaged(PathBuf, serde_json::Error),
}

/// What is known about one task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskRecord {
    /// How often it was checked.
    pub tries: u32,
    /// The best result, in percent.
    pub best: u32,
    /// Seconds since 1970 of the last check.
    pub last: u64,
    /// The solution was looked at before it was solved.
    pub peeked: bool,
    /// When it is to be done once more, in seconds since 1970. Zero: never.
    pub due: u64,
    /// How often it has gone well since it went wrong.
    pub steady: u8,
    /// Solved without hints and without the solution.
    pub clean: bool,
    /// Solved within its time.
    pub swift: bool,
    /// It went wrong at first and was solved later.
    pub mended: bool,
    /// Seconds since 1970 of the first time it went well. Zero: earlier versions did not know.
    pub solved: u64,
}

/// A day in seconds.
const DAY: u64 = 24 * 60 * 60;

/// What went wrong comes again a day after it went well, and once more a week after that.
const PAUSES: [u64; 2] = [DAY, 7 * DAY];

impl TaskRecord {
    /// Whether it is time to do it once more.
    #[must_use]
    pub fn to_repeat(&self, now: u64) -> bool {
        // Earlier versions did not write down when. What never went well is due in any case.
        (self.due > 0 && self.due <= now) || (self.tries > 0 && self.best < 100)
    }

    fn plan(&mut self, percent: u32, now: u64) {
        if percent < 100 {
            (self.due, self.steady) = (now.max(1), 0);
            return;
        }
        // Right at the first go, and without the solution: nothing to repeat.
        let wrong_before = self.due > 0 || (self.best < 100 && (self.peeked || self.tries > 0));
        // Done again before its time it proves nothing yet.
        let early = self.steady > 0 && self.due > now;
        if !wrong_before || early {
            return;
        }
        let pause = PAUSES.get(usize::from(self.steady));
        self.due = pause.map_or(0, |pause| now + pause);
        self.steady = if self.due > 0 { self.steady + 1 } else { 0 };
    }
}

/// A finished practice exam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExamRecord {
    /// `cka`.
    pub exam: String,
    /// The same seed gives the same exam again.
    pub seed: String,
    /// Seconds since 1970.
    pub finished: u64,
    /// How long it took, in seconds.
    pub took: u64,
    /// The score.
    pub percent: u32,
    /// Whether it was enough.
    pub passed: bool,
    /// Percent by domain.
    pub domains: BTreeMap<String, u32>,
    /// By domain: the seconds that were spent on the tasks that were looked at, and those that
    /// they were given. Earlier versions did not write them down.
    #[serde(default)]
    pub times: BTreeMap<String, [u64; 2]>,
}

/// What becomes of the cluster when the window is closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Closing {
    /// Asked each time.
    #[default]
    Ask,
    /// It is turned off.
    Stop,
    /// It goes on.
    Keep,
}

/// How far a lesson on YouTube was watched.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lesson {
    /// Where it goes on.
    pub second: u32,
    /// Which one of a list, counted from zero.
    pub lesson: u32,
    /// Watched to the end.
    pub done: bool,
}

/// Everything that is kept.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    /// By the id of the task.
    pub tasks: BTreeMap<String, TaskRecord>,
    /// Oldest first.
    pub exams: Vec<ExamRecord>,
    /// The days on which something was done, counted since 1970.
    pub days: BTreeSet<u64>,
    /// The stamps in the logbook, and when they were given.
    pub seals: BTreeMap<String, u64>,
    /// How often in a row each of the short commands was typed right at once.
    pub drills: BTreeMap<String, u32>,
    /// The seconds of the fastest round of commands without a mistake, by subject.
    pub best_round: BTreeMap<String, u64>,
    /// By the address of the lesson.
    pub lessons: BTreeMap<String, Lesson>,
    /// The written lessons that were read to the end.
    pub read: BTreeSet<String>,
    /// How the window is set up.
    pub settings: Settings,
}

/// How the window is set up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// `en`, `uk` or `ru`. Empty: that of the system.
    pub language: String,
    /// Light colours instead of dark ones.
    pub light: bool,
    /// How large everything is, in percent.
    pub scale: u16,
    /// The size of the text in the terminal.
    pub terminal: u16,
    /// How much of the width the words beside the terminal have, in percent.
    pub split: u16,
    /// Nothing glides or grows.
    pub calm: bool,
    /// Does not look for a new version at the start.
    pub quiet: bool,
    /// The day of each exam, counted since 1970.
    pub days: BTreeMap<String, u64>,
    /// The first pages were seen.
    pub welcomed: bool,
    /// Goes the whole way from Linux to the exam, and the first page shows where one is on it.
    pub path: bool,
    /// What becomes of the cluster when the window is closed.
    pub closing: Closing,
    /// The live map stands above the terminal.
    pub map: bool,
    /// The final test of a course is done on a real machine, where it could be done on a station.
    pub real: bool,
    /// Practice exams are drawn from the harder tasks first.
    pub harder: bool,
    /// The cluster is a container of Docker instead of a virtual machine.
    pub docker: bool,
    /// The folder through which several computers keep the same progress. Empty: none.
    pub folder: String,
    /// What this computer is called there.
    pub here: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            real: false,
            language: String::new(),
            light: false,
            scale: 100,
            terminal: 14,
            split: 44,
            calm: false,
            quiet: false,
            days: BTreeMap::new(),
            welcomed: false,
            path: false,
            closing: Closing::Ask,
            map: true,
            harder: false,
            docker: false,
            folder: String::new(),
            here: String::new(),
        }
    }
}

impl TaskRecord {
    /// One task as two computers know it.
    fn join(&mut self, other: Self) {
        let first = [self.solved, other.solved];
        let first = first.into_iter().filter(|at| *at > 0).min().unwrap_or(0);
        let (tries, best) = (self.tries.max(other.tries), self.best.max(other.best));
        let clean = self.clean || other.clean;
        let swift = self.swift || other.swift;
        let mended = self.mended || other.mended;
        // When it is to be done again is known where it was done last.
        if other.last > self.last {
            *self = other;
        }
        *self = Self {
            tries,
            best,
            clean,
            swift,
            mended,
            solved: first,
            ..self.clone()
        };
    }
}

impl Progress {
    /// Whether there is anything in it besides the settings.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
            && self.exams.is_empty()
            && self.drills.is_empty()
            && self.read.is_empty()
            && self.lessons.is_empty()
    }

    /// Adds what was done on another computer. Nothing is lost on either side, and the same file
    /// once more changes nothing. How the window is set up stays as it is here.
    pub fn join(&mut self, other: Self) {
        for (id, record) in other.tasks {
            self.tasks.entry(id).or_default().join(record);
        }
        for exam in other.exams {
            let same = |e: &ExamRecord| e.seed == exam.seed && e.finished == exam.finished;
            if !self.exams.iter().any(same) {
                self.exams.push(exam);
            }
        }
        self.exams.sort_by_key(|e| e.finished);
        self.days.extend(other.days);
        self.read.extend(other.read);
        for (seal, at) in other.seals {
            let here = self.seals.entry(seal).or_insert(at);
            *here = at.min(*here);
        }
        for (drill, row) in other.drills {
            let here = self.drills.entry(drill).or_default();
            *here = row.max(*here);
        }
        for (subject, seconds) in other.best_round {
            let here = self.best_round.entry(subject).or_insert(seconds);
            *here = seconds.min(*here);
        }
        for (url, there) in other.lessons {
            let here = self.lessons.entry(url).or_default();
            let far = |l: &Lesson| (l.done, l.lesson, l.second);
            if far(&there) > far(here) {
                *here = there;
            }
        }
        for (exam, day) in other.settings.days {
            self.settings.days.entry(exam).or_insert(day);
        }
    }

    /// Takes down a check of a task.
    pub fn checked(&mut self, task: &str, percent: u32, now: u64) {
        let record = self.tasks.entry(task.to_owned()).or_default();
        record.plan(percent, now);
        record.mended |= percent >= 100 && record.tries > 0 && record.best < 100;
        if percent >= 100 && record.best < 100 {
            record.solved = now;
        }
        record.tries += 1;
        record.best = record.best.max(percent);
        record.last = now;
    }

    /// Takes down how a task was solved. What it was once it stays.
    pub fn solved_so(&mut self, task: &str, clean: bool, swift: bool) {
        let record = self.tasks.entry(task.to_owned()).or_default();
        // Who has seen the solution before did not find it alone.
        record.clean |= clean && !record.peeked;
        record.swift |= swift;
    }

    /// Takes down that something was done on this day. The time is that of the place, not of Greenwich.
    pub fn seen_on(&mut self, here: u64) {
        self.days.insert(here / DAY);
    }

    /// Earlier versions did not write the days down. What is known of them is filled in.
    pub fn tidy_days(&mut self, day: impl Fn(u64) -> u64) {
        let tasks = self.tasks.values().filter(|t| t.tries > 0).map(|t| t.last);
        let exams = self.exams.iter().map(|e| e.finished);
        let days: Vec<u64> = tasks.chain(exams).map(day).collect();
        self.days.extend(days);
    }

    /// How many days in a row something was done, up to today or yesterday.
    #[must_use]
    pub fn row_of_days(&self, now: u64) -> usize {
        let today = now / DAY;
        let last = if self.days.contains(&today) {
            today
        } else {
            today.saturating_sub(1)
        };
        (0..=last)
            .rev()
            .take_while(|d| self.days.contains(d))
            .count()
    }

    /// The most days in a row there ever were.
    #[must_use]
    pub fn longest_row(&self) -> usize {
        let (mut most, mut row, mut before) = (0, 0, None);
        for day in &self.days {
            let follows = before.is_some_and(|b| b + 1 == *day);
            row = if follows { row + 1 } else { 1 };
            most = most.max(row);
            before = Some(*day);
        }
        most
    }

    /// Takes down that the solution was shown. After it was solved that is no peeking.
    pub fn peeked(&mut self, task: &str) {
        let record = self.tasks.entry(task.to_owned()).or_default();
        record.peeked |= record.best < 100;
    }

    /// Earlier versions counted every task of a practice exam as tried, also those nobody had
    /// touched. What was only ever looked at when an exam ended is taken out again.
    pub fn tidy(&mut self) {
        let ends: Vec<u64> = self.exams.iter().map(|e| e.finished).collect();
        self.tasks
            .retain(|_, t| t.tries != 1 || t.best >= 100 || t.peeked || !ends.contains(&t.last));
    }

    /// Whether it went wrong and it is time to do it once more.
    #[must_use]
    pub fn to_repeat(&self, task: &str, now: u64) -> bool {
        self.tasks.get(task).is_some_and(|t| t.to_repeat(now))
    }

    /// Solved, whether or not the solution was looked at.
    #[must_use]
    pub fn solved(&self, task: &str) -> bool {
        self.tasks.get(task).is_some_and(|t| t.best >= 100)
    }
}

/// The file.
#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    /// Keeps it at `path`.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The folder for something that is kept beside it.
    #[must_use]
    pub fn beside(&self, name: &str) -> PathBuf {
        self.path.with_file_name(name)
    }

    /// Reads it. No file yet is an empty progress.
    ///
    /// # Errors
    /// It cannot be read or is damaged.
    pub fn read(&self) -> Result<Progress, Error> {
        match std::fs::read(&self.path) {
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|e| Error::Damaged(self.path.clone(), e))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Progress::default()),
            Err(e) => Err(Error::Io(self.path.clone(), e)),
        }
    }

    /// Gives a damaged file another name, so that nothing in it is lost and a new one can begin.
    ///
    /// # Errors
    /// It cannot be renamed.
    pub fn set_aside(&self, now: u64) -> Result<PathBuf, Error> {
        let kept = self.path.with_extension(format!("damaged-{now}.json"));
        std::fs::rename(&self.path, &kept).map_err(|e| Error::Io(self.path.clone(), e))?;
        Ok(kept)
    }

    /// Writes it: first beside, then in place, so that a crash leaves the old one whole.
    ///
    /// # Errors
    /// It cannot be written.
    pub fn write(&self, progress: &Progress) -> Result<(), Error> {
        let fail = |e| Error::Io(self.path.clone(), e);
        let dir = self.path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir).map_err(fail)?;
        let beside = self.path.with_extension("new");
        let bytes = serde_json::to_vec_pretty(progress).map_err(|e| fail(e.into()))?;
        let mut file = std::fs::File::create(&beside).map_err(fail)?;
        file.write_all(&bytes).map_err(fail)?;
        file.sync_all().map_err(fail)?;
        std::fs::rename(&beside, &self.path).map_err(fail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_is_kept_and_a_new_one_begins() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("progress.json"));
        std::fs::write(dir.path().join("progress.json"), "{ half").unwrap();
        assert!(matches!(store.read(), Err(Error::Damaged(..))));
        let kept = store.set_aside(7).unwrap();
        assert_eq!(std::fs::read_to_string(kept).unwrap(), "{ half");
        assert_eq!(store.read().unwrap(), Progress::default());
        store.write(&Progress::default()).unwrap();
    }

    #[test]
    fn what_is_written_is_read_again() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("deep/progress.json"));
        assert_eq!(store.read().unwrap(), Progress::default());
        let mut p = Progress::default();
        p.checked("a", 40, 1);
        p.checked("a", 100, 2);
        p.checked("a", 60, 3);
        p.peeked("a");
        p.peeked("b");
        store.write(&p).unwrap();
        let p = store.read().unwrap();
        assert_eq!((p.tasks["a"].best, p.tasks["a"].tries), (100, 3));
        assert!(p.solved("a") && !p.solved("b"));
        assert!(!p.tasks["a"].peeked && p.tasks["b"].peeked);
    }

    #[test]
    fn what_two_computers_know_comes_together() {
        let exam = |seed: &str, finished| ExamRecord {
            exam: "cka".into(),
            seed: seed.into(),
            finished,
            took: 60,
            percent: 70,
            passed: true,
            domains: BTreeMap::new(),
            times: BTreeMap::new(),
        };
        let (mut here, mut there) = (Progress::default(), Progress::default());
        assert!(here.is_empty());
        here.checked("both", 100, 50);
        here.exams.push(exam("b", 60));
        here.days.insert(1);
        here.settings.light = true;
        here.best_round.insert("kubernetes".into(), 90);
        there.checked("both", 40, 70);
        there.checked("there", 100, 20);
        there.exams.push(exam("a", 30));
        there.days.insert(2);
        there.settings.days.insert("cka".into(), 9);
        there.best_round.insert("kubernetes".into(), 80);
        here.join(there.clone());
        assert!(here.solved("both") && here.solved("there"));
        // It went wrong there later than it went well here.
        assert!(here.to_repeat("both", 71));
        assert_eq!(
            here.exams.iter().map(|e| e.finished).collect::<Vec<_>>(),
            [30, 60]
        );
        assert_eq!((here.days.len(), here.best_round["kubernetes"]), (2, 80));
        assert!(here.settings.light && here.settings.days["cka"] == 9);
        let once = here.clone();
        here.join(there);
        assert_eq!(here, once);
        here.join(once.clone());
        assert_eq!(here, once);
    }

    #[test]
    fn a_file_of_an_earlier_version_can_be_read() {
        let old = r#"{"exams": [{"exam": "cka", "seed": "s", "finished": 1, "took": 2,
            "percent": 3, "passed": false, "domains": {}}], "settings": {"light": true}}"#;
        let old: Progress = serde_json::from_str(old).unwrap();
        assert!(old.exams[0].times.is_empty() && old.settings.closing == Closing::Ask);
    }

    #[test]
    fn what_went_wrong_comes_again_until_it_sticks() {
        let mut p = Progress::default();
        p.checked("at once", 100, 10);
        assert!(!p.to_repeat("at once", 1000 * DAY));
        p.checked("a", 50, 10);
        assert!(p.to_repeat("a", 10));
        p.checked("a", 100, 20);
        assert!(!p.to_repeat("a", 21) && p.to_repeat("a", 20 + DAY));
        // Too early: the day stays as it was.
        p.checked("a", 100, 30);
        assert!(p.to_repeat("a", 20 + DAY));
        p.checked("a", 100, 2 * DAY);
        assert!(!p.to_repeat("a", 3 * DAY) && p.to_repeat("a", 9 * DAY));
        p.checked("a", 100, 9 * DAY);
        assert!(!p.to_repeat("a", 1000 * DAY));
        p.checked("a", 0, 1000 * DAY);
        assert!(p.to_repeat("a", 1000 * DAY));
        // Solved after a look at the solution: once more tomorrow, without it.
        p.peeked("b");
        assert!(!p.to_repeat("b", 10));
        p.checked("b", 100, 10);
        assert!(p.to_repeat("b", 10 + DAY));
    }

    #[test]
    fn days_in_a_row_are_counted() {
        let mut p = Progress::default();
        assert_eq!((p.row_of_days(9 * DAY), p.longest_row()), (0, 0));
        for day in [1, 2, 3, 4, 7, 8] {
            p.seen_on(day * DAY + 5);
        }
        assert_eq!(p.longest_row(), 4);
        // Today is not over yet.
        assert_eq!([8, 9, 10].map(|d| p.row_of_days(d * DAY)), [2, 2, 0]);
    }

    #[test]
    fn who_saw_the_solution_did_not_find_it_alone() {
        let mut p = Progress::default();
        p.peeked("a");
        for task in ["a", "b"] {
            p.checked(task, 30, 1);
            p.checked(task, 100, 2);
            p.solved_so(task, true, false);
        }
        assert!(!p.tasks["a"].clean && p.tasks["b"].clean);
        assert!(p.tasks["b"].mended && !p.tasks["b"].swift);
    }

    #[test]
    fn tasks_nobody_touched_in_an_exam_are_forgotten() {
        let mut p = Progress::default();
        for (task, percent, at) in [("untouched", 12, 9), ("solved", 100, 9), ("tried", 40, 5)] {
            p.checked(task, percent, at);
        }
        p.exams.push(ExamRecord {
            exam: "cka".into(),
            seed: "x".into(),
            finished: 9,
            took: 1,
            percent: 6,
            passed: false,
            domains: BTreeMap::new(),
            times: BTreeMap::new(),
        });
        p.tidy();
        assert_eq!(p.tasks.keys().collect::<Vec<_>>(), ["solved", "tried"]);
    }

    #[test]
    fn a_damaged_file_is_not_overwritten_by_reading() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.json");
        std::fs::write(&path, "{oops").unwrap();
        assert!(matches!(Store::at(&path).read(), Err(Error::Damaged(..))));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{oops");
    }
}
