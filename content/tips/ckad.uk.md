- **Налаштування:**
  ```
  k -n shop create cm app --from-literal=MODE=fast
  k -n shop create secret generic db --from-literal=USER=admin
  ```
- **Робота, яка має кінець:**
  ```
  k create job once --image=busybox -- echo ok
  k create cronjob nightly --image=busybox --schedule="0 3 * * *" -- echo ok
  ```
- **Под із мітками та його Service:**
  ```
  k run web --image=nginx --labels=tier=front --port=80
  k expose pod web
  ```
- **Перевірки.** Невдала `livenessProbe` перезапускає контейнер, невдала `readinessProbe` лише прибирає под із Service.
- **Помічнику,** який працює поруч із програмою, місце в `initContainers` з `restartPolicy: Always`.
- **Після невдалого випуску:**
  ```
  k rollout history deploy web
  k rollout undo deploy web
  ```
