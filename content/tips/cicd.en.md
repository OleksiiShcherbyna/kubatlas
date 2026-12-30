- **Red or green is decided by one number:** the exit code of the step. `set -euo pipefail` at the top of each script.
- **Build once, carry it on.** What was tested goes live, by its exact version, never `latest`.
- **A foreign action belongs pinned to a commit,** and `permissions:` as small as possible.
- **What does the word say?** `Unknown`: the repository. `OutOfSync`: the manifests. `Degraded`: the pods.
  ```
  kubectl -n argocd get applications
  kubectl -n argocd describe application NAME
  ```
- **Before you switch on `prune`,** look at what would be deleted.
- **Going back is a commit:** `git revert COMMIT`, and no `--force`.
- **Wait for the result:** `kubectl rollout status deployment/NAME --timeout=60s`.
