set -euo pipefail
trap 'echo "stopped at line $LINENO" >&2' ERR
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
until kubectl get --raw /readyz >/dev/null 2>&1; do sleep 1; done
until [ -n "$(kubectl get nodes -o name)" ]; do sleep 1; done
kubectl wait --for=condition=Ready node --all --timeout=180s >/dev/null
for app in coredns local-path-provisioner metrics-server; do
  until kubectl -n kube-system get deployment "$app" >/dev/null 2>&1; do sleep 1; done
  kubectl -n kube-system rollout status deployment "$app" --timeout=180s >/dev/null
done
# What a new cluster has. A reset takes away everything else.
if [ ! -s /etc/kubatlas/baseline ]; then
  kinds=$(kubectl api-resources --namespaced=false --verbs=list,delete -o name | grep -vE '^(nodes|certificatesigningrequests|apiservices|csinodes|flowschemas|prioritylevelconfigurations)' | paste -sd,)
  {
    kubectl get "$kinds" -o name 2>/dev/null || true
    kubectl get all,configmaps,secrets,serviceaccounts -n default -o name | sed 's|^|default:|'
  } > /etc/kubatlas/baseline.new
  mv /etc/kubatlas/baseline.new /etc/kubatlas/baseline
fi
