//! All tasks together, and what is wrong with them.

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Curriculum, Error, Kind, Language, Param, Result, Rule, Task};

/// The tasks, sorted by id.
#[derive(Debug, Clone, Default)]
pub struct Library {
    /// Sorted by id.
    pub tasks: Vec<Task>,
}

/// Something wrong with a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Which task.
    pub task: String,
    /// What.
    pub what: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.task, self.what)
    }
}

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<()> {
    let entries = std::fs::read_dir(dir).map_err(|e| Error::io(dir, e))?;
    for entry in entries {
        let path = entry.map_err(|e| Error::io(dir, e))?.path();
        if path.is_dir() {
            files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
    Ok(())
}

/// Reads what `build.rs` has packed.
pub(crate) fn unpack<T: serde::de::DeserializeOwned>(packed: &[u8]) -> Result<T> {
    let broken = |e: String| Error::format(Path::new("the tasks of the program"), e);
    let json =
        miniz_oxide::inflate::decompress_to_vec(packed).map_err(|e| broken(e.to_string()))?;
    serde_json::from_slice(&json).map_err(|e| broken(e.to_string()))
}

impl Library {
    /// The tasks that are part of the program.
    ///
    /// # Errors
    /// One of them is damaged, which a test makes sure of on every build.
    pub fn built_in() -> Result<Self> {
        let tasks = unpack(include_bytes!(concat!(env!("OUT_DIR"), "/tasks")))?;
        Ok(Self { tasks })
    }

    /// Reads every `*.toml` under these folders.
    ///
    /// # Errors
    /// A folder or file cannot be read, or is not a task.
    pub fn read(dirs: &[&Path]) -> Result<Self> {
        let mut paths = Vec::new();
        for dir in dirs {
            files(dir, &mut paths)?;
        }
        let mut tasks = Vec::with_capacity(paths.len());
        for path in paths {
            let text = std::fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?;
            let task: Task = toml::from_str(&text).map_err(|e| Error::format(&path, e))?;
            if path.file_stem().and_then(|s| s.to_str()) != Some(task.id.as_str()) {
                return Err(Error::format(&path, "the id is not the name of the file"));
            }
            tasks.push(task);
        }
        tasks.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self { tasks })
    }

    /// The task with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Task> {
        self.tasks
            .binary_search_by(|t| t.id.as_str().cmp(id))
            .ok()
            .map(|i| &self.tasks[i])
    }

    /// Without the tasks that need a kernel of their own.
    #[must_use]
    pub fn for_container(&self) -> Self {
        let tasks = self.tasks.iter().filter(|t| !t.machine);
        Self {
            tasks: tasks.cloned().collect(),
        }
    }

    /// Tasks for an exam.
    pub fn of<'a>(&'a self, exam: &'a str) -> impl Iterator<Item = &'a Task> {
        self.tasks
            .iter()
            .filter(move |t| t.exams().any(|e| e == exam))
    }

    /// Lines of the curriculum no finished task covers: `cka/storage/…`.
    #[must_use]
    pub fn uncovered(&self, curriculum: &Curriculum) -> Vec<String> {
        let covered: BTreeSet<&str> = self
            .tasks
            .iter()
            .flat_map(|t| t.topics.iter().map(String::as_str))
            .collect();
        let mut out = Vec::new();
        for exam in &curriculum.exams {
            for domain in &exam.domains {
                for c in &domain.competencies {
                    let topic = format!("{}/{}/{}", exam.id, domain.id, c.id);
                    if !covered.contains(topic.as_str()) {
                        out.push(topic);
                    }
                }
            }
        }
        out
    }

    /// Everything wrong with the tasks. Empty when all is well.
    #[must_use]
    pub fn problems(&self, curriculum: &Curriculum) -> Vec<Problem> {
        let mut out = Vec::new();
        for pair in self.tasks.windows(2) {
            if pair[0].id == pair[1].id {
                out.push(Problem {
                    task: pair[0].id.clone(),
                    what: "there are two with this id".into(),
                });
            }
        }
        for task in &self.tasks {
            for what in faults(task, curriculum) {
                out.push(Problem {
                    task: task.id.clone(),
                    what,
                });
            }
        }
        out
    }
}

/// Without this one cannot work with a task.
pub(crate) fn essential(task: &Task, curriculum: &Curriculum) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |bad: bool, what: String| {
        if bad {
            out.push(what);
        }
    };
    say(
        !task
            .id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        "the id may have only a-z, 0-9 and -".into(),
    );
    say(task.topics.is_empty(), "no topic".into());
    for topic in &task.topics {
        say(
            curriculum.find(topic).is_none(),
            format!("no such topic in the curriculum: {topic}"),
        );
    }
    say(task.minutes == 0, "no time".into());
    say(task.question.trim().is_empty(), "no question".into());
    for (name, param) in &task.params {
        say(
            matches!(param, Param::Choice { choice } if choice.is_empty())
                || matches!(param, Param::Range { min, max } if min > max),
            format!("nothing to draw {name} from"),
        );
    }
    for doc in &task.docs {
        say(
            !doc.url.starts_with("https://"),
            format!("not an https link: {}", doc.url),
        );
    }
    match task.kind() {
        Kind::Question => {
            say(
                !task.choices.iter().any(|c| c.correct),
                "no right answer".into(),
            );
            say(
                task.choices.iter().all(|c| c.correct),
                "every answer is right".into(),
            );
        }
        Kind::Task => say(task.checks.is_empty(), "no checks".into()),
    }
    for check in &task.checks {
        say(check.points == 0, format!("no points for {:?}", check.name));
        let empty = match &check.rule {
            Rule::Field { expect, .. }
            | Rule::File { expect, .. }
            | Rule::Script { expect, .. } => expect.is_empty(),
            _ => false,
        };
        say(empty, format!("{:?} asks for nothing", check.name));
    }
    out
}

fn faults(task: &Task, curriculum: &Curriculum) -> Vec<String> {
    let mut out = essential(task, curriculum);
    let mut say = |bad: bool, what: String| {
        if bad {
            out.push(what);
        }
    };
    // What is only written into a file is not done.
    let done = |script: &str| {
        let mut until: Option<String> = None;
        let mut out = String::new();
        for line in script.lines() {
            if until.as_deref() == Some(line) {
                until = None;
            } else if until.is_none() {
                out.push_str(line);
                out.push('\n');
                let end = line.strip_prefix("cat >").and_then(|l| l.split_once("<<"));
                until = end.map(|(_, end)| end.trim_matches(['\'', '-']).to_owned());
            }
        }
        out
    };
    // Without that setting no Service answers a pod of the same node.
    let closes = [
        "kubectl cordon",
        "kubectl taint",
        "kubectl drain",
        "bridge-nf-call-iptables=0",
        "ip_forward=0",
    ];
    say(
        !task.alone && closes.iter().any(|c| done(&task.setup).contains(c)),
        "it closes the node for the others, so it needs `alone = true`".into(),
    );
    for language in Language::ALL {
        // People write such texts without them, and so do we.
        let words = task.words(language);
        let text = serde_json::to_string(&words).unwrap_or_default();
        say(
            text.contains(['\u{2013}', '\u{2014}']),
            format!("a long dash in {}", language.code()),
        );
    }
    // What needs more than the cluster does not come up in an exam.
    if task.kind() == Kind::Task && task.needs.is_empty() {
        for language in Language::ALL {
            let words = task.words(language);
            say(
                words.context.trim().is_empty() || crate::task::items(&words.question).is_none(),
                format!("no wording for the exam in {}", language.code()),
            );
        }
    }
    say(task.docs.is_empty(), "no link to the documentation".into());
    say(task.explanation.trim().is_empty(), "no explanation".into());
    if task.kind() == Kind::Task {
        say(task.solution.trim().is_empty(), "no solution".into());
        say(
            task.id.starts_with("review-") && task.bait.trim().is_empty(),
            "nothing shows that the proposal fails as it is".into(),
        );
        say(task.hints.len() < 2, "fewer than two hints".into());
        for check in &task.checks {
            say(
                check.why.is_empty(),
                format!("{:?} does not say why it matters", check.name),
            );
        }
        // Text in a file says nothing about whether the cluster works.
        say(
            task.checks
                .iter()
                .all(|c| matches!(c.rule, Rule::File { .. } | Rule::Exists { .. })),
            "nothing checks that the solution works".into(),
        );
    }
    if task.kind() == Kind::Question {
        say(task.choices.len() < 4, "fewer than four answers".into());
        // A right answer that is much longer than the others gives itself away.
        let longest = |right: bool| {
            let answers = task.choices.iter().filter(|c| c.correct == right);
            answers.map(|c| c.text.chars().count()).max().unwrap_or(0)
        };
        say(
            2 * longest(true) > 3 * longest(false).max(12),
            "the right answer is by far the longest".into(),
        );
    }
    for language in Language::ALL {
        let code = language.code();
        if language == Language::English {
            continue;
        }
        let Some(t) = task.translation.get(code) else {
            say(true, format!("not translated: {code}"));
            continue;
        };
        say(
            t.hints.len() != task.hints.len()
                || t.checks.len() != task.checks.len()
                || t.choices.len() != task.choices.len(),
            format!("the hints, checks or answers in {code} are not those of the original"),
        );
        let notes = task.solution.lines().filter(|l| crate::task::is_note(l));
        say(
            t.notes.len() != notes.count(),
            format!("the notes in the solution are not all there in {code}"),
        );
        say(
            t.explanation.trim().is_empty(),
            format!("no explanation in {code}"),
        );
    }
    let drawn = task.with(&crate::Seed("check".into()).draw(&task.id, &task.params));
    if let Ok(text) = toml::to_string(&drawn)
        && let Some(at) = text.find("{{")
    {
        let left: String = text[at..].chars().take(24).collect();
        // Go templates and Jinja use the same braces; ours is one bare word.
        let name = left[2..].split("}}").next().unwrap_or("");
        say(
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric()),
            format!("no value for {{{{{name}}}}}"),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Library {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        Library::read(&[&root.join("tasks")]).unwrap()
    }

    #[test]
    fn the_tasks_that_come_with_the_program_are_in_order() {
        let problems = shipped().problems(&Curriculum::official());
        let text: Vec<String> = problems.iter().map(ToString::to_string).collect();
        assert!(problems.is_empty(), "{}", text.join("\n"));
    }

    #[test]
    fn the_program_carries_all_of_them() {
        assert_eq!(Library::built_in().unwrap().tasks, shipped().tasks);
    }

    #[test]
    fn a_task_survives_being_written_and_read() {
        for task in shipped().tasks {
            let text = toml::to_string(&task).unwrap();
            assert_eq!(toml::from_str::<Task>(&text).unwrap(), task);
        }
    }

    #[test]
    fn a_task_without_a_real_check_is_reported() {
        let task: Task = toml::from_str(
            r#"
id = "x"
title = "X"
topics = ["cka/storage/nothing"]
level = "easy"
minutes = 5
question = "Do {{it}}"
[[check]]
name = "text"
points = 1
kind = "file"
path = "/x"
"#,
        )
        .unwrap();
        let curriculum = Curriculum::official();
        let said = faults(&task, &curriculum).join("\n");
        for part in [
            "no such topic",
            "asks for nothing",
            "no solution",
            "nothing checks that the solution works",
            "no value for {{it}}",
        ] {
            assert!(said.contains(part), "{part} not in {said}");
        }
    }
}
