set -euo pipefail
trap 'echo "reset stopped at line $LINENO" >&2' ERR
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
base=/etc/kubatlas/baseline
[ -s "$base" ] || { echo 'no record of the new cluster' >&2; exit 1; }
# "Nothing to remove" is no error, neither here nor below.
extra() { grep -vxFf "$base" || true; }
without() { grep -vE "$1" || true; }
list() { kubectl get "$@" -o name 2>/dev/null || true; }

# Namespaces first: most of what a task leaves is in them.
list namespaces | extra | xargs -r kubectl delete --wait=true --timeout=120s >/dev/null

here=$(kubectl api-resources --namespaced=true --verbs=list,delete -o name | without '^(events|leases|endpoints|endpointslices|pods\.metrics)' | paste -sd,)
list "$here" -n default | sed 's|^|default:|' | extra | sed 's|^default:||' \
  | xargs -r kubectl delete -n default --ignore-not-found --wait=true --timeout=90s >/dev/null

kinds=$(kubectl api-resources --namespaced=false --verbs=list,delete -o name | without '^(nodes|certificatesigningrequests|apiservices|csinodes|flowschemas|prioritylevelconfigurations|namespaces)' | paste -sd,)
list "$kinds" | extra | without '/(system:|k3s)' \
  | xargs -r kubectl delete --ignore-not-found --wait=true --timeout=90s >/dev/null

node=$(kubectl get nodes -o jsonpath='{.items[0].metadata.name}')
kubectl uncordon "$node" >/dev/null
for taint in $(kubectl get node "$node" -o jsonpath='{range .spec.taints[*]}{.key}{"\n"}{end}' | without '^node\.kubernetes\.io/'); do
  kubectl taint node "$node" "$taint-" >/dev/null
done
mkdir -p /opt/course
find /opt/course -mindepth 1 -delete
