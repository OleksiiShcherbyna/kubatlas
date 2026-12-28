<p align="center">
  <img src="assets/icon-256.png" width="112" alt="">
</p>

<h1 align="center">Kubatlas</h1>

<p align="center">
  <b>Prepare for the Kubernetes exams in a real cluster on your own computer.</b><br>
  CKA · CKAD · CKS · KCNA · KCSA. For macOS, Windows and Linux. Free and open source.
</p>

<p align="center">
  <a href="https://github.com/OleksiiShcherbyna/kubatlas/actions/workflows/ci.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/OleksiiShcherbyna/kubatlas/ci.yml?branch=main&style=flat-square&label=build"></a>
  <img alt="Kubernetes 1.37" src="https://img.shields.io/badge/Kubernetes-1.37-2a9d8f?style=flat-square&logo=kubernetes&logoColor=white">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-no%20browser%20inside-e8833a?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-3fb87f?style=flat-square"></a>
</p>

<p align="center">
  <a href="#install"><img alt="Install on macOS" src="https://img.shields.io/badge/Install-macOS-2a9d8f?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="#install"><img alt="Install on Windows" src="https://img.shields.io/badge/Install-Windows-2a9d8f?style=for-the-badge"></a>
  <a href="#install"><img alt="Install on Linux" src="https://img.shields.io/badge/Install-Linux-2a9d8f?style=for-the-badge&logo=linux&logoColor=white"></a>
</p>

<p align="center">
  <img src="docs/pictures/check.png" width="920" alt="A task with the result of its check on the left and a terminal on the right">
</p>

<p align="center">
  <a href="#it-looks-at-what-works">Checks</a> ·
  <a href="#a-cluster-with-one-button">Lab</a> ·
  <a href="#the-whole-curriculum">Curriculum</a> ·
  <a href="#hints-one-at-a-time">Hints</a> ·
  <a href="#a-practice-exam">Exam</a> ·
  <a href="#questions-that-explain">Questions</a> ·
  <a href="#in-your-language">Languages</a> ·
  <a href="#install">Install</a>
</p>

---

## It looks at what works

A shop is down, and you have a terminal. You find out why, you mend it, and you press **Check**. Kubatlas does not compare your answer with a text. It asks the cluster whether things **work** now, and if they do not, it tells you what it expected, what it found and where to look.

<table>
<tr>
<td width="50%" valign="top">

**The result counts**<br>
The Service has to answer. The network policy has to block. The robot must not be able to read secrets any more.

</td>
<td width="50%" valign="top">

**Your way is fine**<br>
`kubectl edit`, a manifest or a patch: whatever leads there is right.

</td>
</tr>
<tr>
<td width="50%" valign="top">

**New every time**<br>
Names and numbers change with each attempt. You learn the idea, not the answer.

</td>
<td width="50%" valign="top">

**Nothing to peek at**<br>
Solutions and checks are never copied to the server you work on.

</td>
</tr>
</table>

## A cluster with one button

Press **Create the lab**, and a small Linux server with Kubernetes 1.37 is made on your computer. Break it as much as you like: nothing outside it changes, and Kubatlas never touches a cluster it did not make.

<p align="center">
  <img src="docs/pictures/lab.png" width="920" alt="The lab is being created">
</p>

<table>
<tr>
<td width="50%" valign="top">

**It works on a train**<br>
What the lab needs comes along with the installation. After that no internet is needed.

</td>
<td width="50%" valign="top">

**It cleans up**<br>
Each task starts in a clean cluster. Switch the lab off when you are done, or delete it in the settings.

</td>
</tr>
</table>

## The whole curriculum

Each exam is drawn as a map. A domain is as wide as its official share of the points, and every small square in it is a task that takes on colour once you solve it. Press a domain to see it alone, search by title, or show only what is still to do. **Continue** opens the task that comes next.

<p align="center">
  <img src="docs/pictures/practice.png" width="920" alt="The five exams on the left, the map of the chosen one, and its tasks by domain">
</p>

At a glance you see how far you are, and how your practice exams went.

<p align="center">
  <img src="docs/pictures/progress.png" width="920" alt="The map of every exam with the solved tasks in colour">
</p>

| | Now | |
|---|---|---|
| **Practical tasks** | 82 | 51 count for CKA, 48 for CKAD and 34 for CKS, and every line of the official curriculum has at least one task or question. Every build solves them on a live cluster: the checks must fail before the solution and pass after it. |
| **Questions** | 143 | 74 for KCNA and 69 for KCSA; some also help with CKA, CKAD and CKS. |

## Hints, one at a time

First a question, then a direction, and only at the end nearly the answer. The solution comes with an explanation of why it is right, and with a line on what saves time at the exam.

<p align="center">
  <img src="docs/pictures/hints.png" width="920" alt="Two hints for a task">
</p>

## A practice exam

Drawn by the official weights of the domains, against the clock and without hints. Skip a task, flag it, come back to it later.

<p align="center">
  <img src="docs/pictures/sitting.png" width="920" alt="A practice exam with the time left and the numbers of the tasks">
</p>

Afterwards you get a score for each domain, and you can open every task and see what was missing.

<p align="center">
  <img src="docs/pictures/score.png" width="920" alt="The score of a practice exam">
</p>

Before you begin, the page tells you what is good to know for this very exam: how the day goes, and the commands that save the most time.

## Questions that explain

For KCNA and KCSA there are questions that come up at random, with their answers in another order each time. Right or wrong, you learn why, and a link leads to the documentation. They need no lab at all.

<p align="center">
  <img src="docs/pictures/question.png" width="920" alt="A question with its explanation">
</p>

## In your language

English, Ukrainian and Russian, in light and in dark colours. The names of Kubernetes stay as they are, because that is how you will meet them at the exam.

<p align="center">
  <img src="docs/pictures/light.png" width="920" alt="A task in Ukrainian">
</p>

<p align="center">
  <img src="docs/pictures/russian.png" width="920" alt="A question in Russian, in dark colours">
</p>

## Make it yours

Language, colours, the size of the text, less motion for those who prefer calm. New versions are installed with one click. There is no account, and your progress stays on your computer.

<p align="center">
  <img src="docs/pictures/settings.png" width="920" alt="The settings">
</p>

## Small and quick

About 11 MB on the disk and a 7 MB download, written in Rust with no browser inside. It draws only while something moves, so an open window costs next to nothing.

## Install

> The first release is on its way. Until it is out, these lines have nothing to fetch: [build it yourself](#build-it-yourself).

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

Then open a task and press **Create the lab**. If [Multipass](https://canonical.com/multipass), which runs the Linux server, is not on your computer yet, Kubatlas starts its installer, your system asks for the password once, and the rest happens by itself.

The lab takes 2 processor cores, 3 GB of memory and up to 15 GB of disk space.

## Build it yourself

You need [Rust](https://rustup.rs):

```sh
git clone https://github.com/OleksiiShcherbyna/kubatlas
cd kubatlas
cargo xtask lab                # everything for the lab, once; you may leave it out
cargo xtask app
```

The last line builds the program and opens it. On a Mac it is `dist/Kubatlas.app`, with its icon: drag it to your applications if you want to keep it.

<details>
<summary><b>From the command line</b></summary>
<br>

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

## Add a task

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), change it, and run `kubatlas lint`, then `kubatlas verify` with its name. Good first steps: finish a task that is being rewritten, or correct a translation.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## How close is it to the exam?

As close as it can honestly be. The tasks and questions follow the official curriculum, its domains and their weights, and they ask for the same skills in the same form: a cluster, a terminal, a clock. The words, the names and the stories are our own. Nothing here is copied from a real exam, and nothing like that is accepted, because every candidate signs an agreement not to pass the questions on. So do not expect to meet these very tasks on the day. Expect to know what to do.

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, KCNA and KCSA are their trademarks.
