//! Looks after a lab: finds what is wrong with it and mends that, keeps a moment of the work and
//! comes back to it.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{Host, Lab, Result};

/// Where the kept moment lies. A new task takes it away.
pub(crate) const KEPT: &str = "/var/lib/kubatlas-kept";
const DB: &str = "/var/lib/rancher/k3s/server/db";
/// Whether the DNS of the cluster takes questions, by the way every pod asks it.
const NAMES: &str = "timeout 3 bash -c '</dev/tcp/10.43.0.10/53' 2>/dev/null";
/// The volumes of the tasks and the files they work with.
const FILES: [&str; 2] = ["/var/lib/rancher/k3s/storage", "/opt/course"];

/// Something a lab needs, in the order it is looked at: each needs those before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The clock: after the computer slept it can be wrong, and then no certificate is valid.
    Clock,
    /// Room on the disk.
    Disk,
    /// Memory that is left.
    Memory,
    /// Kubernetes answers and the node is ready.
    Kubernetes,
    /// Names are found in the cluster.
    Names,
    /// The image the tasks start from.
    Image,
    /// Only Docker, Go and other tools need it.
    Internet,
}

impl Part {
    /// All of them.
    pub const ALL: [Self; 7] = [
        Self::Clock,
        Self::Disk,
        Self::Memory,
        Self::Kubernetes,
        Self::Names,
        Self::Image,
        Self::Internet,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Clock => "clock",
            Self::Disk => "disk",
            Self::Memory => "memory",
            Self::Kubernetes => "kubernetes",
            Self::Names => "names",
            Self::Image => "image",
            Self::Internet => "internet",
        }
    }
}

/// How it stands with a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    /// Nothing was wrong.
    Good,
    /// Something was wrong and has been mended.
    Mended,
    /// It could not be mended.
    Bad,
}

/// `care NAME TEST REPAIR`: tests, repairs where there is a repair, and tests again for a while.
const CARE: &str = r#"export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
care() {
  if ( eval "$2" ) >/dev/null 2>&1; then echo "$1 good"; return; fi
  if [ -n "$3" ]; then
    ( eval "$3" ) >/dev/null 2>&1
    for i in $(seq 30); do
      if ( eval "$2" ) >/dev/null 2>&1; then echo "$1 mended"; return; fi
      sleep 2
    done
  fi
  echo "$1 bad"
}
# Not $SECONDS: bash counts it by the very clock that is wrong here.
up() { cut -d. -f1 /proc/uptime; }
now() { echo $((NOW + $(up) - BEGAN)); }
right() { local d=$(( $(date +%s) - $(now) )); [ ${d#-} -lt 60 ]; }
free() { [ "$(df --output=avail -k / | tail -1)" -gt 900000 ]; }
room() { [ "$(awk '/MemAvailable/ {print $2}' /proc/meminfo)" -gt 250000 ]; }
node() { kubectl get --raw=/readyz --request-timeout=4s && [ "$(kubectl get nodes --request-timeout=4s -o jsonpath='{.items[0].status.conditions[?(@.type=="Ready")].status}')" = True ]; }
names() { [ "$(kubectl -n kube-system get deployment coredns --request-timeout=4s -o jsonpath='{.status.availableReplicas}')" -ge 1 ] && timeout 3 bash -c '</dev/tcp/10.43.0.10/53'; }
image() { k3s crictl inspecti docker.io/library/busybox:1.37; }
BEGAN=$(up)
care clock right 'date -s "@$(now)"; systemctl restart systemd-timesyncd'
care disk free 'journalctl --vacuum-size=30M; apt-get clean; rm -rf /var/lib/kubatlas-download; find /var/log -name "*.gz" -delete'
care memory room ''
care kubernetes node 'systemctl restart --no-block k3s'
care names names 'kubectl --request-timeout=9s -n kube-system scale deployment coredns --replicas=1; kubectl --request-timeout=9s -n kube-system delete pod -l k8s-app=kube-dns --force --grace-period=0'
care image image 'timeout 90 k3s crictl pull docker.io/library/busybox:1.37'
care internet 'curl -fsS -m 6 -o /dev/null https://github.com' ''
"#;

fn read(said: &str) -> Vec<(Part, Condition)> {
    let line = |line: &str| {
        let (name, how) = line.trim().split_once(' ')?;
        let part = Part::ALL.into_iter().find(|p| p.word() == name)?;
        let how = match how {
            "good" => Condition::Good,
            "mended" => Condition::Mended,
            "bad" => Condition::Bad,
            _ => return None,
        };
        Some((part, how))
    };
    said.lines().filter_map(line).collect()
}

impl<H: Host> Lab<H> {
    /// Looks at everything a lab needs and mends what can be mended.
    ///
    /// # Errors
    /// The machine does not answer.
    pub fn care(&self) -> Result<Vec<(Part, Condition)>> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        self.care_at(now.map_or(0, |d| d.as_secs()))
    }

    /// The same where somebody else knows what time it is: in seconds since 1970.
    ///
    /// # Errors
    /// The machine does not answer.
    pub fn care_at(&self, now: u64) -> Result<Vec<(Part, Condition)>> {
        let script = format!("NOW={now}\n{CARE}");
        Ok(read(&self.must(&script, Duration::from_secs(8 * 60))?))
    }

    /// Keeps the cluster and the files of the tasks as they are now. Nothing stops for it.
    ///
    /// # Errors
    /// There is no room, or the machine does not answer.
    pub fn keep(&self) -> Result<()> {
        let files = FILES.join(" ");
        let script = format!(
            "set -e\nrm -rf {KEPT}.new; mkdir -p {KEPT}.new\n\
             python3 - <<'KUBATLAS_END'\nimport sqlite3\n\
             now = sqlite3.connect('{DB}/state.db', timeout=20)\n\
             kept = sqlite3.connect('{KEPT}.new/state.db')\n\
             now.backup(kept)\nkept.close()\nKUBATLAS_END\n\
             for f in {files}; do [ ! -d $f ] || cp -a --parents $f {KEPT}.new; done\n\
             rm -rf {KEPT}; mv {KEPT}.new {KEPT}\n"
        );
        self.must(&script, Duration::from_secs(120)).map(|_| ())
    }

    /// Makes the cluster and those files what they were when they were kept.
    ///
    /// # Errors
    /// Nothing was kept, or Kubernetes does not come up again.
    pub fn back(&self) -> Result<()> {
        let (files, free) = (FILES.join(" "), crate::cluster::FREE);
        // Who listens to the cluster would wait for numbers that come much later now: the parts
        // of the system begin anew.
        let script = format!(
            "set -e\nexport KUBECONFIG=/etc/rancher/k3s/k3s.yaml\n[ -s {KEPT}/state.db ]\n\
             systemctl stop k3s\nrm -f {DB}/state.db*\ncp {KEPT}/state.db {DB}/state.db\n\
             {free}\nfind /opt/course -mindepth 1 -delete\n\
             for f in {files}; do [ ! -d {KEPT}$f ] || cp -a {KEPT}$f/. $f/; done\n\
             systemctl start k3s\n\
             for i in $(seq 60); do kubectl get --raw=/readyz >/dev/null 2>&1 && break; sleep 1; done\n\
             kubectl -n kube-system delete pod --all --grace-period=1 --timeout=60s >/dev/null 2>&1 || true\n\
             for i in $(seq 60); do kubectl -n kube-system wait pod -l k8s-app=kube-dns --for=condition=Ready --timeout=5s >/dev/null 2>&1 && break; sleep 1; done\n\
             for i in $(seq 90); do {NAMES} && break; sleep 1; done\n"
        );
        self.must(&script, Duration::from_secs(180))?;
        self.settle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_machine_says_is_read() {
        let said = "clock mended\ndisk good\nnoise\nkubernetes bad\nnames perhaps\n";
        let wanted = [
            (Part::Clock, Condition::Mended),
            (Part::Disk, Condition::Good),
            (Part::Kubernetes, Condition::Bad),
        ];
        assert_eq!(read(said), wanted);
    }

    #[test]
    fn every_part_is_looked_at() {
        for part in Part::ALL {
            assert!(
                CARE.contains(&format!("\ncare {} ", part.word())),
                "{part:?}"
            );
        }
    }
}
