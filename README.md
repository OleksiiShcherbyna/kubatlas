<p align="center">
  <img src="assets/icon-256.png" width="112" alt="">
</p>

<h1 align="center">Kubatlas</h1>

<p align="center">
  <b>Learn Kubernetes for the exam by repairing a real cluster on your own computer.</b><br>
  CKA · CKAD · CKS · KCNA · KCSA
</p>

<p align="center">
  <a href="https://github.com/OleksiiShcherbyna/kubatlas/actions/workflows/ci.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/OleksiiShcherbyna/kubatlas/ci.yml?branch=main&style=flat-square&label=build"></a>
  <img alt="Kubernetes 1.37" src="https://img.shields.io/badge/Kubernetes-1.37-1b5a7c?style=flat-square&logo=kubernetes&logoColor=white">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-no%20browser%20inside-b51767?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-237245?style=flat-square"></a>
</p>

<p align="center">
  <img src="docs/pictures/check.png" width="940" alt="The result of a check on the left, the terminal on the right">
</p>

## Install

> [!NOTE]
> The first release is on its way. Until it is out these lines have nothing to fetch, so [build it yourself](#build-it-yourself): two commands.

One line. No account and no administrator. The same line brings Kubatlas up to date.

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

It fetches the program and everything its cluster needs, about 1 GB. After that no internet is needed. Only the program, for now? Put `KUBATLAS_SMALL=1` in front, or set it first in PowerShell with `$env:KUBATLAS_SMALL=1`.

**Nothing else to prepare.** The cluster runs in [Multipass](https://canonical.com/multipass), a free program from Canonical. If you do not have it, Kubatlas downloads its installer, checks it and opens it when you start your first task. Your system asks for the password once, and the rest happens by itself.

**Your computer** needs 3 GB of free memory and up to 15 GB of disk space. On Windows Home, Multipass also needs [VirtualBox](https://www.virtualbox.org), because that edition has no Hyper-V.

## How it works

| 1. Start | 2. Solve | 3. Check |
|---|---|---|
| Pick a task and press **Start**. The cluster is created or switched on, the task is prepared in it, and your time begins. | Work in the terminal beside the task, the way you like: `kubectl edit`, a manifest, a patch. | Press **Check**. Kubatlas looks at the cluster and shows, point by point, what works and what does not. |

It does not compare your answer with a text. The Service has to answer, the network policy has to block, the robot must no longer read secrets. Where something is missing you see what was expected, what was found and where to look. Until you press **Check**, nobody looks over your shoulder.

Names and numbers change with every attempt, so you learn the idea and not the answer.

## A chart for every exam

<p align="center">
  <img src="docs/pictures/practice.png" width="940" alt="The chart of the CKA with the course through its topics, and the list of tasks">
</p>

An atlas is a book of charts, and here each exam has one, with a coast of its own. The numbers are the topics, as far apart as their share of the points. The line is what you have already sailed. The dot shows where you are, and **Continue** takes you on from there.

| | |
|---|---|
| **88 practical tasks** | 51 count for CKA, 48 for CKAD and 40 for CKS. Every build solves all of them on a live cluster: the checks must fail before the solution and pass after it. |
| **143 questions** | 74 for KCNA and 69 for KCSA. Some also help with CKA, CKAD and CKS. |
| **The whole curriculum** | Every line of the official curriculum has at least one task or question, and every topic shows its share of the points. |

## A solution you can follow

First a hint, then a better one. The solution comes in steps with the reason below them, and one press puts a step into the clipboard or straight into the terminal.

<p align="center">
  <img src="docs/pictures/solution.png" width="940" alt="A solution in steps, with coloured code">
</p>

## A practice exam

Tasks are drawn by the official weights. The clock runs, and there are no hints. The first task is ready soon, and the others are prepared while you work.

<p align="center">
  <img src="docs/pictures/exam.png" width="940" alt="What to know before a practice exam">
</p>

<p align="center">
  <img src="docs/pictures/sitting.png" width="940" alt="During the exam: the time that is left, the numbers of the tasks, a task and the terminal">
</p>

Afterwards you see your score by topic, and for every task what was missing. Tasks you did not get right come back later.

<p align="center">
  <img src="docs/pictures/score.png" width="940" alt="The score of a practice exam">
</p>

## Questions that explain

Right or wrong, you learn why, and a link leads to the documentation. The answers stand in another order every time. Questions need no cluster at all.

<p align="center">
  <img src="docs/pictures/question.png" width="940" alt="A question with its explanation">
</p>

## What went wrong comes back

A task that did not work out waits for you on the first page. Once you get it right it returns after a day, and once more after a week. Then it has stuck.

## See how far you are

<p align="center">
  <img src="docs/pictures/progress.png" width="940" alt="Solved tasks, topics and past exams">
</p>

## The cluster looks after itself

A small Linux server with Kubernetes 1.37. Break it as much as you like: nothing outside it changes, and Kubatlas never touches a cluster it did not make. It turns on when you start a task. Turn it off when you are done for today, and the memory is free again. Deleted, it leaves nothing behind, and the next task makes a new one.

<p align="center">
  <img src="docs/pictures/cluster.png" width="940" alt="The cluster is being created">
</p>

## Yours

English, Ukrainian and Russian. Light and dark. Both are one click away, at the lower left. Larger text, or less motion. Your progress stays on your computer. Kubatlas is written in Rust with no browser inside, and it draws only while something moves.

<p align="center">
  <img src="docs/pictures/languages.png" width="940" alt="A task in Ukrainian">
</p>

## Build it yourself

You need [Rust](https://rustup.rs):

```sh
git clone https://github.com/OleksiiShcherbyna/kubatlas
cd kubatlas
cargo xtask lab                # everything for the cluster, once; you may leave it out
cargo xtask app
```

The last line builds the program and opens it. On a Mac it is `dist/Kubatlas.app`, with its icon: drag it to your applications if you want to keep it.

<details>
<summary><b>From the command line</b></summary>
<br>

Everything but the window works in a terminal too:

```bash
alias kubatlas='cargo run -q -p kubatlas-cli --'

kubatlas up                          # make the cluster
kubatlas start cka-quiet-storefront  # prepare a task
kubatlas shell                       # work on it
kubatlas check cka-quiet-storefront  # see how you did
kubatlas down                        # switch the cluster off
kubatlas remove --yes                # delete the cluster
```

</details>

<details>
<summary><b>How it is built</b></summary>
<br>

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

</details>

## Add a task, or a whole subject

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), change it, and run `kubatlas lint`, then `kubatlas verify` with its name. A good first step: correct a translation.

Kubernetes is the first subject, and it need not stay the only one. In [curriculum.toml](content/curriculum.toml) a subject is three lines, and an exam or a course names the subject it belongs to:

```toml
[[subject]]
id = "rust"
name = "Rust"
lab = "nothing"      # or "cluster"
```

Its courses then stand in the column at the left below Kubernetes, each with a chart, topics, questions, a timed exam and repetition. What is good to know before the exam goes into [content/tips](content/tips), in three languages. Nothing in the program has to change for that as long as the subject has questions, or tasks that run in the cluster. Tasks in another kind of workshop, a compiler for example, need that workshop written first.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## How close is it to the exam?

As close as it can honestly be. The tasks and questions follow the official curriculum, its domains and their weights, and they ask for the same skills in the same form: a cluster, a terminal, a clock. The words, the names and the stories are our own. Nothing here is copied from a real exam, and nothing like that is accepted, because every candidate signs an agreement not to pass the questions on. So do not expect to meet these very tasks on the day. Expect to know what to do.

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, KCNA and KCSA are their trademarks.
