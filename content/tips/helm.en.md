- **Look before you install:**
  ```
  helm template NAME ./chart --debug
  helm lint ./chart
  ```
- **Texts** always with `| quote`, numbers never. `no`, `1.10` and `0049` are not texts for YAML.
- **Several lines** always with `nindent`, and inside `range` the whole is called `$`.
- **`deployed`** does not mean that it runs. For that there is `--wait`.
- **Stuck?** First `helm history NAME`, then `helm rollback NAME REVISION`.
- **What is set** belongs into a file in git, not into the memory of a laptop.
- **Kustomize:** before you apply, `kubectl diff -k FOLDER`.
