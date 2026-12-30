//! One task: what is asked, how the cluster is prepared, how it is solved and checked.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Param, Seed, Values, fill};

/// A task or a question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// The same as the name of its file.
    pub id: String,
    /// A few words.
    pub title: String,
    /// Paths in the curriculum: `cka/storage/…`. The first is the main one.
    pub topics: Vec<String>,
    /// How hard it is.
    pub level: Level,
    /// The time it should take at the exam.
    pub minutes: u32,
    /// What the lab needs beyond a plain cluster. It is fetched when the task is started, so such a
    /// task does not come up in an exam.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
    /// It changes the node for everyone on it, so nothing else can stand beside it in an exam.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alone: bool,
    /// It needs a kernel of its own, so it cannot be done where the lab is a container.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub machine: bool,
    /// How the exam begins the question: what there is and what to do, without the story. The items
    /// of the question follow it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub context: String,
    /// What is asked, in Markdown.
    pub question: String,
    /// Prepares the cluster (bash).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub setup: String,
    /// Undoes what a reset of the cluster does not: changes to nodes and files.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cleanup: String,
    /// Solves it (bash). It is run by `verify`, so it is known to work.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub solution: String,
    /// What somebody does who takes the proposal as it is (bash). `verify` runs it: the checks must
    /// not pass after it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bait: String,
    /// Why it is solved that way, in Markdown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub explanation: String,
    /// From a nudge to nearly the answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
    /// Answers to choose from. Empty for a task.
    #[serde(default, rename = "choice", skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// Values that change with every attempt.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, Param>,
    /// What has to be true at the end.
    #[serde(default, rename = "check", skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
    /// Pages allowed at the exam.
    #[serde(default, rename = "doc", skip_serializing_if = "Vec::is_empty")]
    pub docs: Vec<Doc>,
    /// Whose work it is based on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// The same words in other languages, by language code.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub translation: BTreeMap<String, Translation>,
}

/// Something that is not in every lab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Need {
    /// Docker with Compose.
    Docker,
    /// The Go toolchain.
    Go,
    /// Istio, a service mesh.
    Istio,
    /// Kyverno, policies for what comes into the cluster.
    Kyverno,
    /// cert-manager, certificates that renew themselves.
    #[serde(rename = "cert-manager")]
    CertManager,
    /// Falco, watches what programs do.
    Falco,
    /// Prometheus, collects measurements.
    Prometheus,
    /// Grafana, shows them.
    Grafana,
    /// Cilium, the network of the cluster.
    Cilium,
    /// Argo CD, brings into the cluster what stands in git.
    Argo,
    /// Kueue, lines up work that has to wait for its turn.
    Kueue,
    /// OpenTofu, makes what is described in files.
    Tofu,
}

/// How hard a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// One step.
    Easy,
    /// As at the exam.
    Medium,
    /// Several things to find out first.
    Hard,
}

/// A task is worked on in the terminal, a question is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Work in the terminal.
    Task,
    /// Multiple choice.
    Question,
}

/// One answer of a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// The answer.
    pub text: String,
    /// It is a right one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub correct: bool,
}

/// A page of the documentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Doc {
    /// What it is about.
    pub label: String,
    /// Where it is.
    pub url: String,
}

/// Whose work a task is based on: the licences ask to say so, and it is right to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// `kube-forge`.
    pub project: String,
    /// Where it is.
    pub url: String,
    /// Which task of that project.
    pub id: String,
    /// `Apache-2.0`.
    pub license: String,
    /// What was changed.
    pub changes: String,
}

/// The words of a task in another language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Translation {
    /// A few words.
    pub title: String,
    /// How the exam begins the question.
    #[serde(default)]
    pub context: String,
    /// What is asked.
    pub question: String,
    /// Why it is solved that way.
    #[serde(default)]
    pub explanation: String,
    /// The answers to choose from, in the order of the original.
    #[serde(default)]
    pub choices: Vec<String>,
    /// In the order of the original.
    #[serde(default)]
    pub hints: Vec<String>,
    /// The name of each check and why it matters, in the order of the original.
    #[serde(default)]
    pub checks: Vec<(String, String)>,
    /// What the notes in the solution say, in the order of the original.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// The part of a question from its first list on.
#[must_use]
pub fn items(question: &str) -> Option<&str> {
    let mut at = 0;
    for line in question.split_inclusive('\n') {
        if line.starts_with("1. ") || line.starts_with("- ") {
            return Some(&question[at..]);
        }
        at += line.len();
    }
    None
}

/// Whether a line of a solution is a note in words. A command that is only shown stands further
/// in: `#   kubectl …`.
#[must_use]
pub fn is_note(line: &str) -> bool {
    line.strip_prefix("# ").is_some_and(|l| !l.starts_with(' '))
}

/// The language a task is shown in. The exam itself is held in English.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// As at the exam.
    #[serde(rename = "en")]
    English,
    /// Russian.
    #[serde(rename = "ru")]
    Russian,
    /// Ukrainian.
    #[serde(rename = "uk")]
    Ukrainian,
}

impl Language {
    /// In the order they are offered.
    pub const ALL: [Self; 3] = [Self::English, Self::Ukrainian, Self::Russian];

    /// `ru`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
            Self::Ukrainian => "uk",
        }
    }
}

/// One thing that has to be true at the end.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    /// What is looked at, in words the learner sees.
    pub name: String,
    /// What it is worth.
    pub points: u32,
    /// Shown when it fails: what it means and where to look.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// How it is looked at.
    #[serde(flatten)]
    pub rule: Rule,
}

/// How a check looks at the cluster.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Rule {
    /// The object is there (or, with `absent`, is not).
    Exists {
        /// `deployment/web`.
        resource: String,
        /// Its namespace.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        namespace: String,
        /// It must not be there.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        absent: bool,
    },
    /// A field of an object has a value.
    Field {
        /// `deployment/web`.
        resource: String,
        /// Its namespace.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        namespace: String,
        /// A JSONPath as `kubectl` takes it: `{.spec.replicas}`.
        path: String,
        /// What the value must be.
        #[serde(flatten)]
        expect: Matcher,
    },
    /// All replicas run the current version and are ready.
    Ready {
        /// `deployment/web`.
        resource: String,
        /// Its namespace.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        namespace: String,
        /// Exactly this many.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        replicas: String,
    },
    /// Someone may (or may not) do something.
    Access {
        /// `system:serviceaccount:shop:deployer`.
        who: String,
        /// `list`.
        verb: String,
        /// `pods`.
        resource: String,
        /// Where; empty for the whole cluster.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        namespace: String,
        /// Whether it should be allowed.
        allowed: bool,
    },
    /// A service answers over HTTP.
    Http {
        /// The service.
        service: String,
        /// Its namespace.
        namespace: String,
        /// The port of the service.
        port: String,
        /// The path asked for.
        #[serde(default = "root", skip_serializing_if = "is_root")]
        path: String,
        /// What the answer must contain.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        contains: String,
    },
    /// One pod can (or cannot) reach another place: a network policy at work.
    Traffic {
        /// The pod it goes out from; it needs `nc` or `wget`, which busybox has.
        from: String,
        /// The namespace of that pod.
        namespace: String,
        /// Host name or address.
        host: String,
        /// Port.
        port: String,
        /// Whether it should get through.
        allowed: bool,
    },
    /// Something in a file on the node.
    File {
        /// Where the file is.
        path: String,
        /// What it must be like.
        #[serde(flatten)]
        expect: Matcher,
    },
    /// Anything else: what a script prints.
    Script {
        /// Bash, run as root on the control plane node.
        run: String,
        /// What it must print.
        #[serde(flatten)]
        expect: Matcher,
    },
}

fn root() -> String {
    "/".into()
}

fn is_root(path: &String) -> bool {
    path == "/"
}

/// What a value must be. Everything given has to hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Matcher {
    /// Exactly this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equals: Option<String>,
    /// Anything but this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not: Option<String>,
    /// All of these somewhere in it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contains: Vec<String>,
    /// None of these in it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lacks: Vec<String>,
}

impl Matcher {
    /// Nothing is asked for: such a check would always pass.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.equals.is_none()
            && self.not.is_none()
            && self.contains.is_empty()
            && self.lacks.is_empty()
    }

    /// Whether `value` fits.
    #[must_use]
    pub fn fits(&self, value: &str) -> bool {
        self.equals.as_ref().is_none_or(|w| value == w)
            && self.not.as_ref().is_none_or(|w| value != w)
            && self.contains.iter().all(|w| value.contains(w.as_str()))
            && !self.lacks.iter().any(|w| value.contains(w.as_str()))
    }

    /// In words: `"3"`, `not "x"`, `… "a" …`.
    #[must_use]
    pub fn wanted(&self) -> String {
        let mut parts = Vec::new();
        parts.extend(self.equals.iter().map(|w| format!("{w:?}")));
        parts.extend(self.not.iter().map(|w| format!("not {w:?}")));
        parts.extend(self.contains.iter().map(|w| format!("contains {w:?}")));
        parts.extend(self.lacks.iter().map(|w| format!("without {w:?}")));
        parts.join(", ")
    }

    fn fill(&mut self, values: &Values) {
        for text in self
            .equals
            .iter_mut()
            .chain(&mut self.not)
            .chain(&mut self.contains)
            .chain(&mut self.lacks)
        {
            *text = fill(text, values);
        }
    }
}

impl Task {
    /// Task or question.
    #[must_use]
    pub fn kind(&self) -> Kind {
        if self.choices.is_empty() {
            Kind::Task
        } else {
            Kind::Question
        }
    }

    /// What it is worth.
    #[must_use]
    pub fn points(&self) -> u32 {
        match self.kind() {
            Kind::Task => self.checks.iter().map(|c| c.points).sum(),
            Kind::Question => 1,
        }
    }

    /// The exams it prepares for.
    pub fn exams(&self) -> impl Iterator<Item = &str> {
        self.topics.iter().filter_map(|t| t.split('/').next())
    }

    /// The task with the values of one attempt in place.
    #[must_use]
    pub fn with(&self, values: &Values) -> Self {
        let mut task = self.clone();
        for text in [
            &mut task.title,
            &mut task.context,
            &mut task.question,
            &mut task.setup,
            &mut task.cleanup,
            &mut task.solution,
            &mut task.bait,
            &mut task.explanation,
        ]
        .into_iter()
        .chain(&mut task.hints)
        {
            *text = fill(text, values);
        }
        for t in task.translation.values_mut() {
            for text in [
                &mut t.title,
                &mut t.context,
                &mut t.question,
                &mut t.explanation,
            ]
            .into_iter()
            .chain(&mut t.hints)
            .chain(&mut t.notes)
            .chain(t.checks.iter_mut().flat_map(|(name, why)| [name, why]))
            {
                *text = fill(text, values);
            }
        }
        for check in &mut task.checks {
            check.name = fill(&check.name, values);
            check.why = fill(&check.why, values);
            check.rule.fill(values);
        }
        task
    }

    /// The task as one attempt shows it: the values are drawn and the answers are mixed, for a
    /// place in a list must not give an answer away.
    #[must_use]
    pub fn drawn(&self, seed: &Seed) -> Self {
        let mut task = self.with(&seed.draw(&self.id, &self.params));
        let mut order: Vec<usize> = (0..task.choices.len()).collect();
        order.sort_by_key(|i| seed.number(&format!("{}\0answer {i}", self.id)));
        task.choices = order.iter().map(|&i| task.choices[i].clone()).collect();
        for t in task.translation.values_mut() {
            t.choices = order
                .iter()
                .filter_map(|&i| t.choices.get(i).cloned())
                .collect();
        }
        task
    }

    /// The task as the exam words it: short and dry, in all languages.
    #[must_use]
    pub fn examined(mut self) -> Self {
        let words = self.translation.values_mut();
        let ours = words.map(|t| (&t.context, &mut t.question));
        for (context, question) in ours.chain([(&self.context, &mut self.question)]) {
            if let Some(items) = items(question).filter(|_| !context.is_empty()) {
                *question = format!("{}\n\n{items}", context.trim());
            }
        }
        self
    }

    /// The solution with its notes in this language.
    #[must_use]
    pub fn solution_in(&self, language: Language) -> String {
        let ours = self.translation.get(language.code());
        let mut notes = ours.into_iter().flat_map(|t| &t.notes);
        let line = |line: &str| match is_note(line).then(|| notes.next()).flatten() {
            Some(note) => format!("# {note}"),
            None => line.to_owned(),
        };
        self.solution
            .lines()
            .map(line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The words of the task in a language, or in English where it is missing.
    #[must_use]
    pub fn words(&self, language: Language) -> Translation {
        self.translation
            .get(language.code())
            .cloned()
            .unwrap_or_else(|| Translation {
                title: self.title.clone(),
                context: self.context.clone(),
                question: self.question.clone(),
                explanation: self.explanation.clone(),
                choices: self.choices.iter().map(|c| c.text.clone()).collect(),
                hints: self.hints.clone(),
                checks: self
                    .checks
                    .iter()
                    .map(|c| (c.name.clone(), c.why.clone()))
                    .collect(),
                notes: Vec::new(),
            })
    }
}

impl Rule {
    fn fill(&mut self, values: &Values) {
        let texts: Vec<&mut String> = match self {
            Self::Exists {
                resource,
                namespace,
                ..
            } => vec![resource, namespace],
            Self::Field {
                resource,
                namespace,
                path,
                expect,
            } => {
                expect.fill(values);
                vec![resource, namespace, path]
            }
            Self::Ready {
                resource,
                namespace,
                replicas,
            } => vec![resource, namespace, replicas],
            Self::Access {
                who,
                verb,
                resource,
                namespace,
                ..
            } => vec![who, verb, resource, namespace],
            Self::Http {
                service,
                namespace,
                port,
                path,
                contains,
            } => vec![service, namespace, port, path, contains],
            Self::Traffic {
                from,
                namespace,
                host,
                port,
                ..
            } => vec![from, namespace, host, port],
            Self::File { path, expect } => {
                expect.fill(values);
                vec![path]
            }
            Self::Script { run, expect } => {
                expect.fill(values);
                vec![run]
            }
        };
        for text in texts {
            *text = fill(text, values);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exam_leaves_the_story_out() {
        let task: Task = toml::from_str(
            r#"
id = "x"
title = "X"
topics = []
level = "easy"
minutes = 1
context = "The Service `{{app}}` does not answer."
question = "Once upon a time.\n\n1. Mend it.\n2. Rest."
[params]
app = { choice = ["shop"] }
[translation.uk]
title = "X"
context = "Service `{{app}}` не відповідає."
question = "Колись давно.\n\n1. Полагодьте."
"#,
        )
        .unwrap();
        let task = task.drawn(&Seed("a".into())).examined();
        assert_eq!(
            task.question,
            "The Service `shop` does not answer.\n\n1. Mend it.\n2. Rest."
        );
        assert_eq!(
            task.words(Language::Ukrainian).question,
            "Service `shop` не відповідає.\n\n1. Полагодьте."
        );
    }

    #[test]
    fn answers_change_places_together_with_their_translations() {
        let task: Task = toml::from_str(
            r#"
id = "x"
title = "X"
topics = []
level = "easy"
minutes = 1
question = "?"
choice = [{ text = "a", correct = true }, { text = "b" }, { text = "c" }, { text = "d" }]
[translation.uk]
title = "X"
question = "?"
choices = ["a uk", "b uk", "c uk", "d uk"]
"#,
        )
        .unwrap();
        let mut places = std::collections::BTreeSet::new();
        for n in 0..40 {
            let drawn = task.drawn(&Seed(n.to_string()));
            let words = drawn.words(Language::Ukrainian);
            for (choice, word) in drawn.choices.iter().zip(&words.choices) {
                assert_eq!(&format!("{} uk", choice.text), word);
                assert_eq!(choice.correct, choice.text == "a");
            }
            places.extend(drawn.choices.iter().position(|c| c.correct));
        }
        assert_eq!(places.len(), 4, "the right answer is found in every place");
    }
}
