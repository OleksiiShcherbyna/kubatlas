- **Rights.** Give them and check them at once:
  ```
  k -n shop create role r --verb=get,list --resource=pods
  k -n shop auth can-i list pods --as=system:serviceaccount:shop:robot
  ```
- **Scaling and limits:**
  ```
  k -n shop autoscale deploy web --min=1 --max=5 --cpu=70%
  k -n shop create quota q --hard=pods=8
  ```
- **Gateway API.** An HTTPRoute finds its Gateway through `parentRefs`. First look at what is there:
  ```
  k get gateway,gatewayclass -A
  ```
- **etcd.** Copy, then bring it back into a new folder:
  ```
  etcdctl snapshot save copy.db
  etcdutl snapshot restore copy.db --data-dir new-folder
  ```
- **A node is `NotReady`:**
  ```
  systemctl status kubelet
  journalctl -u kubelet
  ```
- **The control plane does not start:**
  ```
  crictl ps -a
  ls /etc/kubernetes/manifests
  ```
