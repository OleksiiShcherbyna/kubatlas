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

/// The lines that belong to the way: no looking around, nothing twice in a row.
fn way(all: &str) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for line in all.lines().map(str::trim_end) {
        if line.is_empty() || ASIDE.contains(&line.trim()) || kept.last().is_some_and(|l| l == line)
        {
            continue;
        }
        kept.push(line.to_owned());
    }
    let more = kept.len().saturating_sub(MOST);
    kept.split_off(more)
}

impl<H: Host> Lab<H> {
    /// What was typed in the terminal since the task was prepared, in order.
    ///
    /// # Errors
    /// The machine does not answer.
    pub fn typed(&self) -> Result<Vec<String>> {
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
        assert_eq!(way, ["k get pods", "cat > a.yaml <<E", "  kind: Pod", "E"]);
    }

    #[test]
    fn of_a_long_walk_the_end_is_kept() {
        let all: Vec<String> = (0..200).map(|i| format!("echo {i}")).collect();
        let way = way(&all.join("\n"));
        assert_eq!((way.len(), way[MOST - 1].as_str()), (MOST, "echo 199"));
    }
}
