//! The practice cluster: a small Linux machine with Kubernetes in it, made for this and nothing
//! else. The program never touches a cluster it did not make.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod care;
mod change;
mod cluster;
mod container;
mod docker;
mod exam;
mod go;
mod host;
mod local;
mod multipass;
mod run;
mod sight;
mod supply;
mod tofu;
mod tools;
mod typed;

use std::time::Duration;

pub use care::{Condition, Part};
pub use change::{Change, Name, Shot, What};
pub use container::{Container, Machine};
pub use host::{Host, Shell, Step};
pub use local::Local;
pub use multipass::Multipass;
pub use run::{Output, run};
pub use sight::{Door, Fault, Group, Health, Place, Pod, Service, Sight, Way};
pub use supply::Supply;
pub use typed::Typed;

/// The version of k3s the lab runs: the Kubernetes of the current exams.
pub const K3S: &str = "v1.37.4+k3s1";

/// The mark that says a machine was made for practice.
pub(crate) const MARK: &str = "/etc/kubatlas/lab";

/// How often a machine that has just been started is asked before it counts as silent.
const PATIENCE: u32 = 10;

/// What is not in every lab, and comes when a task asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    /// Docker with Compose.
    Docker,
    /// The Go toolchain.
    Go,
    /// A service mesh.
    Istio,
    /// Policies for what comes into the cluster.
    Kyverno,
    /// Certificates that renew themselves.
    CertManager,
    /// Watches what programs do.
    Falco,
    /// Collects measurements.
    Prometheus,
    /// Shows them.
    Grafana,
    /// The network of the cluster, instead of the usual one.
    Cilium,
    /// Brings into the cluster what stands in git.
    Argo,
    /// Lines up work that has to wait for its turn.
    Kueue,
    /// Makes what is described in files.
    Tofu,
}

impl Extra {
    /// Those that run in the cluster itself.
    pub const TOOLS: [Self; 9] = [
        Self::Istio,
        Self::Kyverno,
        Self::CertManager,
        Self::Falco,
        Self::Prometheus,
        Self::Grafana,
        Self::Cilium,
        Self::Argo,
        Self::Kueue,
    ];

    /// Its own name, the same in every language.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Docker => "Docker",
            Self::Go => "Go",
            Self::Istio => "Istio",
            Self::Kyverno => "Kyverno",
            Self::CertManager => "cert-manager",
            Self::Falco => "Falco",
            Self::Prometheus => "Prometheus",
            Self::Grafana => "Grafana",
            Self::Cilium => "Cilium",
            Self::Argo => "Argo CD",
            Self::Kueue => "Kueue",
            Self::Tofu => "OpenTofu",
        }
    }
}

/// What can go wrong with the lab.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Something a task needs could not be fetched into the lab.
    #[error("{0}: {1}")]
    Fetch(&'static str, String),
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

    /// Looks for the mark on the machine. Only a clear "no" makes it a machine of someone else:
    /// one that has just been started may not answer yet, and one that starts for the first time
    /// may not have written the mark.
    fn check_ours(&self) -> Result<()> {
        let script = format!(
            "test -f {MARK} || timeout 200 cloud-init status --wait >/dev/null 2>&1\n\
             test -f {MARK} && echo ours || echo other"
        );
        let mut tries = 0;
        loop {
            let out = self.host.exec(&script, Duration::from_secs(240));
            tries += 1;
            match out {
                Ok(out) if out.code == 0 && out.stdout.trim() == "ours" => return Ok(()),
                Ok(out) if out.code == 0 && out.stdout.trim() == "other" => {
                    if !self.host.noted() {
                        return Err(Error::NotOurs);
                    }
                    // We made it, but it was interrupted before it could write the mark.
                    let mark = format!("install -D /dev/null {MARK}");
                    return self.must(&mark, Duration::from_secs(60)).map(|_| ());
                }
                Ok(out) if tries >= PATIENCE => return Err(Error::Failed(out.last_words())),
                Err(e @ Error::Missing(_)) => return Err(e),
                Err(e) if tries >= PATIENCE => return Err(e),
                _ => std::thread::sleep(self.host.pause()),
            }
        }
    }

    /// Whether the lab has a kernel of its own, which a few tasks need.
    pub fn own_kernel(&self) -> bool {
        self.host.own_kernel()
    }

    /// Makes the lab, or starts the one that is there, and waits until it can be used.
    ///
    /// # Errors
    /// The machine cannot be made, or Kubernetes does not come up.
    pub fn up(&self, tell: &mut dyn FnMut(Step)) -> Result<()> {
        let mut gathered = None;
        match self.host.state()? {
            State::Absent => {
                tell(Step::Machine);
                let image = self.supply.as_ref().and_then(|s| s.file(Supply::UBUNTU));
                if self.supply.is_none() {
                    // Kubernetes comes while the machine is being made. What cannot be had like
                    // that the machine gets by itself.
                    let made = std::thread::scope(|scope| {
                        let files = scope.spawn(|| self.host.gather());
                        let made = self.host.create(image.as_deref());
                        gathered = files.join().ok().flatten();
                        made
                    });
                    made?;
                } else {
                    self.host.create(image.as_deref())?;
                }
            }
            State::Stopped => {
                tell(Step::Machine);
                self.host.start()?;
                self.check_ours()?;
            }
            State::Running => self.check_ours()?,
        }
        tell(Step::Kubernetes);
        self.install(self.supply.as_ref().or(gathered.as_ref()))?;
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
        // Kubernetes can need a second go: while one of its parts restarts, things stay behind.
        self.clean().or_else(|_| self.clean())
    }

    /// Deletes the machine with everything on it, if it is ours. Afterwards its name is free.
    ///
    /// # Errors
    /// It is not ours, or it cannot be deleted.
    pub fn delete(&self) -> Result<()> {
        let state = self.host.state()?;
        if state != State::Absent && !self.host.noted() {
            if state == State::Stopped {
                // Only on a running machine can be seen whose it is.
                self.host.start()?;
            }
            self.check_ours()?;
        }
        self.host.remove()?;
        match self.host.state()? {
            State::Absent => Ok(()),
            _ => Err(Error::Failed("the machine is still there".into())),
        }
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
            self.add(setup, cleanup)?;
        }
        Ok(())
    }

    /// Deletes namespaces, so that a setup that stopped halfway can begin anew.
    ///
    /// # Errors
    /// They do not go.
    pub fn forget(&self, namespaces: &[String]) -> Result<()> {
        if namespaces.is_empty() {
            return Ok(());
        }
        let names: Vec<String> = namespaces.iter().map(|n| cluster::quote(n)).collect();
        let script = format!(
            "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\n\
             kubectl delete namespace --ignore-not-found --timeout=100s {}",
            names.join(" ")
        );
        self.must(&script, Duration::from_secs(120)).map(|_| ())
    }

    /// Prepares one more task beside those that are there.
    ///
    /// # Errors
    /// Its setup fails.
    pub fn add(&self, setup: &str, cleanup: &str) -> Result<()> {
        // Before the setup, for that can stop halfway.
        if !cleanup.trim().is_empty() {
            self.remember(cleanup)?;
        }
        if !setup.trim().is_empty() {
            self.must(setup, Duration::from_secs(300))?;
        }
        Ok(())
    }

    /// Prepares a task that needs more than the cluster: a clean lab, what it needs, its setup.
    ///
    /// # Errors
    /// The cluster cannot be cleaned, something cannot be fetched, or the setup fails.
    pub fn prepare_with(&self, extras: &[Extra], setup: &str, cleanup: &str) -> Result<()> {
        self.reset()?;
        for extra in extras {
            let (ready, gone) = match extra {
                Extra::Docker => ([docker::GET, docker::READY].concat(), docker::GONE),
                Extra::Go => (go::READY.to_owned(), ""),
                Extra::Tofu => (tofu::READY.to_owned(), ""),
                Extra::Cilium => (tools::ready(*extra).unwrap_or_default(), tools::CILIUM_GONE),
                tool => (tools::ready(*tool).unwrap_or_default(), ""),
            };
            if !gone.is_empty() {
                self.remember(gone)?;
            }
            self.get(*extra, &ready)?;
        }
        self.add(setup, cleanup)
    }

    /// Fetches what some tasks need now, so that later they do without the internet. What is
    /// there already, and perhaps in use, is left as it is.
    ///
    /// # Errors
    /// Something cannot be fetched.
    pub fn fetch(&self, extras: &[Extra]) -> Result<()> {
        for extra in extras {
            let script = match extra {
                Extra::Docker => [docker::GET, docker::REST].concat(),
                Extra::Go => go::READY.to_owned(),
                Extra::Tofu => tofu::READY.to_owned(),
                // These live in the cluster, which is made clean for every task.
                _ => continue,
            };
            self.get(*extra, &script)?;
        }
        Ok(())
    }

    fn get(&self, extra: Extra, script: &str) -> Result<()> {
        let out = self.exec(script, Duration::from_secs(600))?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::Fetch(extra.name(), out.last_words()))
        }
    }

    /// The program that opens a shell for the learner.
    pub fn shell(&self) -> Shell {
        self.host.shell()
    }

    /// Makes the machine ready for [`Lab::exam_shell`].
    ///
    /// # Errors
    /// The machine does not answer in time.
    pub fn dress_exam(&self) -> Result<()> {
        let out = self.exec(&exam::dress(), Duration::from_secs(60))?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }

    /// The program that opens the terminal of a practice exam.
    #[must_use]
    pub fn exam_shell(&self) -> Shell {
        self.host.shell_with(exam::command())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        state: State,
        ours: bool,
        /// How often it does not answer yet.
        silent: Mutex<u32>,
        removed: Mutex<bool>,
        seen: Mutex<Vec<String>>,
    }

    impl Host for Fake {
        fn state(&self) -> Result<State> {
            Ok(if *self.removed.lock().unwrap() {
                State::Absent
            } else {
                self.state
            })
        }
        fn pause(&self) -> Duration {
            Duration::ZERO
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
            *self.removed.lock().unwrap() = true;
            Ok(())
        }
        fn exec(&self, script: &str, _: Duration) -> Result<Output> {
            self.seen.lock().unwrap().push(script.to_owned());
            if script.starts_with("test -f") {
                let mut silent = self.silent.lock().unwrap();
                let (code, word) = match (*silent, self.ours) {
                    (0, true) => (0, "ours"),
                    (0, false) => (0, "other"),
                    _ => (2, ""),
                };
                *silent = silent.saturating_sub(1);
                return Ok(Output {
                    code,
                    stdout: format!("{word}\n"),
                    stderr: String::new(),
                });
            }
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
            // Questions stand in brackets, one in a line.
            let asked = script.lines().filter(|line| line.starts_with("( "));
            let stdout = asked.map(|line| format!("{}\n--- kubatlas ---\n", part(line)));
            Ok(Output {
                code: 0,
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
            silent: Mutex::default(),
            removed: Mutex::default(),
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
    fn a_machine_that_is_still_starting_is_not_taken_for_a_foreign_one() {
        let lab = lab(State::Stopped, true);
        *lab.host().silent.lock().unwrap() = 3;
        lab.delete().unwrap();
        assert_eq!(lab.host().state().unwrap(), State::Absent);
        *lab.host().silent.lock().unwrap() = 1000;
        *lab.host().removed.lock().unwrap() = false;
        let silent = lab.delete();
        assert!(matches!(silent, Err(Error::Failed(_))), "{silent:?}");
    }

    #[test]
    fn a_task_starts_on_a_clean_cluster() {
        let lab = lab(State::Running, true);
        lab.prepare("echo setup", "rm -f 'a file'").unwrap();
        let seen = lab.host().seen.lock().unwrap();
        assert!(seen[0].starts_with("test -f"));
        let first = &seen[1];
        assert!(first.contains("bash /var/lib/kubatlas-cleanup"), "{first}");
        let clean = &seen[seen.len() - 3];
        assert!(clean.contains("kubectl delete") && clean.contains("'namespace/market'"));
        assert!(!clean.contains("kube-system"), "{clean}");
        // What the last task left is taken away first, what this one leaves is noted.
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
