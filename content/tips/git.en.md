- **Lost something?** First `git reflog`, then stay calm. What was ever in a commit can be found.
- **Not pushed yet:** you may rewrite it. **Pushed already:** `git revert`.
- **A key in git** is a key in the open. First make it invalid, then tidy up.
- **Look before you take:**
  ```
  git fetch
  git log --oneline --graph --all
  ```
- **`--force`** never on `main`. On your own branch `--force-with-lease`.
- **In a conflict** ask what each of the two wanted, and do not simply take one side.
- **In the message** stands why, not what.
