//! A virtual machine made with Multipass, which runs on macOS, Windows and Linux: a real Linux
//! server with systemd and SSH, as at the exam.

use std::path::Path;
use std::time::Duration;

use crate::cluster::NODE;
use crate::run::run_with;
use crate::{Error, Host, MARK, Output, Result, Shell, State, run};

/// What a new machine sets up by itself. The editors, `jq` and `tmux` are part of Ubuntu's image.
fn first_start() -> String {
    format!(
        "#cloud-config
hostname: {NODE}
write_files:
  - path: {MARK}
    content: Made by Kubatlas for practice.
"
    )
}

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
    fn launch(&self, image: &str) -> Result<()> {
        self.must(
            &[
                "launch",
                image,
                "--name",
                &self.name,
                "--cpus",
                "2",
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

/// Finds the state in the answer of `multipass list --format csv`.
fn state_in(list: &str, name: &str) -> State {
    list.lines()
        .map(|l| l.split(',').collect::<Vec<_>>())
        .find(|f| f.first() == Some(&name))
        .map_or(State::Absent, |f| match f.get(1) {
            Some(&"Running") => State::Running,
            _ => State::Stopped,
        })
}

impl Host for Multipass {
    fn state(&self) -> Result<State> {
        let out = self.ask(&["list", "--format", "csv"], "", Duration::from_secs(30))?;
        if out.code != 0 {
            return Err(Error::Failed(out.last_words()));
        }
        Ok(state_in(&out.stdout, &self.name))
    }

    fn create(&self, image: Option<&Path>) -> Result<()> {
        if let Some(image) = image {
            let done = self.launch(&format!("file://{}", image.display()));
            // Where Multipass may not read the file, nothing is made and Ubuntu is downloaded.
            if done.is_ok() || self.state()? != State::Absent {
                return done;
            }
        }
        self.launch("24.04")
    }

    fn start(&self) -> Result<()> {
        self.must(&["start", &self.name], "", Duration::from_secs(300))
    }

    fn stop(&self) -> Result<()> {
        self.must(&["stop", &self.name], "", Duration::from_secs(120))
    }

    fn remove(&self) -> Result<()> {
        // Only this machine: a general `purge` would also take what others have deleted.
        self.must(
            &["delete", "--purge", &self.name],
            "",
            Duration::from_secs(120),
        )
    }

    fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        self.ask(
            &["exec", "-n", &self.name, "--", "sudo", "bash", "-s"],
            script,
            timeout,
        )
    }

    fn put(&self, from: &Path, to: &str) -> Result<()> {
        let to = format!("of={to}");
        let out = run_with(
            &program(),
            &[
                "exec",
                "-n",
                &self.name,
                "--",
                "sudo",
                "dd",
                &to,
                "bs=1M",
                "status=none",
            ],
            std::fs::File::open(from)?,
            Duration::from_secs(10 * 60),
        )?;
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_is_read_from_the_list() {
        let list = "Name,State,IPv4,IPv6,Release,AllIPv4\n\
                    kubernetes,Running,192.168.2.4,,Ubuntu 26.10,\n\
                    kubatlas,Stopped,--,,Ubuntu 24.04 LTS,";
        assert_eq!(state_in(list, "kubatlas"), State::Stopped);
        assert_eq!(state_in(list, "kubernetes"), State::Running);
        assert_eq!(state_in(list, "kube"), State::Absent);
        assert_eq!(state_in("", "kubatlas"), State::Absent);
    }
}
