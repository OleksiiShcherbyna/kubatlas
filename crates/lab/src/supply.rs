//! The files a lab is made of when they come with the program: with them nothing has to be
//! downloaded, and a lab can be made without the internet.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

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

    /// Where Multipass is published.
    pub const MULTIPASS: &str = "https://github.com/canonical/multipass/releases/download/v1.17.2";
    /// Its installers: what they are called here, there, and their checksums.
    pub const INSTALLERS: [(&str, &str, &str); 2] = [
        (
            "multipass.pkg",
            "multipass-1.17.2%2Bmac-Darwin.pkg",
            "87bea28b67857eda23d61a5c5133dfd08da6bd082002d44585aa02bbb46dff0a",
        ),
        (
            "multipass.msi",
            "multipass-1.17.2%2Bwin-win64.msi",
            "f4e5e1c0055d3a8c87db14b28681a4980f131013c8ca6a751b28a4a956b0b837",
        ),
    ];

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

    /// Downloads Kubernetes and its images to this computer. They stay here, so the next lab is
    /// made without the internet and much sooner. `None` when that does not work.
    pub(crate) fn gather() -> Option<Self> {
        let folder = Self::home()?;
        std::fs::create_dir_all(&folder).ok()?;
        let arch = match std::env::consts::ARCH {
            "aarch64" => "arm64",
            "x86_64" => "amd64",
            _ => return None,
        };
        let from = format!(
            "{}/{}",
            crate::cluster::RELEASES,
            crate::K3S.replace('+', "%2B")
        );
        let get = |file: &str, to: &str| -> Option<()> {
            let part = folder.join(format!("{to}.part"));
            let url = format!("{from}/{file}");
            let args = ["-fsSL", "--retry", "3", "-o", part.to_str()?, &url];
            let out =
                crate::run("curl", &args, "", std::time::Duration::from_secs(15 * 60)).ok()?;
            // In one step: half a file is never taken for a whole one.
            (out.code == 0).then(|| std::fs::rename(&part, folder.join(to)).ok())?
        };
        let k3s = if arch == "arm64" { "k3s-arm64" } else { "k3s" };
        let system = format!("k3s-airgap-images-{arch}.tar.zst");
        std::thread::scope(|scope| {
            let images = scope.spawn(|| get(&system, Self::SYSTEM));
            get(&format!("sha256sum-{arch}.txt"), "sums.txt")?;
            get(k3s, Self::K3S)?;
            images.join().ok()?
        })?;
        let theirs = std::fs::read_to_string(folder.join("sums.txt")).ok()?;
        let mut ours = String::new();
        for (file, name) in [(k3s, Self::K3S), (&system, Self::SYSTEM)] {
            let sum = crate::cluster::sum_of(&theirs, file)?;
            ours += &format!("{sum}  {name}\n");
        }
        std::fs::write(folder.join(Self::VERSION), crate::K3S).ok()?;
        std::fs::write(folder.join(Self::SUMS), ours).ok()?;
        Self::at(folder)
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

    /// Downloads that installer. `None` when that does not work or it is not what it should be.
    #[must_use]
    pub fn fetch_installer() -> Option<PathBuf> {
        let (name, file, wanted) = Self::INSTALLERS
            .into_iter()
            .find(|(name, ..)| name.ends_with(if cfg!(windows) { "msi" } else { "pkg" }))
            .filter(|_| cfg!(any(windows, target_os = "macos")))?;
        let folder = dirs::cache_dir()?.join("kubatlas");
        std::fs::create_dir_all(&folder).ok()?;
        let path = folder.join(name);
        let right = || {
            let bytes = std::fs::read(&path).ok()?;
            let sum: String = Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            (sum == wanted).then(|| path.clone())
        };
        if let Some(path) = right() {
            return Some(path);
        }
        let url = format!("{}/{file}", Self::MULTIPASS);
        let args = ["-fsSL", "--retry", "3", "-o", path.to_str()?, &url];
        let time = std::time::Duration::from_secs(15 * 60);
        let out = crate::run("curl", &args, "", time).ok()?;
        if out.code == 0 { right() } else { None }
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
