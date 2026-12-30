//! A practice exam: which tasks, how long, what score.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use kubatlas_content::{Exam, ExamKind, Kind, Level, Library, Seed, Task};
use serde::{Deserialize, Serialize};

/// What a setup makes under a name that only one task in a cluster can have.
fn places(setup: &str) -> BTreeSet<String> {
    let made = [
        "create namespace ",
        "create ns ",
        "create clusterrole ",
        "create clusterrolebinding ",
    ];
    let named = made.iter().flat_map(|command| {
        setup.match_indices(command).filter_map(move |(at, _)| {
            let rest = &setup[at + command.len()..];
            rest.split_whitespace().next().map(str::to_owned)
        })
    });
    let folders = setup
        .match_indices("/opt/course/")
        .filter_map(|(at, start)| {
            let rest = &setup[at + start.len()..];
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && !"-_{}".contains(c));
            let name = &rest[..end.unwrap_or(rest.len())];
            (!name.is_empty()).then(|| format!("{start}{name}"))
        });
    // Those that change are drawn so that they differ.
    named.chain(folders).collect()
}

/// The namespaces a setup makes.
#[must_use]
pub fn namespaces(setup: &str) -> Vec<String> {
    let mut all = Vec::new();
    for command in ["create namespace ", "create ns "] {
        for (at, _) in setup.match_indices(command) {
            let rest = &setup[at + command.len()..];
            all.extend(rest.split_whitespace().next().map(str::to_owned));
        }
    }
    all
}

/// Of what a setup makes, only that which is called the same at every attempt.
fn fixed_places(task: &Task) -> BTreeSet<String> {
    let mut all = places(&task.setup);
    all.retain(|p| !p.contains('{'));
    all
}

/// How demanding the tasks of a practice exam are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Measure {
    /// As they come, like on the day itself.
    #[default]
    Usual,
    /// Tasks with several things to find out come first, those of one step last.
    Harder,
}

/// Draws the tasks of a practice exam with their names and numbers, so that no two of them get
/// into each other's way in one cluster.
#[must_use]
pub fn sit(library: &Library, exam: &Exam, seed: &Seed, measure: Measure) -> Vec<Task> {
    beside(draw(library, exam, seed, measure), seed)
}

/// These tasks once more, with other names and numbers: what went wrong in an exam is tried again.
#[must_use]
pub fn sit_again(library: &Library, ids: &[String], seed: &Seed) -> Vec<Task> {
    beside(ids.iter().filter_map(|id| library.get(id)).collect(), seed)
}

/// Gives each its names and numbers, so that they do not get into each other's way.
fn beside(drawn: Vec<&Task>, seed: &Seed) -> Vec<Task> {
    let mut taken: BTreeSet<String> = drawn.iter().flat_map(|t| fixed_places(t)).collect();
    drawn
        .into_iter()
        .map(|task| {
            let fixed = fixed_places(task);
            let draws = (0..50).map(|n| match n {
                0 => task.drawn(seed),
                n => task.drawn(&Seed(format!("{}/{n}", seed.0))),
            });
            let mut last = None;
            for one in draws {
                let new: BTreeSet<String> =
                    places(&one.setup).difference(&fixed).cloned().collect();
                let free = new.is_disjoint(&taken);
                last = Some((one, new));
                if free {
                    break;
                }
            }
            let (one, new) = last.unwrap_or_else(|| (task.clone(), BTreeSet::new()));
            taken.extend(new);
            one.examined()
        })
        .collect()
}

/// Draws the tasks of a practice exam: the same seed gives the same exam, and the domains get as
/// many tasks as their official weights ask for. Fewer come back only when all are used up.
#[must_use]
pub fn draw<'a>(library: &'a Library, exam: &Exam, seed: &Seed, measure: Measure) -> Vec<&'a Task> {
    let turn = |task: &Task| match (measure, task.level) {
        (Measure::Usual, _) | (_, Level::Medium) => seed.number(&task.id),
        // Early, but not always the same ones.
        (_, Level::Hard) => seed.number(&task.id) / 4,
        (_, Level::Easy) => u64::MAX,
    };
    let wanted = match exam.kind {
        ExamKind::Tasks => Kind::Task,
        ExamKind::Questions => Kind::Question,
    };
    let mut pools: Vec<Vec<&Task>> = exam
        .domains
        .iter()
        .map(|domain| {
            let place = format!("{}/{}/", exam.id, domain.id);
            let mut pool: Vec<&Task> = library
                .tasks
                .iter()
                .filter(|t| {
                    t.kind() == wanted
                        && t.needs.is_empty()
                        && !t.own()
                        && !t.alone
                        && t.topics.iter().any(|topic| topic.starts_with(&place))
                })
                .collect();
            pool.sort_by_key(|t| (turn(t), &t.id));
            pool
        })
        .collect();
    let weights: Vec<u32> = exam.domains.iter().map(|d| d.weight).collect();
    let mut wanted: Vec<_> = shares(&weights, exam.length)
        .into_iter()
        .zip(&mut pools)
        .collect();
    // A task can stand under two domains but is asked only once, so the domains with the least to
    // spare choose first.
    wanted.sort_by_key(|(count, pool)| pool.len().saturating_sub(*count));
    let mut drawn: Vec<&Task> = Vec::new();
    let mut take = |pool: &mut Vec<&'a Task>, count: usize| {
        let mut taken = 0;
        for task in std::mem::take(pool) {
            let fixed = fixed_places(task);
            let clash = |d: &&Task| d.id == task.id || !fixed_places(d).is_disjoint(&fixed);
            if drawn.iter().any(clash) {
                continue;
            }
            if taken < count {
                drawn.push(task);
                taken += 1;
            } else {
                pool.push(task);
            }
        }
        taken
    };
    let mut missing = exam.length;
    for (count, pool) in &mut wanted {
        missing -= take(pool, *count);
    }
    // What one domain lacks the others give, so that the exam is as long as the real one.
    for (_, pool) in wanted.iter_mut().rev() {
        missing -= take(pool, missing);
    }
    drawn.sort_by_key(|t| (seed.number(&format!("order/{}", t.id)), &t.id));
    drawn
}

/// Splits `total` by weight without losing any to rounding: the largest remainders get the rest.
fn shares(weights: &[u32], total: usize) -> Vec<usize> {
    let sum: usize = weights.iter().map(|w| *w as usize).sum::<usize>().max(1);
    let mut out: Vec<usize> = weights.iter().map(|w| *w as usize * total / sum).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(weights[i] as usize * total % sum), i));
    let left = total - out.iter().sum::<usize>();
    for &i in order.iter().take(left) {
        out[i] += 1;
    }
    out
}

/// The clock of an exam. It is told the time rather than asking for it, so it can be tested and
/// a computer that slept does not stop it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// Seconds since 1970 when it began.
    pub started: u64,
    /// How long it lasts.
    pub seconds: u64,
}

impl Clock {
    /// What is left.
    #[must_use]
    pub fn left(&self, now: u64) -> Duration {
        Duration::from_secs(
            (self.started + self.seconds)
                .saturating_sub(now)
                .min(self.seconds),
        )
    }

    /// Time is up.
    #[must_use]
    pub fn over(&self, now: u64) -> bool {
        self.left(now).is_zero()
    }
}

/// The minutes that are left when they are to be called out, as at the real exam: at 30, 15 and
/// 5, for some seconds. An exam that is not much longer than that does not begin with it.
#[must_use]
pub fn called_out(clock: &Clock, now: u64) -> Option<u64> {
    let left = clock.left(now).as_secs();
    [30, 15, 5].into_iter().find(|minutes| {
        let at = minutes * 60;
        clock.seconds > at + 60 && left <= at && left + 15 > at
    })
}

/// `1:59:03` or `04:10`.
#[must_use]
pub fn clock_face(left: Duration) -> String {
    let s = left.as_secs();
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Points earned and points there are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Points {
    /// Earned.
    pub earned: u32,
    /// There are.
    pub total: u32,
}

impl Points {
    /// The share, from 0 to 1. Nothing to earn is nothing earned.
    #[must_use]
    pub fn share(self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            f64::from(self.earned) / f64::from(self.total)
        }
    }
}

/// The result of an exam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Score {
    /// Percent, rounded down: 65.9 is not 66.
    pub percent: u32,
    /// Enough to pass.
    pub passed: bool,
    /// Percent for each domain that was asked, by its id.
    pub domains: BTreeMap<String, u32>,
}

/// The part of the exam a task belongs to.
#[must_use]
pub fn domain_of<'a>(exam: &Exam, task: &'a Task) -> Option<&'a str> {
    let ours = |t: &'a String| t.strip_prefix(&exam.id)?.strip_prefix('/');
    task.topics.iter().find_map(|t| ours(t)?.split('/').next())
}

/// Adds up an exam. Every task counts the same whatever its number of checks; a task that was
/// not touched is simply given no points.
#[must_use]
pub fn score(exam: &Exam, results: &[(&Task, Points)]) -> Score {
    let percent = |of: &[f64]| {
        if of.is_empty() {
            0
        } else {
            // The small part makes up for sums like 0.1 + 0.2.
            (of.iter().sum::<f64>() * 100.0 / of.len() as f64 + 1e-9).floor() as u32
        }
    };
    let mut by_domain: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (task, points) in results {
        if let Some(domain) = domain_of(exam, task) {
            by_domain
                .entry(domain.to_owned())
                .or_default()
                .push(points.share());
        }
    }
    let all: Vec<f64> = results.iter().map(|(_, p)| p.share()).collect();
    let percent_all = percent(&all);
    Score {
        percent: percent_all,
        passed: percent_all >= exam.passing,
        domains: by_domain
            .into_iter()
            .map(|(d, shares)| (d, percent(&shares)))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kubatlas_content::Curriculum;

    fn task(id: &str, topic: &str) -> Task {
        toml::from_str(&format!(
            "id = \"{id}\"\ntitle = \"t\"\ntopics = [\"{topic}\"]\nlevel = \"easy\"\nminutes = 1\nquestion = \"q\"\n"
        ))
        .unwrap()
    }

    fn full(exam: &Exam) -> Library {
        let mut tasks = Vec::new();
        for (d, domain) in exam.domains.iter().enumerate() {
            for n in 0..12 {
                let topic = format!("{}/{}/{}", exam.id, domain.id, domain.competencies[0].id);
                tasks.push(task(&format!("t{d}-{n}"), &topic));
            }
        }
        Library { tasks }
    }

    #[test]
    fn nothing_is_lost_to_rounding() {
        assert_eq!(shares(&[25, 15, 20, 10, 30], 17), [4, 3, 3, 2, 5]);
        for total in 0..40 {
            assert_eq!(
                shares(&[25, 15, 20, 10, 30], total).iter().sum::<usize>(),
                total
            );
        }
    }

    #[test]
    fn a_seed_gives_one_exam_without_repeats() {
        let all = Curriculum::official();
        let exam = all.exam("cka").unwrap();
        let library = full(exam);
        let ids = |seed: &str| -> Vec<String> {
            draw(&library, exam, &Seed(seed.into()), Measure::Usual)
                .iter()
                .map(|t| t.id.clone())
                .collect()
        };
        assert_eq!(ids("a"), ids("a"));
        assert_ne!(ids("a"), ids("b"));
        let mut one = ids("a");
        assert_eq!(one.len(), exam.length);
        one.sort();
        one.dedup();
        assert_eq!(one.len(), exam.length);
    }

    #[test]
    fn an_exam_is_whole_as_long_as_there_are_tasks() {
        let library = Library::built_in().unwrap();
        for exam in &Curriculum::official().exams {
            let kind = match exam.kind {
                ExamKind::Tasks => Kind::Task,
                ExamKind::Questions => Kind::Question,
            };
            let there = library
                .of(&exam.id)
                .filter(|t| t.kind() == kind && t.needs.is_empty() && !t.alone)
                .count();
            for seed in 0..20 {
                for measure in [Measure::Usual, Measure::Harder] {
                    let drawn = draw(&library, exam, &Seed(seed.to_string()), measure);
                    assert_eq!(drawn.len(), exam.length.min(there), "{}", exam.id);
                }
            }
        }
    }

    #[test]
    fn a_harder_exam_is_harder_and_still_changes() {
        let library = Library::built_in().unwrap();
        for exam in &Curriculum::official().exams {
            let mut hard = [0, 0];
            let mut seen = BTreeSet::new();
            for seed in 0..30 {
                let seed = Seed(seed.to_string());
                for (i, measure) in [Measure::Usual, Measure::Harder].into_iter().enumerate() {
                    let drawn = draw(&library, exam, &seed, measure);
                    let of = |level| drawn.iter().filter(|t| t.level == level).count();
                    hard[i] += of(Level::Hard);
                    if i == 1 {
                        seen.extend(drawn.iter().map(|t| t.id.clone()));
                    }
                }
            }
            println!("{}: {hard:?}, {} different", exam.id, seen.len());
            // Where nearly all are drawn every time there is nothing to choose.
            let wanted = match exam.kind {
                ExamKind::Tasks => Kind::Task,
                ExamKind::Questions => Kind::Question,
            };
            let all = library.of(&exam.id).filter(|t| t.kind() == wanted);
            let few = all.count() < 2 * exam.length;
            assert!(few || hard[1] > hard[0], "{}", exam.id);
            assert!(seen.len() > exam.length, "{}", exam.id);
        }
    }

    #[test]
    fn no_two_tasks_of_an_exam_want_the_same_place() {
        let library = Library::built_in().unwrap();
        for exam in &Curriculum::official().exams {
            for seed in 0..60 {
                let measure = [Measure::Usual, Measure::Harder][seed % 2];
                let tasks = sit(&library, exam, &Seed(seed.to_string()), measure);
                let mut taken = BTreeMap::new();
                for task in &tasks {
                    assert!(!task.alone);
                    for place in places(&task.setup) {
                        let before = taken.insert(place.clone(), &task.id);
                        assert_eq!(before, None, "{} {seed}: {place} {}", exam.id, task.id);
                    }
                }
            }
        }
    }

    #[test]
    fn the_clock_does_not_go_below_zero_or_back() {
        let c = Clock {
            started: 100,
            seconds: 60,
        };
        assert_eq!(c.left(100).as_secs(), 60);
        assert_eq!(c.left(130).as_secs(), 30);
        assert!(c.over(160) && c.over(1000));
        // The clock of the computer was set back.
        assert_eq!(c.left(10).as_secs(), 60);
        assert_eq!(clock_face(Duration::from_secs(7143)), "1:59:03");
        assert_eq!(clock_face(Duration::from_secs(250)), "04:10");
    }

    #[test]
    fn the_last_half_hour_is_called_out() {
        let c = Clock {
            started: 0,
            seconds: 7200,
        };
        let said = |left: u64| called_out(&c, 7200 - left);
        assert_eq!(said(1801), None);
        assert_eq!(
            (said(1800), said(1786), said(1785)),
            (Some(30), Some(30), None)
        );
        assert_eq!((said(900), said(300), said(0)), (Some(15), Some(5), None));
        let short = Clock {
            started: 0,
            seconds: 1800,
        };
        assert_eq!(called_out(&short, 0), None);
    }

    #[test]
    fn sixty_six_passes_and_a_bit_less_does_not() {
        let all = Curriculum::official();
        let exam = all.exam("cka").unwrap();
        let t = task("a", "cka/storage/x");
        let points = |earned, total| Points { earned, total };
        assert!(score(exam, &[(&t, points(66, 100))]).passed);
        let less = score(exam, &[(&t, points(659, 1000))]);
        assert_eq!((less.percent, less.passed), (65, false));
        let two = score(exam, &[(&t, points(1, 1)), (&t, points(0, 9))]);
        assert_eq!(two.percent, 50);
        assert_eq!(two.domains["storage"], 50);
        assert_eq!(score(exam, &[]).percent, 0);
    }
}
