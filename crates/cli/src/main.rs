//! Kubatlas from the command line: practise without a window, and check the tasks themselves.

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use kubatlas_content::{Curriculum, Drill, Kind, Library, Need, Seed, Task};
use kubatlas_grader::{Report, Verdict, grade, grade_before};
use kubatlas_lab::{Extra, Host, Lab, Local, Multipass, Step, Supply};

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
  drills                      see that kubectl knows every answer of the short commands
  installer                   fetch the installer of Multipass and say where it lies
  state                       whether Multipass answers, and whether there is a lab
  exam EXAM [SEED]            prepare and solve a whole practice exam in one cluster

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
    let before = grade(lab, task, Duration::ZERO).map_err(text)?;
    if before.passed() {
        return Err("passes before anything is done".into());
    }
    solve(lab, task).map(|_| ())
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
        if task.solution.is_empty() {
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

/// Asks the real `kubectl` for the help of every answer: a flag it does not know is an error even
/// then, and nothing is changed.
fn drills<H: Host>(lab: &Lab<H>) -> Outcome {
    let drills = Drill::built_in();
    let mut bad = Vec::new();
    for drill in &drills {
        for answer in &drill.answers {
            // What follows a lone `--` is meant for the program in the container.
            let asked = match answer.split_once(" -- ") {
                Some((own, _)) => format!("{own} --help"),
                None => format!("{answer} --help"),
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
    tell_github("commands that kubectl does not know", &bad);
    println!("{} commands, {} problems", drills.len(), bad.len());
    Ok(bad.is_empty())
}

/// Prepares a whole practice exam in one cluster, as the window does, and looks at it before
/// anything is done: every task has to come up, and nothing may count as solved. Then it solves
/// all of them side by side.
fn exam<H: Host>(lab: &Lab<H>, id: &str, seed: &Seed) -> Outcome {
    let (library, curriculum) = (library()?, Curriculum::official());
    let exam = curriculum.exam(id).ok_or("which exam?")?;
    let tasks = kubatlas_exam::sit(&library, exam, seed);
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
        let text = bad.join("\n").replace('%', "%25").replace('\n', "%0A");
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
        "drills" => return drills(&lab),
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
    let Some(command) = args.first() else {
        print!("{HELP}");
        return Ok(true);
    };
    match command.as_str() {
        "help" | "--help" | "-h" => print!("{HELP}"),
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
