//! Tasks that somebody has written for themself or for others: one file each, beside the progress.

use std::path::Path;

use crate::library::essential;
use crate::{Curriculum, Error, Library, Result, Task};

/// What the id of every such task begins with, so that none can take the place of ours.
pub const PREFIX: &str = "own-";
/// Larger than any task needs to be.
const LARGEST: u64 = 512 * 1024;

/// A task to begin with. It works as it is.
pub const SAMPLE: &str = include_str!("own.toml");

/// Reads a task and sees whether one can work with it.
///
/// # Errors
/// It is not a task, or something is missing without which it cannot be solved or checked.
pub fn parse(text: &str, curriculum: &Curriculum) -> Result<Task> {
    let broken = |what: String| Error::format(Path::new("task"), what);
    let mut task: Task = toml::from_str(text).map_err(|e| broken(e.message().to_owned()))?;
    if !task.id.starts_with(PREFIX) {
        task.id.insert_str(0, PREFIX);
    }
    let faults = essential(&task, curriculum);
    if faults.is_empty() {
        Ok(task)
    } else {
        Err(broken(faults.join("; ")))
    }
}

/// Reads the file somebody has chosen.
///
/// # Errors
/// It cannot be read, or is not a task.
pub fn open(path: &Path, curriculum: &Curriculum) -> Result<Task> {
    let size = std::fs::metadata(path).map_err(|e| Error::io(path, e))?;
    if size.len() > LARGEST {
        return Err(Error::format(path, "too large for a task"));
    }
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    parse(&text, curriculum)
}

/// Everything in the folder. What is broken is left out, and left alone.
#[must_use]
pub fn all(dir: &Path, curriculum: &Curriculum) -> Vec<Task> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| open(&p, curriculum).ok())
        .collect()
}

/// Puts a task into the folder.
///
/// # Errors
/// It cannot be written.
pub fn keep(dir: &Path, task: &Task) -> Result<()> {
    let path = dir.join(format!("{}.toml", task.id));
    let text = toml::to_string(task).map_err(|e| Error::format(&path, e))?;
    std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
    std::fs::write(&path, text).map_err(|e| Error::io(&path, e))
}

/// Takes a task out of the folder. Its id was read by [`parse`], so it is no path.
///
/// # Errors
/// It cannot be deleted.
pub fn drop(dir: &Path, task: &Task) -> Result<()> {
    let path = dir.join(format!("{}.toml", task.id));
    std::fs::remove_file(&path).map_err(|e| Error::io(&path, e))
}

impl Task {
    /// Whether its work is done in the cluster. Docker, Go and OpenTofu are beside it.
    #[must_use]
    pub fn in_cluster(&self) -> bool {
        use crate::Need;
        let beside = |need: &Need| matches!(need, Need::Docker | Need::Go);
        !self.needs.iter().any(beside)
    }

    /// Whether it did not come with the program.
    #[must_use]
    pub fn own(&self) -> bool {
        self.id.starts_with(PREFIX)
    }
}

impl Library {
    /// Puts a task in its place, instead of one with the same id.
    pub fn add(&mut self, task: Task) {
        match self.tasks.binary_search_by(|t| t.id.cmp(&task.id)) {
            Ok(at) => self.tasks[at] = task,
            Err(at) => self.tasks.insert(at, task),
        }
    }

    /// Those that did not come with the program.
    pub fn own(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|t| t.own())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_works_and_comes_back_from_the_folder() {
        let official = Curriculum::official();
        let task = parse(SAMPLE, &official).unwrap();
        assert!(task.own());
        let dir = std::env::temp_dir().join(format!("kubatlas-own-{}", std::process::id()));
        keep(&dir, &task).unwrap();
        std::fs::write(dir.join("broken.toml"), "id = 3").unwrap();
        assert_eq!(all(&dir, &official), std::slice::from_ref(&task));
        drop(&dir, &task).unwrap();
        assert!(all(&dir, &official).is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_cannot_be_solved_is_refused() {
        let official = Curriculum::official();
        for (from, to) in [
            ("sample-greeting", "../../somewhere"),
            ("cka/workloads", "cka/nowhere"),
            ("https://", "file://"),
            ("[[check]]", "[[chek]]"),
        ] {
            assert!(SAMPLE.contains(from), "{from}");
            assert!(parse(&SAMPLE.replace(from, to), &official).is_err(), "{to}");
        }
    }

    #[test]
    fn a_task_of_ones_own_never_takes_the_place_of_ours() {
        let mut library = Library::built_in().unwrap();
        let before = library.tasks.len();
        let text = SAMPLE.replace("sample-greeting", &library.tasks[0].id);
        let task = parse(&text, &Curriculum::official()).unwrap();
        library.add(task.clone());
        library.add(task);
        assert_eq!(
            (library.tasks.len(), library.own().count()),
            (before + 1, 1)
        );
        assert!(library.tasks.is_sorted_by(|a, b| a.id < b.id));
    }
}
