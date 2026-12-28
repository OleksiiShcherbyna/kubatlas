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

A shop is down, and you have a terminal. You find out why, you mend it, and you press **Check**. Kubatlas does not compare your answer with a text. It asks the cluster whether things **work** now, and if they do not, it tells you what it expected, what it found and where to look.

## Install

> The first release is on its way. Until it is out, these lines have nothing to fetch: [build it yourself](#how-it-is-built).

One line. No account, no administrator, no browser. The same line brings Kubatlas up to date.

**macOS** (Apple silicon), in the Terminal:

```sh
f=$(mktemp) && curl -fsSL https://github.com/OleksiiShcherbyna/kubatlas/releases/latest/download/kubatlas-get-macos-arm64 -o "$f" && chmod +x "$f" && "$f"
```

**Windows**, in PowerShell:

```powershell
curl.exe -fsSLo "$env:TEMP\kubatlas-get.exe" https://github.com/OleksiiShcherbyna/kubatlas/releases/latest/download/kubatlas-get-windows-x86_64.exe; & "$env:TEMP\kubatlas-get.exe"
```

**Linux** (x86_64), in a terminal:

```sh
f=$(mktemp) && curl -fsSL https://github.com/OleksiiShcherbyna/kubatlas/releases/latest/download/kubatlas-get-linux-x86_64 -o "$f" && chmod +x "$f" && "$f"
```

It fetches the program and then everything the lab needs, about 1 GB: Ubuntu, Kubernetes and the images of the tasks. After that you can practise on a train. Only the program, for now? Put `KUBATLAS_SMALL=1` in front, or set it first in PowerShell with `$env:KUBATLAS_SMALL=1`.

Then open a task and press **Create the lab**. If [Multipass](https://canonical.com/multipass), which runs the Linux server, is not on your computer yet, Kubatlas starts its installer, your system asks for the password once, and the rest happens by itself. The questions for KCNA and KCSA need no lab at all.

The lab takes 2 processor cores, 3 GB of memory and up to 15 GB of disk space.

## Why Kubatlas

- **A real cluster, one button away.** Kubernetes 1.37 on a small Linux server of its own. Kubatlas never touches a cluster it did not make.
- **Checks that look at the result.** The Service has to answer. The network policy has to block. The robot must not be able to read secrets any more.
- **A new task every time.** Names and numbers change with each attempt, and questions come up at random with their answers shuffled. You learn the idea, not the answer.
- **Hints one at a time.** First a question, then a direction. The solution comes with an explanation of why it is right.
- **Practice exams.** Drawn by the official weights of the domains, against the clock, without hints, with a score for each domain.
- **Honest secrets.** Solutions and checks are never copied to the server you work on.
- **Light on your computer.** One native program written in Rust. It draws only when something moves.
- **Three languages.** English, Ukrainian and Russian.

| Every domain of the curriculum | A practice exam against the clock |
|---|---|
| ![The list of tasks by domain](docs/pictures/practice.png) | ![A practice exam](docs/pictures/sitting.png) |
| **A score for each domain** | **Light colours** |
| ![The score of a practice exam](docs/pictures/score.png) | ![A task in Ukrainian in light colours](docs/pictures/light.png) |
| **Questions with an explanation** | **The lab makes itself** |
| ![A question in Russian](docs/pictures/question.png) | ![The lab is being created](docs/pictures/lab.png) |

## Tasks

| | Now | |
|---|---|---|
| Practical tasks | 27 | 21 count for CKA, 19 for CKAD and 9 for CKS, in three languages. Every build solves them on a live cluster: the checks must fail before the solution and pass after it. |
| Questions | 127 | 71 for KCNA and 56 for KCSA; some also help with CKA, CKAD and CKS. Three languages, each with an explanation and a link to read more. |
| Drafts, being rewritten | 192 | For CKA, CKAD and CKS, in English. Turn them on in the settings. They never come up in an exam. |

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
| `update` | finds a new version, checks it and puts it in place |
| `get` | the installer behind the one line above |
| `cli` | all of it from the command line |
| `xtask` | makes the icons and the files of a release |

The terminal is that of [Tessarum](https://github.com/OleksiiShcherbyna/tessarum).

To build it yourself you need [Rust](https://rustup.rs):

```sh
git clone https://github.com/OleksiiShcherbyna/kubatlas
cd kubatlas
cargo xtask lab                # everything for the lab, once; you may leave it out
cargo run --release -p kubatlas
```

## Add a task

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), change it, and run `kubatlas lint`, then `kubatlas verify` with its name. Good first steps: finish a task that is being rewritten, or correct a translation.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## How close is it to the exam?

As close as it can honestly be. The tasks and questions follow the official curriculum, its domains and their weights, and they ask for the same skills in the same form: a cluster, a terminal, a clock. The words, the names and the stories are our own. Nothing here is copied from a real exam, and nothing like that is accepted, because every candidate signs an agreement not to pass the questions on. So do not expect to meet these very tasks on the day. Expect to know what to do.

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, KCNA and KCSA are their trademarks.
