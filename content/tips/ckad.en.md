- **Settings:**
  ```
  k -n shop create cm app --from-literal=MODE=fast
  k -n shop create secret generic db --from-literal=USER=admin
  ```
- **Work with an end:**
  ```
  k create job once --image=busybox -- echo ok
  k create cronjob nightly --image=busybox --schedule="0 3 * * *" -- echo ok
  ```
- **A pod with labels, and its Service:**
  ```
  k run web --image=nginx --labels=tier=front --port=80
  k expose pod web
  ```
- **Probes.** A failed `livenessProbe` restarts the container, a failed `readinessProbe` only takes the pod out of the Service.
- **A helper** that runs beside the program belongs in `initContainers` with `restartPolicy: Always`.
- **After a bad release:**
  ```
  k rollout history deploy web
  k rollout undo deploy web
  ```
