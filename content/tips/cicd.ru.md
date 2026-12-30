- **Красный или зелёный решает одно число:** код завершения шага. `set -euo pipefail` в начало каждого скрипта.
- **Собрать один раз и нести дальше.** В бой идёт то, что проверили, с точной версией, никогда `latest`.
- **Чужой action закрепляют на коммите,** а `permissions:` как можно меньше.
- **Что говорит слово?** `Unknown`: репозиторий. `OutOfSync`: манифесты. `Degraded`: поды.
  ```
  kubectl -n argocd get applications
  kubectl -n argocd describe application NAME
  ```
- **Прежде чем включить `prune`,** посмотрите, что будет удалено.
- **Шаг назад - это коммит:** `git revert COMMIT`, и никакого `--force`.
- **Дождитесь результата:** `kubectl rollout status deployment/NAME --timeout=60s`.
