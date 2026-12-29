//! Checks a solution against the live cluster.
//!
//! Every check becomes a small script; all of them go to the machine together, so a task is
//! checked in one round trip. What comes back is judged here, on the side of the program.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod script;

use std::time::{Duration, Instant};

use kubatlas_content::{Check, Matcher, Rule, Task};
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

/// What a check wanted or found. The window puts it into the language of the learner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// Something of the cluster itself: a value, a name, an error.
    Raw(String),
    /// A value that fits this.
    Like(Matcher),
    /// That this is not there.
    Without(String),
    /// Ready replicas: this many, or all of them when empty.
    Ready(String),
    /// Whether someone may do something.
    Allowed(bool),
    /// Whether a connection gets through.
    Through(bool),
    /// An answer, with this in it.
    Answer(String),
    /// A pod from which the connection can be tried.
    Origin,
}

impl std::fmt::Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Raw(text) => f.write_str(text),
            Self::Like(matcher) => f.write_str(&matcher.wanted()),
            Self::Without(what) => write!(f, "no {what}"),
            Self::Ready(count) if count.is_empty() => f.write_str("all replicas ready"),
            Self::Ready(count) => write!(f, "{count} ready"),
            Self::Allowed(true) => f.write_str("allowed"),
            Self::Allowed(false) => f.write_str("forbidden"),
            Self::Through(true) => f.write_str("gets through"),
            Self::Through(false) => f.write_str("is blocked"),
            Self::Answer(part) if part.is_empty() => f.write_str("an answer"),
            Self::Answer(part) => write!(f, "an answer with {part:?}"),
            Self::Origin => f.write_str("a pod to try from"),
        }
    }
}

/// The end of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// As it should be.
    Passed,
    /// Not as it should be.
    Failed {
        /// What it should be.
        wanted: Said,
        /// What it is.
        found: Said,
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

    /// Both together: right is what is right in one of them.
    #[must_use]
    pub fn or(mut self, other: Self) -> Self {
        for (ours, theirs) in self.outcomes.iter_mut().zip(other.outcomes) {
            if ours.verdict != Verdict::Passed {
                *ours = theirs;
            }
        }
        self
    }

    /// Everything is as it should be.
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.outcomes.is_empty() && self.earned() == self.total()
    }

    /// Something is right now that was not right in `before`, the report of the untouched
    /// cluster. Without that nothing was done, and what was right from the start earns nothing.
    #[must_use]
    pub fn beyond(&self, before: &Self) -> bool {
        self.outcomes.iter().enumerate().any(|(i, now)| {
            now.verdict == Verdict::Passed
                && before
                    .outcomes
                    .get(i)
                    .is_none_or(|b| b.verdict != Verdict::Passed)
        })
    }

    /// The cluster did not answer for some of it.
    #[must_use]
    pub fn unsure(&self) -> bool {
        self.outcomes
            .iter()
            .any(|o| matches!(o.verdict, Verdict::Unknown(_)))
    }
}

/// How a task stands before anything is done. A cluster needs a moment until everything in it
/// answers, so it is looked at twice, and whatever was right once was right from the start.
///
/// # Errors
/// The cluster cannot be reached.
pub fn grade_before<H: Host>(lab: &Lab<H>, task: &Task) -> Result<Report> {
    let first = grade(lab, task, Duration::ZERO)?;
    if first.passed() {
        return Ok(first);
    }
    std::thread::sleep(Duration::from_secs(3));
    Ok(first.or(grade(lab, task, Duration::ZERO)?))
}

/// Checks a task. What is not right yet is looked at again until `patience` runs out: a pod needs
/// a moment to start, and that must not cost points.
///
/// # Errors
/// The machine does not answer.
pub fn grade<H: Host>(lab: &Lab<H>, task: &Task, patience: Duration) -> Result<Report> {
    grade_telling(lab, task, patience, &mut |_| ())
}

/// The same, and tells what it has found so far every time it is going to look again.
///
/// # Errors
/// The machine does not answer.
pub fn grade_telling<H: Host>(
    lab: &Lab<H>,
    task: &Task,
    patience: Duration,
    tell: &mut dyn FnMut(&Report),
) -> Result<Report> {
    let start = Instant::now();
    let mut report = look(lab, &task.checks)?;
    while !report.passed() && start.elapsed() < patience {
        tell(&report);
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
        "The connection to the server",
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
    let failed = |wanted: Said, found: Said| Verdict::Failed {
        wanted,
        found,
        why: check.why.clone(),
    };
    let said = || {
        Said::Raw(if answer.out.is_empty() {
            answer.err.clone()
        } else {
            answer.out.clone()
        })
    };
    let error = || Said::Raw(answer.err.clone());
    let pass_if = |good: bool, wanted: Said, found: Said| {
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
            (false, there) => pass_if(there, Said::Raw(resource.clone()), error()),
            // Only a clear "not found" counts: any other error proves nothing.
            (true, false) if missing => Verdict::Passed,
            (true, false) => Verdict::Unknown(answer.err.clone()),
            (true, true) => failed(Said::Without(resource.clone()), said()),
        },
        Rule::Field { expect, .. } | Rule::File { expect, .. } => {
            let wanted = Said::Like(expect.clone());
            if answer.code == 0 {
                let found = Said::Raw(format!("{:?}", answer.out));
                pass_if(expect.fits(&answer.out), wanted, found)
            } else {
                failed(wanted, error())
            }
        }
        Rule::Script { expect, .. } => {
            pass_if(expect.fits(&answer.out), Said::Like(expect.clone()), said())
        }
        Rule::Ready { replicas, .. } => pass_if(
            answer.code == 0 && ready(&answer.out, replicas),
            Said::Ready(replicas.clone()),
            said(),
        ),
        Rule::Access { allowed, .. } => match answer.out.lines().last().unwrap_or_default() {
            word @ ("yes" | "no") => {
                let may = word == "yes";
                pass_if(may == *allowed, Said::Allowed(*allowed), Said::Allowed(may))
            }
            _ => Verdict::Unknown(answer.err.clone()),
        },
        Rule::Http { contains, .. } => pass_if(
            answer.code == 0 && answer.out.contains(contains.as_str()),
            Said::Answer(contains.clone()),
            said(),
        ),
        Rule::Traffic { allowed, .. } => match answer.out.as_str() {
            word @ ("open" | "closed") => {
                let open = word == "open";
                pass_if(
                    open == *allowed,
                    Said::Through(*allowed),
                    Said::Through(open),
                )
            }
            // The pod it should go out from is not there or does not run.
            _ => failed(Said::Origin, said()),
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
    fn what_was_right_once_was_right_from_the_start() {
        let report = |all: [bool; 2]| Report {
            outcomes: all
                .map(|right| Outcome {
                    name: "x".into(),
                    points: 1,
                    verdict: if right {
                        Verdict::Passed
                    } else {
                        Verdict::Unknown("x".into())
                    },
                })
                .into(),
        };
        let before = report([false, true]).or(report([true, false]));
        assert!(!report([true, true]).beyond(&before));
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
    fn what_was_right_from_the_start_is_no_work() {
        let bad = || Verdict::Failed {
            wanted: Said::Origin,
            found: Said::Raw("x".into()),
            why: String::new(),
        };
        let report = |verdicts: Vec<Verdict>| Report {
            outcomes: verdicts
                .into_iter()
                .map(|verdict| Outcome {
                    name: "n".into(),
                    points: 1,
                    verdict,
                })
                .collect(),
        };
        let before = report(vec![Verdict::Passed, bad()]);
        assert!(!before.beyond(&before));
        assert!(!report(vec![bad(), bad()]).beyond(&before));
        assert!(report(vec![bad(), Verdict::Passed]).beyond(&before));
    }

    #[test]
    fn a_failure_says_what_was_found() {
        let expect = Matcher {
            equals: Some("80".into()),
            ..Matcher::default()
        };
        assert_eq!(Said::Like(expect.clone()).to_string(), "\"80\"");
        let rule = Rule::Field {
            resource: "svc/x".into(),
            namespace: String::new(),
            path: "{.p}".into(),
            expect: expect.clone(),
        };
        assert_eq!(
            judge(&check(rule), &answer(0, "8080", "")),
            Verdict::Failed {
                wanted: Said::Like(expect),
                found: Said::Raw("\"8080\"".into()),
                why: "because".into()
            }
        );
    }
}
