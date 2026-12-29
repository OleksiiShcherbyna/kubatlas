//! Progress and history, in one file that can be read and copied.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: String::new(),
            light: false,
            scale: 100,
            terminal: 14,
            split: 44,
            calm: false,
            quiet: false,
            days: BTreeMap::new(),
            welcomed: false,
        }
    }
}

impl Progress {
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

    /// Takes down that something was done on this day.
    pub fn seen_on(&mut self, now: u64) {
        self.days.insert(now / DAY);
    }

    /// Earlier versions did not write the days down. What is known of them is filled in.
    pub fn tidy_days(&mut self) {
        let tasks = self.tasks.values().filter(|t| t.tries > 0).map(|t| t.last);
        let exams = self.exams.iter().map(|e| e.finished);
        let days: Vec<u64> = tasks.chain(exams).map(|at| at / DAY).collect();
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
