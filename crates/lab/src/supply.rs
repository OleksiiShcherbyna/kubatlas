//! The files a lab is made of when they come with the program: with them nothing has to be
//! downloaded, and a lab can be made without the internet.

use std::path::{Path, PathBuf};

/// A folder with the files of a lab. `cargo xtask lab` makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supply(PathBuf);

impl Supply {
    /// Ubuntu for the machine.
    pub const UBUNTU: &str = "ubuntu.img";
    /// Kubernetes itself.
    pub const K3S: &str = "k3s";
    /// The images Kubernetes starts from.
    pub const SYSTEM: &str = "system-images.tar.zst";
    /// The images the tasks start from.
    pub const TASKS: &str = "task-images.tar";
    /// Which Kubernetes they are for.
    pub const VERSION: &str = "version";
    /// The checksums of all of them.
    pub const SUMS: &str = "SHA256SUMS";

    /// The files in this folder, if they are there and for the Kubernetes of this program.
    #[must_use]
    pub fn at(folder: PathBuf) -> Option<Self> {
        let version = std::fs::read_to_string(folder.join(Self::VERSION)).ok()?;
        (version.trim() == crate::K3S && folder.join(Self::SUMS).is_file()).then_some(Self(folder))
    }

    /// Where the installer puts them: apart from the program, so that an update of the program
    /// leaves them alone.
    #[must_use]
    pub fn home() -> Option<PathBuf> {
        Some(dirs::data_dir()?.join("kubatlas/lab"))
    }

    /// The files that came with the running program.
    #[must_use]
    pub fn found() -> Option<Self> {
        let program = std::env::current_exe().ok()?;
        // Built from source: `target/release` and `dist/lab` are neighbours.
        let built = program.parent().map(|f| f.join("../../dist/lab"));
        [Self::home(), built]
            .into_iter()
            .flatten()
            .find_map(Self::at)
    }

    /// One of the files, if it is there.
    #[must_use]
    pub fn file(&self, name: &str) -> Option<PathBuf> {
        let path = self.0.join(name);
        // Without `..`, which another program may not want to follow.
        path.is_file()
            .then(|| path.canonicalize().map_or(path, plain))
    }

    /// The installer of Multipass for this system.
    #[must_use]
    pub fn installer(&self) -> Option<PathBuf> {
        ["multipass.pkg", "multipass.msi"]
            .into_iter()
            .find_map(|name| self.file(name))
    }

    /// What is written about their checksums.
    pub(crate) fn sums(&self) -> String {
        std::fs::read_to_string(self.0.join(Self::SUMS)).unwrap_or_default()
    }
}

/// Windows puts `\\?\` before a path it has looked up, and few programs understand that.
fn plain(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|p| p.strip_prefix(r"\\?\")) {
        Some(rest) => Path::new(rest).to_owned(),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_counts_only_with_its_checksums() {
        let folder = std::env::temp_dir().join(format!("kubatlas-supply-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(Supply::at(folder.clone()), None);
        std::fs::write(folder.join(Supply::SUMS), "aa  k3s\n").unwrap();
        std::fs::write(folder.join(Supply::VERSION), "v1.0.0").unwrap();
        assert_eq!(Supply::at(folder.clone()), None, "for another Kubernetes");
        std::fs::write(folder.join(Supply::VERSION), crate::K3S).unwrap();
        std::fs::write(folder.join(Supply::K3S), "x").unwrap();
        let supply = Supply::at(folder.clone()).unwrap();
        assert!(supply.file(Supply::K3S).is_some());
        assert!(supply.file(Supply::UBUNTU).is_none());
        assert_eq!(supply.installer(), None);
        assert_eq!(supply.sums(), "aa  k3s\n");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
