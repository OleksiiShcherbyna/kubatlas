- **Read the last line of the plan first:** `Plan: 1 to add, 0 to change, 0 to destroy`. The third number matters most.
- **Look for `forces replacement`.** `-/+` means: destroyed and made anew.
- **Renamed something?** A `moved` block, otherwise the old one is destroyed.
- **It exists already?** An `import` block, then correct the file until the plan is quiet.
- **Afterwards the plan must be empty.** Check it:
  ```
  tofu plan -detailed-exitcode; echo $?
  ```
- **What has a name gets `for_each`,** what is all alike `count`.
- **Into git:** `.terraform.lock.hcl`. **Not into git:** the state, `.terraform/`, keys.
