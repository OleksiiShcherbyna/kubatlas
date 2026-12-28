//! Kubatlas from the command line: practise without a window, and check the tasks themselves.

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use kubatlas_content::{Curriculum, Kind, Library, Seed, Status, Task, import};
use kubatlas_grader::{Report, Verdict, grade};
use kubatlas_lab::{Host, Lab, Local, Multipass, Step, Supply};

const HELP: &str = "\
Kubatlas: practice for the Kubernetes exams

  list [EXAM]                 the tasks
  show TASK [SEED]            what is asked
  up                          make the lab, or start it
  start TASK [SEED]           prepare a task in the lab
  shell                       open a terminal in the lab
  check TASK [SEED]           check the solution
  solution TASK [SEED]        show how it is solved
  down                        switch the lab off
  remove --yes                delete the lab

For those who write tasks:
  lint                        what is wrong with the tasks, what is not covered
  verify [PREFIX]             solve every task and see that the checks agree
  import kube-forge|kubekosh DIR

  --here                      the lab is this machine, which is thrown away afterwards
";

type Outcome = Result<bool, Box<dyn std::error::Error>>;

fn library() -> Result<Library, kubatlas_content::Error> {
    // Those who write tasks see their changes without building the program again.
    match std::env::var_os("KUBATLAS_CONTENT") {
        Some(dir) => {
            let dir = Path::new(&dir);
            Library::read(&[&dir.join("tasks"), &dir.join("imported")])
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
fn verify_one<H: Host>(lab: &Lab<H>, task: &Task) -> Result<(), String> {
    let text = |e: kubatlas_lab::Error| e.to_string();
    lab.prepare(&task.setup)
        .map_err(|e| format!("setup: {e}"))?;
    let before = grade(lab, task, Duration::ZERO).map_err(text)?;
    if before.passed() {
        return Err("passes before anything is done".into());
    }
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
    if !task.cleanup.is_empty() {
        lab.exec(&task.cleanup, Duration::from_secs(60))
            .map_err(text)?;
    }
    Ok(())
}

fn verify<H: Host>(lab: &Lab<H>, prefix: &str) -> Outcome {
    let library = library()?;
    let (mut good, mut bad, mut skipped) = (0, Vec::new(), 0);
    let mut ready_failed = false;
    for task in library.tasks.iter().filter(|t| t.id.starts_with(prefix)) {
        if task.kind() == Kind::Question {
            continue;
        }
        if task.solution.is_empty() || !task.needs.is_empty() {
            skipped += 1;
            continue;
        }
        let start = Instant::now();
        let drawn = task.with(&Seed("verify".into()).draw(&task.id, &task.params));
        match verify_one(lab, &drawn) {
            Ok(()) => {
                good += 1;
                println!("ok    {} ({:.0} s)", task.id, start.elapsed().as_secs_f32());
            }
            Err(why) => {
                let why = why.replace('\n', " ");
                println!("FAIL  {}: {why}", task.id);
                ready_failed |= task.status == Status::Ready;
                let short: String = why.chars().take(400).collect();
                bad.push(format!("{}: {short}", task.id));
            }
        }
    }
    if std::env::var_os("GITHUB_ACTIONS").is_some() && !bad.is_empty() {
        // An annotation can be read without signing in, a log cannot.
        println!("::warning title={prefix} do not work::{}", bad.join("%0A"));
    }
    println!(
        "\n{good} work, {} do not, {skipped} cannot be tried yet",
        bad.len()
    );
    // An imported task that does not work waits to be rewritten; a finished one must work.
    Ok(!ready_failed)
}

fn lint() -> Outcome {
    let (library, curriculum) = (library()?, Curriculum::official());
    let problems = library.problems(&curriculum);
    for p in &problems {
        println!("{p}");
    }
    let ready = library
        .tasks
        .iter()
        .filter(|t| t.status == Status::Ready)
        .count();
    println!(
        "{} tasks, {ready} finished, {} problems",
        library.tasks.len(),
        problems.len()
    );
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
            lab.up(&mut |step| {
                println!(
                    "{}",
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
            lab.prepare(&task.setup)?;
            println!("{}\n\n{}", task.title, task.question);
        }
        "check" => {
            let report = grade(&lab, &find(one, two)?, Duration::from_secs(20))?;
            print_report(&report);
            return Ok(report.passed());
        }
        "shell" => {
            let shell = lab.shell();
            let status = std::process::Command::new(shell.program)
                .args(shell.args)
                .status()?;
            return Ok(status.success());
        }
        "verify" => return verify(&lab, one.map_or("", String::as_str)),
        "down" => lab.host().stop()?,
        "remove" if one.is_some_and(|a| a == "--yes") => lab.host().remove()?,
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
    let Some(command) = args.first() else {
        print!("{HELP}");
        return Ok(true);
    };
    match command.as_str() {
        "help" | "--help" | "-h" => print!("{HELP}"),
        "list" => {
            for t in &library()?.tasks {
                if args.get(1).is_none_or(|exam| t.exams().any(|e| e == exam)) {
                    let mark = if t.status == Status::Ready { ' ' } else { '·' };
                    println!("{mark} {:<58} {:>3} min  {}", t.id, t.minutes, t.title);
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
        "import" => {
            let from = Path::new(args.get(2).ok_or("from which folder?")?);
            let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/imported");
            let (dir, take): (_, fn(&Path, &Path) -> _) = match args.get(1).map(String::as_str) {
                Some("kube-forge") => ("kube-forge", import::kube_forge),
                Some("kubekosh") => ("kubekosh", import::kubekosh),
                _ => return Err("from kube-forge or kubekosh?".into()),
            };
            let out = out.join(dir);
            std::fs::create_dir_all(&out)?;
            println!("{} tasks", take(from, &out)?);
        }
        _ if here.is_some() => return on(Local, &args),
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
