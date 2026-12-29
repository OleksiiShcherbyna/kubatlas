- **Настройки:**
  ```
  k -n shop create cm app --from-literal=MODE=fast
  k -n shop create secret generic db --from-literal=USER=admin
  ```
- **Работа, у которой есть конец:**
  ```
  k create job once --image=busybox -- echo ok
  k create cronjob nightly --image=busybox --schedule="0 3 * * *" -- echo ok
  ```
- **Под с метками и его Service:**
  ```
  k run web --image=nginx --labels=tier=front --port=80
  k expose pod web
  ```
- **Проверки.** Неудачная `livenessProbe` перезапускает контейнер, неудачная `readinessProbe` только убирает под из Service.
- **Помощнику,** который работает рядом с программой, место в `initContainers` с `restartPolicy: Always`.
- **После неудачного выпуска:**
  ```
  k rollout history deploy web
  k rollout undo deploy web
  ```
