- **First look, then touch.** What is running, what is full, what does the journal say?
  ```
  systemctl --failed
  df -h; df -i
  journalctl -p err --since "1 hour ago"
  ```
- **Who holds the port or the file?** `sudo ss -ltnp`, `sudo ls -l /proc/PID/fd`.
- **After each change of a unit:** `sudo systemctl daemon-reload`. And `enable --now`, not only `start`.
- **Before you delete,** run `find` without `-delete` and read the list.
- **Try out what only counts at the next start:** `sudo mount -a`, `sudo visudo -c`, `systemd-analyze verify`.
- **Keep a second window open** when you change `sudo`, `ssh` or the network.
