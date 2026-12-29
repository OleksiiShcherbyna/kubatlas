//! Runs a program with a limit on how long it may take.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::{Error, Result};

/// What a program said and how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Zero is good.
    pub code: i32,
    /// Its standard output.
    pub stdout: String,
    /// Its errors.
    pub stderr: String,
}

impl Output {
    /// The last lines of what went wrong, for a message.
    #[must_use]
    pub fn last_words(&self) -> String {
        let text = if self.stderr.trim().is_empty() {
            &self.stdout
        } else {
            &self.stderr
        };
        let lines: Vec<&str> = text.trim().lines().collect();
        lines[lines.len().saturating_sub(4)..].join("\n")
    }
}

/// What a program says, collected on a thread of its own.
struct Drain {
    bytes: Arc<Mutex<Vec<u8>>>,
    thread: std::thread::JoinHandle<()>,
}

impl Drain {
    fn of(mut from: impl Read + Send + 'static) -> Self {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&bytes);
        let thread = std::thread::spawn(move || {
            let mut part = vec![0; 16 * 1024];
            // What came before an error is still worth showing.
            while let Ok(n @ 1..) = from.read(&mut part) {
                let mut all = into.lock().unwrap_or_else(|e| e.into_inner());
                all.extend_from_slice(&part[..n]);
            }
        });
        Self { bytes, thread }
    }

    /// The program has ended. Something it left running may still hold the pipe, and for that
    /// nobody waits.
    fn text(self) -> String {
        let start = Instant::now();
        while !self.thread.is_finished() && start.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(2));
        }
        let all = self.bytes.lock().unwrap_or_else(|e| e.into_inner());
        String::from_utf8_lossy(&all).into_owned()
    }
}

fn wait(child: &mut Child, timeout: Duration) -> Result<i32> {
    let start = Instant::now();
    let mut pause = Duration::from_millis(2);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status.code().unwrap_or(-1));
        }
        if start.elapsed() >= timeout {
            // It may have ended by itself just now, which is as good.
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::Timeout(timeout));
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(50));
    }
}

/// Runs a program, gives it `input` and waits for its end, but no longer than `timeout`.
///
/// # Errors
/// It cannot be started or does not end in time.
pub fn run(program: &str, args: &[&str], input: &str, timeout: Duration) -> Result<Output> {
    let input = std::io::Cursor::new(input.to_owned());
    run_with(program, args, input, timeout)
}

/// The same with an input that is too large for the memory, such as a file.
pub(crate) fn run_with(
    program: &str,
    args: &[&str],
    mut input: impl Read + Send + 'static,
    timeout: Duration,
) -> Result<Output> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up beside the program.
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().map(Drain::of);
    let stderr = child.stderr.take().map(Drain::of);
    if let Some(mut stdin) = child.stdin.take() {
        // On a thread of its own: a program that writes before it reads would block both.
        std::thread::spawn(move || {
            // A program that does not read to the end closes the pipe; that is its right.
            let _ = std::io::copy(&mut input, &mut stdin);
        });
    }
    let code = wait(&mut child, timeout)?;
    let text = |t: Option<Drain>| t.map(Drain::text).unwrap_or_default();
    Ok(Output {
        code,
        stdout: text(stdout),
        stderr: text(stderr),
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn it_gives_the_input_and_takes_the_output() {
        let out = run(
            "sh",
            &["-c", "cat; echo bad >&2; exit 3"],
            "hello",
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!((out.code, out.stdout.as_str()), (3, "hello"));
        assert_eq!(out.last_words(), "bad");
    }

    #[test]
    fn one_that_hangs_is_ended() {
        let start = Instant::now();
        let out = run("sleep", &["30"], "", Duration::from_millis(100));
        assert!(matches!(out, Err(Error::Timeout(_))));
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn what_a_program_leaves_running_holds_up_nobody() {
        let start = Instant::now();
        let out = run(
            "sh",
            &["-c", "echo done; sleep 30 &"],
            "",
            Duration::from_secs(9),
        )
        .unwrap();
        assert_eq!(out.stdout, "done\n");
        assert!(start.elapsed() < Duration::from_secs(8));
    }

    #[test]
    fn a_long_answer_does_not_block() {
        let out = run(
            "sh",
            &["-c", "head -c 300000 /dev/zero | tr '\\0' x"],
            "",
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(out.stdout.len(), 300_000);
    }
}
