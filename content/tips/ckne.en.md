- **Where does the packet stop?** Ask from the inside to the outside: the pod by its address, then the Service, then the name.
  ```
  k exec phone -- wget -qO- -T 3 http://POD-IP:8080
  k get endpointslices -l kubernetes.io/service-name=shop
  k exec phone -- nslookup shop.my-ns
  ```
- **"Refused" or silence?** Refused: nobody listens at the port. A timeout: a policy or the route is in the way.
- **On the node:**
  ```
  ip route
  sudo iptables-save -t nat | grep my-ns/shop
  sudo tcpdump -ni any port 8080
  ```
- **NetworkPolicy.** Whoever forbids `Egress` forbids DNS as well. Allow port 53, UDP and TCP.
- **Gateway API.** `k describe gateway` and `k describe httproute` say in their conditions what does not fit.
- **CoreDNS.** Save the ConfigMap before you change it, and read the log afterwards:
  ```
  k -n kube-system logs -l k8s-app=kube-dns
  ```
- **Cilium and Istio.** Nobody learns all fields by heart: `k explain ciliumnetworkpolicy.spec`, and both manuals are allowed.
