- **Суворі правила для всього простору імен:**
  ```
  k label ns shop pod-security.kubernetes.io/enforce=restricted
  ```
- **Захищений контейнер.** Кому API не потрібен, тому ще й `automountServiceAccountToken: false`.
  ```
  runAsNonRoot: true
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities: {drop: [ALL]}
  seccompProfile: {type: RuntimeDefault}
  ```
- **Сервер API.** Перед зміною скопіюйте його маніфест в іншу теку. Якщо сервер не піднявся:
  ```
  crictl ps -a
  crictl logs CONTAINER
  ```
- **Аудит.** `secrets` лише на рівні `Metadata`, а вирішує перше правило, що підходить.
- **Шифрування.** Новий ключ стоїть першим, `identity: {}` останнім. Далі перезапишіть усі Secret:
  ```
  k get secrets -A -o json | k replace -f -
  ```
- **Образи.** Називайте їх через `@sha256:…` і шукайте діри:
  ```
  trivy image --severity HIGH,CRITICAL IMAGE
  ```
