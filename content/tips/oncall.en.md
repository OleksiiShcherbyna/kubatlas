- **Look first, then touch.** Who is affected, since when, what was changed last?
  ```
  k -n NS get all,events
  k -n NS get events --sort-by=.lastTimestamp
  ```
- **Go along the way of the request:** name, Service, its pods, readiness, program. Test each piece by itself.
- **One change at a time,** and look again after each. Behind the first fault often stands a second.
- **The reason stands in the events** of whoever stopped: of the pod, or one step higher, of the ReplicaSet or the Job.
  ```
  k -n NS describe pod NAME
  k -n NS logs NAME --previous
  ```
- **Only the customer decides whether it is mended.** Ask from the outside, not only whether the pods are green.
