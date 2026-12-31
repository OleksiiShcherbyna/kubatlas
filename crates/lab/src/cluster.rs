//! Kubernetes on the machine: how it is installed, when it is ready and how it is made new again.
//!
//! The decisions are taken here; the machine only gets single commands.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::typed::TYPED;
use crate::{Error, Host, K3S, Lab, Result, Supply};

/// The name of the only node, as at the exam.
pub(crate) const NODE: &str = "controlplane";

const KUBECONFIG: &str = "/etc/rancher/k3s/k3s.yaml";
/// What a new cluster has. A reset takes away everything else.
const BASELINE: &str = "/etc/kubatlas/baseline";
/// Where a program waits until its checksum is known to be right.
const DOWNLOAD: &str = "/var/lib/kubatlas-download";
/// What the tasks since the last reset want to be taken away outside the cluster.
const CLEANUP: &str = "/var/lib/kubatlas-cleanup";
/// Images that Kubernetes takes in at its start.
const IMAGES: &str = "/var/lib/rancher/k3s/agent/images";
pub(crate) const RELEASES: &str = "https://github.com/k3s-io/k3s/releases/download";
/// What a new cluster runs and a task may need at once.
const SYSTEM: [&str; 4] = [
    "coredns",
    "local-path-provisioner",
    "metrics-server",
    "traefik",
];
/// What Kubernetes puts into the cluster by itself at its start.
const MANIFESTS: &str = "/var/lib/rancher/k3s/server/manifests";

/// What the pods of the tasks are made from.
const IMAGE: &str = "docker.io/library/busybox:1.37";

/// The service that keeps Kubernetes running.
const UNIT: &str = "[Unit]
Description=Kubernetes for practice
After=network-online.target
Wants=network-online.target
[Service]
Type=notify
ExecStartPre=-/sbin/modprobe br_netfilter
ExecStart=/usr/local/bin/k3s server --disable=servicelb --write-kubeconfig-mode=644 --node-name=controlplane
KillMode=process
Delegate=yes
LimitNOFILE=1048576
TasksMax=infinity
TimeoutStartSec=0
Restart=always
RestartSec=5s
[Install]
WantedBy=multi-user.target
";

/// The way in from outside, for Ingress and for the Gateway API. It comes with k3s, and only this is
/// changed: it listens on the usual ports of the node, so that `curl localhost` gets there, and a
/// GatewayClass is there but no Gateway yet.
const DOOR: &str = "apiVersion: helm.cattle.io/v1
kind: HelmChartConfig
metadata:
  name: traefik
  namespace: kube-system
spec:
  valuesContent: |-
    service: {spec: {type: ClusterIP}}
    ports:
      web: {port: 80, hostPort: 80}
      websecure: {port: 443, hostPort: 443}
    updateStrategy:
      rollingUpdate: {maxUnavailable: 1, maxSurge: 0}
    gateway: {enabled: false}
    gatewayClass: {enabled: false}
    providers:
      kubernetesGateway:
        enabled: true
        statusAddress: {hostname: localhost, service: {enabled: false}}
      kubernetesIngress:
        publishedService: {enabled: false}
    additionalArguments:
    - --providers.kubernetesingress.ingressendpoint.hostname=localhost
";
/// Made once the kinds of the Gateway API are there.
const DOOR_CLASS: &str = "apiVersion: gateway.networking.k8s.io/v1
kind: GatewayClass
metadata: {name: traefik}
spec: {controllerName: traefik.io/gateway-controller}
";

/// Takes away what a task has mounted in its folder. Otherwise the folder could not be emptied.
pub(crate) const FREE: &str =
    r#"awk '$2 ~ "^/opt/course/" {print $2}' /proc/mounts | sort -r | xargs -r -n1 umount -l"#;

/// What the shell of the learner reads: `k` and completion, as at the exam. Folders in which
/// everybody may write are blue like all others; the settings of Ubuntu come after this file.
const PROFILE: &str = r#"export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
alias k=kubectl
# Helm is unpacked beside everything else. Whoever is faster waits for it.
helm() {
  n=0
  while [ ! -x /opt/kubatlas/helm ] && [ $n -lt 90 ]; do sleep 1; n=$((n+1)); done
  /opt/kubatlas/helm "$@"
}
if [ -n "${BASH_VERSION:-}" ] && [ -t 0 ]; then
  . <(kubectl completion bash)
  complete -o default -F __start_kubectl k
  # After each command it is noted, so that the way can be read again when the task is solved.
  # Set, though empty, it lets the hour be written beside each command.
  HISTTIMEFORMAT=
  PROMPT_COMMAND='export LS_COLORS="$LS_COLORS:ow=01;34:tw=01;34"
    PROMPT_COMMAND="history -a /opt/kubatlas/typed/$UID 2>/dev/null"'
fi
"#;

/// The editors know YAML and Go: the next line begins where the last one did, and the tab key gives
/// two spaces where a tab would be a mistake.
const EDITORS: &str = r##"sed -i '/^# kubatlas$/,$d' /etc/nanorc 2>/dev/null
[ ! -d /usr/share/nano ] || cat >> /etc/nanorc <<'KUBATLAS_END'
# kubatlas
set autoindent
set tabsize 4
extendsyntax yaml tabgives "  "
KUBATLAS_END
mkdir -p /etc/vim
cat > /etc/vim/vimrc.local <<'KUBATLAS_END'
syntax on
set autoindent
autocmd FileType yaml setlocal expandtab tabstop=2 shiftwidth=2 softtabstop=2
autocmd FileType go setlocal noexpandtab tabstop=4 shiftwidth=4
KUBATLAS_END"##;

/// `yq` stands on the machines of the exam. It is fetched beside everything else, and nobody waits
/// for it: no task needs it, and without the internet it comes another time.
const YQ: &str = r#"#!/bin/sh
version=v4.55.1
case $(uname -m) in
  aarch64) file=yq_linux_arm64 sum=69d0349df0e6b6bcedc7261d4672c09169505fbbbce277e4a20dcec8ee7580e9;;
  x86_64) file=yq_linux_amd64 sum=6e92be74575f4a03255b0aff9f7fcba37071a26c955387d4f62ca21ed4e190e9;;
  *) exit 0;;
esac
[ -x /usr/local/bin/yq ] && exit 0
got=$(mktemp)
curl -fsSL --retry 3 --max-time 200 -o "$got" "https://github.com/mikefarah/yq/releases/download/$version/$file" &&
  echo "$sum  $got" | sha256sum -c --quiet && install -m 755 "$got" /usr/local/bin/yq
rm -f "$got"
"#;

/// Helm stands on the machines of the exam too. k3s carries it in one of its own images, so nothing
/// is fetched. The tasks and the tools call this same script when it is not there yet.
///
/// containerd remembers a mount by its folder, even one that broke off half way, and refuses the
/// same folder afterwards. So every try has a folder of its own.
const HELM: &str = r#"#!/bin/sh
mkdir -p /opt/kubatlas
exec 9>/opt/kubatlas/helm.lock; flock 9
said=$(mktemp)
for i in $(seq 100); do
  [ -x /opt/kubatlas/helm ] && { rm -f "$said"; exit 0; }
  image=$(k3s ctr images ls -q 2>"$said" | grep klipper-helm | grep -v '@' | head -1)
  if [ -n "$image" ]; then
    dir=$(mktemp -d /opt/kubatlas/image.XXXXXX)
    if k3s ctr images mount "$image" "$dir" >/dev/null 2>"$said"; then
      file=$(find "$dir/usr" -name 'helm*' -type f -size +10M | sort | tail -1)
      [ -n "$file" ] && cp "$file" /opt/kubatlas/helm.part &&
        chmod 755 /opt/kubatlas/helm.part && mv /opt/kubatlas/helm.part /opt/kubatlas/helm
    fi
    k3s ctr images unmount --rm "$dir" >/dev/null 2>&1
    rmdir "$dir" 2>/dev/null
    [ -x /opt/kubatlas/helm ] && continue
  fi
  sleep 3
done
echo "Helm did not come out of the image of k3s: $(tail -n 1 "$said")" >&2
rm -f "$said"
exit 1
"#;

/// Kinds that belong to the cluster itself or cannot be deleted in a useful way.
const KEEP_KINDS: [&str; 12] = [
    "nodes",
    "certificatesigningrequests",
    "apiservices",
    "csinodes",
    "flowschemas",
    "prioritylevelconfigurations",
    "events",
    "leases",
    "endpoints",
    "endpointslices",
    "podmetrics",
    "nodemetrics",
];

/// Asks for the kinds of things without a namespace and for those with one.
const KINDS: [&str; 2] = [
    "kubectl api-resources --namespaced=false --verbs=list,delete -o name",
    "kubectl api-resources --namespaced=true --verbs=list,delete -o name",
];

/// Separates the answers of several commands that went over in one go.
const NEXT: &str = "--- kubatlas ---";

/// Something as one word for the shell, whatever is in it.
pub(crate) fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

fn write(path: &str, content: &str) -> String {
    format!("printf %s {} > {}", quote(content), quote(path))
}

/// The file of k3s and the list of checksums for a processor.
fn build_for(machine: &str) -> Option<(&'static str, &'static str)> {
    match machine {
        "aarch64" => Some(("k3s-arm64", "sha256sum-arm64.txt")),
        "x86_64" => Some(("k3s", "sha256sum-amd64.txt")),
        _ => None,
    }
}

/// The checksum of a file in a list as `sha256sum` writes it.
pub(crate) fn sum_of<'a>(list: &'a str, file: &str) -> Option<&'a str> {
    list.lines().find_map(|line| {
        let (sum, name) = line.split_once(' ')?;
        (name.trim_start_matches([' ', '*']) == file).then_some(sum)
    })
}

/// Whether every node and every part of the system runs.
fn settled(nodes: &str, deployments: &str) -> bool {
    let nodes_ready = !nodes.trim().is_empty() && nodes.lines().all(|l| l.trim() == "True");
    let runs = |app: &&str| {
        deployments
            .lines()
            .filter_map(|line| line.trim().split_once(' '))
            .filter_map(|(name, count)| Some((name, count.split_once('/')?)))
            .any(|(name, (have, want))| name == *app && have == want)
    };
    nodes_ready && SYSTEM.iter().all(runs)
}

/// The kinds a reset looks at, from the answer of `kubectl api-resources -o name`.
fn kinds(answer: &str) -> String {
    let wanted = answer.lines().map(str::trim).filter(|kind| {
        let plain = kind.split('.').next().unwrap_or_default();
        // The numbers of the metrics server are called like the things they measure.
        !kind.is_empty() && !kind.contains(".metrics.k8s.io") && !KEEP_KINDS.contains(&plain)
    });
    wanted.collect::<Vec<_>>().join(",")
}

/// Everything in the cluster that a task can have made.
#[derive(Debug, Default, PartialEq, Eq)]
struct Inventory {
    /// Without a namespace, as `kind/name`.
    cluster: BTreeSet<String>,
    /// In the namespace `default`.
    default: BTreeSet<String>,
}

impl Inventory {
    fn read(cluster: &str, default: &str) -> Self {
        let set = |text: &str| {
            let lines = text.lines().map(str::trim);
            lines.filter(|l| !l.is_empty()).map(str::to_owned).collect()
        };
        Self {
            cluster: set(cluster),
            default: set(default),
        }
    }

    /// As it is kept on the machine.
    fn to_text(&self) -> String {
        let default = self.default.iter().map(|o| format!("default:{o}\n"));
        let cluster = self.cluster.iter().map(|o| format!("{o}\n"));
        cluster.chain(default).collect()
    }

    fn from_text(text: &str) -> Self {
        let mut all = Self::default();
        for line in text.lines().filter(|l| !l.is_empty()) {
            match line.strip_prefix("default:") {
                Some(object) => all.default.insert(object.to_owned()),
                None => all.cluster.insert(line.to_owned()),
            };
        }
        all
    }
}

/// The commands that take away what is there now and was not there at first.
fn removal(first: &Inventory, now: &Inventory) -> Vec<String> {
    let delete = |what: &str, objects: &[&String]| {
        let names: Vec<String> = objects.iter().map(|o| quote(o)).collect();
        (!names.is_empty()).then(|| {
            format!(
                "kubectl delete {what} --ignore-not-found --timeout=120s {} >/dev/null",
                names.join(" ")
            )
        })
    };
    let own = |object: &&String| {
        // Kubernetes and k3s make these for themselves, and at any time.
        let name = object.split_once('/').map_or("", |(_, name)| name);
        !name.starts_with("system:") && !name.starts_with("k3s")
    };
    let new: Vec<&String> = now.cluster.difference(&first.cluster).filter(own).collect();
    let pick = |test: &dyn Fn(&str) -> bool| -> Vec<&String> {
        new.iter().copied().filter(|o| test(o)).collect()
    };
    let hook = |o: &str| o.contains("webhookconfiguration");
    let namespace = |o: &str| o.starts_with("namespace/");
    let definition = |o: &str| o.starts_with("customresourcedefinition");
    let default: Vec<&String> = now.default.difference(&first.default).collect();
    // What runs in a namespace may take half a minute to say goodbye. Nobody waits for that.
    let spaces: Vec<String> = pick(&namespace)
        .iter()
        .filter_map(|o| Some(quote(o.split_once('/')?.1)))
        .collect();
    let hurry = (!spaces.is_empty()).then(|| {
        let all = spaces.join(" ");
        format!(
            // Whoever answers for a part of the API goes with its namespace. As long as that part is
            // still announced, Kubernetes cannot say what a namespace holds and removes none.
            "kubectl get apiservices --no-headers -o \
             custom-columns=N:.metadata.name,S:.spec.service.namespace | \
             while read -r a s; do for n in {all}; do [ \"$s\" != $n ] || \
             kubectl delete apiservice $a >/dev/null; done; done\n\
             kubectl delete namespace --ignore-not-found --wait=false {all} >/dev/null\n\
             for n in {all}; do kubectl -n $n delete pods --all --force --grace-period=0 \
             --wait=false >/dev/null 2>&1 || true; done"
        )
    });
    [
        // A broken webhook would refuse everything that comes after it.
        delete("", &pick(&hook)),
        hurry,
        delete("", &pick(&namespace)),
        delete("-n default", &default),
        delete("", &pick(&|o| !hook(o) && !namespace(o) && !definition(o))),
        // Last, for with it go all things of its kind.
        delete("", &pick(&definition)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The commands that make the node usable again, from its taints, one key in a line.
fn node_repair(taints: &str) -> Vec<String> {
    let mut all = vec![format!("kubectl uncordon {NODE} >/dev/null")];
    let keys: BTreeSet<&str> = taints
        .lines()
        .map(str::trim)
        // Those of Kubernetes come and go by themselves.
        .filter(|key| !key.is_empty() && !key.starts_with("node.kubernetes.io/"))
        .collect();
    all.extend(keys.into_iter().map(|key| {
        format!(
            "kubectl taint node {NODE} {} >/dev/null",
            quote(&format!("{key}-"))
        )
    }));
    all
}

impl<H: Host> Lab<H> {
    /// Runs commands one after another, up to the first that fails.
    fn commands(&self, commands: &[String], timeout: Duration) -> Result<String> {
        let script = format!(
            "export KUBECONFIG={KUBECONFIG}\nset -e\n{}\n",
            commands.join("\n")
        );
        self.must(&script, timeout)
    }

    /// Asks several things in one go. A question without an answer gives an empty one.
    fn ask<const N: usize>(&self, questions: [&str; N]) -> Result<[String; N]> {
        self.ask_after("", questions)
    }

    /// The same, but this is done first. The questions themselves are asked side by side.
    fn ask_after<const N: usize>(&self, first: &str, questions: [&str; N]) -> Result<[String; N]> {
        let mut script = format!(
            "export KUBECONFIG={KUBECONFIG}\n{first}\nd=$(mktemp -d)\ntrap 'rm -rf \"$d\"' EXIT\n"
        );
        for (i, question) in questions.iter().enumerate() {
            script.push_str(&format!("( {question} ) >$d/{i} 2>/dev/null &\n"));
        }
        script.push_str("wait\n");
        for i in 0..N {
            script.push_str(&format!("cat $d/{i}; echo; echo '{NEXT}'\n"));
        }
        let out = self.must(&script, Duration::from_secs(180))?;
        let mut answers = out.split(NEXT).map(|a| a.trim().to_owned());
        Ok(std::array::from_fn(|_| answers.next().unwrap_or_default()))
    }

    /// Copies a file onto the machine and makes sure that it came over whole.
    fn bring(&self, from: &Path, name: &str, to: &str, sums: &str) -> Result<()> {
        self.host().put(from, to)?;
        self.check_sum(to, name, sums)
    }

    /// Copies Kubernetes and its images, side by side.
    fn bring_all(&self, supply: &Supply) -> Result<()> {
        let k3s = supply
            .file(Supply::K3S)
            .ok_or(Error::Failed("no k3s".into()))?;
        let sums = supply.sums();
        let mut all = vec![(k3s, Supply::K3S, format!("{DOWNLOAD}/k3s"))];
        for name in [Supply::SYSTEM, Supply::TASKS] {
            if let Some(images) = supply.file(name) {
                // Kubernetes takes in what lies in this folder when it starts.
                all.push((images, name, format!("{IMAGES}/{name}")));
            }
        }
        std::thread::scope(|scope| {
            let sums = &sums;
            let ways: Vec<_> = all
                .iter()
                .map(|(from, name, to)| scope.spawn(move || self.bring(from, name, to, sums)))
                .collect();
            ways.into_iter().try_for_each(|way| {
                way.join()
                    .unwrap_or_else(|_| Err(Error::Failed("the copy broke off".into())))
            })
        })
    }

    /// Removes a file on the machine that is not what the list of checksums says.
    fn check_sum(&self, path: &str, name: &str, sums: &str) -> Result<()> {
        let found = self.commands(&[format!("sha256sum {path}")], Duration::from_secs(120))?;
        if sum_of(sums, name).is_some_and(|wanted| found.split(' ').next() == Some(wanted)) {
            return Ok(());
        }
        self.commands(&[format!("rm -f {path}")], Duration::from_secs(20))?;
        Err(Error::Failed(format!("{name} is damaged")))
    }

    /// Installs Kubernetes, or another version of it, and starts it.
    pub(crate) fn install(&self, supply: Option<&Supply>) -> Result<()> {
        let [version, machine] = self.ask(["k3s --version", "uname -m"])?;
        if !version.contains(K3S) {
            let (file, sums) = build_for(&machine)
                .ok_or_else(|| Error::Failed(format!("k3s has no build for {machine:?}")))?;
            self.commands(
                &[format!("mkdir -p {DOWNLOAD} {IMAGES}")],
                Duration::from_secs(20),
            )?;
            if !supply.is_some_and(|s| self.bring_all(s).is_ok()) {
                let from = format!("{RELEASES}/{}", K3S.replace('+', "%2B"));
                let get = "curl -fsSL --retry 5 --retry-all-errors";
                let sums =
                    self.commands(&[format!("{get} {from}/{sums}")], Duration::from_secs(120))?;
                self.commands(
                    &[format!("{get} -o {DOWNLOAD}/k3s {from}/{file}")],
                    Duration::from_secs(12 * 60),
                )?;
                self.check_sum(&format!("{DOWNLOAD}/k3s"), file, &sums)?;
            }
            self.commands(
                &[
                    format!("install -m 755 {DOWNLOAD}/k3s /usr/local/bin/k3s"),
                    format!("rm -rf {DOWNLOAD}"),
                    "ln -sf k3s /usr/local/bin/kubectl".into(),
                    "ln -sf k3s /usr/local/bin/crictl".into(),
                    write("/etc/systemd/system/k3s.service", UNIT),
                    "systemctl daemon-reload".into(),
                ],
                Duration::from_secs(60),
            )?;
        }
        self.commands(
            &[
                format!("mkdir -p {MANIFESTS}"),
                write(&format!("{MANIFESTS}/kubatlas-door.yaml"), DOOR),
            ],
            Duration::from_secs(20),
        )?;
        let bashrc = "/etc/bash.bashrc";
        let line = ". /etc/profile.d/kubatlas.sh";
        self.commands(
            &[
                "systemctl enable --now k3s 2>&1".into(),
                "mkdir -p /opt/course".into(),
                "chmod 777 /opt/course".into(),
                format!("install -d -m 777 {TYPED}"),
                write("/etc/profile.d/kubatlas.sh", PROFILE),
                EDITORS.into(),
                write("/usr/local/lib/kubatlas-yq", YQ),
                "[ -x /usr/local/bin/yq ] || systemd-run --no-block --collect --quiet \
                 sh /usr/local/lib/kubatlas-yq || true"
                    .into(),
                write("/usr/local/lib/kubatlas-helm", HELM),
                "[ -x /opt/kubatlas/helm ] || systemd-run --no-block --collect --quiet \
                 sh /usr/local/lib/kubatlas-helm || true"
                    .into(),
                format!(
                    "grep -qxF {0} {bashrc} || echo {0} >> {bashrc}",
                    quote(line)
                ),
            ],
            Duration::from_secs(240),
        )
        .map(|_| ())
    }

    /// Waits until everything runs, and notes what a new cluster has.
    pub(crate) fn settle(&self) -> Result<()> {
        let limit = Duration::from_secs(5 * 60);
        let start = Instant::now();
        loop {
            let [nodes, deployments] = self.ask([
                r#"kubectl get nodes -o jsonpath='{range .items[*]}{.status.conditions[?(@.type=="Ready")].status}{"\n"}{end}'"#,
                r#"kubectl -n kube-system get deployments -o jsonpath='{range .items[*]}{.metadata.name} {.status.availableReplicas}/{.spec.replicas}{"\n"}{end}'"#,
            ])?;
            if settled(&nodes, &deployments) {
                break;
            }
            if start.elapsed() > limit {
                return Err(Error::Timeout(limit));
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        let [known] = self.ask([&format!("cat {BASELINE}")])?;
        if known.is_empty() {
            // The tasks start from it. Without the internet it came with the program.
            let _ = self.commands(
                &[format!(
                    "k3s crictl inspecti {IMAGE} >/dev/null 2>&1 || k3s crictl pull {IMAGE} >/dev/null"
                )],
                Duration::from_secs(180),
            );
            self.commands(
                &[format!(
                    "printf %s {} | kubectl apply -f - >/dev/null",
                    quote(DOOR_CLASS)
                )],
                Duration::from_secs(60),
            )?;
            let (new, _) = self.inventory()?;
            let draft = format!("{BASELINE}.new");
            self.commands(
                &[
                    write(&draft, &new.to_text()),
                    // In one step, so that half a list is never taken for a whole one.
                    format!("mv {draft} {BASELINE}"),
                ],
                Duration::from_secs(30),
            )?;
        }
        Ok(())
    }

    /// What is in the cluster, and the taints of the node.
    fn inventory(&self) -> Result<(Inventory, String)> {
        let [cluster, namespaced] = self.ask(KINDS)?;
        self.inventory_of(&cluster, &namespaced)
    }

    /// The same, when the kinds are known: those without a namespace and those with one.
    fn inventory_of(&self, cluster: &str, namespaced: &str) -> Result<(Inventory, String)> {
        let [cluster, default, taints] = self.ask([
            &format!("kubectl get {} -o name", quote(&kinds(cluster))),
            &format!("kubectl get {} -n default -o name", quote(&kinds(namespaced))),
            &format!(
                r#"kubectl get node {NODE} -o jsonpath='{{range .spec.taints[*]}}{{.key}}{{"\n"}}{{end}}'"#
            ),
        ])?;
        let all = Inventory::read(&cluster, &default);
        // Every cluster has it. Without it the answer is no answer, and "nothing to remove"
        // would be a lie.
        if all.cluster.contains("namespace/default") {
            Ok((all, taints))
        } else {
            Err(Error::Failed("the cluster does not answer".into()))
        }
    }

    /// Notes what the next reset is to run on the machine.
    pub(crate) fn remember(&self, cleanup: &str) -> Result<()> {
        let line = format!("printf '%s\\n' {} >> {CLEANUP}", quote(cleanup));
        self.commands(&[line], Duration::from_secs(20)).map(|_| ())
    }

    /// Takes away everything that was not there when the lab was new.
    pub(crate) fn clean(&self) -> Result<()> {
        // Before anything is counted, for it takes away some of what would be counted. A failure
        // there must not keep the rest from being cleaned.
        let tasks = format!(
            "if [ -f {CLEANUP} ] && [ -s {BASELINE} ]; then \
             timeout 100 bash {CLEANUP} >/dev/null 2>&1 || true; rm -f {CLEANUP}; fi; rm -f {TYPED}/*"
        );
        let [known, cluster, namespaced] =
            self.ask_after(&tasks, [&format!("cat {BASELINE}"), KINDS[0], KINDS[1]])?;
        let first = Inventory::from_text(&known);
        // Without the list a reset would delete the cluster itself.
        if !first.cluster.contains("namespace/kube-system") {
            return Err(Error::Failed("no record of the new cluster".into()));
        }
        let (now, taints) = self.inventory_of(&cluster, &namespaced)?;
        let mut commands = removal(&first, &now);
        commands.extend(node_repair(&taints));
        commands.push(format!("rm -rf {}", crate::care::KEPT));
        commands.push("mkdir -p /opt/course".into());
        commands.push(FREE.into());
        commands.push("find /opt/course -mindepth 1 -delete".into());
        self.commands(&commands, Duration::from_secs(300))
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory(cluster: &[&str], default: &[&str]) -> Inventory {
        Inventory::read(&cluster.join("\n"), &default.join("\n"))
    }

    #[test]
    fn a_word_stays_one_word() {
        assert_eq!(quote("it's $HOME"), r"'it'\''s $HOME'");
    }

    #[test]
    fn the_checksum_is_that_of_the_very_file() {
        let list = "aa  k3s-airgap-images.tar\nbb  k3s\ncc *k3s-arm64\n";
        assert_eq!(sum_of(list, "k3s"), Some("bb"));
        assert_eq!(sum_of(list, "k3s-arm64"), Some("cc"));
        assert_eq!(sum_of(list, "k3s-armhf"), None);
    }

    #[test]
    fn it_is_settled_when_all_of_it_runs() {
        let all = "coredns 1/1\nlocal-path-provisioner 1/1\nmetrics-server 1/1\ntraefik 1/1";
        assert!(settled("True", all));
        assert!(!settled("", all));
        assert!(!settled("True\nFalse", all));
        assert!(!settled("True", "coredns 1/1\nlocal-path-provisioner 1/1"));
        // Before the first pod runs the number is not there at all.
        assert!(!settled(
            "True",
            &all.replace("metrics-server 1/1", "metrics-server /1")
        ));
    }

    #[test]
    fn a_reset_leaves_the_cluster_itself_alone() {
        let answer = "namespaces\nnodes\nnodes.metrics.k8s.io\npersistentvolumes\n\
                      clusterroles.rbac.authorization.k8s.io\n";
        assert_eq!(
            kinds(answer),
            "namespaces,persistentvolumes,clusterroles.rbac.authorization.k8s.io"
        );
        assert_eq!(
            kinds("pods\npods.metrics.k8s.io\nevents\nevents.events.k8s.io"),
            "pods"
        );
    }

    #[test]
    fn only_what_is_new_is_removed_and_in_a_good_order() {
        let first = inventory(
            &["namespace/default", "namespace/kube-system"],
            &["service/kubernetes"],
        );
        assert!(removal(&first, &first).is_empty());
        let now = inventory(
            &[
                "namespace/default",
                "namespace/kube-system",
                "namespace/market",
                "clusterrole.rbac.authorization.k8s.io/system:new",
                "clusterrole.rbac.authorization.k8s.io/reader",
                "customresourcedefinition.apiextensions.k8s.io/a.b",
                "validatingwebhookconfiguration.admissionregistration.k8s.io/no",
            ],
            &["service/kubernetes", "pod/web"],
        );
        let commands = removal(&first, &now);
        let order = [
            "/no'", "--force", "/market'", "pod/web'", "/reader'", "/a.b'",
        ];
        assert_eq!(commands.len(), order.len(), "{commands:?}");
        for (command, part) in commands.iter().zip(order) {
            assert!(command.contains(part), "{command} has no {part}");
        }
        let all = commands.join("\n");
        assert!(!all.contains("system:") && !all.contains("service/kubernetes"));
    }

    #[test]
    fn the_list_survives_being_kept() {
        let all = inventory(&["namespace/default"], &["service/kubernetes"]);
        assert_eq!(Inventory::from_text(&all.to_text()), all);
    }

    #[test]
    fn taints_of_a_task_go_and_those_of_kubernetes_stay() {
        let commands = node_repair("gpu\nnode.kubernetes.io/unschedulable\ngpu\n");
        assert_eq!(commands.len(), 2);
        assert!(commands[1].contains("'gpu-'"));
    }
}
