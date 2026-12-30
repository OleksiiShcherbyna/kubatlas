- **A card is counted whole:** `nvidia.com/gpu: 1` under `limits`. Half a card does not exist.
- **Reserved is taken,** whether anybody works on it or not.
- **Is a pod waiting?** Look here first:
  ```
  kubectl describe pod NAME
  ```
- **No spare card for an update:** `maxSurge: 0`.
- **Who comes first is decided by** `priorityClassName`, not by who came first.
- **All or none:** a training with half of its pods works not at all. For that there is Kueue.
- **Grow with the queue, not with the processor.** And keep the model close by.
