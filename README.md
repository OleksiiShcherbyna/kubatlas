<p align="center">
  <img src="assets/icon-256.png" width="112" alt="">
</p>

<h1 align="center">Kubatlas</h1>

<p align="center">
  <b>Learn Kubernetes, Docker, Go and the tools around them by doing, on a real Linux machine inside your computer.</b><br>
  Exams: CKA · CKAD · CKS · CKNE · KCNA · KCSA<br>
  Courses: Linux · Docker · Go · Git · CI/CD and GitOps · Helm · Terraform · PostgreSQL · Observability · AI in Kubernetes<br>
  And for work: On call (incidents) · Check the AI (find the mistake in its answer) · Tools (Istio, Cilium, Kyverno, cert-manager, Falco, Prometheus, Grafana)
</p>

<p align="center">
  <b><a href="https://pitchfork-us.github.io/kubatlas/en/index.html">Try it in the browser</a></b>: the questions, the lessons and the living boards of Git, Linux, Docker and Kubernetes, without installing anything
</p>

<p align="center">
  <a href="https://github.com/Pitchfork-us/kubatlas/actions/workflows/ci.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/Pitchfork-us/kubatlas/ci.yml?branch=main&style=flat-square&label=build"></a>
  <img alt="Kubernetes 1.37" src="https://img.shields.io/badge/Kubernetes-1.37-6d97c0?style=flat-square&logo=kubernetes&logoColor=white">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-no%20Electron-c278a0?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-5fa07c?style=flat-square"></a>
</p>

<p align="center">
  <img src="docs/pages/start.webp" width="940" alt="A Service leads nowhere: the map shows where the way ends, two commands repair it, and the check finds everything right">
</p>

<p align="center">
  <b>294 practical tasks</b> on a live machine · <b>30</b> on a living Git tree · <b>40</b> in a small Linux of ice · <b>522 questions</b> · <b>264 lessons</b> with <b>476 exercises</b> · <b>practice exams</b> against the clock<br>
  English, Ukrainian and Russian · light and dark · macOS, Windows and Linux
</p>

## Install

One line. No account and no administrator. The same line brings Kubatlas up to date.

**macOS** (Apple silicon), in the Terminal:

```sh
f=$(mktemp) && curl -fsSL https://github.com/Pitchfork-us/kubatlas/releases/latest/download/kubatlas-get-macos-arm64 -o "$f" && chmod +x "$f" && "$f"
```

**Windows**, in PowerShell:

```powershell
curl.exe -fsSLo "$env:TEMP\kubatlas-get.exe" https://github.com/Pitchfork-us/kubatlas/releases/latest/download/kubatlas-get-windows-x86_64.exe; & "$env:TEMP\kubatlas-get.exe"
```

**Linux** (x86_64), in a terminal:

```sh
f=$(mktemp) && curl -fsSL https://github.com/Pitchfork-us/kubatlas/releases/latest/download/kubatlas-get-linux-x86_64 -o "$f" && chmod +x "$f" && "$f"
```

It fetches the program and everything its cluster needs, about 1 GB. After that Kubernetes needs no internet; Docker, Go and OpenTofu are fetched once, with the first task about them. Only the program, for now? Put `KUBATLAS_SMALL=1` in front, or set it first in PowerShell with `$env:KUBATLAS_SMALL=1`.

No `curl`? A fresh Ubuntu may lack it: `sudo apt install curl`.

**Nothing else to prepare.** The cluster runs in [Multipass](https://canonical.com/multipass), a free program from Canonical. If you do not have it, Kubatlas downloads its installer, checks it and opens it when you start your first task. Your system asks for the password once, and the rest happens by itself.

**You have Docker already?** Then the cluster can be a container instead: choose Docker under Settings, Cluster. Two practices, about AppArmor and Cilium, need a kernel of their own and stay with Multipass; all others work in both.

**Your computer** needs 3 GB of free memory and up to 15 GB of disk space. The questions work without any of that.

<details>
<summary><b>On a computer that has just been set up</b></summary>
<br>

| | Runs on | What may still come up |
|---|---|---|
| macOS | Apple silicon. No Intel Macs. | The installer of Multipass asks for your password. |
| Windows | Windows 10 and 11, 64 bit | Every edition, Home included. Multipass uses the virtualization built into Windows, which may have to be switched on, with a restart. The program is not signed by a paid certificate, so Smart App Control, where it is on, can refuse it. |
| Linux | x86_64: Ubuntu 22.04, Debian 12, Fedora and newer | Multipass comes as a snap. Ubuntu has that on board, elsewhere [install snapd](https://snapcraft.io/docs/installing-snapd) first. |

**Something is missing? It works all the same.** Where the graphics card or its driver does not play along, the processor draws the window. Without WebView2 on Windows, and always on Linux, the videos open in your browser. Without Multipass, without virtualization or without internet the lessons, the questions, the final tests and the commands to train are all there. If the file with your progress is ever damaged, it is kept beside and a new one begins. And where something cannot go on, Kubatlas says what is missing and what to do.

Virtualization must be switched on in the firmware, as it is on nearly every computer. A virtual machine is no good place for the cluster: it would be one inside another.

</details>

## Three steps

| 1. Start | 2. Solve | 3. Check |
|---|---|---|
| Pick a task and press **Start**. The cluster comes up by itself, the task is prepared in it, and the terminal opens. | Work beside the task, the way you like: `kubectl edit`, a manifest, a patch. | Press **Check**. Kubatlas looks at the cluster and shows, point by point, what works and what does not. |

<p align="center">
  <img src="docs/pages/check.png" width="940" alt="The result of a check on the left, the terminal on the right">
</p>

It does not compare your answer with a text. The Service has to answer, the network policy has to block, the robot must no longer read secrets. Where something is missing you see what was expected, what was found and where to look.

### You see what you build

<p align="center">
  <img src="docs/pages/map.png" width="940" alt="The live map above the terminal: an Ingress, two Services and three Deployments with their pods, and a line that ends in a cross">
</p>

Above the terminal stands a live map of your cluster: what lets requests in, which Service they reach and which pods answer. A pod appears as you create it, turns yellow while it starts and red when it fails. Where a Service finds nobody, the line ends in a cross. Press anything on the map and the command that describes it is written into the terminal for you.

After a check that failed, Kubatlas draws the place where the way ends and says why: *the Service looks for pods with `tier=frontend`, but the closest ones carry `tier=web`.*

One key hides the map. In the practice exam it is not there, just as at the real one.

Names and numbers change with every attempt, so you learn the idea and not the answer.

**What have I changed?** One page lists every object that is new, different or gone since the task began, field by field. **Save point:** keep the cluster as it is, try something bold, and go back to it with one press.

<p align="center">
  <img src="docs/pages/changes.png" width="940" alt="What has changed since the beginning: a Service with its old and its new selector">
</p>

Drag the line between task and terminal, or give the terminal the whole window. Everything goes from the keyboard too: with `Cmd` on a Mac and `Ctrl+Shift` elsewhere, `K` starts and checks, `I` gives a hint, `N` opens the next task, `E` widens the terminal and `G` shows or hides the map. In the list the arrow keys choose a task and Enter opens it.

## A course up to the day of the exam

Tell Kubatlas when your exam is. It spreads what is left over the days and says how much is due today. Above the list it shows how ready you are, weighed like the real exam, and which topic pulls you down most. **Train** puts together a round out of exactly that.

<table>
<tr>
<td width="50%"><img src="docs/pages/calendar.png" alt="Choosing the day of the exam in a calendar"></td>
<td width="50%"><img src="docs/pages/commands.png" alt="A command to type from memory, and all commands as keys below"></td>
</tr>
<tr>
<td valign="top"><b>A plan with a date</b><br>Missed a day? The rest is spread anew.</td>
<td valign="top"><b>Commands from memory</b><br>190 short ones for <code>kubectl</code>, <code>docker</code>, <code>git</code>, <code>helm</code>, <code>go</code> and Linux, each a key that takes on colour as you learn it. In peace, by topic, or ten against the clock, without a cluster.</td>
</tr>
</table>

## A picture, not a list

<p align="center">
  <img src="docs/pages/practice.png" width="940" alt="The cluster of the CKA: a rack for each topic, a blade for each task, and the list below">
</p>

Every course has a picture of what it is about, and every task is a piece of it. The CKA is a row of racks with servers, the CKAD a comb of pods, the CKS a wall with its towers, the CKNE a network, the KCNA clouds, the KCSA shields, Docker a ship with containers, and Go the burrow of a gopher. What you have solved gets its colour, so one look tells you where you stand. Point at a piece to read its name, press it to open the task. Press the number of a topic to see it alone. **Continue** takes you to the next task.

When a task is solved, your own commands stand beside the solution, and Kubatlas looks back with you: where you paused longest, and what goes with less typing next time, such as setting the namespace once or letting `kubectl` draw the file. At the exam these are the minutes that are missing in the end.

**Two computers, one progress.** Pick the same folder on each, in iCloud, Dropbox, OneDrive or on a shared disk, and they keep each other up to date. No account, no server of ours. Or carry a file across by hand.

Every solved task brings points, one for each minute it is worth, and they carry you from newcomer to helmsman, which is what the Greek word Kubernetes means. Docker and Go have ranks of their own, from loader to head of the port and from beginner to gopher. The sign of your rank is always in sight, and the journal shows all eight, so you know what comes next. What you do especially well earns an award: five tasks without a hint, a hard one, three days in a row, a whole topic, a passed exam.

<p align="center">
  <img src="docs/pages/solved.png" width="940" alt="A solved task: a new rank and a new award">
</p>

<p align="center">
  <img src="docs/pages/progress.png" width="940" alt="The journal with rank, points and awards, and how all exams stand">
</p>

## The practice exam is an exam

Tasks are drawn at random every time, by the official weights. They are prepared in a clean cluster, and **you** start the clock, on a fresh terminal. No hints, no solutions, no names that remind you of something practised, only numbers. What you do there stays apart from your practice. As on the day itself, the time is called out when 30, 15 and 5 minutes are left.

Whoever wants something to spare picks **Harder**: tasks with several things to find out come first, easy ones hardly at all, and the time stays the same.

The terminal opens on `base`, as at the real exam, where `kubectl` is not at hand. Every task names its host: `ssh cka-04` leads there, `sudo -i` makes you root, `exit` brings you back, and from one host to another there is no way. All hosts are your one machine, so what you practise is the habit. **Documentation** lists only the sites that the Linux Foundation [allows for this exam](https://docs.linuxfoundation.org/tc-docs/certification/certification-resources-allowed).

<table>
<tr>
<td width="50%"><img src="docs/pages/sitting.png" alt="The time that is left, the numbers of the tasks, a task and the terminal"></td>
<td width="50%"><img src="docs/pages/score.png" alt="The score of a practice exam"></td>
</tr>
<tr>
<td valign="top"><b>During the exam</b><br>Time, numbers, the host of the task, a flag for later. Nothing else.</td>
<td valign="top"><b>Afterwards</b><br>By topic and by task: your time, what was missing, and the solution beside it. Under Progress you see one exam after another, and which topics eat your time.</td>
</tr>
</table>

The questions are worded as dryly as there: what is wrong, in which namespace, what is to be done. The little stories and the explanations belong to the practice.

## First learn it, then be examined

**Every Kubernetes exam has its lessons now.** For the CKA they go through the whole curriculum: workloads, network, storage, RBAC, `kubeadm`, upgrades, etcd, CRDs, and then how to find a fault. CKAD, CKS and CKNE add what only they ask, and KCNA and KCSA explain the ideas and show them on the cluster. A lesson that serves several exams stands in each of them, and you read it once. What needs several real machines (`kubeadm`, BGP, a mesh) is there to read, and the lesson says so.

**You begin from nothing?** Say so at the first start. Then a line above the tasks leads you from Linux through Docker and the KCNA to the CKA and shows how far you are.

**The breakage of the day** waits on the first page of every Kubernetes exam: one broken cluster for everybody, new each morning. Mend it, and copy the result for a friend; it does not tell what it was.

## When you are stuck

**How to find a fault** is a course of its own in the CKA: 13 lessons that break something small, read the message and mend it. `Pending`, `ImagePullBackOff`, `CrashLoopBackOff`, `OOMKilled`, a Service that does not answer, a name that is not found, a volume that does not come, `Forbidden`. After it you know where to look first, and why.

<p align="center">
  <img src="docs/pages/fault.png" width="940" alt="A lesson about OOMKilled: the reason in plain words, and a small Deployment that is killed for want of memory">
</p>

<table>
<tr>
<td width="50%"><img src="docs/pages/solution.png" alt="A solution in steps, with coloured code"></td>
<td width="50%"><img src="docs/pages/question.png" alt="A question with its explanation"></td>
</tr>
<tr>
<td valign="top"><b>A solution you can follow</b><br>First a hint, then a better one. Then the solution in steps, and each says what it is for. One press puts a step into the clipboard or into the terminal. Once the task is solved, the commands you typed yourself stand above it, to compare. They never leave the machine you practise in.</td>
<td valign="top"><b>Questions that explain</b><br>Right or wrong, you learn why, and a link leads to the documentation. No cluster needed.</td>
</tr>
</table>

**What went wrong comes back.** A task that did not work out waits for you on the first page. Once you get it right it returns after a day, and once more after a week. Then it has stuck.

After an exam **Mistakes again** puts together what did not work, with other names and numbers.

## On call

<p align="center">
  <img src="docs/pages/oncall.png" width="940" alt="The course On call: houses at night, one window for each incident">
</p>

The exam says what to do. At work the phone rings, and somebody says "it does not work". 23 incidents begin like that: a shop that sells nothing, a release that hangs since midnight, a backup that never was, a namespace that will not go away, every third answer wrong. Several things are broken at once, and one hides the other. Sometimes nothing is red at all, and only the logs of two programs or a curve in Prometheus know the reason. Afterwards you read what the customers saw, what was broken, why it took long, and how it does not happen again.

And there is the **surprise**: one of twelve faults is drawn, another one each time, and nobody tells you which.

And once a week there is the **incident of the week**. The other courses have a **task of the day** instead: a few minutes, chosen for you, the same one until midnight.

## Check the AI

<p align="center">
  <img src="docs/pages/review.png" width="940" alt="The course Check the AI: folders on a desk, one sheet for each answer to be checked">
</p>

An assistant writes the file in ten seconds. Whether it is right, somebody has to see. Here you get answers that look good and have one mistake: a rule that lets everybody in, a password that stays in a layer of the image, a loop that swallows a wrong price, a plan that deletes the database. 12 of them you correct on a live machine (Kubernetes, Docker, Go), 18 are questions (Terraform, GitHub Actions, Dockerfile, Compose, shell, Go). Afterwards you read why such mistakes happen and how to find them next time. No AI runs in Kubatlas for that: the answers come with the program, and every build proves that the wrong one fails and the right one passes.

## Tools

<p align="center">
  <img src="docs/pages/tools.png" width="940" alt="The course Tools: chests with a drawer for each task">
</p>

The real programs, not only their objects: canary releases and mutual TLS with **Istio**, rules for single pages with **Cilium**, policies with **Kyverno**, certificates with **cert-manager**, alarms with **Falco**, numbers and bells with **Prometheus** and **Grafana**. Each is fetched in a fixed version, checked against its checksum, and put into the cluster when a task needs it. 6 GB for the cluster are good here; you choose that in the settings.

## First shown, then asked

<table>
<tr>
<td width="50%"><img src="docs/pages/lesson.png" alt="A lesson about the Dockerfile: words, the file and what it prints"></td>
<td width="50%"><img src="docs/pages/beside.png" alt="The lesson beside the task that needs it"></td>
</tr>
<tr>
<td valign="top"><b>Lessons from the first line on</b><br>54 for Go, 43 for Docker, 38 for Linux, 15 for Git, 60 for the Kubernetes exams, 13 for PostgreSQL and 11 for Helm, in plain words. Hard things are explained simply, each on a small example, and at the end you try it yourself; the answer waits behind a button. Every example shows what it prints, and every build runs them all to see that this is true. At the end of each lesson stand links to the official documentation.</td>
<td valign="top"><b>The syntax beside the task</b><br>Each practical task of these courses has the lessons it needs in a tab of its own, on another example. One press puts the example into the terminal.</td>
</tr>
</table>

## A cluster of hives

<p align="center">
  <img src="docs/pages/hives.png" width="940" alt="The small Kubernetes as an apiary in the middle of an update: two hives are the nodes, pods sit in the comb with faces, the old version leaves and the new one is ready, a signpost is the Service, the goal at the right, the terminal below">
</p>

**11 of the CKA lessons are played in an apiary.** A node is a hive, a pod is a cell of its comb, and its face says how it is: it sleeps while the image comes, works, doubts when its probe fails, falls when the program ends. A Deployment is a board with one small comb for each ready pod, coloured by version, so you see an update go through step by step and where it gets stuck. A Service is a signpost whose number says how many pods it has found, and a wrong port puts a red cross on the way. What finds no node waits on a cloud. Type `kubectl` as you do at work, or press and carry: drop a pod into the basket and watch who brings a new one. It needs no cluster and no internet.

**The breakage of the day** is one more thing for the browser. Every day something else is broken, the same for everybody: a shop without guests, a full disk with nothing on it, a container that runs and stays silent. You read only the complaint, look around in the terminal and mend it your own way, because what is checked is whether it works again. At the end you see how many commands it took, and one press copies a result for your friends that does not give the answer away. [Today's breakage](https://pitchfork-us.github.io/kubatlas/play/#en/daily).

## Linux

<p align="center">
  <img src="docs/pages/linux.png" width="940" alt="The course Linux: boilers with gauges, joined by a pipe, one gauge for each task">
</p>

What lies beneath all the rest. 38 lessons begin where everybody begins, with a line that waits for you: walking through folders, copying and deleting, reading a long log, leaving `vim` alive, finding a file, stars, arrows and pipes. Then searching and changing text, processes and signals, disks, links and archives, services and what survives a restart, packages, cron and logs, rights, a room for the whole team, root, ports, names and SSH, up to a script that does not lie. Every example was run on both kinds of processors. 13 practical tasks on the machine itself: a process that runs hot, a deleted file that still fills the disk, a disk that is full although it is not, a service of systemd that you write, one that you mend, a timer, rights for two people and not for the third, one command with `sudo` and no more, a port that somebody else holds, a name that leads to the wrong place, five thousand lines of a log, a backup that always says it went well. And 17 questions out of the same work.

**All 38 lessons and 40 tasks are played in the ice.** A folder is a floe, a file is a fish, a process is a seal with its number, a service is a lighthouse whose lamp says how it is, and you are the penguin. Type real commands, with pipes, arrows and `sudo`, or press and carry: put the penguin on another floe and it is `cd`, drop a fish there and it is `mv`. A seal that takes the whole processor sweats, a paused one sleeps, root wears a crown, a shut folder has a lock, and a deleted file that somebody still holds keeps the disk full. A disk is a drum: carry it onto a floe and it is mounted, and what lay there is covered. Other computers are igloos on the horizon, and `ssh` takes you into one, to a station of its own. `vim` opens in the terminal and does not let you go before you know how. When a step says that the night has passed, cron and the timers have really done their work, or not. The final test draws eight tasks from all topics, with the clock running and no hints; you choose whether you sit it in the ice or on a real machine. Nothing on your computer is touched, and it needs no cluster and no internet.

<p align="center">
  <img src="docs/pages/ice.png" width="940" alt="The small Linux: floes with bridges are the folders, fish are files, a seal is a process, a lighthouse is a service, the goal at the right, the terminal below">
</p>

## Docker

<p align="center">
  <img src="docs/pages/docker.png" width="940" alt="The Docker course: a ship with its containers, practice first">
</p>

A course of its own with its own picture: images, containers, networking, storage, Compose, security, and what goes on under the hood. 43 lessons in plain words, with real programs (nginx, Python, Node, PostgreSQL, Redis) and 82 exercises whose answers wait behind a button, lead from `docker run` over fast and small images to namespaces, cgroups, supply chains and a service built from nothing. Then 15 practical tasks with a real Docker, 43 questions out of everyday work and a test at the end. The practice: write your first Dockerfile, find out why a container left, speed up a build, keep a key out of an image, join containers and shut others off, save a volume, turn a script into a Compose file. Docker is fetched into the machine of the cluster with the first of them; your own computer stays as it is.

<p align="center">
  <img src="docs/pages/harbor.png" width="940" alt="The small Docker as a harbor: images are stacks of sheets in the warehouse, containers stand on piers, a pier is a network, a barrel is a volume, the goal at the right, the terminal below">
</p>

**18 of the lessons are played in a harbor.** An image is a stack of sheets in the warehouse, and two images that share a sheet show it by its colour. A container is a steel box with its name, a lamp and the door that leads outside, a network is a pier, a volume is a barrel with a hose to whoever uses it, and far out lies the registry. Type real commands or press and carry: put an image on a pier and it runs there, carry a container onto another pier and a gangway joins the two, drop something on the barge and it is gone. A door that leads to a port where nobody listens gets a red sign, a build shows which sheets came out of the cache, and one file of Compose raises pier, barrel and boxes at once. It needs no Docker, no cluster and no internet.

## Go

<p align="center">
  <img src="docs/pages/go.png" width="940" alt="The Go course: six rooms of a burrow, one for each topic, and the list below">
</p>

From the first `go mod init` to a service you could run at work: basics, types and interfaces, errors and tests, concurrency, data and the web, tools. 54 lessons for Go 1.27, each explained line by line and with exercises to try (102 in all), go as deep as iterators, fuzzing, leaking goroutines, profiles and the scheduler, show how work is done at work (the test first, caches, rate limits and circuit breakers, passwords and signed tickets, metrics), and end with a whole program in five steps. With them 30 practical tasks and 24 questions. Five of the tasks are one project: a pier that rents out boats, from the book of bookings over the file and the web to a program that stops politely. The checks run your code: they put wrong versions under your test to see whether it notices, send a whole bus of guests to your service at once, and look whether a goroutine was left behind. Go is fetched into the machine of the cluster with the first task and needs no internet after that. Whoever is going to be offline gets Docker, Go and OpenTofu beforehand with one button in the settings.

## CI/CD and GitOps

<p align="center">
  <img src="docs/pages/cicd.png" width="940" alt="The course CI/CD: parcels on a conveyor belt, one for each task, and a lamp above each topic">
</p>

How a change gets from the desk to the guests, and back when it was a bad one. 7 short lessons need nothing but bash and git: what a pipeline is, why red has to stay red, a whole pipeline built by hand, reading a workflow, secrets, foreign actions. Then 11 practical tasks: a workflow that never starts, a test that fails and shines green all the same, every branch that goes live, a key that opens far too much. After them a real **Argo CD** in your machine with its git beside it: bring the first program out of git, find out who changes things by hand, delete what has gone from git without losing the guest book, mend an application that says `Unknown`, go back to yesterday, move a version from the rehearsal to the stage. And 16 questions.

## Terraform

<p align="center">
  <img src="docs/pages/terraform.png" width="940" alt="The course Terraform: plans on a drawing board, one room for each task, a ruler above them">
</p>

Infrastructure in files, with the free **OpenTofu**, which speaks the same language. 7 short lessons run without any cloud: the first file, reading a plan, variables, what the state remembers, numbers or names, modules, secrets. No bill afterwards either: the 8 practical tasks build files and objects of your own cluster. Read the plan before you say yes, give a program fifty copies instead of five and notice it in time, rename something without tearing it down, take over what somebody made by hand, settle who steers when two want to, take the first one out of a list without moving all the others, turn a copy into a module, and make it work on other computers too. And 13 questions about plans, state and secrets.

## Observability

<p align="center">
  <img src="docs/pages/observability.png" width="940" alt="The course Observability: dials on panels, one for each task, and the line of a pen above them">
</p>

What a system says about itself, and how to ask it. 8 lessons need only small files and the command line, so that you see what stands behind the words: a counter and its speed, the share of errors, why the average flatters, logs with fields, reading a trace, whom an alarm may wake, a budget for failures. Then 7 practical tasks with a real **Prometheus** and a real **OpenTelemetry Collector**: which service is worst, when the one with the most errors is not; how long the slowest five of a hundred wait; an alert for the program that says nothing any more; a collector that is green and passes nothing on; a card number that must not get out; a slow request, followed through five services; one order in three logs. And 12 questions about numbers, alerts, traces and logs.

## Git

<p align="center">
  <img src="docs/pages/git.png" width="940" alt="The course Git: four trees on one ground, and in each a fruit for every task">
</p>

The whole course is **done on a living tree**, not with answers to tick. 15 lessons lead from the first commit to a release, 30 tasks follow, and the final test draws ten of them and gives no hints. History grows as an apple tree: every commit is an apple, branch names hang on it as signs, and `HEAD` is a bird that flies to where you are. Files lie in a folder, a basket (the index) and a sealed crate (the last commit), and what was thrown away is only an outline. Beside it stands the goal, with a ring around what is still missing, and below a wide terminal for real commands. Press a commit, a branch, `HEAD` or a file, and you see what can be done with it, each command with a word about what it does. Carry a branch onto another one and Kubatlas shows the command before you let go. Or type. At once boughs grow, papers fly from the folder to the basket, a rebase copies apples to another bough, a conflict turns the file red. Any way to the same tree counts, every move can be taken back, and it needs no cluster and no internet.

Unfinished work goes into a drawer (`git stash`). `git rebase -i` opens its list in the terminal, and there every line can be moved, melted into the one above or thrown out with the mouse. A rebase that stops at a conflict waits for `--continue`, `--skip` or `--abort`, as the real one does.

The tasks are evenings on which something has gone wrong: bring back what a `reset --hard` swept away, get a key out of the history before it is pushed, find the commit that broke the till, settle a conflict in which both are right, make one good commit out of "wip" and "oops", carry a single repair over to a release.

<p align="center">
  <img src="docs/pages/tree.png" width="940" alt="The Git garden: folder, basket and crate on a shelf, below them an apple tree whose apples are the commits, a bird that is HEAD, the goal at the right, the terminal below">
</p>

## Helm and Kustomize

<p align="center">
  <img src="docs/pages/helm.png" width="940" alt="The course Helm: three cupboards of a pantry with labelled jars, one for each task">
</p>

Packages for a cluster that others can install too. 8 practical tasks: why Norway becomes `false`, why the lines slip, why new settings change nothing, a fence around the values, a Job that must run before each upgrade, a release that got stuck in the middle, a program that moves into Helm without its pods noticing, and with Kustomize one piece for two places instead of two copies. And 12 questions.

11 lessons lead there from an empty folder: the first chart, values and what beats what, templates with their brackets and dashes, helpers, going forward and back, hooks and tests, charts inside charts, taking over what is already running, and then Kustomize with its patches, generators and components. Every example was run with Helm 4 on a real cluster, which is there in the terminal from the start.

## PostgreSQL

<p align="center">
  <img src="docs/pages/postgres.png" width="940" alt="The course PostgreSQL: stacks of disks on a table, joined by a cable, one disk for each task">
</p>

The database behind nearly everything. 8 practical tasks with a real PostgreSQL 18 in your cluster: the right index and one that looks on idly, a shop that stands still because somebody went to lunch in a transaction, two guests in one room, the last ticket sold twice, a program that may do too much, a guest list out of last night's backup, a table that nobody cleans. And 18 questions about queries, plans, locks, connections and backups.

13 lessons begin with the first table and the first question to it: finding, joining, counting, rules and rights. Then how an index works and how to read a plan, transactions, locks, connections, a backup that somebody has really tried to restore, and what `VACUUM` is for. Each runs in a pod of its own that is thrown away at the end.

## AI in Kubernetes

<p align="center">
  <img src="docs/pages/ai.png" width="940" alt="The course AI in Kubernetes: graphics cards on their boards, one for each task, and above them a queue of those who wait">
</p>

What it means to run models when the cards are dear and there are too few of them. You need none yourself: in 6 practical tasks the node only says that it has some, and the scheduler counts them all the same. An update that waits for ever for a card that is not free, guests who come before a training, who sits on how many cards, a model of 40 GB that is fetched anew with each start, and a real **Kueue**: a queue for three trainings and room for two, and a share that is lent and asked back. And 11 questions about sharing a card, growing with the load, and what a model must not be allowed to do.

## What is in it

| | CKA | CKAD | CKS | CKNE | KCNA | KCSA | Linux | Docker | Go | CI/CD | Terraform | Observability | Git | Helm | PostgreSQL | AI in K8s | On call | Check the AI | Tools |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Practical tasks | 75 | 68 | 54 | 32 | | | 34 | 15 | 30 | 11 | 8 | 7 | 30 | 8 | 8 | 6 | 24 | 12 | 12 |
| Questions | 29 | 16 | 21 | 12 | 148 | 148 | 17 | 43 | 24 | 16 | 13 | 12 | | 12 | 18 | 11 | | 18 | 24 |
| Practice exam | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | final test | final test | final test | final test | final test | final test | final test | final test | final test | final test | final test | final test | final test |
| Lessons with code | 34 | 24 | 13 | 12 | 18 | 13 | 38 | 43 | 54 | 7 | 7 | 8 | 15 | 11 | 13 | 8 | 14 |  |  |
| Commands to train | 53 | 53 | 53 | 53 | 53 | 53 | 36 | 26 | 24 |  |  |  | 31 | 20 |  |  |  |  |  |
| Videos picked by hand | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

Many tasks count for more than one exam: there are 302 of them in all. Every line of the official curriculum has at least one task or question. Every build solves all 302 on a live machine: the checks must fail before the solution and pass after it.

**Something to watch.** Each course has a page with free lessons on YouTube in English, Russian and, where there are good ones, Ukrainian, with your language first. Beside each one stands the year it was made, and every course says for which version it is and when it was last checked. They play inside Kubatlas: large, or small in a corner that you pick, so that you can watch and do the task beside it. Next time a lesson goes on where you left it. (On Linux they open in the browser.) Long courses for the beginning, short talks for the evening before.

The CKNE, for network engineers, is the newest of them. Cilium, Istio, Multus and the like are in its tasks only as kinds of objects: you write what they need, and that is what is checked. The course Tools has the real ones. Everything else really runs, down to the packet.

## The cluster looks after itself

A small Linux server with Kubernetes 1.37. Break it as much as you like: nothing outside it changes, and Kubatlas never touches a cluster it did not make. It turns on when you start a task. When you close the window, Kubatlas asks whether to turn it off, so that the memory is free again, and remembers your answer if you like. Deleted, it leaves nothing behind, and the next task makes a new one.

<table>
<tr>
<td width="50%"><img src="docs/pages/cluster.png" alt="The cluster is being created"></td>
<td width="50%"><img src="docs/pages/languages.png" alt="A task in Ukrainian"></td>
</tr>
<tr>
<td valign="top"><b>Made while you watch</b><br>A few minutes, once.</td>
<td valign="top"><b>In your language</b><br>Switch it at the upper right at any time, and light or dark beside it.</td>
</tr>
</table>

<p align="center">
  <img src="docs/pages/lab.png" width="940" alt="The settings of the cluster: Multipass or Docker, a look at everything it needs, and its memory">
</p>

Something is odd? **Check the environment** looks at the clock, the disk, the memory, Kubernetes, the names and the image, and mends what it can. In the same place you choose how much memory the cluster gets.

Your progress stays on your computer. To take it to another one, save it to a file in the settings and open it there: it is added to what is there already. Kubatlas is written in Rust with no browser inside, and it draws only while something moves. Too much motion? One switch in the settings stops it.

## Build it yourself

You need [Rust](https://rustup.rs):

```sh
git clone https://github.com/Pitchfork-us/kubatlas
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
| `tree`, `ice`, `dock`, `hive` | the small Git, Linux, Docker and Kubernetes of the living lessons |
| `store` | progress and history |
| `update` | finds a new version, checks it and puts it in place |
| `get` | the installer behind the one line above |
| `cli` | all of it from the command line |
| `play` | the living lessons of Git, Linux, Docker and Kubernetes as a page: the same board as in the program |
| `xtask` | makes the icons, the files of a release and the pages to try it in a browser |

The terminal is that of [Tessarum](https://github.com/Pitchfork-us/tessarum).

</details>

## Add a task, or a whole subject

**Only for yourself or your team?** Under Settings, Program, Own tasks you open a file with a question or a practice, and it stands in the list like the others. A sample to start from is written with one press. Your own tasks never come up in a practice exam.

[CONTRIBUTING.md](CONTRIBUTING.md) tells in a few minutes how to correct a text, add a question or a practice, and try it.

A task is one TOML file. [Look at one](content/tasks/cka/cka-quiet-storefront.toml), change it, and run `kubatlas lint`, then `kubatlas verify` with its name. A good first step: correct a translation.

Kubernetes was the first subject, Docker and Go came after it, and there is room for more. In [curriculum.toml](content/curriculum.toml) a subject is a few lines, and an exam or a course names the subject it belongs to:

```toml
[[subject]]
id = "rust"
name = "Rust"
lab = "nothing"      # or "cluster"
about = { en = "The language, step by step", uk = "Мова, крок за кроком", ru = "Язык, шаг за шагом" }
```

Its courses then stand in the list at the upper left beside the others, each with a picture, topics, questions, a timed exam and repetition. What is good to know before the exam goes into [content/tips](content/tips), in three languages. Nothing in the program has to change for that as long as the subject has questions, or tasks that run in the cluster. Tasks that need another tool in the machine have it fetched there, as [Go](crates/lab/src/go.rs) is.

## Thanks

Kubatlas stands on the work of [kube-forge](https://github.com/WhoisMonesh/kube-forge) by Monesh Ram and [KubeKosh](https://github.com/zeborg/kubekosh) by its authors. Every task taken from them says so. See [NOTICE](NOTICE).

## How close is it to the exam?

As close as it can honestly be. The tasks and questions follow the official curriculum, its domains and their weights, and they ask for the same skills in the same form: a cluster, a terminal, a clock. The words, the names and the stories are our own. Nothing here is copied from a real exam, and nothing like that is accepted, because every candidate signs an agreement not to pass the questions on. So do not expect to meet these very tasks on the day. Expect to know what to do.

## License

[Apache License 2.0](LICENSE). Kubatlas is independent and has no ties to the CNCF or the Linux Foundation. Kubernetes, CKA, CKAD, CKS, CKNE, KCNA and KCSA are their trademarks.
