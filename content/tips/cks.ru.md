- **Строгие правила для всего пространства имён:**
  ```
  k label ns shop pod-security.kubernetes.io/enforce=restricted
  ```
- **Защищённый контейнер.** Кому API не нужен, тому ещё и `automountServiceAccountToken: false`.
  ```
  runAsNonRoot: true
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities: {drop: [ALL]}
  seccompProfile: {type: RuntimeDefault}
  ```
- **Сервер API.** Перед правкой скопируйте его манифест в другую папку. Если сервер не поднялся:
  ```
  crictl ps -a
  crictl logs CONTAINER
  ```
- **Аудит.** `secrets` только на уровне `Metadata`, а решает первое подходящее правило.
- **Шифрование.** Новый ключ стоит первым, `identity: {}` последним. Затем перезапишите все Secret:
  ```
  k get secrets -A -o json | k replace -f -
  ```
- **Образы.** Называйте их через `@sha256:…` и ищите дыры:
  ```
  trivy image --severity HIGH,CRITICAL IMAGE
  ```
