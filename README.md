# Kubatlas

Practice for the Kubernetes exams: CKA, CKAD, CKS, KCNA and KCSA. You work in a real cluster on your own computer, and Kubatlas checks whether what you did **works**.

> **Early days.** The core and the first tasks are here; the window is being built. There is no release yet.

## What makes it different

- **A real cluster.** Kubernetes 1.37, the version of the current exams, on a small Linux server of its own. Kubatlas never touches a cluster it did not make.
- **Checks that look at the result.** A Service has to answer, a network policy has to block, an autoscaler has to know the load. Text in a file is not enough.
- **Never the same twice.** Names and numbers change with every attempt, so you learn the idea and not the answer.
- **A reason for every mistake.** What was expected, what was found, and where to look.
- **Answers stay out of the lab.** Solutions and checks are never copied to the server you work on.
- **The official curriculum.** Practice exams follow its domains and weights.
- **Three languages:** English, Українська, Русский.

## Tasks

| | Now | |
|---|---|---|
| Written for Kubatlas | 8 | CKA, all five domains, in three languages, solved on a live cluster by every build |
| Taken over, being rewritten | 375 | from kube-forge and KubeKosh; for practice only, never drawn for an exam |

Kubatlas has no questions from the real exams, and none are accepted: publishing them breaks the agreement every candidate signs.

## Try it from the command line

You need [Rust](https://rustup.rs) and [Multipass](https://canonical.com/multipass/install). The lab takes 2 CPUs, 3 GB of memory and up to 15 GB of disk.

```bash
git clone https://github.com/OleksiiShcherbyna/kubatlas && cd kubatlas
alias kubatlas='cargo run -q -p kubatlas-cli --'

kubatlas up                          # make the lab; the first time takes a few minutes
kubatlas start cka-quiet-storefront  # prepare a task
kubatlas shell                       # work on it
kubatlas check cka-quiet-storefront  # see how you did
kubatlas down                        # switch the lab off
```

## How it is built

| Crate | What it does |
|---|---|
| `content` | the format of tasks, the curriculum, the values drawn for each attempt, the importers |
| `lab` | the server and the cluster on it |
| `grader` | checks a solution, all checks in one round trip |
| `exam` | draws a practice exam by the official weights, keeps the time, adds up the score |
| `store` | progress and history |
| `cli` | all of it from the command line |

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), and run `kubatlas lint` after a change.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, KCNA and KCSA are their trademarks.
