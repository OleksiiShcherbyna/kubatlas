- **Сначала смотреть, потом трогать.** Что работает, что заполнено, что говорит журнал?
  ```
  systemctl --failed
  df -h; df -i
  journalctl -p err --since "1 hour ago"
  ```
- **Кто держит порт или файл?** `sudo ss -ltnp`, `sudo ls -l /proc/PID/fd`.
- **После каждого изменения юнита:** `sudo systemctl daemon-reload`. И `enable --now`, а не только `start`.
- **Прежде чем удалять,** запустите `find` без `-delete` и прочитайте список.
- **Проверяйте сразу то, что сработает только при следующем запуске:** `sudo mount -a`, `sudo visudo -c`, `systemd-analyze verify`.
- **Держите открытым второе окно,** когда меняете `sudo`, `ssh` или сеть.
