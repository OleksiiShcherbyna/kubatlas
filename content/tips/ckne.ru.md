- **Где останавливается пакет?** Спрашивайте изнутри наружу: сначала под по адресу, потом Service, потом имя.
  ```
  k exec phone -- wget -qO- -T 3 http://POD-IP:8080
  k get endpointslices -l kubernetes.io/service-name=shop
  k exec phone -- nslookup shop.my-ns
  ```
- **Отказ или тишина?** Refused: на порту никто не слушает. Таймаут: мешает политика или маршрут.
- **На узле:**
  ```
  ip route
  sudo iptables-save -t nat | grep my-ns/shop
  sudo tcpdump -ni any port 8080
  ```
- **NetworkPolicy.** Кто запрещает `Egress`, запрещает и DNS. Разрешите порт 53, UDP и TCP.
- **Gateway API.** `k describe gateway` и `k describe httproute` в условиях говорят, что не сходится.
- **CoreDNS.** Сохраните ConfigMap до изменения, а после прочитайте журнал:
  ```
  k -n kube-system logs -l k8s-app=kube-dns
  ```
- **Cilium и Istio.** Все поля наизусть не учит никто: есть `k explain ciliumnetworkpolicy.spec`, и обе документации разрешены.
