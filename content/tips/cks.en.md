- **Strict pods for a whole namespace:**
  ```
  k label ns shop pod-security.kubernetes.io/enforce=restricted
  ```
- **A hardened container.** Who does not need the API also gets `automountServiceAccountToken: false`.
  ```
  runAsNonRoot: true
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities: {drop: [ALL]}
  seccompProfile: {type: RuntimeDefault}
  ```
- **API server.** Copy its manifest to another folder before you change it. If the server does not come back:
  ```
  crictl ps -a
  crictl logs CONTAINER
  ```
- **Audit.** `secrets` only at the level `Metadata`, and the first rule that fits decides.
- **Encryption.** A new key stands first, `identity: {}` last. Then write all Secrets anew:
  ```
  k get secrets -A -o json | k replace -f -
  ```
- **Images.** Name them by `@sha256:…`, and look for holes:
  ```
  trivy image --severity HIGH,CRITICAL IMAGE
  ```
