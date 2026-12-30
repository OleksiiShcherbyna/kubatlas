- **Slow?** Do not guess, ask the database:
  ```
  EXPLAIN (ANALYZE, BUFFERS) SELECT ...
  ```
- **Everything hangs?** Who waits for whom, says `pg_stat_activity` together with `pg_blocking_pids(pid)`.
- **An index on a living table:** `CREATE INDEX CONCURRENTLY`.
- **Before a change in the tables:** `SET lock_timeout = '2s'`, and rather try again.
- **`idle in transaction`** holds locks and keeps the cleaning from its work.
- **A backup** is one only when somebody has restored it.
- **The program** does not log in as `postgres`.
