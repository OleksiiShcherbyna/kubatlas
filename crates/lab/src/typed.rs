//! What the learner has typed, to lay their own way beside the solution. The shell writes it down
//! inside the machine, it stays there, and the next task begins with an empty page.

use std::time::Duration;

use crate::{Error, Host, Lab, Result};

/// One file for each user, for with `sudo -i` there are two.
pub(crate) const TYPED: &str = "/opt/kubatlas/typed";

/// More is no way any more but a walk.
const MOST: usize = 60;

/// Commands with which somebody only looks around or tidies the window.
const ASIDE: [&str; 8] = [
    "ls", "ll", "clear", "pwd", "exit", "history", "logout", "reset",
];

/// One line of the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    pub line: String,
    /// When it was entered, in seconds since 1970. The later lines of a longer one have none, and
    /// neither has anything from a machine that was made before the hour was written down.
    pub at: Option<u64>,
    /// So many times in a row.
    pub times: u32,
}

/// Bash writes the hour as a line of its own before the command: `#1767225600`.
fn hour(line: &str) -> Option<u64> {
    let digits = line.strip_prefix('#').filter(|d| d.len() >= 9)?;
    digits.parse().ok()
}

/// The lines that belong to the way: no looking around, nothing twice in a row.
fn way(all: &str) -> Vec<Typed> {
    let mut kept: Vec<Typed> = Vec::new();
    let mut at = None;
    for line in all.lines().map(str::trim_end) {
        if let Some(hour) = hour(line) {
            at = Some(hour);
            continue;
        }
        let at = at.take();
        if line.is_empty() || ASIDE.contains(&line.trim()) {
            continue;
        }
        match kept.last_mut() {
            Some(last) if last.line == line => last.times += 1,
            _ => kept.push(Typed {
                line: line.to_owned(),
                at,
                times: 1,
            }),
        }
    }
    let more = kept.len().saturating_sub(MOST);
    kept.split_off(more)
}

impl<H: Host> Lab<H> {
    /// What was typed in the terminal since the task was prepared, in order.
    ///
    /// # Errors
    /// The machine does not answer.
    pub fn typed(&self) -> Result<Vec<Typed>> {
        let script = format!("cat {TYPED}/* 2>/dev/null || true");
        let out = self.exec(&script, Duration::from_secs(10))?;
        if out.code == 0 {
            Ok(way(&out.stdout))
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_way_is_kept() {
        let all = "ls\nk get pods\nk get pods\nclear\ncat > a.yaml <<E\n  kind: Pod\nE\nexit\n";
        let way = way(all);
        let lines: Vec<_> = way.iter().map(|t| t.line.as_str()).collect();
        assert_eq!(
            lines,
            ["k get pods", "cat > a.yaml <<E", "  kind: Pod", "E"]
        );
        assert_eq!((way[0].times, way[0].at), (2, None));
    }

    #[test]
    fn the_hour_belongs_to_the_command_after_it() {
        let all = "#1767225600\nk get pods\n#1767225660\ncat > a <<E\n# a note\nE\n";
        let way = way(all);
        assert_eq!(way[0].at, Some(1_767_225_600));
        assert_eq!(way[1].at, Some(1_767_225_660));
        assert_eq!((way[2].line.as_str(), way[2].at), ("# a note", None));
    }

    #[test]
    fn of_a_long_walk_the_end_is_kept() {
        let all: Vec<String> = (0..200).map(|i| format!("echo {i}")).collect();
        let way = way(&all.join("\n"));
        assert_eq!((way.len(), way[MOST - 1].line.as_str()), (MOST, "echo 199"));
    }
}
