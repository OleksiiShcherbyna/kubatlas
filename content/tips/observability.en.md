- **Numbers say that, traces say where, logs say why.** Ask in this order.
- **First `rate`, then `sum`:**
  ```
  sum by (service) (rate(http_requests_total[5m]))
  ```
- **Compare shares, not amounts:** errors divided by all requests.
- **For the percentile keep `le`:** `histogram_quantile(0.95, sum by (le) (rate(x_bucket[5m])))`.
- **An alert on silence too:** `absent(...)`. What is dead reports no number.
- **Every alert needs `for`,** and a reason to get up at night.
- **In the collector:** described is not plugged in. Look under `service.pipelines`.
