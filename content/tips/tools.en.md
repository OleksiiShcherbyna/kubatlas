- **Know what the tool is asked.** Istio stands between programs, Kyverno at the entrance, Falco at the kernel, Prometheus goes round and counts.
- **A tool has objects of its own.** What they are called, and which fields they have, the cluster itself says:
  ```
  k api-resources | grep istio
  k explain peerauthentication.spec
  ```
- **An object that is there does not work for sure.** Look at its `status`, then try it: once what must pass, once what must not.
- **A selector that finds nothing reports no error.** Compare it with the real labels, letter by letter.
- **What the tool says about itself** stands in its own namespace:
  ```
  k -n kyverno logs deploy/kyverno-admission-controller
  k -n cert-manager logs deploy/cert-manager
  ```
