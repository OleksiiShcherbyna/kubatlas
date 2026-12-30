//! A virtual machine made with Multipass, which runs on macOS, Windows and Linux: a real Linux
//! server with systemd and SSH, as at the exam.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::cluster::{NODE, quote};
use crate::run::run_with;
use crate::{Error, Host, MARK, Output, Result, Shell, State, Supply, run};

/// What a new machine sets up by itself. The editors, `jq` and `tmux` are part of Ubuntu's image.
fn first_start() -> String {
    format!(
        "#cloud-config
hostname: {NODE}
# As at the exam. Without it the machine is told the one of the computer, and Ubuntu does not know
# every old name, such as Europe/Kiev.
timezone: Etc/UTC
write_files:
  - path: {MARK}
    content: Made by Kubatlas for practice.
  # Nothing but the prompt when the terminal opens.
  - path: /etc/skel/.hushlogin
    content: \"\"
package_update: false
package_upgrade: false
bootcmd:
  # A machine for practice has no use for them, and they take the processor when it starts.
  - systemctl mask --now snapd.service snapd.socket snapd.seeded.service unattended-upgrades.service apt-daily.timer apt-daily-upgrade.timer motd-news.timer man-db.timer 2>/dev/null || true
runcmd:
  - touch /home/ubuntu/.hushlogin
"
    )
}

/// Half of the processor, but not more than four parts of it. It is only used while the cluster
/// works.
fn cores() -> usize {
    let all = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
    (all / 2).clamp(2, 4)
}

/// Where a file waits on the machine until it is there whole.
const PART: &str = "/home/ubuntu/.kubatlas-part";

/// A virtual machine named `kubatlas`.
#[derive(Debug, Clone)]
pub struct Multipass {
    name: String,
}

impl Default for Multipass {
    fn default() -> Self {
        Self {
            name: "kubatlas".into(),
        }
    }
}

/// Where Multipass puts itself; a program started from the desktop has a short `PATH`.
fn program() -> String {
    [
        "/usr/local/bin/multipass",
        "/opt/homebrew/bin/multipass",
        "/snap/bin/multipass",
        // A program that was open while Multipass was installed still has the old `PATH`.
        r"C:\Program Files\Multipass\bin\multipass.exe",
    ]
    .into_iter()
    .find(|p| std::path::Path::new(p).exists())
    .unwrap_or("multipass")
    .to_owned()
}

impl Multipass {
    /// Whether Multipass is installed.
    #[must_use]
    pub fn installed() -> bool {
        run(&program(), &["version"], "", Duration::from_secs(20)).is_ok()
    }

    fn ask(&self, args: &[&str], input: &str, timeout: Duration) -> Result<Output> {
        run(&program(), args, input, timeout).map_err(|e| match e {
            Error::Io(e) if e.kind() == std::io::ErrorKind::NotFound => Error::Missing("Multipass"),
            other => other,
        })
    }

    fn must(&self, args: &[&str], input: &str, timeout: Duration) -> Result<()> {
        let out = self.ask(args, input, timeout)?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }
}

impl Multipass {
    /// Where is written down that the machine was made here.
    fn note(&self) -> Option<PathBuf> {
        Some(
            dirs::data_dir()?
                .join("kubatlas")
                .join(format!("made-{}", self.name)),
        )
    }

    /// Without it the machine itself is asked, so it does not matter if this fails.
    fn take_note(&self) {
        if let Some(note) = self.note()
            && let Some(folder) = note.parent()
        {
            let _ = std::fs::create_dir_all(folder);
            let _ = std::fs::write(note, "");
        }
    }

    fn drop_note(&self) {
        if let Some(note) = self.note() {
            let _ = std::fs::remove_file(note);
        }
    }

    fn list(&self) -> Result<String> {
        let out = self.ask(&["list", "--format", "csv"], "", Duration::from_secs(30))?;
        if out.code == 0 {
            Ok(out.stdout)
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }

    fn purge(&self) -> Result<()> {
        // Only this machine: a general `purge` would also take what others have deleted.
        self.must(
            &["delete", "--purge", &self.name],
            "",
            Duration::from_secs(120),
        )
    }

    /// A deleted machine keeps its name until it is purged. If it is ours the name is freed.
    fn empty_the_bin(&self) -> Result<()> {
        if !in_the_bin(&self.list()?, &self.name) {
            return Ok(());
        }
        if !self.noted() {
            // It has to run to say whose it is.
            self.must(&["recover", &self.name], "", Duration::from_secs(60))?;
            let ours = self.start().and_then(|()| {
                let script = format!("test -f {MARK} && echo ours || echo other");
                self.exec(&script, Duration::from_secs(60))
            });
            if !ours.is_ok_and(|out| out.stdout.trim() == "ours") {
                self.must(&["delete", &self.name], "", Duration::from_secs(120))?;
                return Err(Error::NotOurs);
            }
        }
        self.purge()
    }

    fn make(&self, image: Option<&Path>) -> Result<()> {
        if let Some(image) = image {
            let done = self.launch(&format!("file://{}", image.display()));
            // Where Multipass may not read the file, nothing is made and Ubuntu is downloaded.
            if done.is_ok() || self.state()? != State::Absent {
                return done;
            }
        }
        self.launch("24.04")
    }

    fn launch(&self, image: &str) -> Result<()> {
        self.must(
            &[
                "launch",
                image,
                "--name",
                &self.name,
                "--cpus",
                &cores().to_string(),
                "--memory",
                "3G",
                "--disk",
                "15G",
                "--timeout",
                "900",
                "--cloud-init",
                "-",
            ],
            &first_start(),
            Duration::from_secs(20 * 60),
        )
    }
}

/// Reads `3.0GiB` as Multipass writes it.
fn gigabytes(said: &str) -> Option<u32> {
    let said = said.trim();
    let end = said.find(|c: char| !c.is_ascii_digit() && c != '.')?;
    let number: f64 = said[..end].parse().ok()?;
    let whole = match said[end..].chars().next()? {
        'G' => number,
        'M' => number / 1024.0,
        _ => return None,
    };
    Some(whole.round() as u32)
}

/// Whether the machine was deleted but not purged.
fn in_the_bin(list: &str, name: &str) -> bool {
    list.lines()
        .map(|l| l.split(','))
        .any(|mut f| f.next() == Some(name) && f.next() == Some("Deleted"))
}

/// Finds the state in the answer of `multipass list --format csv`.
fn state_in(list: &str, name: &str) -> State {
    list.lines()
        .map(|l| l.split(',').collect::<Vec<_>>())
        .find(|f| f.first() == Some(&name))
        .map_or(State::Absent, |f| match f.get(1) {
            Some(&"Running") => State::Running,
            // In the bin of Multipass; `create` empties it.
            Some(&"Deleted") => State::Absent,
            _ => State::Stopped,
        })
}

impl Host for Multipass {
    fn state(&self) -> Result<State> {
        Ok(state_in(&self.list()?, &self.name))
    }

    fn memory(&self) -> Option<u32> {
        let key = format!("local.{}.memory", self.name);
        let out = self.ask(&["get", &key], "", Duration::from_secs(20)).ok()?;
        (out.code == 0).then(|| gigabytes(&out.stdout))?
    }

    fn set_memory(&self, gigabytes: u32) -> Result<()> {
        let to = format!("local.{}.memory={gigabytes}G", self.name);
        self.must(&["set", &to], "", Duration::from_secs(60))
    }

    fn gather(&self) -> Option<Supply> {
        Supply::gather()
    }

    fn noted(&self) -> bool {
        self.note().is_some_and(|n| n.exists())
    }

    fn create(&self, image: Option<&Path>) -> Result<()> {
        self.empty_the_bin()?;
        self.take_note();
        let made = self.make(image);
        if made.is_err() && self.state().is_ok_and(|s| s == State::Absent) {
            self.drop_note();
        }
        made
    }

    fn start(&self) -> Result<()> {
        self.must(&["start", &self.name], "", Duration::from_secs(300))
    }

    fn stop(&self) -> Result<()> {
        self.must(&["stop", &self.name], "", Duration::from_secs(120))
    }

    fn remove(&self) -> Result<()> {
        let list = self.list()?;
        if state_in(&list, &self.name) != State::Absent || in_the_bin(&list, &self.name) {
            self.purge()?;
        }
        self.drop_note();
        Ok(())
    }

    fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        self.ask(
            &["exec", "-n", &self.name, "--", "sudo", "bash", "-s"],
            script,
            timeout,
        )
    }

    fn put(&self, from: &Path, to: &str) -> Result<()> {
        // `exec` loses parts of a long input on some systems, `transfer` does not. It gets the
        // open file: where Multipass comes as a snap it may not look into every folder itself.
        // It cannot write as root, so the file is moved to its place afterwards.
        let name = Path::new(to).file_name().unwrap_or_default();
        let waiting = format!("{PART}-{}", name.to_string_lossy());
        let part = format!("{}:{waiting}", self.name);
        let out = run_with(
            &program(),
            &["transfer", "-", &part],
            std::fs::File::open(from)?,
            Duration::from_secs(10 * 60),
        )?;
        if out.code != 0 {
            return Err(Error::Failed(out.last_words()));
        }
        let place = format!("mv {waiting} {to} && chown root:root {to}", to = quote(to));
        let out = self.exec(&place, Duration::from_secs(5 * 60))?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }

    fn shell(&self) -> Shell {
        Shell {
            program: program(),
            args: vec!["shell".into(), self.name.clone()],
        }
    }

    fn shell_with(&self, command: [String; 4]) -> Shell {
        let mut args = vec!["exec".into(), self.name.clone(), "--".into()];
        args.extend(command);
        Shell {
            program: program(),
            args,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_memory_is_read() {
        let said = ["3.0GiB\n", "6GiB", "3072.0MiB", "", "much"];
        let read = said.map(gigabytes);
        assert_eq!(read, [Some(3), Some(6), Some(3), None, None]);
    }

    #[test]
    fn the_state_is_read_from_the_list() {
        let list = "Name,State,IPv4,IPv6,Release,AllIPv4\n\
                    kubernetes,Running,192.168.2.4,,Ubuntu 26.10,\n\
                    kubatlas,Stopped,--,,Ubuntu 24.04 LTS,";
        assert_eq!(state_in(list, "kubatlas"), State::Stopped);
        assert_eq!(state_in(list, "kubernetes"), State::Running);
        assert_eq!(state_in(list, "kube"), State::Absent);
        assert_eq!(state_in("", "kubatlas"), State::Absent);
        let deleted = "Name,State\nkubatlas,Deleted,--,,,\nother,Stopped";
        assert_eq!(state_in(deleted, "kubatlas"), State::Absent);
        assert!(in_the_bin(deleted, "kubatlas"));
        assert!(!in_the_bin(deleted, "other") && !in_the_bin(list, "kubatlas"));
    }
}
