- **Every task has a server of its own.** The command `ssh …` stands at the top of the task. When you are done, leave with `exit`: you cannot go from one server to the next. `sudo -i` makes you root.
- **Go for the points.** Two hours for 15 to 20 tasks are six to eight minutes each. If you are stuck, flag the task and move on.
- **Look before you leave.** Ten seconds with `kubectl get` show whether it works. A pod in `Pending` earns nothing.
- **Type less.** The short form `k` and completion with Tab are already set up. One line saves the rest:
  ```
  export do="--dry-run=client -o yaml"
  k create deploy web --image=nginx $do > web.yaml
  ```
- **Forgot the name of a field?** This is faster than the documentation:
  ```
  k explain pod.spec.containers --recursive
  ```
