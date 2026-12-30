//! Real tools for the cluster: Istio, Kyverno, cert-manager, Falco, Prometheus, Grafana, Argo CD.
//!
//! Each comes in one fixed version and is checked against a checksum that is written down here.
//! Its images are fetched the first time and stay on the machine. A reset takes the tool out of
//! the cluster again like everything else that was not there at first.

use crate::Extra;

/// What all of them share: Helm, which k3s carries in one of its own images, and a way to fetch
/// a file only once.
const BASE: &str = r#"set -e
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml HOME=/root
mkdir -p /opt/kubatlas/tools
# The tasks about Helm take it from the same place.
exec 9>/opt/kubatlas/helm.lock; flock 9
if [ ! -x /opt/kubatlas/helm ]; then
  image=$(k3s ctr images ls -q | grep klipper-helm | grep -v '@' | head -1)
  mkdir -p /opt/kubatlas/image
  k3s ctr images mount "$image" /opt/kubatlas/image >/dev/null
  cp "$(find /opt/kubatlas/image/usr -name 'helm*' -type f -size +10M | sort | tail -1)" /opt/kubatlas/helm
  k3s ctr images unmount /opt/kubatlas/image >/dev/null; rmdir /opt/kubatlas/image
fi
helm() { /opt/kubatlas/helm "$@"; }
# fetch FILE CHECKSUM ADDRESS
fetch() {
  echo "$2  $1" | sha256sum -c --quiet 2>/dev/null && return
  curl -fsSL --retry 3 --max-time 300 -o "$1.part" "$3"
  echo "$2  $1.part" | sha256sum -c --quiet
  mv "$1.part" "$1"
}
cd /opt/kubatlas/tools
"#;

const ISTIO: &str = r#"
version=1.32.2
case $(uname -m) in
  aarch64) arch=arm64 sum=f8d1c9cc17e7177989440df8a8fdb0f95533dcf747dabd25918a9d2c1db7c8a4;;
  *) arch=amd64 sum=a9aedb1cc3ba5fb70bad60cc18799711ef3d7f51ddd1ab4c89b7c15cc375ff11;;
esac
if [ "$(cat istio.version 2>/dev/null)" != $version ]; then
  fetch istio.tgz $sum "https://github.com/istio/istio/releases/download/$version/istio-$version-linux-$arch.tar.gz"
  tar -xzf istio.tgz --strip-components=2 -C /usr/local/bin istio-$version/bin/istioctl
  chown root: /usr/local/bin/istioctl; rm -f istio.tgz; echo $version > istio.version
fi
istioctl install -y --set profile=minimal \
  --set values.pilot.resources.requests.cpu=10m --set values.pilot.resources.requests.memory=128Mi \
  --set values.global.proxy.resources.requests.cpu=10m \
  --set values.global.proxy.resources.requests.memory=40Mi >/dev/null
"#;

const KYVERNO: &str = r#"
fetch kyverno-3.10.0.tgz 55961392dc0821eb367323f0e9585c061dd4407ef7ada921bd56ea1642c2a301 \
  https://kyverno.github.io/kyverno/kyverno-3.10.0.tgz
helm install kyverno kyverno-3.10.0.tgz -n kyverno --create-namespace \
  --set reportsController.enabled=false --set cleanupController.enabled=false \
  --wait --timeout 7m >/dev/null
"#;

const CERT_MANAGER: &str = r#"
fetch cert-manager-v1.22.0.tgz 32282a777ad6a5719960dc9792877520bfa209dd5344e27f642860f28bd19301 \
  https://charts.jetstack.io/charts/cert-manager-v1.22.0.tgz
helm install cert-manager cert-manager-v1.22.0.tgz -n cert-manager --create-namespace \
  --set crds.enabled=true --set global.leaderElection.namespace=cert-manager \
  --wait --timeout 7m >/dev/null
"#;

/// Rules of the learner go into the ConfigMap `falco-rules`, in the file `own.yaml`.
const FALCO: &str = r#"
fetch falco-9.2.2.tgz b8a1aa984c3d513ab1639be760e6a07a9eb203d4da77a45a1512d382b6d3687d \
  https://github.com/falcosecurity/charts/releases/download/falco-9.2.2/falco-9.2.2.tgz
cat > falco-values.yaml <<'KUBATLAS_END'
driver: {kind: modern_ebpf}
tty: true
falcoctl: {artifact: {follow: {enabled: false}}}
collectors:
  kubernetes: {enabled: false}
  containerEngine:
    engines:
      docker: {enabled: false}
      podman: {enabled: false}
      containerd: {enabled: false}
      cri: {enabled: true, sockets: [/run/k3s/containerd/containerd.sock]}
      lxc: {enabled: false}
      libvirt_lxc: {enabled: false}
      bpm: {enabled: false}
resources: {requests: {cpu: 20m, memory: 128Mi}}
customRules:
  own.yaml: |-
    # Your rules go here.
    []
KUBATLAS_END
helm install falco falco-9.2.2.tgz -n falco --create-namespace -f falco-values.yaml \
  --wait --timeout 7m >/dev/null
"#;

const PROMETHEUS: &str = r#"
fetch prometheus-31.3.4.tgz 7e6824d970dab6cc75bf1896e9d938174843a759809d9918a47f6ef58cf8c97a \
  https://github.com/prometheus-community/helm-charts/releases/download/prometheus-31.3.4/prometheus-31.3.4.tgz
helm install prometheus prometheus-31.3.4.tgz -n monitoring --create-namespace \
  --set alertmanager.enabled=false --set prometheus-pushgateway.enabled=false \
  --set server.persistentVolume.enabled=false --set server.global.scrape_interval=10s \
  --set server.global.evaluation_interval=10s --wait --timeout 7m >/dev/null
"#;

const GRAFANA: &str = r#"
fetch grafana-10.5.15.tgz c08c87969270402e7d5227edb8385af67cc32ee34817bff89773ad02303b5d79 \
  https://github.com/grafana/helm-charts/releases/download/grafana-10.5.15/grafana-10.5.15.tgz
helm install grafana grafana-10.5.15.tgz -n monitoring --create-namespace \
  --set adminPassword=lighthouse --wait --timeout 7m >/dev/null
"#;

/// Only the parts that compare and bring over. The repositories lie on the machine itself, in
/// `/srv/git`, and are seen under the same path from within: nobody needs an account for them.
const ARGO: &str = r#"
fetch argo-cd-10.21.1.tgz 5b36dca3e68b202ee2ff379a1abed760599039d04715e2cf4d3d042e7abfcecc \
  https://github.com/argoproj/argo-helm/releases/download/argo-cd-10.21.1/argo-cd-10.21.1.tgz
mkdir -p /srv/git
cat > argo-values.yaml <<'KUBATLAS_END'
dex: {enabled: false}
notifications: {enabled: false}
applicationSet: {replicas: 0}
server: {replicas: 0}
configs:
  cm: {timeout.reconciliation: 10s, timeout.reconciliation.jitter: 0s}
controller: {resources: {requests: {cpu: 20m, memory: 128Mi}}}
repoServer:
  resources: {requests: {cpu: 20m, memory: 64Mi}}
  env:
  - {name: GIT_CONFIG_COUNT, value: "1"}
  - {name: GIT_CONFIG_KEY_0, value: safe.directory}
  - {name: GIT_CONFIG_VALUE_0, value: "*"}
  volumes: [{name: git, hostPath: {path: /srv/git, type: DirectoryOrCreate}}]
  volumeMounts: [{name: git, mountPath: /srv/git, readOnly: true}]
KUBATLAS_END
helm install argocd argo-cd-10.21.1.tgz -n argocd --create-namespace -f argo-values.yaml \
  --wait --timeout 7m >/dev/null
# It has done its work, and it would only go away by itself in the middle of a task.
kubectl -n argocd delete job argocd-redis-secret-init --ignore-not-found >/dev/null
# Usually the server makes this project, and that one is left out here.
kubectl apply -f - >/dev/null <<'KUBATLAS_END'
apiVersion: argoproj.io/v1alpha1
kind: AppProject
metadata: {name: default, namespace: argocd}
spec:
  sourceRepos: ['*']
  destinations: [{namespace: '*', server: '*'}]
  clusterResourceWhitelist: [{group: '*', kind: '*'}]
KUBATLAS_END
"#;

const KUEUE: &str = r#"
fetch kueue-0.21.2.tgz 1f3f3af5671175f1dabdf2ddea0c2eb505d0fd2eaccbd1d49a3882a38fcb3a94 \
  https://github.com/kubernetes-sigs/kueue/releases/download/v0.21.2/kueue-0.21.2.tgz
helm install kueue kueue-0.21.2.tgz -n kueue-system --create-namespace \
  --set controllerManager.manager.image.repository=registry.k8s.io/kueue/kueue \
  --set controllerManager.manager.image.tag=v0.21.2 \
  --set controllerManager.manager.image.pullPolicy=IfNotPresent \
  --set controllerManager.manager.resources.requests.cpu=20m \
  --set controllerManager.manager.resources.requests.memory=64Mi --wait --timeout 7m >/dev/null
"#;

/// It takes the place of the usual network, so Kubernetes has to be started without that one, and
/// every pod that is there has to be made anew.
const CILIUM: &str = r#"
fetch cilium-1.20.6.tgz f7039072dc5b78e038aa6327deb37f6e74f9a0a659b9a2113e9616aab750d46a \
  https://helm.cilium.io/cilium-1.20.6.tgz
# Traefik listens on ports of the node, and that is done by a part that k3s keeps to itself.
mkdir -p /opt/cni/bin
cp -L /var/lib/rancher/k3s/data/current/bin/portmap /opt/cni/bin/portmap
printf 'flannel-backend: none\ndisable-network-policy: true\n' > /etc/rancher/k3s/config.yaml
systemctl restart k3s
# The tunnel of the usual network holds the port that this one wants too.
for link in flannel.1 flannel-v6.1 cni0; do ip link del $link 2>/dev/null || true; done
for i in $(seq 60); do kubectl get --raw=/readyz >/dev/null 2>&1 && break; sleep 1; done
helm install cilium cilium-1.20.6.tgz -n kube-system --set operator.replicas=1 \
  --set ipam.operator.clusterPoolIPv4PodCIDRList=10.42.0.0/16 --set cni.chainingMode=portmap \
  --set envoy.enabled=false --set tls.secretsNamespace.create=false \
  --set tls.secretsNamespace.name=kube-system >/dev/null
kubectl -n kube-system rollout status daemonset/cilium --timeout=400s >/dev/null
kubectl -n kube-system delete pod -l 'k8s-app!=cilium,name!=cilium-operator' --force --grace-period=0 >/dev/null 2>&1
for i in $(seq 90); do timeout 3 bash -c '</dev/tcp/10.43.0.10/53' 2>/dev/null && break; sleep 1; done
"#;

/// And the usual one again.
pub(crate) const CILIUM_GONE: &str = r#"export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
/opt/kubatlas/helm uninstall cilium -n kube-system --ignore-not-found
kubectl delete ciliumnetworkpolicies -A --all --timeout=20s
rm -f /etc/rancher/k3s/config.yaml /etc/cni/net.d/*cilium*
for link in cilium_host cilium_net cilium_vxlan; do ip link del $link; done
rm -rf /sys/fs/bpf/cilium /sys/fs/bpf/tc/globals/cilium*
for t in iptables ip6tables; do $t-save | grep -iv cilium | $t-restore; done
systemctl restart k3s
for i in $(seq 60); do kubectl get --raw=/readyz && break; sleep 1; done
kubectl delete pod -A --all --force --grace-period=0
kubectl get crd -o name | grep 'cilium.io$' | xargs -r kubectl delete --timeout=20s
for i in $(seq 40); do timeout 3 bash -c '</dev/tcp/10.43.0.10/53' && break; sleep 1; done
"#;

/// Puts a tool into a clean cluster. `None`: it is no tool for the cluster.
pub(crate) fn ready(extra: Extra) -> Option<String> {
    let own = match extra {
        Extra::Istio => ISTIO,
        Extra::Kyverno => KYVERNO,
        Extra::CertManager => CERT_MANAGER,
        Extra::Falco => FALCO,
        Extra::Prometheus => PROMETHEUS,
        Extra::Grafana => GRAFANA,
        Extra::Cilium => CILIUM,
        Extra::Argo => ARGO,
        Extra::Kueue => KUEUE,
        Extra::Docker | Extra::Go | Extra::Tofu => return None,
    };
    Some([BASE, own].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_is_fetched_has_a_checksum() {
        for extra in Extra::TOOLS {
            let script = ready(extra).unwrap();
            let own = script.strip_prefix(BASE).unwrap();
            let sums = own.split(|c: char| !c.is_ascii_hexdigit());
            assert!(sums.into_iter().any(|word| word.len() == 64), "{extra:?}");
            assert!(!own.contains("curl"), "{extra:?} fetches past the check");
        }
    }
}
