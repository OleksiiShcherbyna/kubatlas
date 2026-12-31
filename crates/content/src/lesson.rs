//! Lessons: how something is written, before a task asks for it. Every example is a whole program
//! with what it prints.

use serde::Deserialize;

use crate::{Doc, Language, Task};

/// A few pages about one thing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    /// Unique.
    pub id: String,
    /// The exam it belongs to, from the name of its folder.
    pub exam: String,
    /// The topic of the exam under which it stands.
    pub domain: String,
    /// What it prepares for: paths in the curriculum, or single tasks.
    #[serde(rename = "for")]
    pub serves: Vec<String>,
    en: String,
    uk: String,
    ru: String,
    /// Where the makers explain it themselves.
    pub docs: Vec<Doc>,
    /// What is said and shown, in this order.
    #[serde(rename = "part")]
    pub parts: Vec<Part>,
    /// Small things to do at the end. The code and the command are the answer, which is hidden
    /// until somebody asks for it.
    #[serde(rename = "try", default)]
    pub tries: Vec<Part>,
    /// A tree of commits that answers to what is typed.
    pub tree: Option<Tree>,
}

/// A small repository to play with, and what is to be done in it, one thing after another.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    /// The task it stands for, where it belongs to no lesson.
    #[serde(default)]
    pub task: String,
    /// Another name than the task has.
    pub title: Option<Title>,
    /// It is a small Linux and no repository.
    #[serde(default)]
    pub ice: bool,
    /// It is a small Docker.
    #[serde(default)]
    pub dock: bool,
    /// It is a small Kubernetes.
    #[serde(default)]
    pub hive: bool,
    /// It is a breakage of the day: only the complaint is told, and any repair counts.
    #[serde(default)]
    pub alarm: bool,
    /// What it was, told when it is mended.
    pub why: Option<Title>,
    /// What has to answer as it does in the goal, if it is a breakage.
    #[serde(default)]
    pub proof: Vec<String>,
    /// What was done before the lesson begins.
    pub start: Vec<String>,
    #[serde(rename = "step")]
    pub steps: Vec<Step>,
}

/// A name in three languages.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Title {
    en: String,
    uk: String,
    ru: String,
}

impl Title {
    #[must_use]
    pub fn words(&self, language: Language) -> &str {
        said(language, [&self.en, &self.uk, &self.ru])
    }
}

impl Tree {
    /// The breakages of the day, in their order.
    #[must_use]
    pub fn alarms() -> Vec<Self> {
        // Read by a test on every build.
        crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/alarms")))
            .unwrap_or_default()
    }

    /// The tasks that are done on a tree instead of in a terminal.
    #[must_use]
    pub fn of_tasks() -> Vec<Self> {
        // Read by a test on every build.
        crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/trees")))
            .unwrap_or_default()
    }
}

/// One thing to do in a tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    en: String,
    uk: String,
    ru: String,
    /// What others have done in the meantime.
    #[serde(default)]
    pub meanwhile: Vec<String>,
    /// One way to do it.
    pub way: Vec<String>,
}

impl Step {
    /// What is asked for, as Markdown.
    #[must_use]
    pub fn words(&self, language: Language) -> &str {
        said(language, [&self.en, &self.uk, &self.ru])
    }
}

/// Some words, and mostly the code they are about.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    en: String,
    uk: String,
    ru: String,
    /// Where the code belongs.
    #[serde(default = "main")]
    pub file: String,
    /// A whole file.
    #[serde(default)]
    pub code: String,
    /// What is typed in the shell.
    #[serde(default)]
    pub run: String,
    /// Drawn under the words.
    pub picture: Option<crate::Picture>,
    /// What comes out. Nothing: it is not to be tried by a machine.
    pub prints: Option<String>,
}

fn main() -> String {
    "main.go".into()
}

fn said(language: Language, [en, uk, ru]: [&String; 3]) -> &str {
    match language {
        Language::English => en,
        Language::Ukrainian => uk,
        Language::Russian => ru,
    }
}

impl Part {
    /// What is said, as Markdown.
    #[must_use]
    pub fn words(&self, language: Language) -> &str {
        said(language, [&self.en, &self.uk, &self.ru])
    }

    /// What is typed to see it, or nothing if the code alone does nothing yet.
    #[must_use]
    pub fn command(&self) -> &str {
        match self.run.trim() {
            "" if self.prints.is_some() => "go run .",
            run => run,
        }
    }
}

impl Lesson {
    /// Those in the program, in their order.
    #[must_use]
    pub fn built_in() -> Vec<Self> {
        // Read by a test on every build.
        crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/lessons")))
            .unwrap_or_default()
    }

    /// The breakage of a day, as a lesson of the course `daily`.
    #[must_use]
    pub fn of_day(number: usize, mut tree: Tree) -> Self {
        let title = tree.title.take();
        let name = |language| {
            let own = title.as_ref().map_or("", |t| t.words(language));
            format!("№ {number}. {own}")
        };
        let [en, uk, ru] = [Language::English, Language::Ukrainian, Language::Russian].map(name);
        Self {
            id: format!("daily-{number}"),
            exam: "daily".into(),
            domain: String::new(),
            serves: Vec::new(),
            en,
            uk,
            ru,
            docs: Vec::new(),
            parts: Vec::new(),
            tries: Vec::new(),
            tree: Some(tree),
        }
    }

    /// Everything that is said and done, the small things at the end included.
    pub fn pieces(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().chain(&self.tries)
    }

    /// Its name.
    #[must_use]
    pub fn title(&self, language: Language) -> &str {
        said(language, [&self.en, &self.uk, &self.ru])
    }

    /// The lessons of an exam with their places among all, chapter by chapter, as they are read.
    /// Those written for it come before those it shares with another.
    #[must_use]
    pub fn of_exam<'a>(all: &'a [Self], exam: &str) -> Vec<(usize, &'a Self)> {
        let here = all.iter().enumerate();
        let mut here: Vec<_> = here.filter(|(_, l)| l.domain_in(exam).is_some()).collect();
        here.sort_by_key(|(_, l)| l.exam != exam);
        let mut chapters: Vec<Option<&str>> = Vec::new();
        for (_, lesson) in &here {
            let chapter = lesson.domain_in(exam);
            if !chapters.contains(&chapter) {
                chapters.push(chapter);
            }
        }
        here.sort_by_key(|(_, l)| chapters.iter().position(|c| *c == l.domain_in(exam)));
        here
    }

    /// The part of an exam it belongs to. A lesson of the CKA about rights also stands in the CKS,
    /// where it serves a topic; its own course names the part by itself.
    #[must_use]
    pub fn domain_in(&self, exam: &str) -> Option<&str> {
        if self.exam == exam {
            return Some(&self.domain);
        }
        let mut topics = self.serves.iter().map(|s| s.split('/'));
        topics.find_map(|mut topic| {
            let here = topic.next() == Some(exam);
            here.then(|| topic.next()).flatten()
        })
    }

    /// Whether it shows what this task asks for.
    #[must_use]
    pub fn prepares(&self, task: &Task) -> bool {
        let here = |s: &String| *s == task.id || task.topics.contains(s);
        self.serves.iter().any(here)
    }

    /// The commands that write the files of this part and of those before it into a folder of
    /// their own, and run it. The shell stays where it is.
    #[must_use]
    pub fn script(&self, at: usize) -> String {
        let upto: Vec<&Part> = self.pieces().take(at + 1).collect();
        let mut files: Vec<(&str, &str)> = Vec::new();
        for part in upto.iter().copied().filter(|p| !p.code.is_empty()) {
            files.retain(|(file, _)| *file != part.file);
            files.push((&part.file, part.code.trim()));
        }
        let command = upto.last().map_or("", |p| p.command());
        let mut out = format!("(mkdir -p ~/lessons/{0}; cd ~/lessons/{0}\n", self.id);
        if self.exam == "go" {
            out += "[ -f go.mod ] || go mod init example.com/try 2>/dev/null\n";
        }
        for (file, code) in files {
            if let Some((folder, _)) = file.rsplit_once('/') {
                out += &format!("mkdir -p {folder}\n");
            }
            out += &format!("cat > {file} <<'END'\n{code}\nEND\n");
        }
        // On a line of its own: the command may end with the last word of a here-document.
        out + command + "\n)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Curriculum, Library};

    #[test]
    fn lessons_are_whole_and_lead_somewhere() {
        let (all, curriculum) = (Lesson::built_in(), Curriculum::official());
        let library = Library::built_in().unwrap();
        assert!(all.len() >= 24);
        for lesson in &all {
            let id = &lesson.id;
            let exam = curriculum.exam(&lesson.exam).unwrap();
            assert!(exam.domains.iter().any(|d| d.id == lesson.domain), "{id}");
            assert_eq!(all.iter().filter(|l| l.id == *id).count(), 1, "{id}");
            for language in Language::ALL {
                assert!(!lesson.title(language).is_empty(), "{id}");
            }
            let official = [
                "https://docs.docker.com/",
                "https://go.dev/",
                "https://pkg.go.dev/",
                "https://kubernetes.io/docs/",
                "https://git-scm.com/",
                "https://manpages.ubuntu.com/",
                "https://helm.sh/docs/",
                "https://kubectl.docs.kubernetes.io/",
                "https://www.postgresql.org/docs/",
                "https://docs.github.com/en/actions/",
                "https://www.gnu.org/software/bash/manual/",
                "https://opentofu.org/docs/",
                "https://kubernetes.io/releases/",
                "https://gateway-api.sigs.k8s.io/",
                "https://falco.org/docs/",
                "https://www.cncf.io/projects/",
                "https://attack.mitre.org/",
                "https://slsa.dev/",
                "https://kueue.sigs.k8s.io/docs/",
                "https://metallb.io/",
                "https://docs.cilium.io/en/stable/",
                "https://gateway-api-inference-extension.sigs.k8s.io/",
                "https://prometheus.io/docs/",
                "https://opentelemetry.io/docs/",
            ];
            let known = |d: &Doc| official.iter().any(|o| d.url.starts_with(o));
            assert!(
                !lesson.docs.is_empty() && lesson.docs.iter().all(known),
                "{id}"
            );
            let steps = lesson.tree.iter().flat_map(|t| &t.steps);
            for step in steps {
                let words = Language::ALL.map(|l| step.words(l));
                assert!(words.iter().all(|w| !w.contains(['—', '–'])), "{id}");
                let code = words.map(|w| {
                    let mut code: Vec<&str> = w.split('`').skip(1).step_by(2).collect();
                    code.sort_unstable();
                    code
                });
                assert!(code.iter().all(|c| *c == code[0]), "{id}: {code:?}");
                assert!(!step.way.is_empty(), "{id}");
            }
            for part in lesson.pieces() {
                let words = Language::ALL.map(|l| part.words(l));
                assert!(
                    words.iter().all(|w| !w.contains('—') && !w.contains('–')),
                    "{id}"
                );
                // The same code is named in every language.
                let code = words.map(|w| w.matches('`').count());
                assert!(
                    code.iter().all(|n| *n == code[0]),
                    "{id}: {code:?} {}",
                    words[0]
                );
                assert!(part.prints.is_none() || !part.command().is_empty(), "{id}");
            }
            // Whoever is asked to do something can look how it is done.
            let answered = |p: &Part| !p.code.is_empty() || !p.command().is_empty();
            assert!(lesson.tries.iter().all(answered), "{id}");
            for of in &lesson.serves {
                let used = library.tasks.iter().any(|t| lesson.prepares(t));
                assert!(used, "{id}: {of}");
                // A misspelled exam would only hide the lesson there.
                let mut names = of.split('/');
                if let (Some(exam), Some(domain)) = (names.next(), names.next()) {
                    let exam = curriculum.exam(exam).unwrap();
                    assert!(exam.domains.iter().any(|d| d.id == domain), "{id}: {of}");
                }
            }
        }
        // Whoever has to write Go has seen how before.
        let own = |t: &&Task| {
            let of = |exam: &str| t.topics[0].starts_with(exam);
            let practice = t.kind() == crate::Kind::Task;
            of("go/") || ["docker/", "git/", "linux/"].into_iter().any(of) && practice
        };
        for task in library.tasks.iter().filter(own) {
            assert!(all.iter().any(|l| l.prepares(task)), "{}", task.id);
        }
    }

    #[test]
    fn a_script_brings_the_files_of_the_parts_before() {
        let all = Lesson::built_in();
        let tests = all.iter().find(|l| l.id == "go-tests").unwrap();
        let script = tests.script(2);
        assert_eq!(script.matches("cat > grade_test.go").count(), 1);
        assert!(script.contains("cat > grade.go"));
        assert!(script.contains("too few") && script.ends_with("go test -v\n)"));
    }
}
