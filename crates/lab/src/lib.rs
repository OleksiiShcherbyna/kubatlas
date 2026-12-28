//! The practice cluster: a small Linux machine with Kubernetes in it, made for this and nothing
//! else. The program never touches a cluster it did not make.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod cluster;
mod host;
mod local;
mod multipass;
mod run;
mod supply;

use std::time::Duration;

pub use host::{Host, Shell, Step};
pub use local::Local;
pub use multipass::Multipass;
pub use run::{Output, run};
pub use supply::Supply;

/// The version of k3s the lab runs: the Kubernetes of the current exams.
pub const K3S: &str = "v1.37.4+k3s1";

/// The mark that says a machine was made for practice.
pub(crate) const MARK: &str = "/etc/kubatlas/lab";

/// What can go wrong with the lab.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A program the lab needs is not installed.
    #[error("{0} is not installed")]
    Missing(&'static str),
    /// It did not end in time.
    #[error("no answer within {} s", .0.as_secs())]
    Timeout(Duration),
    /// It ended with an error.
    #[error("{0}")]
    Failed(String),
    /// The machine was not made by Kubatlas, so it is left alone.
    #[error("this machine was not made by Kubatlas, so it is left alone")]
    NotOurs,
    /// A program could not be started or talked to.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// The result of asking the lab for something.
pub type Result<T> = std::result::Result<T, Error>;

/// How the lab is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// There is none yet.
    Absent,
    /// It is there but switched off.
    Stopped,
    /// It runs.
    Running,
}

/// The cluster and what is done with it, whatever machine it is on.
pub struct Lab<H> {
    host: H,
    supply: Option<Supply>,
}

impl<H: Host> Lab<H> {
    /// A lab on this machine.
    pub fn new(host: H) -> Self {
        Self { host, supply: None }
    }

    /// The same, made from files that are already here instead of downloads.
    #[must_use]
    pub fn with(mut self, supply: Option<Supply>) -> Self {
        self.supply = supply;
        self
    }

    /// The files it is made from, if they are here.
    pub fn supply(&self) -> Option<&Supply> {
        self.supply.as_ref()
    }

    /// Where it runs.
    pub fn host(&self) -> &H {
        &self.host
    }

    /// Runs a script as root on the control plane.
    ///
    /// # Errors
    /// The machine does not answer in time. A script that fails is not an error here: see
    /// [`Output::code`].
    pub fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        self.host.exec(script, timeout)
    }

    fn must(&self, script: &str, timeout: Duration) -> Result<String> {
        let out = self.host.exec(script, timeout)?;
        if out.code == 0 {
            Ok(out.stdout)
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }

    fn check_ours(&self) -> Result<()> {
        let out = self
            .host
            .exec(&format!("test -f {MARK}"), Duration::from_secs(20))?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::NotOurs)
        }
    }

    /// Makes the lab, or starts the one that is there, and waits until it can be used.
    ///
    /// # Errors
    /// The machine cannot be made, or Kubernetes does not come up.
    pub fn up(&self, tell: &mut dyn FnMut(Step)) -> Result<()> {
        match self.host.state()? {
            State::Absent => {
                tell(Step::Machine);
                let image = self.supply.as_ref().and_then(|s| s.file(Supply::UBUNTU));
                self.host.create(image.as_deref())?;
            }
            State::Stopped => {
                tell(Step::Machine);
                self.host.start()?;
                self.check_ours()?;
            }
            State::Running => self.check_ours()?,
        }
        tell(Step::Kubernetes);
        self.install()?;
        tell(Step::Settling);
        self.settle()?;
        tell(Step::Ready);
        Ok(())
    }

    /// Takes away everything that was not there when the lab was new.
    ///
    /// # Errors
    /// The machine is not ours, or something cannot be removed.
    pub fn reset(&self) -> Result<()> {
        self.check_ours()?;
        self.clean()
    }

    /// Deletes the machine with everything on it, if it is ours.
    ///
    /// # Errors
    /// It is not ours, or it cannot be deleted.
    pub fn delete(&self) -> Result<()> {
        if self.host.state()? == State::Stopped {
            // Only on a running machine can be seen whose it is.
            self.host.start()?;
        }
        self.check_ours()?;
        self.host.remove()
    }

    /// Prepares a task: a clean cluster, then its setup. What `cleanup` takes away again goes with
    /// the next reset, even if the program was closed in between.
    ///
    /// # Errors
    /// The cluster cannot be cleaned, or the setup fails.
    pub fn prepare(&self, setup: &str, cleanup: &str) -> Result<()> {
        self.prepare_all([(setup, cleanup)])
    }

    /// Prepares several tasks side by side in one clean cluster, as an exam needs.
    ///
    /// # Errors
    /// The cluster cannot be cleaned, or a setup fails.
    pub fn prepare_all<'a>(
        &self,
        tasks: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<()> {
        self.reset()?;
        for (setup, cleanup) in tasks {
            // Before the setup, for that can stop halfway.
            if !cleanup.trim().is_empty() {
                self.remember(cleanup)?;
            }
            if !setup.trim().is_empty() {
                self.must(setup, Duration::from_secs(300))?;
            }
        }
        Ok(())
    }

    /// The program that opens a shell for the learner.
    pub fn shell(&self) -> Shell {
        self.host.shell()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        state: State,
        ours: bool,
        seen: Mutex<Vec<String>>,
    }

    impl Host for Fake {
        fn state(&self) -> Result<State> {
            Ok(self.state)
        }
        fn create(&self, _: Option<&std::path::Path>) -> Result<()> {
            Ok(())
        }
        fn put(&self, _: &std::path::Path, to: &str) -> Result<()> {
            self.seen.lock().unwrap().push(format!("put {to}"));
            Ok(())
        }
        fn start(&self) -> Result<()> {
            Ok(())
        }
        fn stop(&self) -> Result<()> {
            Ok(())
        }
        fn remove(&self) -> Result<()> {
            Ok(())
        }
        fn exec(&self, script: &str, _: Duration) -> Result<Output> {
            self.seen.lock().unwrap().push(script.to_owned());
            let code = i32::from(script.starts_with("test -f") && !self.ours);
            // The answers of a small new cluster on which one task has left a namespace.
            let part = |command: &str| {
                if command.contains("--version") {
                    K3S
                } else if command.contains("cat /etc/kubatlas/baseline") {
                    "namespace/default\nnamespace/kube-system"
                } else if command.contains("conditions") {
                    "True"
                } else if command.contains("get deployments") {
                    "coredns 1/1\nlocal-path-provisioner 1/1\nmetrics-server 1/1\ntraefik 1/1"
                } else if command.contains("get 'namespaces'") {
                    "namespace/default\nnamespace/kube-system\nnamespace/market"
                } else if command.contains("--namespaced=false") {
                    "namespaces"
                } else {
                    ""
                }
            };
            let stdout = script.lines().map(|line| {
                if line.contains("--- kubatlas ---") {
                    "--- kubatlas ---\n".to_owned()
                } else {
                    format!("{}\n", part(line))
                }
            });
            Ok(Output {
                code,
                stdout: stdout.collect(),
                stderr: String::new(),
            })
        }
        fn shell(&self) -> Shell {
            Shell {
                program: "sh".into(),
                args: Vec::new(),
            }
        }
    }

    fn lab(state: State, ours: bool) -> Lab<Fake> {
        Lab::new(Fake {
            state,
            ours,
            seen: Mutex::default(),
        })
    }

    #[test]
    fn a_machine_of_someone_else_is_left_alone() {
        let lab = lab(State::Running, false);
        assert!(matches!(lab.reset(), Err(Error::NotOurs)));
        assert!(matches!(lab.prepare("rm -rf /", ""), Err(Error::NotOurs)));
        assert!(matches!(lab.up(&mut |_| ()), Err(Error::NotOurs)));
        assert!(matches!(lab.delete(), Err(Error::NotOurs)));
        let seen = lab.host().seen.lock().unwrap();
        assert!(seen.iter().all(|s| s.starts_with("test -f")), "{seen:?}");
    }

    #[test]
    fn a_task_starts_on_a_clean_cluster() {
        let lab = lab(State::Running, true);
        lab.prepare("echo setup", "rm -f 'a file'").unwrap();
        let seen = lab.host().seen.lock().unwrap();
        assert!(seen[0].starts_with("test -f"));
        let clean = &seen[seen.len() - 3];
        assert!(clean.contains("kubectl delete") && clean.contains("'namespace/market'"));
        assert!(!clean.contains("kube-system"), "{clean}");
        // What the last task left is taken away first, what this one leaves is noted.
        assert!(clean.find("kubatlas-cleanup") < clean.find("kubectl delete"));
        let noted = &seen[seen.len() - 2];
        assert!(noted.contains("rm -f") && noted.contains(">> /var/lib/kubatlas-cleanup"));
        assert_eq!(seen[seen.len() - 1], "echo setup");
    }

    #[test]
    fn a_new_lab_tells_how_far_it_is() {
        let mut steps = Vec::new();
        lab(State::Absent, true).up(&mut |s| steps.push(s)).unwrap();
        assert_eq!(
            steps,
            [Step::Machine, Step::Kubernetes, Step::Settling, Step::Ready]
        );
    }
}
