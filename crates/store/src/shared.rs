//! Several computers, one progress: each writes a file of its own into a folder that some cloud
//! carries from one to the other, and reads those of the others. So no two ever write the same
//! file, and there is nothing to quarrel about.

use std::path::{Path, PathBuf};

use crate::{Error, Progress, Settings, Store};

const NAME: &str = "kubatlas-";

#[derive(Debug, Clone)]
pub struct Shared {
    folder: PathBuf,
    /// The name of the file of this computer.
    own: String,
}

impl Shared {
    /// `here` tells this computer from the others.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>, here: &str) -> Self {
        Self {
            folder: folder.into(),
            own: format!("{NAME}{here}.json"),
        }
    }

    /// Adds what the others have done, and lays down what is known here. Gives back the whole.
    ///
    /// # Errors
    /// The folder is not there, or cannot be written to.
    pub fn meet(&self, mine: &Progress) -> Result<Progress, Error> {
        let fail = |e| Error::Io(self.folder.clone(), e);
        let mut whole = mine.clone();
        // A folder that is gone is not made anew: it may be on a disk that is not plugged in.
        for entry in std::fs::read_dir(&self.folder).map_err(fail)? {
            let path = entry.map_err(fail)?.path();
            // A file that has only half arrived is read the next time.
            if self.of_another(&path)
                && let Ok(theirs) = Store::at(path).read()
            {
                whole.join(theirs);
            }
        }
        // How the window is set up is nobody else's business, and neither is where the folder lies.
        let told = Progress {
            settings: Settings {
                days: whole.settings.days.clone(),
                ..Settings::default()
            },
            ..whole.clone()
        };
        let own = Store::at(self.folder.join(&self.own));
        if own.read().ok().as_ref() != Some(&told) {
            own.write(&told)?;
        }
        Ok(whole)
    }

    fn of_another(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str());
        let ours = |n: &str| n.starts_with(NAME) && n != self.own;
        name.is_some_and(ours) && path.extension().is_some_and(|e| e == "json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_computers_know_the_same_in_the_end() {
        let dir = tempfile::tempdir().unwrap();
        let [desk, lap] = ["a", "b"].map(|n| Shared::new(dir.path(), n));
        let (mut at_desk, mut at_lap) = (Progress::default(), Progress::default());
        at_desk.checked("one", 100, 5);
        at_desk.settings.light = true;
        at_desk.settings.folder = "/somewhere".into();
        at_lap.checked("two", 100, 9);
        at_desk = desk.meet(&at_desk).unwrap();
        at_lap = lap.meet(&at_lap).unwrap();
        at_desk = desk.meet(&at_desk).unwrap();
        assert!(at_desk.solved("two") && at_lap.solved("one"));
        assert_eq!(at_desk.tasks, at_lap.tasks);
        // The window of each stays its own, and nobody reads where the folder lies.
        assert!(at_desk.settings.light && !at_lap.settings.light);
        let told = std::fs::read_to_string(dir.path().join("kubatlas-a.json")).unwrap();
        assert!(!told.contains("/somewhere"));
        // Once more changes nothing.
        assert_eq!(desk.meet(&at_desk).unwrap(), at_desk);
    }

    #[test]
    fn half_a_file_and_strange_ones_do_no_harm() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("kubatlas-b.json"), "{ \"tasks\"").unwrap();
        std::fs::write(dir.path().join("holiday.json"), "[]").unwrap();
        let here = Shared::new(dir.path(), "a");
        assert_eq!(
            here.meet(&Progress::default()).unwrap(),
            Progress::default()
        );
        let half = std::fs::read_to_string(dir.path().join("kubatlas-b.json")).unwrap();
        assert_eq!(half, "{ \"tasks\"");
    }

    #[test]
    fn a_folder_that_is_gone_is_not_made_anew() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("stick");
        assert!(Shared::new(&gone, "a").meet(&Progress::default()).is_err());
        assert!(!gone.exists());
    }
}
