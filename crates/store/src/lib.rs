//! Progress and history, in one file that can be read and copied.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;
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
    /// Nothing glides or grows.
    pub calm: bool,
    /// Does not look for a new version at the start.
    pub quiet: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: String::new(),
            light: false,
            scale: 100,
            terminal: 14,
            calm: false,
            quiet: false,
        }
    }
}

impl Progress {
    /// Takes down a check of a task.
    pub fn checked(&mut self, task: &str, percent: u32, now: u64) {
        let record = self.tasks.entry(task.to_owned()).or_default();
        record.tries += 1;
        record.best = record.best.max(percent);
        record.last = now;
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
