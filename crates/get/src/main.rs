//! Installs Kubatlas, or brings it up to date, and opens it. No administrator is needed.
//!
//! - `KUBATLAS_SMALL=1`: only the program. Ubuntu and Kubernetes are then downloaded when the lab
//!   is created, and not now.
//! - `KUBATLAS_DIR`: where to put it. Without it: `/Applications`, else `~/Applications`, on
//!   macOS; `~/.local/share/Kubatlas` on Linux; `%LOCALAPPDATA%\Programs\Kubatlas` on Windows.
//! - `KUBATLAS_FROM`: a folder or an address with the files of a release instead of the latest.
//! - `KUBATLAS_OPEN=0`: do not open it afterwards.

use std::env;
use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};

use kubatlas_update::{LATEST, NAME};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    if let Err(e) = run() {
        eprintln!("\nKubatlas was not installed: {e}.");
        std::process::exit(1);
    }
}

fn set(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

/// A bar that grows in its line.
fn bar(share: f32) {
    let done = (share.clamp(0.0, 1.0) * 40.0) as usize;
    print!(
        "\r  [{:<40}] {:>3.0}%",
        "#".repeat(done),
        share.min(1.0) * 100.0
    );
    // A terminal that shows nothing is no reason to stop.
    let _ = std::io::stdout().flush();
}

fn run() -> Result {
    let from = set("KUBATLAS_FROM").unwrap_or_else(|| LATEST.into());
    let folder = match set("KUBATLAS_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => system::folder()?,
    };
    let target = std::path::absolute(folder)?.join(NAME);
    let release = kubatlas_update::find(&from)?;
    println!("Kubatlas {}", release.version);
    kubatlas_update::install(&from, &release, &target, &mut bar)
        .map_err(|e| format!("{e}. If Kubatlas is open, quit it and try again"))?;
    let program = target.join(system::PROGRAM);
    system::finish(&program)?;
    println!("\nInstalled: {}", target.display());
    if set("KUBATLAS_SMALL").is_none() {
        println!("Now everything for the lab, about 1 GB. Later it needs no internet.");
        match kubatlas_update::install_lab(&from, &release, &mut bar) {
            Ok(()) => println!("\nThe lab is ready to be created."),
            // The program works without them: it gets what it needs when the lab is created.
            Err(e) => println!("\nNot now: {e}. Kubatlas gets them when you create the lab."),
        }
    }
    if set("KUBATLAS_OPEN").as_deref() != Some("0") {
        system::open(&target, &program)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod system {
    use std::fs;
    use std::process::Command;

    use super::*;

    pub const PROGRAM: &str = "Contents/MacOS/kubatlas";

    pub fn folder() -> Result<PathBuf> {
        let all = PathBuf::from("/Applications");
        let trial = all.join(".kubatlas-trial");
        if fs::create_dir(&trial).is_ok() {
            fs::remove_dir(&trial)?;
            return Ok(all);
        }
        Ok(dirs::home_dir()
            .ok_or("no home folder")?
            .join("Applications"))
    }

    pub fn finish(program: &Path) -> Result {
        let app = program.ancestors().nth(3).ok_or("no app")?;
        let whole = Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(app)
            .status()?;
        if whole.success() {
            Ok(())
        } else {
            Err("the app is not whole".into())
        }
    }

    pub fn open(app: &Path, _: &Path) -> Result {
        Command::new("/usr/bin/open").arg(app).status()?;
        Ok(())
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod system {
    use std::fs;
    use std::process::Command;

    use super::*;

    pub const PROGRAM: &str = "kubatlas";

    pub fn folder() -> Result<PathBuf> {
        Ok(dirs::data_dir().ok_or("no home folder")?)
    }

    pub fn finish(program: &Path) -> Result {
        let home = dirs::home_dir().ok_or("no home folder")?;
        let bin = home.join(".local/bin");
        fs::create_dir_all(&bin)?;
        for name in ["kubatlas", "kubatlas-cli"] {
            let link = bin.join(name);
            if link.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
                fs::remove_file(&link)?;
            }
            std::os::unix::fs::symlink(program.with_file_name(name), &link)
                .map_err(|e| format!("{}: {e}", link.display()))?;
        }
        let menu = dirs::data_dir()
            .ok_or("no home folder")?
            .join("applications");
        fs::create_dir_all(&menu)?;
        let icon = program.with_file_name("kubatlas.png");
        let entry = fs::read_to_string(program.with_file_name("kubatlas.desktop"))?
            .replace("Exec=kubatlas", &format!("Exec=\"{}\"", program.display()))
            .replace("Icon=kubatlas", &format!("Icon={}", icon.display()));
        fs::write(menu.join("kubatlas.desktop"), entry)?;
        Ok(())
    }

    pub fn open(_: &Path, program: &Path) -> Result {
        Command::new(program).spawn()?;
        Ok(())
    }
}

#[cfg(windows)]
mod system {
    use std::fs;
    use std::process::Command;

    use super::*;

    pub const PROGRAM: &str = "kubatlas.exe";

    pub fn folder() -> Result<PathBuf> {
        Ok(dirs::data_local_dir()
            .ok_or("no folder for programs")?
            .join("Programs"))
    }

    pub fn finish(program: &Path) -> Result {
        let menu = dirs::data_dir()
            .ok_or("no Start menu")?
            .join(r"Microsoft\Windows\Start Menu\Programs");
        mslnk::ShellLink::new(program)?.create_lnk(menu.join("Kubatlas.lnk"))?;
        Ok(())
    }

    pub fn open(_: &Path, program: &Path) -> Result {
        Command::new(program).spawn()?;
        Ok(())
    }
}
