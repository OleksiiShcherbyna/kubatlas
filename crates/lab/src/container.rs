//! The same server in a container of Docker, for those who have no Multipass: Ubuntu with systemd.
//! It shares the kernel with other containers, so the few tasks about the kernel do not work here.

use std::path::Path;
use std::time::Duration;

use crate::cluster::{NODE, quote};
use crate::{Error, Host, MARK, Output, Result, Shell, State, Supply, run};

/// What says that a container was made by Kubatlas.
const LABEL: &str = "io.kubatlas.lab=1";
const IMAGE: &str = "kubatlas-lab:3";
/// Images and volumes of the cluster. The layers of one container cannot lie on those of another,
/// so they need a volume.
const STORE: &str = "kubatlas-lab";
const MEMORY: u32 = 3;

/// The image is built here: Ubuntu, and what a server has that the small image leaves out.
fn recipe() -> String {
    format!(
        r#"FROM ubuntu:24.04
ENV container=docker
RUN apt-get update -q && DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
  systemd systemd-sysv systemd-timesyncd dbus sudo ca-certificates curl jq tmux vim nano less openssl \
  iptables nftables iproute2 iputils-ping kmod procps psmisc lsof python3 python3-yaml bash-completion git \
  netcat-openbsd tcpdump bind9-dnsutils apparmor apparmor-utils openssh-client openssh-server cron file xz-utils \
  && rm -rf /var/lib/apt/lists/*
RUN userdel -r ubuntu 2>/dev/null; useradd -m -s /bin/bash -G sudo ubuntu \
  && echo 'ubuntu ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/ubuntu && touch /home/ubuntu/.hushlogin \
  && install -D /dev/null {MARK} && systemctl set-default multi-user.target \
  && systemctl disable ssh.socket ssh.service; systemctl mask getty.target console-getty.service systemd-logind.service \
     systemd-udevd.service systemd-networkd-wait-online.service apt-daily.timer apt-daily-upgrade.timer
STOPSIGNAL SIGRTMIN+3
CMD ["/sbin/init"]
"#
    )
}

/// A container named `kubatlas`.
#[derive(Debug, Clone)]
pub struct Container {
    name: String,
}

impl Default for Container {
    fn default() -> Self {
        Self {
            name: "kubatlas".into(),
        }
    }
}

/// Where Docker puts itself; a program started from the desktop has a short `PATH`.
fn program() -> String {
    let home = dirs::home_dir().map(|h| h.join(".docker/bin/docker"));
    let places = [
        "/usr/local/bin/docker",
        "/opt/homebrew/bin/docker",
        "/usr/bin/docker",
        "/snap/bin/docker",
        "/Applications/Docker.app/Contents/Resources/bin/docker",
        r"C:\Program Files\Docker\Docker\resources\bin\docker.exe",
    ];
    let places = places.into_iter().map(std::path::PathBuf::from).chain(home);
    places
        .into_iter()
        .find(|p| p.exists())
        .map_or("docker".into(), |p| p.display().to_string())
}

/// The state in the answer of `docker inspect`.
fn state_in(said: &str) -> State {
    match said.trim() {
        "running" | "paused" | "restarting" => State::Running,
        _ => State::Stopped,
    }
}

impl Container {
    /// Whether Docker is there and answers.
    #[must_use]
    pub fn possible() -> bool {
        let asked = run(
            &program(),
            &["info", "--format", "{{.OSType}}"],
            "",
            Duration::from_secs(20),
        );
        asked.is_ok_and(|out| out.code == 0 && out.stdout.trim() == "linux")
    }

    fn ask(&self, args: &[&str], input: &str, timeout: Duration) -> Result<Output> {
        run(&program(), args, input, timeout).map_err(|e| match e {
            Error::Io(e) if e.kind() == std::io::ErrorKind::NotFound => Error::Missing("Docker"),
            other => other,
        })
    }

    fn must(&self, args: &[&str], input: &str, timeout: Duration) -> Result<String> {
        let out = self.ask(args, input, timeout)?;
        if out.code == 0 {
            Ok(out.stdout)
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }
}

impl Host for Container {
    fn own_kernel(&self) -> bool {
        false
    }
    fn state(&self) -> Result<State> {
        let find = format!("name=^/?{}$", self.name);
        let args = [
            "ps",
            "-a",
            "--filter",
            &find,
            "--format",
            "{{.State}} {{.Label \"io.kubatlas.lab\"}}",
        ];
        let said = self.must(&args, "", Duration::from_secs(30))?;
        match said.trim().split_once(' ') {
            Some((state, "1")) => Ok(state_in(state)),
            None if said.trim().is_empty() => Ok(State::Absent),
            // Somebody else has a container of this name.
            _ => Err(Error::NotOurs),
        }
    }

    fn create(&self, _: Option<&Path>) -> Result<()> {
        let there = self.ask(&["image", "inspect", IMAGE], "", Duration::from_secs(30))?;
        if there.code != 0 {
            let build = ["build", "-q", "-t", IMAGE, "--label", LABEL, "-"];
            self.must(&build, &recipe(), Duration::from_secs(20 * 60))?;
        }
        let memory = format!("{MEMORY}g");
        let store = format!("{STORE}:/var/lib/rancher");
        self.must(
            &[
                "run",
                "-d",
                "--name",
                &self.name,
                "--hostname",
                NODE,
                "--label",
                LABEL,
                // Kubernetes in it starts containers of its own.
                "--privileged",
                "--cgroupns=private",
                "--memory",
                &memory,
                "--memory-swap",
                &memory,
                "--tmpfs",
                "/run",
                "--tmpfs",
                "/run/lock",
                "-v",
                &store,
                "-v",
                "/var/lib/docker",
                "-v",
                "/var/lib/containerd",
                "-v",
                "/lib/modules:/lib/modules:ro",
                IMAGE,
            ],
            "",
            Duration::from_secs(120),
        )?;
        // The kubelet wants to see its mounts from everywhere.
        let ready = "for i in $(seq 60); do s=$(systemctl is-system-running); \
             [ \"$s\" = running ] || [ \"$s\" = degraded ] && break; sleep 0.5; done; \
             mount --make-rshared /";
        self.exec(ready, Duration::from_secs(60)).map(|_| ())
    }

    fn start(&self) -> Result<()> {
        self.must(&["start", &self.name], "", Duration::from_secs(60))?;
        self.exec("mount --make-rshared /", Duration::from_secs(30))
            .map(|_| ())
    }

    fn stop(&self) -> Result<()> {
        self.must(
            &["stop", "-t", "20", &self.name],
            "",
            Duration::from_secs(60),
        )
        .map(|_| ())
    }

    fn remove(&self) -> Result<()> {
        if self.state()? != State::Absent {
            self.must(
                &["rm", "-f", "-v", &self.name],
                "",
                Duration::from_secs(120),
            )?;
        }
        self.must(&["volume", "rm", "-f", STORE], "", Duration::from_secs(120))
            .map(|_| ())
    }

    fn noted(&self) -> bool {
        // `state` has looked at the label already.
        true
    }

    fn gather(&self) -> Option<Supply> {
        Supply::gather()
    }

    fn memory(&self) -> Option<u32> {
        let args = ["inspect", "-f", "{{.HostConfig.Memory}}", &self.name];
        let said = self.must(&args, "", Duration::from_secs(20)).ok()?;
        let bytes: u64 = said.trim().parse().ok()?;
        u32::try_from(bytes >> 30).ok().filter(|g| *g > 0)
    }

    fn set_memory(&self, gigabytes: u32) -> Result<()> {
        let size = format!("{gigabytes}g");
        let args = [
            "update",
            "--memory",
            &size,
            "--memory-swap",
            &size,
            &self.name,
        ];
        self.must(&args, "", Duration::from_secs(60)).map(|_| ())
    }

    fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        let args = ["exec", "-i", &self.name, "bash", "-s"];
        self.ask(&args, script, timeout)
    }

    fn put(&self, from: &Path, to: &str) -> Result<()> {
        let from = from.to_string_lossy();
        let place = format!("{}:{to}", self.name);
        self.must(&["cp", &from, &place], "", Duration::from_secs(10 * 60))?;
        let own = format!("chown root:root {}", quote(to));
        self.exec(&own, Duration::from_secs(60)).map(|_| ())
    }

    fn shell(&self) -> Shell {
        self.shell_of(vec!["bash".into(), "-l".into()])
    }

    fn shell_with(&self, command: [String; 4]) -> Shell {
        self.shell_of(command.to_vec())
    }
}

impl Container {
    fn shell_of(&self, command: Vec<String>) -> Shell {
        let start = ["exec", "-it", "-u", "ubuntu", "-w", "/home/ubuntu"];
        let mut args: Vec<String> = start.map(String::from).to_vec();
        args.extend(["-e", "LANG=C.UTF-8", "-e", "TERM=xterm-256color"].map(String::from));
        args.push(self.name.clone());
        args.extend(command);
        Shell {
            program: program(),
            args,
        }
    }
}

/// Whichever of the two the learner has.
#[derive(Debug, Clone)]
pub enum Machine {
    /// A virtual machine.
    Virtual(crate::Multipass),
    /// A container.
    Container(Container),
}

macro_rules! either {
    ($self:ident, $host:ident => $what:expr) => {
        match $self {
            Self::Virtual($host) => $what,
            Self::Container($host) => $what,
        }
    };
}

impl Host for Machine {
    fn own_kernel(&self) -> bool {
        either!(self, h => h.own_kernel())
    }
    fn state(&self) -> Result<State> {
        either!(self, h => h.state())
    }
    fn create(&self, image: Option<&Path>) -> Result<()> {
        either!(self, h => h.create(image))
    }
    fn start(&self) -> Result<()> {
        either!(self, h => h.start())
    }
    fn stop(&self) -> Result<()> {
        either!(self, h => h.stop())
    }
    fn remove(&self) -> Result<()> {
        either!(self, h => h.remove())
    }
    fn noted(&self) -> bool {
        either!(self, h => h.noted())
    }
    fn memory(&self) -> Option<u32> {
        either!(self, h => h.memory())
    }
    fn set_memory(&self, gigabytes: u32) -> Result<()> {
        either!(self, h => h.set_memory(gigabytes))
    }
    fn gather(&self) -> Option<Supply> {
        either!(self, h => h.gather())
    }
    fn pause(&self) -> Duration {
        either!(self, h => h.pause())
    }
    fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        either!(self, h => h.exec(script, timeout))
    }
    fn put(&self, from: &Path, to: &str) -> Result<()> {
        either!(self, h => h.put(from, to))
    }
    fn shell(&self) -> Shell {
        either!(self, h => h.shell())
    }
    fn shell_with(&self, command: [String; 4]) -> Shell {
        either!(self, h => h.shell_with(command))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_is_read() {
        let read = ["running\n", "exited", "created"].map(state_in);
        assert_eq!(read, [State::Running, State::Stopped, State::Stopped]);
    }

    #[test]
    fn the_image_carries_the_mark() {
        assert!(recipe().contains(MARK));
    }
}
