- **Права.** Выдайте и сразу проверьте:
  ```
  k -n shop create role r --verb=get,list --resource=pods
  k -n shop auth can-i list pods --as=system:serviceaccount:shop:robot
  ```
- **Масштаб и лимиты:**
  ```
  k -n shop autoscale deploy web --min=1 --max=5 --cpu=70%
  k -n shop create quota q --hard=pods=8
  ```
- **Gateway API.** HTTPRoute находит свой Gateway через `parentRefs`. Сначала посмотрите, что уже есть:
  ```
  k get gateway,gatewayclass -A
  ```
- **etcd.** Сделайте копию, затем разверните её в новую папку:
  ```
  etcdctl snapshot save copy.db
  etcdutl snapshot restore copy.db --data-dir new-folder
  ```
- **Узел `NotReady`:**
  ```
  systemctl status kubelet
  journalctl -u kubelet
  ```
- **Не стартует управляющий узел:**
  ```
  crictl ps -a
  ls /etc/kubernetes/manifests
  ```
