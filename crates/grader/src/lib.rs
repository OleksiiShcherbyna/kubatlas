//! Checks a solution against the live cluster.
//!
//! Every check becomes a small script; all of them go to the machine together, so a task is
//! checked in one round trip. What comes back is judged here, on the side of the program.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod script;

use std::time::{Duration, Instant};

use kubatlas_content::{Check, Rule, Task};
use kubatlas_lab::{Host, Lab, Result};

pub use script::quote;

/// How one check ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// What was looked at.
    pub name: String,
    /// What it is worth.
    pub points: u32,
    /// How it ended.
    pub verdict: Verdict,
}

/// The end of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// As it should be.
    Passed,
    /// Not as it should be.
    Failed {
        /// What it should be.
        wanted: String,
        /// What it is.
        found: String,
        /// What that means and where to look.
        why: String,
    },
    /// It could not be found out: the cluster did not answer. This is no fault of the learner,
    /// and it is never counted as right either.
    Unknown(String),
}

/// How a task ended.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// In the order of the task.
    pub outcomes: Vec<Outcome>,
}

impl Report {
    /// Points earned.
    #[must_use]
    pub fn earned(&self) -> u32 {
        self.outcomes
            .iter()
            .filter(|o| o.verdict == Verdict::Passed)
            .map(|o| o.points)
            .sum()
    }

    /// Points there are.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.outcomes.iter().map(|o| o.points).sum()
    }

    /// Everything is as it should be.
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.outcomes.is_empty() && self.earned() == self.total()
    }

    /// The cluster did not answer for some of it.
    #[must_use]
    pub fn unsure(&self) -> bool {
        self.outcomes
            .iter()
            .any(|o| matches!(o.verdict, Verdict::Unknown(_)))
    }
}

/// Checks a task. What is not right yet is looked at again until `patience` runs out: a pod needs
/// a moment to start, and that must not cost points.
///
/// # Errors
/// The machine does not answer.
pub fn grade<H: Host>(lab: &Lab<H>, task: &Task, patience: Duration) -> Result<Report> {
    let start = Instant::now();
    let mut report = look(lab, &task.checks)?;
    while !report.passed() && start.elapsed() < patience {
        std::thread::sleep(Duration::from_secs(2));
        // All of them, not only the failed ones: what was right may not be any more.
        report = look(lab, &task.checks)?;
    }
    Ok(report)
}

fn look<H: Host>(lab: &Lab<H>, checks: &[Check]) -> Result<Report> {
    let out = lab.exec(&script::join(checks), Duration::from_secs(120))?;
    let answers = script::split(&out.stdout, checks.len());
    let outcomes = checks
        .iter()
        .zip(answers)
        .map(|(check, answer)| Outcome {
            name: check.name.clone(),
            points: check.points,
            verdict: answer
                .map_or_else(|| Verdict::Unknown(out.last_words()), |a| judge(check, &a)),
        })
        .collect();
    Ok(Report { outcomes })
}

/// What one script said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub code: i32,
    pub out: String,
    pub err: String,
}

/// The cluster itself is out of reach, which says nothing about the solution.
fn out_of_reach(err: &str) -> bool {
    [
        "connection refused",
        "Unable to connect to the server",
        "i/o timeout",
        "TLS handshake timeout",
        "ServiceUnavailable",
        "etcdserver:",
    ]
    .iter()
    .any(|w| err.contains(w))
}

fn judge(check: &Check, answer: &Answer) -> Verdict {
    let kubectl = !matches!(check.rule, Rule::File { .. } | Rule::Script { .. });
    if kubectl && answer.code != 0 && out_of_reach(&answer.err) {
        return Verdict::Unknown(answer.err.clone());
    }
    let missing = answer.err.contains("NotFound") || answer.err.contains("not found");
    let failed = |wanted: String, found: String| Verdict::Failed {
        wanted,
        found,
        why: check.why.clone(),
    };
    let said = || {
        if answer.out.is_empty() {
            answer.err.clone()
        } else {
            answer.out.clone()
        }
    };
    let pass_if = |good: bool, wanted: String, found: String| {
        if good {
            Verdict::Passed
        } else {
            failed(wanted, found)
        }
    };
    match &check.rule {
        Rule::Exists {
            resource, absent, ..
        } => match (absent, answer.code == 0) {
            (false, there) => pass_if(there, resource.clone(), answer.err.clone()),
            // Only a clear "not found" counts: any other error proves nothing.
            (true, false) if missing => Verdict::Passed,
            (true, false) => Verdict::Unknown(answer.err.clone()),
            (true, true) => failed(format!("no {resource}"), answer.out.clone()),
        },
        Rule::Field { expect, .. } | Rule::File { expect, .. } => {
            if answer.code == 0 {
                pass_if(
                    expect.fits(&answer.out),
                    expect.wanted(),
                    format!("{:?}", answer.out),
                )
            } else {
                failed(expect.wanted(), answer.err.clone())
            }
        }
        Rule::Script { expect, .. } => pass_if(expect.fits(&answer.out), expect.wanted(), said()),
        Rule::Ready { replicas, .. } => {
            let wanted = if replicas.is_empty() {
                "all replicas ready".to_owned()
            } else {
                format!("{replicas} ready")
            };
            pass_if(
                answer.code == 0 && ready(&answer.out, replicas),
                wanted,
                said(),
            )
        }
        Rule::Access { allowed, .. } => match answer.out.lines().last().unwrap_or_default() {
            word @ ("yes" | "no") => pass_if(
                (word == "yes") == *allowed,
                if *allowed { "allowed" } else { "forbidden" }.into(),
                if word == "yes" {
                    "allowed"
                } else {
                    "forbidden"
                }
                .into(),
            ),
            _ => Verdict::Unknown(answer.err.clone()),
        },
        Rule::Http { contains, .. } => pass_if(
            answer.code == 0 && answer.out.contains(contains.as_str()),
            if contains.is_empty() {
                "an answer".into()
            } else {
                format!("an answer with {contains:?}")
            },
            said(),
        ),
        Rule::Traffic { allowed, .. } => match answer.out.as_str() {
            word @ ("open" | "closed") => pass_if(
                (word == "open") == *allowed,
                if *allowed {
                    "gets through"
                } else {
                    "is blocked"
                }
                .into(),
                if word == "open" {
                    "gets through"
                } else {
                    "is blocked"
                }
                .into(),
            ),
            // The pod it should go out from is not there or does not run.
            _ => failed("a pod to try from".into(), said()),
        },
    }
}

/// `generation observed wanted updated ready`, numbers that are missing are zero.
fn ready(line: &str, exactly: &str) -> bool {
    let n: Vec<u64> = line
        .split(',')
        .map(|w| w.trim().parse().unwrap_or(0))
        .collect();
    let [generation, observed, wanted, updated, ready] = n[..] else {
        return false;
    };
    observed >= generation
        && wanted > 0
        && updated == wanted
        && ready == wanted
        && (exactly.is_empty() || exactly == wanted.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kubatlas_content::Matcher;

    fn check(rule: Rule) -> Check {
        Check {
            name: "n".into(),
            points: 1,
            why: "because".into(),
            rule,
        }
    }

    fn answer(code: i32, out: &str, err: &str) -> Answer {
        Answer {
            code,
            out: out.into(),
            err: err.into(),
        }
    }

    fn passed(rule: &Rule, a: Answer) -> bool {
        judge(&check(rule.clone()), &a) == Verdict::Passed
    }

    #[test]
    fn a_dead_cluster_proves_nothing() {
        let gone = Rule::Exists {
            resource: "pod/x".into(),
            namespace: String::new(),
            absent: true,
        };
        assert!(passed(
            &gone,
            answer(1, "", "Error from server (NotFound): pods")
        ));
        for err in [
            "The connection to the server was refused: connection refused",
            "odd",
        ] {
            assert!(matches!(
                judge(&check(gone.clone()), &answer(1, "", err)),
                Verdict::Unknown(_)
            ));
        }
        assert!(!passed(&gone, answer(0, "pod/x", "")));
    }

    #[test]
    fn ready_means_the_current_version_runs() {
        assert!(ready("2,2,3,3,3", ""));
        assert!(ready("2,2,3,3,3", "3"));
        assert!(!ready("2,2,3,3,3", "4"));
        assert!(!ready("2,1,3,3,3", ""), "the change is not seen yet");
        assert!(!ready("2,2,3,1,3", ""), "old pods are still counted");
        assert!(!ready("1,1,0,,", ""), "scaled to nothing");
        assert!(!ready("", ""));
    }

    #[test]
    fn access_and_traffic_are_checked_both_ways() {
        for allowed in [true, false] {
            let access = Rule::Access {
                who: "u".into(),
                verb: "get".into(),
                resource: "pods".into(),
                namespace: String::new(),
                allowed,
            };
            assert_eq!(passed(&access, answer(0, "yes", "")), allowed);
            assert_eq!(passed(&access, answer(1, "no", "")), !allowed);
            assert_eq!(passed(&access, answer(1, "Warning: x\nno", "")), !allowed);
            let traffic = Rule::Traffic {
                from: "p".into(),
                namespace: "n".into(),
                host: "h".into(),
                port: "80".into(),
                allowed,
            };
            assert_eq!(passed(&traffic, answer(0, "open", "")), allowed);
            assert_eq!(passed(&traffic, answer(0, "closed", "")), !allowed);
            assert!(!passed(&traffic, answer(1, "", "pods \"p\" not found")));
        }
    }

    #[test]
    fn a_failure_says_what_was_found() {
        let rule = Rule::Field {
            resource: "svc/x".into(),
            namespace: String::new(),
            path: "{.p}".into(),
            expect: Matcher {
                equals: Some("80".into()),
                ..Matcher::default()
            },
        };
        assert_eq!(
            judge(&check(rule), &answer(0, "8080", "")),
            Verdict::Failed {
                wanted: "\"80\"".into(),
                found: "\"8080\"".into(),
                why: "because".into()
            }
        );
    }
}
