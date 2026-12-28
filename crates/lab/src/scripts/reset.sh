set -euo pipefail
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
base=/etc/kubatlas/baseline
[ -s "$base" ] || { echo 'no record of the new cluster' >&2; exit 1; }
extra() { grep -vxFf "$base" || true; }

# Namespaces first: most of what a task leaves is in them.
kubectl get namespaces -o name | extra | xargs -r kubectl delete --wait=true --timeout=120s >/dev/null

here=$(kubectl api-resources --namespaced=true --verbs=list,delete -o name | grep -vE '^(events|leases|endpoints|endpointslices|pods\.metrics)' | paste -sd,)
kubectl get "$here" -n default -o name 2>/dev/null | sed 's|^|default:|' | extra | sed 's|^default:||' \
  | xargs -r kubectl delete -n default --ignore-not-found --wait=true --timeout=90s >/dev/null

kinds=$(kubectl api-resources --namespaced=false --verbs=list,delete -o name | grep -vE '^(nodes|certificatesigningrequests|apiservices|csinodes|flowschemas|prioritylevelconfigurations|namespaces)' | paste -sd,)
kubectl get "$kinds" -o name 2>/dev/null | extra | grep -vE '/(system:|k3s)' \
  | xargs -r kubectl delete --ignore-not-found --wait=true --timeout=90s >/dev/null

node=$(kubectl get nodes -o jsonpath='{.items[0].metadata.name}')
kubectl uncordon "$node" >/dev/null
for taint in $(kubectl get node "$node" -o jsonpath='{range .spec.taints[*]}{.key}{"\n"}{end}' | grep -v '^node\.kubernetes\.io/'); do
  kubectl taint node "$node" "$taint-" >/dev/null
done
find /opt/course -mindepth 1 -delete
