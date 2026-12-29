- **Права.** Видайте й одразу перевірте:
  ```
  k -n shop create role r --verb=get,list --resource=pods
  k -n shop auth can-i list pods --as=system:serviceaccount:shop:robot
  ```
- **Масштаб і ліміти:**
  ```
  k -n shop autoscale deploy web --min=1 --max=5 --cpu=70%
  k -n shop create quota q --hard=pods=8
  ```
- **Gateway API.** HTTPRoute знаходить свій Gateway через `parentRefs`. Спершу подивіться, що вже є:
  ```
  k get gateway,gatewayclass -A
  ```
- **etcd.** Зробіть копію, потім розгорніть її в нову теку:
  ```
  etcdctl snapshot save copy.db
  etcdutl snapshot restore copy.db --data-dir new-folder
  ```
- **Вузол `NotReady`:**
  ```
  systemctl status kubelet
  journalctl -u kubelet
  ```
- **Не стартує керівний вузол:**
  ```
  crictl ps -a
  ls /etc/kubernetes/manifests
  ```
