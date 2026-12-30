//! Everything that can be found out on this computer before a push, in the order of the CI.
//! Nothing here touches a lab: the one on this computer belongs to whoever learns with it.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::Outcome;

const STEPS: [(&str, &[&str]); 5] = [
    ("format", &["fmt", "--all", "--", "--check"]),
    (
        "clippy",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    ),
    ("tests", &["test", "-q", "--workspace", "--locked"]),
    ("tasks", &["run", "-q", "-p", "kubatlas-cli", "--", "lint"]),
    (
        "Go lessons",
        &["run", "-q", "-p", "kubatlas-cli", "--", "lessons", "go"],
    ),
];

/// Runs all of them side by side, and tells which failed.
pub fn all(root: &Path) -> Outcome {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let run = |name: &str, args: &[&str]| -> std::io::Result<bool> {
        let began = Instant::now();
        let out = Command::new(&cargo).args(args).current_dir(root).output()?;
        let took = began.elapsed().as_secs();
        if out.status.success() {
            println!("ok   {name} ({took} s)");
        } else {
            let [said, why] = [&out.stdout, &out.stderr].map(|t| String::from_utf8_lossy(t));
            println!("BAD  {name} ({took} s)\n{said}\n{why}");
        }
        Ok(out.status.success())
    };
    let failed = std::thread::scope(|scope| {
        let run = &run;
        let all = STEPS.map(|(name, args)| (name, scope.spawn(move || run(name, args))));
        let fell = all.into_iter().filter_map(|(name, one)| {
            let fine = matches!(one.join(), Ok(Ok(true)));
            (!fine).then_some(name)
        });
        fell.collect::<Vec<_>>()
    });
    if failed.is_empty() {
        println!("Docker and Kubernetes are proved by the jobs `lab` on GitHub.");
        Ok(())
    } else {
        Err(format!("not ready for a push: {}", failed.join(", ")).into())
    }
}
