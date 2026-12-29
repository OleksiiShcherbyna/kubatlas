- **Де зупиняється пакет?** Питайте зсередини назовні: спершу под за адресою, потім Service, потім ім’я.
  ```
  k exec phone -- wget -qO- -T 3 http://POD-IP:8080
  k get endpointslices -l kubernetes.io/service-name=shop
  k exec phone -- nslookup shop.my-ns
  ```
- **Відмова чи тиша?** Refused: на порту ніхто не слухає. Тайм-аут: заважає політика або маршрут.
- **На вузлі:**
  ```
  ip route
  sudo iptables-save -t nat | grep my-ns/shop
  sudo tcpdump -ni any port 8080
  ```
- **NetworkPolicy.** Хто забороняє `Egress`, забороняє й DNS. Дозвольте порт 53, UDP і TCP.
- **Gateway API.** `k describe gateway` і `k describe httproute` в умовах кажуть, що не сходиться.
- **CoreDNS.** Збережіть ConfigMap до зміни, а після прочитайте журнал:
  ```
  k -n kube-system logs -l k8s-app=kube-dns
  ```
- **Cilium та Istio.** Усі поля напам’ять не вчить ніхто: є `k explain ciliumnetworkpolicy.spec`, і обидві документації дозволені.
