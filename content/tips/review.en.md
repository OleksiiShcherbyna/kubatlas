- **Take the request word by word** and look for each word in the answer. What is not there was forgotten.
- **Ask the opposite question.** Who must not get in? What must not be deleted? Try exactly that.
- **Look before it changes anything:**
  ```
  k apply --dry-run=server -f answer.yaml
  k diff -f answer.yaml
  ```
- **Before a command that deletes** put `get` in place of `delete` and read the list.
- **A field you do not know** is looked up in `k explain`, not by asking the same AI again.
- **The more rights an answer gives, the easier it works.** That is why it likes to give too many.
