//! The latest release: finding it, checking it and putting it in the place of the old one.
//!
//! A release is described by `latest.json`. When the project has a key for releases, its public
//! half is in `release.pub`, and a description without a valid signature is refused. Every file is
//! compared with the checksum in the description. Files are fetched with `curl` and unpacked with
//! `tar`, which macOS, Windows and nearly every Linux have.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Where the latest release is.
pub const LATEST: &str = "https://github.com/Pitchfork-us/kubatlas/releases/latest/download";

/// The public half of the key of the project, in hexadecimal digits. Empty: there is none yet.
const PUBLIC_KEY: &str = include_str!("../release.pub");

/// What can go wrong.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The page of the releases does not answer, or there is no release.
    #[error("there is no release to be had: {0}")]
    Network(String),
    /// The description is not signed with the key of the project.
    #[error("the signature of the release is not valid")]
    Signature,
    /// The description cannot be understood.
    #[error("the description of the release cannot be read: {0}")]
    Description(String),
    /// Nothing for this computer.
    #[error("the release has no file for {0}")]
    NoFile(String),
    /// What came over is not what was released.
    #[error("the file came over damaged")]
    Damaged,
    /// This copy was built from source or belongs to a package.
    #[error("this copy cannot replace itself")]
    NotOurs,
    /// A program of the system failed.
    #[error("{0}")]
    Failed(String),
    /// Files could not be read or written.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// The result of all of it.
pub type Result<T = ()> = std::result::Result<T, Error>;

/// One file of a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// `kubatlas` or `lab`.
    pub part: String,
    /// `macos-aarch64`.
    pub platform: String,
    /// Its name beside the description.
    pub name: String,
    /// Its checksum.
    pub sha256: String,
    /// Its size in bytes.
    pub size: u64,
}

/// A release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// `0.2.0`.
    pub version: String,
    /// Everything it consists of.
    pub files: Vec<File>,
}

/// The name of this computer in a release.
#[must_use]
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

impl Release {
    /// The file of this part for this computer.
    ///
    /// # Errors
    /// There is none.
    pub fn file(&self, part: &str) -> Result<&File> {
        let here = platform();
        let mut files = self.files.iter();
        files
            .find(|f| f.part == part && f.platform == here)
            .ok_or_else(|| Error::NoFile(format!("{part} on {here}")))
    }

    /// Whether it is newer than this version.
    #[must_use]
    pub fn newer_than(&self, version: &str) -> bool {
        matches!((numbers(&self.version), numbers(version)), (Some(a), Some(b)) if a > b)
    }
}

fn numbers(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    let all = [next()?, next()?, next()?];
    parts.next().is_none().then_some(all)
}

/// Digits such as `a0ff` as bytes.
#[must_use]
pub fn bytes(hex: &str) -> Option<Vec<u8>> {
    let hex = hex.trim();
    (hex.len().is_multiple_of(2) && hex.is_ascii()).then_some(())?;
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

/// Bytes as digits such as `a0ff`.
#[must_use]
pub fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// The checksum of a file.
///
/// # Errors
/// It cannot be read.
pub fn sum_of(path: &Path) -> Result<String> {
    let (mut file, mut part, mut sum) = (fs::File::open(path)?, vec![0; 1 << 20], Sha256::new());
    loop {
        match file.read(&mut part)? {
            0 => break,
            n => sum.update(&part[..n]),
        }
    }
    Ok(hex(sum.finalize()))
}

/// A program of the system, without a window of its own on Windows.
fn program(name: &str) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut command = Command::new(name);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

/// Gets one file, from a folder or from the network, and tells how many bytes are there.
fn get(from: &str, name: &str, to: &Path, tell: &mut dyn FnMut(u64)) -> Result {
    if !from.starts_with("https://") {
        fs::copy(Path::new(from).join(name), to)?;
        return Ok(());
    }
    let mut curl = program("curl")
        .args(["-fsSL", "--retry", "5", "--connect-timeout", "15"])
        // A line that has gone silent is given up after a minute.
        .args(["--speed-limit", "1", "--speed-time", "60", "-o"])
        .arg(to)
        .arg(format!("{from}/{name}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::Failed(format!("curl: {e}")))?;
    loop {
        if let Some(status) = curl.try_wait()? {
            if status.success() {
                return Ok(());
            }
            let mut said = String::new();
            if let Some(mut err) = curl.stderr.take() {
                // Its last words are only an addition.
                let _ = err.read_to_string(&mut said);
            }
            return Err(Error::Network(said.trim().to_owned()));
        }
        tell(fs::metadata(to).map_or(0, |m| m.len()));
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Asks what the latest release is.
///
/// # Errors
/// There is none, or its description is not genuine.
pub fn find(from: &str) -> Result<Release> {
    let work = Work::beside(&std::env::temp_dir().join("kubatlas"))?;
    let path = work.0.join("latest.json");
    get(from, "latest.json", &path, &mut |_| ())?;
    let text = fs::read(&path)?;
    // A folder of this computer is the choice of whoever sits at it; what comes over the network
    // has to be signed.
    if from.starts_with("https://") && !PUBLIC_KEY.trim().is_empty() {
        let path = work.0.join("latest.json.sig");
        get(from, "latest.json.sig", &path, &mut |_| ())?;
        genuine(&text, &fs::read_to_string(path)?, PUBLIC_KEY)?;
    }
    serde_json::from_slice(&text).map_err(|e| Error::Description(e.to_string()))
}

fn genuine(text: &[u8], signature: &str, key: &str) -> Result {
    let key = bytes(key).and_then(|k| k.try_into().ok());
    let key = key.and_then(|k: [u8; 32]| VerifyingKey::from_bytes(&k).ok());
    let signature = bytes(signature).and_then(|s| s.try_into().ok());
    let (Some(key), Some(signature)) = (key, signature) else {
        return Err(Error::Signature);
    };
    key.verify_strict(text, &Signature::from_bytes(&signature))
        .map_err(|_| Error::Signature)
}

/// A folder for unfinished things. It is removed when this ends, however it ends.
struct Work(PathBuf);

impl Work {
    /// Beside `target`, so that the last step is a rename and not a copy.
    fn beside(target: &Path) -> Result<Self> {
        let folder = target.parent().ok_or(Error::NotOurs)?;
        let path = folder.join(format!(".kubatlas-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        // What is left behind does no harm.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Fetches a file of the release, checks it and unpacks it into `work`.
fn bring(from: &str, file: &File, work: &Path, tell: &mut dyn FnMut(f32)) -> Result {
    let packed = work.join(&file.name);
    let whole = file.size.max(1) as f32;
    get(from, &file.name, &packed, &mut |n| tell(n as f32 / whole))?;
    if sum_of(&packed)? != file.sha256 {
        return Err(Error::Damaged);
    }
    // The `tar` of Windows and macOS reads zip files too.
    let status = program("tar")
        .arg("-xf")
        .arg(&packed)
        .arg("-C")
        .arg(work)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| Error::Failed(format!("tar: {e}")))?;
    if !status.success() {
        return Err(Error::Failed("the file cannot be unpacked".into()));
    }
    tell(1.0);
    Ok(fs::remove_file(&packed)?)
}

/// What a release calls the program: an app on macOS, a folder elsewhere.
pub const NAME: &str = if cfg!(target_os = "macos") {
    "Kubatlas.app"
} else {
    "Kubatlas"
};

/// Installs the program as `target`, which ends in [`NAME`], over an older one if there is one.
///
/// # Errors
/// It cannot be fetched, is damaged, or cannot be written there.
pub fn install(from: &str, release: &Release, target: &Path, tell: &mut dyn FnMut(f32)) -> Result {
    let file = release.file("kubatlas")?;
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    let work = Work::beside(target)?;
    bring(from, file, &work.0, tell)?;
    put(&work.0.join(NAME), target, &work.0.join("old"))
}

/// Puts the new one in the place of the old one, which comes back if that fails.
fn put(new: &Path, target: &Path, aside: &Path) -> Result {
    if cfg!(windows) && target.exists() {
        put_files(new, target)
    } else {
        swap(new, target, aside)
    }
}

/// A folder in which a program runs cannot be moved on Windows, but each of its files can.
fn put_files(new: &Path, target: &Path) -> Result {
    let mut done: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(new)? {
        let entry = entry?;
        let there = target.join(entry.file_name());
        if let Err(e) = swap(&entry.path(), &there, &old(&there)) {
            // All of one version or all of the other.
            for there in done.iter().rev() {
                let before = old(there);
                if before.exists() {
                    fs::rename(there, new.join(there.file_name().unwrap_or_default()))?;
                    fs::rename(before, there)?;
                }
            }
            return Err(e);
        }
        done.push(there);
    }
    Ok(())
}

/// Moves `target` aside and `new` into its place. If that fails, `target` is there as before.
fn swap(new: &Path, target: &Path, aside: &Path) -> Result {
    let there = target.exists();
    if there {
        fs::rename(target, aside)?;
    }
    if let Err(e) = fs::rename(new, target) {
        if there {
            fs::rename(aside, target)?;
        }
        return Err(e.into());
    }
    Ok(())
}

fn old(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".old");
    name.into()
}

/// The place of the running program, if it was installed and can replace itself.
#[must_use]
pub fn installed() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    let target = if cfg!(target_os = "macos") {
        program.ancestors().nth(3)?
    } else {
        program.parent()?
    };
    // One built from source is in a folder of another name.
    (target.file_name()? == NAME).then(|| target.to_owned())
}

/// Removes what an update on Windows had to leave behind.
pub fn clean_up() {
    let Some(target) = installed().filter(|_| cfg!(windows)) else {
        return;
    };
    for entry in fs::read_dir(target).into_iter().flatten().flatten() {
        if entry.path().extension().is_some_and(|e| e == "old") {
            // Next time, then.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Gets the files of the lab, unless the same ones are there already.
///
/// # Errors
/// They cannot be fetched, are damaged, or cannot be written.
pub fn install_lab(from: &str, release: &Release, tell: &mut dyn FnMut(f32)) -> Result {
    let file = release.file("lab")?;
    let target = kubatlas_lab::Supply::home()
        .ok_or_else(|| Error::Failed("no folder for the data of programs".into()))?;
    let mark = target.join("archive");
    if fs::read_to_string(&mark).is_ok_and(|sum| sum == file.sha256) {
        return Ok(());
    }
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    let work = Work::beside(&target)?;
    bring(from, file, &work.0, tell)?;
    let new = work.0.join("lab");
    fs::write(new.join("archive"), &file.sha256)?;
    swap(&new, &target, &work.0.join("old"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn versions_are_compared_as_numbers() {
        let release = |version: &str| Release {
            version: version.into(),
            files: Vec::new(),
        };
        assert!(release("0.10.0").newer_than("0.9.9"));
        assert!(!release("0.9.0").newer_than("0.9.0"));
        assert!(!release("rubbish").newer_than("0.1.0"));
    }

    #[test]
    fn only_the_right_key_opens_the_door() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = hex(key.verifying_key().to_bytes());
        let signature = hex(key.sign(b"release").to_bytes());
        assert!(genuine(b"release", &signature, &public).is_ok());
        assert!(genuine(b"another", &signature, &public).is_err());
        assert!(genuine(b"release", "", &public).is_err());
        let other = hex(SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes());
        assert!(genuine(b"release", &signature, &other).is_err());
    }

    #[test]
    fn an_update_that_fails_halfway_leaves_the_old_one_whole() {
        let dir = std::env::temp_dir().join(format!("kubatlas-swap-{}", std::process::id()));
        let (new, target) = (dir.join("new"), dir.join("target"));
        for (folder, text) in [(&new, "2"), (&target, "1")] {
            fs::create_dir_all(folder).unwrap();
            for file in ["a", "b", "c"] {
                fs::write(folder.join(file), text).unwrap();
            }
        }
        // One of the files cannot be put aside: a folder that is not empty is in the way.
        fs::create_dir_all(target.join("b.old/full")).unwrap();
        assert!(put_files(&new, &target).is_err());
        for file in ["a", "b", "c"] {
            assert_eq!(
                fs::read_to_string(target.join(file)).unwrap(),
                "1",
                "{file}"
            );
        }
        // And a folder whose successor is missing comes back.
        assert!(swap(&dir.join("none"), &target, &dir.join("aside")).is_err());
        assert!(target.join("a").exists());
        fs::remove_dir_all(target.join("b.old")).unwrap();
        put_files(&new, &target).unwrap();
        for file in ["a", "b", "c"] {
            assert_eq!(
                fs::read_to_string(target.join(file)).unwrap(),
                "2",
                "{file}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    /// A release in a folder, as `cargo xtask describe` leaves it.
    fn release(folder: &Path, text: &str) -> Release {
        let new = folder.join("make").join(NAME);
        fs::create_dir_all(&new).unwrap();
        fs::write(new.join("version"), text).unwrap();
        let packed = folder.join("program.tar.gz");
        let made = Command::new("tar")
            .arg("-czf")
            .arg(&packed)
            .arg("-C")
            .arg(folder.join("make"))
            .arg(NAME)
            .status();
        assert!(made.unwrap().success());
        Release {
            version: "9.0.0".into(),
            files: vec![File {
                part: "kubatlas".into(),
                platform: platform(),
                name: "program.tar.gz".into(),
                sha256: sum_of(&packed).unwrap(),
                size: 1,
            }],
        }
    }

    #[test]
    fn a_release_takes_the_place_of_the_old_one_and_a_damaged_one_does_not() {
        let dir = std::env::temp_dir().join(format!("kubatlas-update-{}", std::process::id()));
        let from = dir.to_string_lossy().into_owned();
        let target = dir.join("programs").join(NAME);
        for text in ["1", "2"] {
            let release = release(&dir, text);
            install(&from, &release, &target, &mut |_| ()).unwrap();
            assert_eq!(fs::read_to_string(target.join("version")).unwrap(), text);
        }
        let mut bad = release(&dir, "3");
        bad.files[0].sha256 = "00".into();
        let done = install(&from, &bad, &target, &mut |_| ());
        assert!(matches!(done, Err(Error::Damaged)));
        assert_eq!(fs::read_to_string(target.join("version")).unwrap(), "2");
        let left: Vec<_> = fs::read_dir(dir.join("programs")).unwrap().collect();
        assert_eq!(left.len(), 1, "nothing unfinished is left: {left:?}");
        fs::remove_dir_all(dir).unwrap();
    }
}
