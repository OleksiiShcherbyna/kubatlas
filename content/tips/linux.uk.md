- **Спершу дивитися, потім чіпати.** Що працює, що заповнено, що каже журнал?
  ```
  systemctl --failed
  df -h; df -i
  journalctl -p err --since "1 hour ago"
  ```
- **Хто тримає порт або файл?** `sudo ss -ltnp`, `sudo ls -l /proc/PID/fd`.
- **Після кожної зміни юніта:** `sudo systemctl daemon-reload`. І `enable --now`, а не лише `start`.
- **Перш ніж видаляти,** запустіть `find` без `-delete` і прочитайте список.
- **Перевіряйте одразу те, що спрацює лише за наступного запуску:** `sudo mount -a`, `sudo visudo -c`, `systemd-analyze verify`.
- **Тримайте відкритим друге вікно,** коли змінюєте `sudo`, `ssh` або мережу.
