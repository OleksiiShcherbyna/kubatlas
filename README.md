<div align="center">

<img src="assets/icon-256.png" width="128" alt="">

# Kubatlas

**Prepare for the Kubernetes exams in a real cluster on your own computer.**

CKA · CKAD · CKS · KCNA · KCSA

[![CI](https://github.com/OleksiiShcherbyna/kubatlas/actions/workflows/ci.yml/badge.svg)](https://github.com/OleksiiShcherbyna/kubatlas/actions/workflows/ci.yml)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-2a9d8f)](LICENSE)
![Kubernetes 1.37](https://img.shields.io/badge/Kubernetes-1.37-2a9d8f)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-2a9d8f)

English · Українська · Русский

</div>

![A task with the result of its check on the left and a terminal on the right](docs/pictures/check.png)

Something is broken, and there is a terminal. You find out why, you mend it, and you press **Check**. Kubatlas does not compare your answer with a text: it asks the cluster whether things **work** now. If they do not, it says what it expected, what it found and where to look.

## Why Kubatlas

- **A real cluster, one button away.** Kubernetes 1.37 on a small Linux server of its own. Kubatlas never touches a cluster it did not make.
- **Checks that look at the result.** The Service has to answer. The network policy has to block. The robot must not be able to read secrets any more.
- **A new task every time.** Names and numbers change with each attempt, so you learn the idea and not the answer.
- **Hints one at a time.** A question first, a direction next. The solution comes with an explanation of why it is right.
- **Practice exams.** Drawn by the official weights of the domains, against the clock, without hints, with a score for each domain.
- **Honest secrets.** Solutions and checks are never copied to the server you work on.
- **Light on your computer.** One native program written in Rust. No browser, no Docker, no account. It draws only when something changes.

| Every domain of the curriculum | Time runs as at the exam |
|---|---|
| ![The list of tasks by domain](docs/pictures/practice.png) | ![A practice exam](docs/pictures/sitting.png) |
| **A score for each domain** | **Light colours, and three languages** |
| ![The score of a practice exam](docs/pictures/score.png) | ![A task in Ukrainian in light colours](docs/pictures/light.png) |

## Start

> **Early days.** There is no release to download yet, so Kubatlas is built from its source. That is three lines.

You need [Rust](https://rustup.rs) and [Multipass](https://canonical.com/multipass/install), which runs the server for the cluster. The lab takes 2 CPUs, 3 GB of memory and up to 15 GB of disk.

```bash
git clone https://github.com/OleksiiShcherbyna/kubatlas
cd kubatlas
cargo run --release -p kubatlas
```

Open a task, press **Create the lab** and wait a few minutes the first time. After that a task is ready in seconds.

## Tasks

| | Now | |
|---|---|---|
| Practical tasks | 8 | CKA, all five domains, three languages. Every build solves them on a live cluster: the checks must fail before the solution and pass after it. |
| Questions | 80 | 40 each for KCNA and KCSA, three languages, each with an explanation and a link to read more. They need no lab. |
| Drafts, being rewritten | 295 | From kube-forge and KubeKosh, for CKA, CKAD and CKS, in English. Tick “Show drafts too”. They are for practice only and are never drawn for an exam. |

Some tasks count for CKAD and CKS as well. More are on the way.

Kubatlas has no questions from the real exams, and none are accepted: publishing them breaks the agreement every candidate signs.

## From the command line

Everything but the window works in a terminal too:

```bash
alias kubatlas='cargo run -q -p kubatlas-cli --'

kubatlas up                          # make the lab
kubatlas start cka-quiet-storefront  # prepare a task
kubatlas shell                       # work on it
kubatlas check cka-quiet-storefront  # see how you did
kubatlas down                        # switch the lab off
kubatlas remove --yes                # delete the lab
```

## How it is built

| Crate | What it does |
|---|---|
| `app` | the window |
| `content` | the format of tasks, the curriculum, the values drawn for each attempt |
| `lab` | the server and the cluster on it |
| `grader` | checks a solution, all checks in one round trip |
| `exam` | draws a practice exam by the official weights, keeps the time, adds up the score |
| `store` | progress and history |
| `cli` | all of it from the command line |
| `xtask` | makes the icons and the files of a release |

The terminal is that of [Tessarum](https://github.com/OleksiiShcherbyna/tessarum).

## Add a task

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), change it, and run `kubatlas lint`, then `kubatlas verify` with its name. Good first steps: finish a task that is being rewritten, or correct a translation.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, KCNA and KCSA are their trademarks.
