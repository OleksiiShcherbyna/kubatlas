//! Kubatlas from the command line: practise without a window, and check the tasks themselves.

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use kubatlas_content::{Curriculum, Drill, Kind, Lesson, Library, Need, Param, Seed, Task};
use kubatlas_exam::Measure;
use kubatlas_grader::{Report, Verdict, grade, grade_before};
use kubatlas_lab::{Container, Extra, Host, Lab, Local, Multipass, Step, Supply};

const HELP: &str = "\
Kubatlas: practice for the Kubernetes exams

  list [EXAM]                 the tasks
  show TASK [SEED]            what is asked
  up                          make the lab, or start it
  start TASK [SEED]           prepare a task in the lab
  shell                       open a terminal in the lab
  check TASK [SEED]           check the solution
  solution TASK [SEED]        show how it is solved
  fetch                       gets Docker and Go now, for tasks without the internet
  care                        find out what is wrong with the lab, and mend it;
                              with the seconds since 1970 where this clock is wrong too
  keep                        keep the cluster as it is now
  back                        make it what it was when it was kept
  look                        what is in the cluster, and where a way ends
  down                        switch the lab off
  remove --yes                delete the lab

For those who write tasks:
  lint                        what is wrong with the tasks, what is not covered
  verify [PREFIX]             solve every task and see that the checks agree
  drills [subject]            see that kubectl or docker knows every answer of the short commands
  lessons [go|docker|cka|…]    run every example of the lessons and see that it prints what is said
  installer                   fetch the installer of Multipass and say where it lies
  state                       whether Multipass answers, and whether there is a lab
  exam EXAM [SEED]            prepare and solve a whole practice exam in one cluster

  --docker                    the lab is a container of Docker instead of a virtual machine
  --here                      the lab is this machine, which is thrown away afterwards
";

type Outcome = Result<bool, Box<dyn std::error::Error>>;

fn library() -> Result<Library, kubatlas_content::Error> {
    // Those who write tasks see their changes without building the program again.
    match std::env::var_os("KUBATLAS_CONTENT") {
        Some(dir) => {
            let dir = Path::new(&dir);
            Library::read(&[&dir.join("tasks")])
        }
        None => Library::built_in(),
    }
}

fn print_report(report: &Report) {
    for o in &report.outcomes {
        match &o.verdict {
            Verdict::Passed => println!("  ✓ {} ({})", o.name, o.points),
            Verdict::Failed { wanted, found, why } => {
                println!("  ✗ {} (0 of {})", o.name, o.points);
                println!("      wanted: {wanted}\n      found:  {found}");
                if !why.is_empty() {
                    println!("      {why}");
                }
            }
            Verdict::Unknown(why) => println!("  ? {}: {why}", o.name),
        }
    }
    println!("{} of {} points", report.earned(), report.total());
}

/// Solves a task as its author does. The checks must fail before and pass after.
fn prepare<H: Host>(lab: &Lab<H>, task: &Task) -> kubatlas_lab::Result<()> {
    let extra = |need: &Need| match need {
        Need::Docker => Extra::Docker,
        Need::Go => Extra::Go,
        Need::Istio => Extra::Istio,
        Need::Kyverno => Extra::Kyverno,
        Need::CertManager => Extra::CertManager,
        Need::Falco => Extra::Falco,
        Need::Prometheus => Extra::Prometheus,
        Need::Grafana => Extra::Grafana,
        Need::Cilium => Extra::Cilium,
        Need::Argo => Extra::Argo,
        Need::Kueue => Extra::Kueue,
        Need::Tofu => Extra::Tofu,
    };
    let extras: Vec<Extra> = task.needs.iter().map(extra).collect();
    if !extras.is_empty() {
        lab.prepare_with(&extras, &task.setup, &task.cleanup)
    } else {
        lab.prepare(&task.setup, &task.cleanup)
    }
}

fn verify_one<H: Host>(lab: &Lab<H>, task: &Task) -> Result<(), String> {
    let text = |e: kubatlas_lab::Error| e.to_string();
    prepare(lab, task).map_err(|e| format!("setup: {e}"))?;
    // Nothing may look like the work of the learner that is not.
    let shot = lab.shot().map_err(text)?;
    let before = grade(lab, task, Duration::ZERO).map_err(text)?;
    if before.passed() {
        return Err("passes before anything is done".into());
    }
    let idle = shot.until(&lab.shot().map_err(text)?);
    if !idle.is_empty() {
        return Err(format!("changes by itself: {idle:?}"));
    }
    if !task.bait.trim().is_empty() {
        let bait = format!("export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\n{}", task.bait);
        lab.exec(&bait, Duration::from_secs(120)).map_err(text)?;
        // Long enough for what is right by chance to show itself.
        let taken = grade(lab, task, Duration::from_secs(25)).map_err(text)?;
        if taken.passed() {
            return Err("the proposal passes as it is".into());
        }
        prepare(lab, task).map_err(|e| format!("setup again: {e}"))?;
    }
    solve(lab, task)?;
    let done = shot.until(&lab.shot().map_err(text)?);
    println!("      {} objects changed", done.len());
    Ok(())
}

fn solve<H: Host>(lab: &Lab<H>, task: &Task) -> Result<Report, String> {
    let text = |e: kubatlas_lab::Error| e.to_string();
    let out = lab
        .exec(
            &format!(
                "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\nset -e\n{}",
                task.solution
            ),
            Duration::from_secs(240),
        )
        .map_err(|e| format!("solution: {e}"))?;
    if out.code != 0 {
        return Err(format!("solution: {}", out.last_words()));
    }
    let after = grade(lab, task, Duration::from_secs(90)).map_err(text)?;
    if !after.passed() {
        let failed: Vec<String> = after
            .outcomes
            .iter()
            .filter(|o| o.verdict != Verdict::Passed)
            .map(|o| format!("{}: {:?}", o.name, o.verdict))
            .collect();
        return Err(failed.join("; "));
    }
    Ok(after)
}

fn verify<H: Host>(lab: &Lab<H>, prefix: &str) -> Outcome {
    let library = library()?;
    let (mut good, mut bad, mut skipped) = (0, Vec::new(), 0);
    for task in library.tasks.iter().filter(|t| t.id.starts_with(prefix)) {
        if task.kind() == Kind::Question {
            continue;
        }
        if task.solution.is_empty() || (task.machine && !lab.own_kernel()) {
            skipped += 1;
            continue;
        }
        let start = Instant::now();
        let usual = Seed("verify".into()).draw(&task.id, &task.params);
        // Where the fault is drawn, each of them has to be found and mended.
        let tries: Vec<Task> = match task.params.get("fault") {
            Some(Param::Choice { choice }) => choice
                .iter()
                .map(|fault| {
                    let mut values = usual.clone();
                    values.insert("fault".into(), fault.clone());
                    task.with(&values)
                })
                .collect(),
            _ => vec![task.with(&usual)],
        };
        let done = tries.iter().enumerate().try_for_each(|(i, drawn)| {
            verify_one(lab, drawn).map_err(|e| {
                if i > 0 {
                    format!("the {}th: {e}", i + 1)
                } else {
                    e
                }
            })
        });
        match done {
            Ok(()) => {
                good += 1;
                println!("ok    {} ({:.0} s)", task.id, start.elapsed().as_secs_f32());
            }
            Err(why) => {
                let why = why.replace('\n', " ");
                println!("FAIL  {}: {why}", task.id);
                let short: String = why.chars().take(400).collect();
                bad.push(format!("{}: {short}", task.id));
            }
        }
    }
    tell_github(&format!("{prefix} do not work"), &bad);
    println!(
        "\n{good} work, {} do not, {skipped} cannot be tried yet",
        bad.len()
    );
    Ok(bad.is_empty())
}

/// Asks the real `kubectl` or `docker` for the help of every answer: a flag it does not know is an error even
/// then, and nothing is changed.
fn drills<H: Host>(lab: &Lab<H>, subject: &str) -> Outcome {
    let mut drills = Drill::built_in();
    drills.retain(|d| d.subject == subject);
    let mut bad = Vec::new();
    for drill in &drills {
        for answer in &drill.answers {
            let Some(asked) = drill.question(answer) else {
                continue;
            };
            let out = lab.exec(&asked, Duration::from_secs(20))?;
            if out.code != 0 {
                bad.push(format!("{}: {answer}: {}", drill.id, out.last_words()));
            }
        }
    }
    for line in &bad {
        println!("FAIL  {line}");
    }
    tell_github("commands that are not known", &bad);
    println!("{} commands, {} problems", drills.len(), bad.len());
    Ok(bad.is_empty())
}

/// Runs every example of the lessons with the Go, Docker or cluster of this machine, in a folder that goes away again.
fn lessons(exam: &str) -> Outcome {
    let root = std::env::temp_dir().join(format!("kubatlas-lessons-{}", std::process::id()));
    let mut all = Lesson::built_in();
    all.retain(|l| l.exam == exam);
    // Each lesson has a folder of its own, so several can be tried side by side.
    std::fs::create_dir_all(&root)?;
    let one = |lesson: &Lesson| -> std::io::Result<Vec<String>> {
        let began = Instant::now();
        let mut bad = Vec::new();
        for (at, part) in lesson.pieces().enumerate() {
            let Some(wanted) = &part.prints else { continue };
            // The home of the lessons lies in the folder that goes away.
            let script = lesson
                .script(at)
                .replace("~/", &format!("{}/", root.display()));
            // Whoever tries it with Docker sees the complaints too.
            let script = match exam {
                "go" => script,
                // Without a terminal curl would draw how far it is.
                "docker" => {
                    format!("exec 2>&1\ncurl() {{ command curl -sS \"$@\"; }}\n{script}")
                }
                // As in the terminal of the lab, with the tools that stand there.
                _ => format!(
                    "exec 2>&1\n[ -f /etc/profile.d/kubatlas.sh ] && . /etc/profile.d/kubatlas.sh\n{script}"
                ),
            };
            // An example that waits for something for ever must not hold up all the others.
            let mut bash = if cfg!(target_os = "linux") {
                let mut limited = std::process::Command::new("timeout");
                limited.args(["--kill-after=5", "120", "bash"]);
                limited
            } else {
                std::process::Command::new("bash")
            };
            let start = Instant::now();
            // Into files: what an example leaves in the background would keep a pipe open for ever.
            let [said, why] = ["out", "err"].map(|n| root.join(format!("{}.{n}", lesson.id)));
            bash.args(["-c", &script])
                .stdin(std::process::Stdio::null())
                .stdout(std::fs::File::create(&said)?)
                .stderr(std::fs::File::create(&why)?)
                .status()?;
            let took = start.elapsed().as_secs();
            if took >= 20 {
                println!("slow  {} {}: {took} s", lesson.id, at + 1);
            }
            let [said, why] = [std::fs::read(said)?, std::fs::read(why)?];
            let said = String::from_utf8_lossy(&said);
            if !fits(&timeless(wanted), &timeless(&said)) {
                let why = String::from_utf8_lossy(&why);
                bad.push(format!("{} {}: {said}{why}", lesson.id, at + 1));
            }
        }
        let how = if bad.is_empty() { "ok   " } else { "bad  " };
        println!("{how} {} ({} s)", lesson.id, began.elapsed().as_secs());
        Ok(bad)
    };
    let bad = std::thread::scope(|scope| {
        // What Docker lists would show the containers of the other lessons too.
        let side = if exam == "docker" { 1 } else { 4 };
        let part = all.len().div_ceil(side).max(1);
        let workers: Vec<_> = all
            .chunks(part)
            .map(|some| scope.spawn(|| some.iter().map(one).collect::<std::io::Result<Vec<_>>>()))
            .collect();
        let mut bad = Vec::new();
        for worker in workers {
            let found = worker.join().map_err(|_| "a worker fell over")??;
            bad.extend(found.into_iter().flatten());
        }
        Ok::<_, Box<dyn std::error::Error>>(bad)
    })?;
    let count = all.iter().flat_map(Lesson::pieces);
    let count = count.filter(|p| p.prints.is_some()).count();
    std::fs::remove_dir_all(&root).ok();
    for line in &bad {
        println!("FAIL  {line}");
    }
    tell_github("examples that print something else", &bad);
    println!("{count} examples, {} problems", bad.len());
    Ok(bad.is_empty())
}

/// Without the colours that some programs put even into a file.
fn plain(said: &str) -> String {
    let mut parts = said.split("\u{1b}[");
    let mut kept = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let end = part.find(|c: char| c.is_ascii_alphabetic());
        kept.push_str(end.map_or("", |e| &part[e + 1..]));
    }
    kept
}

/// What was printed, without the seconds it took, without the IDs of Docker and without the number
/// a second program in a container happens to get.
fn timeless(said: &str) -> String {
    let said = plain(said);
    let said: String = said
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            let second = words.next().and_then(|w| w.parse::<u32>().ok()) > Some(1);
            let rest = line
                .trim_start()
                .trim_start_matches(|c: char| c.is_ascii_digit());
            let line = if second && words.next() == Some("root") {
                rest
            } else {
                line
            };
            format!("{line}\n")
        })
        .collect();
    let words = said.trim().split_inclusive(char::is_whitespace);
    let time = |w: &str| {
        let w = w.trim().trim_matches(['(', ')']).strip_suffix('s');
        w.is_some_and(|n| n.contains('.') && n.parse::<f64>().is_ok())
    };
    let id = |w: &str| {
        let w = w.trim();
        (w.len() == 12 || w.len() > 16) && w.bytes().all(|b| b.is_ascii_hexdigit())
    };
    // The end of the line stays, or two lines would become one.
    let end = |w: &str| if w.ends_with('\n') { "\n" } else { "" }.to_owned();
    let kept = words.map(|w| {
        if time(w) || id(w) {
            end(w)
        } else {
            w.to_owned()
        }
    });
    kept.collect::<String>().trim().to_owned()
}

/// Whether this was printed. `…` stands for anything in its line, and for any number of lines where
/// it stands alone. How wide the gaps are does not matter.
fn fits(wanted: &str, said: &str) -> bool {
    fn lines(all: &str) -> Vec<String> {
        let one = |l: &str| l.split_whitespace().collect::<Vec<_>>().join(" ");
        // `ssh` says this only when nobody sits at a terminal, as here.
        let ours = |l: &String| !l.is_empty() && !l.starts_with("Pseudo-terminal will not be");
        all.lines().map(one).filter(ours).collect()
    }
    fn line(wanted: &str, said: &str) -> bool {
        let parts: Vec<&str> = wanted.split('…').map(str::trim).collect();
        let [first, middle @ .., last] = &parts[..] else {
            return wanted == said;
        };
        let Some(rest) = said.strip_prefix(first) else {
            return false;
        };
        let mut rest = rest;
        for part in middle {
            let Some(at) = rest.find(part) else {
                return false;
            };
            rest = &rest[at + part.len()..];
        }
        rest.ends_with(last)
    }
    let (wanted, said) = (lines(wanted), lines(said));
    let (mut w, mut s) = (0, 0);
    // Where to go on when the lines after the last `…` turn out to be others.
    let mut again = None;
    while s < said.len() {
        match wanted.get(w) {
            Some(l) if l == "…" => {
                w += 1;
                again = Some((w, s));
            }
            Some(l) if line(l, &said[s]) => {
                w += 1;
                s += 1;
            }
            _ => {
                let Some((after, from)) = again else {
                    return false;
                };
                w = after;
                s = from + 1;
                again = Some((after, s));
            }
        }
    }
    wanted[w..].iter().all(|l| l == "…")
}

/// Prepares a whole practice exam in one cluster, as the window does, and looks at it before
/// anything is done: every task has to come up, and nothing may count as solved. Then it solves
/// all of them side by side.
fn exam<H: Host>(lab: &Lab<H>, id: &str, seed: &Seed) -> Outcome {
    let (library, curriculum) = (library()?, Curriculum::official());
    let exam = curriculum.exam(id).ok_or("which exam?")?;
    let measure = if seed.0.starts_with("harder") {
        Measure::Harder
    } else {
        Measure::Usual
    };
    let tasks = kubatlas_exam::sit(&library, exam, seed, measure);
    let mut bad = Vec::new();
    lab.reset()?;
    let mut ready = Vec::new();
    for task in &tasks {
        let start = Instant::now();
        match lab.add(&task.setup, &task.cleanup) {
            Ok(()) => {
                println!("ready {} ({:.0} s)", task.id, start.elapsed().as_secs_f32());
                ready.push((task, grade_before(lab, task)?));
            }
            Err(e) => bad.push(format!("{}: setup: {e}", task.id)),
        }
    }
    for (task, before) in &ready {
        let now = grade(lab, task, Duration::ZERO)?;
        if now.beyond(before) {
            bad.push(format!("{}: is given points for nothing", task.id));
        }
    }
    for (task, before) in &ready {
        match solve(lab, task) {
            Ok(after) if after.beyond(before) => println!("ok    {}", task.id),
            Ok(_) => bad.push(format!("{}: solved, but not beyond the start", task.id)),
            Err(e) => bad.push(format!("{}: {e}", task.id)),
        }
    }
    for line in &bad {
        println!("FAIL  {line}");
    }
    tell_github(&format!("exam {id} {}", seed.0), &bad);
    println!("{} tasks, {} problems", tasks.len(), bad.len());
    Ok(bad.is_empty())
}

/// An annotation can be read without signing in, a log cannot.
fn tell_github(title: &str, bad: &[String]) {
    if std::env::var_os("GITHUB_ACTIONS").is_some() && !bad.is_empty() {
        // GitHub cuts a long message off, so the names of all of them come first.
        let names: Vec<_> = bad.iter().filter_map(|b| b.split(':').next()).collect();
        let text = format!("{}\n\n{}", names.join(", "), bad.join("\n"));
        let text = text.replace('%', "%25").replace('\n', "%0A");
        println!("::warning title={title}::{text}");
    }
}

fn lint() -> Outcome {
    let (library, curriculum) = (library()?, Curriculum::official());
    let problems = library.problems(&curriculum);
    for p in &problems {
        println!("{p}");
    }
    println!("{} tasks, {} problems", library.tasks.len(), problems.len());
    let open = library.uncovered(&curriculum);
    println!(
        "\nNo finished task yet for {} lines of the curriculum:",
        open.len()
    );
    for topic in open {
        println!("  {topic}");
    }
    Ok(problems.is_empty())
}

fn find(id: Option<&String>, seed: Option<&String>) -> Result<Task, Box<dyn std::error::Error>> {
    let id = id.ok_or("which task? See `list`")?;
    let library = library()?;
    let task = library.get(id).ok_or_else(|| format!("no task {id}"))?;
    let seed = Seed(seed.cloned().unwrap_or_else(|| "practice".into()));
    Ok(task.with(&seed.draw(&task.id, &task.params)))
}

fn on<H: Host>(host: H, args: &[String]) -> Outcome {
    let lab = Lab::new(host).with(Supply::found());
    let (one, two) = (args.get(1), args.get(2));
    match args[0].as_str() {
        "up" => {
            if lab.supply().is_some() {
                println!("From the files that came with the program.");
            }
            let start = Instant::now();
            lab.up(&mut |step| {
                println!(
                    "{:>4.0} s  {}",
                    start.elapsed().as_secs_f32(),
                    match step {
                        Step::Machine => "The machine…",
                        Step::Kubernetes => "Kubernetes…",
                        Step::Settling => "Waiting until everything runs…",
                        Step::Ready => "Ready.",
                    }
                );
            })?;
        }
        "start" => {
            let task = find(one, two)?;
            prepare(&lab, &task)?;
            println!("{}\n\n{}", task.title, task.question);
        }
        "check" => {
            let report = grade(&lab, &find(one, two)?, Duration::from_secs(20))?;
            print_report(&report);
            return Ok(report.passed());
        }
        "fetch" => {
            let start = Instant::now();
            lab.fetch(&[Extra::Docker, Extra::Go, Extra::Tofu])?;
            println!(
                "Docker and Go are there after {} s.",
                start.elapsed().as_secs()
            );
        }
        "care" => {
            let all = match args.get(1).map(|now| now.parse()) {
                Some(now) => lab.care_at(now?)?,
                None => lab.care()?,
            };
            for (part, how) in &all {
                println!("{part:?}: {how:?}");
            }
            return Ok(all
                .iter()
                .all(|(_, how)| *how != kubatlas_lab::Condition::Bad));
        }
        "keep" => lab.keep()?,
        "back" => lab.back()?,
        "look" => {
            for place in lab.look()?.places {
                println!("{}", place.name);
                for door in &place.doors {
                    println!("  {} {} {:?}", door.kind, door.name, door.ways);
                }
                for service in &place.services {
                    let leads = service.leads.iter().map(|i| place.groups[*i].name.as_str());
                    let leads: Vec<_> = leads.collect();
                    println!(
                        "  Service {} -> {leads:?} {:?}",
                        service.name, service.fault
                    );
                }
                for g in &place.groups {
                    println!("  {} {} {}/{}", g.kind, g.name, g.ready(), g.want);
                }
            }
        }
        "shell" => {
            let shell = lab.shell();
            let status = std::process::Command::new(shell.program)
                .args(shell.args)
                .status()?;
            return Ok(status.success());
        }
        "exam" => {
            let seed = Seed(two.cloned().unwrap_or_else(|| "practice".into()));
            return exam(&lab, one.map_or("", String::as_str), &seed);
        }
        "drills" => return drills(&lab, one.map_or("kubernetes", String::as_str)),
        "verify" => return verify(&lab, one.map_or("", String::as_str)),
        "down" => lab.host().stop()?,
        "remove" if one.is_some_and(|a| a == "--yes") => lab.delete()?,
        "remove" => return Err("this deletes the lab with everything on it; add --yes".into()),
        _ => {
            print!("{HELP}");
            return Ok(false);
        }
    }
    Ok(true)
}

fn main_with(mut args: Vec<String>) -> Outcome {
    let here = args
        .iter()
        .position(|a| a == "--here")
        .map(|i| args.remove(i));
    let docker = args.iter().position(|a| a == "--docker");
    let docker = docker.map(|i| args.remove(i));
    let Some(command) = args.first() else {
        print!("{HELP}");
        return Ok(true);
    };
    match command.as_str() {
        "help" | "--help" | "-h" => print!("{HELP}"),
        "lessons" => return lessons(args.get(1).map_or("go", String::as_str)),
        "list" => {
            for t in &library()?.tasks {
                if args.get(1).is_none_or(|exam| t.exams().any(|e| e == exam)) {
                    println!("{:<58} {:>3} min  {}", t.id, t.minutes, t.title);
                }
            }
        }
        "show" => {
            let task = find(args.get(1), args.get(2))?;
            println!("{}\n\n{}", task.title, task.question);
        }
        "solution" => {
            let task = find(args.get(1), args.get(2))?;
            println!("{}\n\n{}", task.solution, task.explanation);
        }
        "lint" => return lint(),
        "installer" => {
            let file = Supply::fetch_installer().ok_or("the installer cannot be had")?;
            println!("{}", file.display());
        }
        "state" => println!("{:?}", Multipass::default().state()?),
        _ if here.is_some() => return on(Local, &args),
        _ if docker.is_some() => return on(Container::default(), &args),
        _ => return on(Multipass::default(), &args),
    }
    Ok(true)
}

fn main() -> ExitCode {
    match main_with(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_stand_for_what_differs_every_time() {
        let table = "CONTAINER ID   IMAGE     NAMES\n4c8a1f0e92b7   box   Up 2 seconds   clock\n";
        let fine = |wanted: &str| fits(&timeless(wanted), &timeless(table));
        assert!(fine(
            "CONTAINER ID   IMAGE   …\nffffffffffff   box …  clock"
        ));
        assert!(fine("…\nffffffffffff   box   …"));
        assert!(fine("CONTAINER…\n…"));
        assert!(!fine("CONTAINER…"));
        assert!(!fine("…\nffffffffffff   box …  watch"));
        assert!(fits("…\nend", "end") && !fits("a…b", "a"));
        let ssh = "Pseudo-terminal will not be allocated because stdin is not a terminal.\nport 22";
        assert!(fits("port 22", ssh));
    }
}
