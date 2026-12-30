- **Червоний чи зелений вирішує одне число:** код завершення кроку. `set -euo pipefail` на початок кожного скрипту.
- **Зібрати один раз і нести далі.** У бій іде те, що перевірили, з точною версією, ніколи `latest`.
- **Чужий action закріплюють на коміті,** а `permissions:` якомога менші.
- **Що каже слово?** `Unknown`: репозиторій. `OutOfSync`: маніфести. `Degraded`: поди.
  ```
  kubectl -n argocd get applications
  kubectl -n argocd describe application ІМ’Я
  ```
- **Перш ніж увімкнути `prune`,** подивіться, що буде видалено.
- **Крок назад - це коміт:** `git revert COMMIT`, і жодного `--force`.
- **Дочекайтеся результату:** `kubectl rollout status deployment/ІМ’Я --timeout=60s`.
