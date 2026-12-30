//! The official domains, weights and competencies of each exam.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Language;

/// Everything that can be learned.
#[derive(Debug, Clone, Deserialize)]
pub struct Curriculum {
    /// In the order they are shown.
    #[serde(rename = "subject")]
    pub subjects: Vec<Subject>,
    /// In the order they are shown.
    #[serde(rename = "exam")]
    pub exams: Vec<Exam>,
    /// Lessons to watch, the best of each language first.
    #[serde(default, rename = "video")]
    pub videos: Vec<Video>,
}

/// A lesson, or a list of them, that somebody has put on YouTube for everyone.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Video {
    /// `en`: what is spoken in it.
    pub language: String,
    /// The exams it is good for.
    pub exams: Vec<String>,
    pub title: String,
    /// Whose it is.
    pub by: String,
    pub url: String,
    /// How many there are, when it is a list.
    #[serde(default)]
    pub lessons: u32,
    /// How long it is, when it is a single one.
    #[serde(default)]
    pub minutes: u32,
    /// When it came out. A list that grew over the years: when its last lesson did.
    pub year: u16,
    /// When such a list began.
    #[serde(default)]
    pub since: Option<u16>,
}

/// Something to learn: Kubernetes, or a programming language.
#[derive(Debug, Clone, Deserialize)]
pub struct Subject {
    /// `kubernetes`.
    pub id: String,
    /// The name of it, the same in every language.
    pub name: String,
    /// Where its hands-on tasks are done.
    #[serde(default)]
    pub lab: Place,
    /// What stands above its exams, by language code, where it has several.
    #[serde(default)]
    pub translation: BTreeMap<String, String>,
    /// What it is about, by language code, where it is a course of its own.
    #[serde(default)]
    pub about: BTreeMap<String, String>,
}

/// What the hands-on tasks of a subject need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// Nothing: the subject has only questions.
    #[default]
    Nothing,
    /// The virtual machine with Kubernetes.
    Cluster,
}

/// What an exam consists of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExamKind {
    /// Work in a terminal.
    Tasks,
    /// Multiple choice.
    Questions,
}

/// The same exam without a machine: its tasks are played in the program itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Station {
    /// How long it lasts.
    pub minutes: u32,
    /// How many tasks it draws.
    pub length: usize,
}

/// One exam.
#[derive(Debug, Clone, Deserialize)]
pub struct Exam {
    /// `cka`.
    pub id: String,
    /// The subject it belongs to.
    pub subject: String,
    /// `CKA`.
    pub short: String,
    /// What it is called in other languages, by language code, where that is not a name.
    #[serde(default)]
    pub called: BTreeMap<String, String>,
    /// The full name.
    pub name: String,
    /// Tasks or questions.
    pub kind: ExamKind,
    /// How long it lasts.
    pub minutes: u32,
    /// Percent needed to pass.
    pub passing: u32,
    /// How many tasks a practice exam draws.
    pub length: usize,
    /// Where it can also be done without a machine.
    #[serde(default)]
    pub station: Option<Station>,
    /// A course of our own: nobody holds an exam in it, and the weights are ours.
    #[serde(default)]
    pub own: bool,
    /// The exam whose lessons are read here too.
    #[serde(default)]
    pub lessons: Option<String>,
    /// The year and the month when the material was last checked: `2026-12`.
    pub checked: String,
    /// The version the exam runs, where it has one.
    #[serde(default)]
    pub version: Option<String>,
    /// The documentation that may be read during it.
    #[serde(default)]
    pub docs: Vec<crate::Doc>,
    /// What is good to know before it, as Markdown, by language code.
    #[serde(default)]
    pub tips: BTreeMap<String, String>,
    /// Domains with their weights, which add up to 100.
    #[serde(rename = "domain")]
    pub domains: Vec<Domain>,
}

/// A part of an exam.
#[derive(Debug, Clone, Deserialize)]
pub struct Domain {
    /// Unique within the exam.
    pub id: String,
    /// As in the official curriculum.
    pub name: String,
    /// The name in other languages, by language code.
    #[serde(default)]
    pub translation: BTreeMap<String, String>,
    /// Percent of the score.
    pub weight: u32,
    /// What one has to be able to do.
    pub competencies: Vec<Competency>,
}

/// One line of the official curriculum.
#[derive(Debug, Clone, Deserialize)]
pub struct Competency {
    /// Unique within the domain.
    pub id: String,
    /// As in the official curriculum.
    pub name: String,
}

impl Domain {
    /// The name in a language, or the official one.
    #[must_use]
    pub fn title(&self, language: Language) -> &str {
        self.translation
            .get(language.code())
            .map_or(self.name.as_str(), String::as_str)
    }
}

impl Exam {
    /// What it is called on a button and over a page.
    #[must_use]
    pub fn label(&self, language: Language) -> &str {
        self.called.get(language.code()).unwrap_or(&self.short)
    }
}

impl Curriculum {
    /// The curriculum that comes with the program.
    #[must_use]
    pub fn official() -> Self {
        // Read by a test on every build, so this cannot fail for a user.
        crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/curriculum"))).unwrap_or(
            Self {
                subjects: Vec::new(),
                exams: Vec::new(),
                videos: Vec::new(),
            },
        )
    }

    /// The subject an exam belongs to.
    #[must_use]
    pub fn subject_of(&self, exam: &str) -> Option<&Subject> {
        let exam = self.exam(exam)?;
        self.subjects.iter().find(|s| s.id == exam.subject)
    }

    /// The exams of a subject.
    pub fn exams_of<'a>(&'a self, subject: &'a str) -> impl Iterator<Item = &'a Exam> {
        self.exams.iter().filter(move |e| e.subject == subject)
    }

    /// The exam with this id.
    #[must_use]
    pub fn exam(&self, id: &str) -> Option<&Exam> {
        self.exams.iter().find(|e| e.id == id)
    }

    /// The lessons that are good for an exam and spoken in this language.
    pub fn videos_of<'a>(
        &'a self,
        exam: &'a str,
        language: Language,
    ) -> impl Iterator<Item = &'a Video> {
        let ours = move |v: &&Video| v.exams.iter().any(|e| e == exam);
        let spoken = move |v: &&Video| v.language == language.code();
        self.videos.iter().filter(ours).filter(spoken)
    }

    /// Finds `cka/storage/manage-persistent-volumes`.
    #[must_use]
    pub fn find(&self, topic: &str) -> Option<(&Exam, &Domain, &Competency)> {
        let mut parts = topic.split('/');
        let exam = self.exam(parts.next()?)?;
        let domain = parts.next()?;
        let domain = exam.domains.iter().find(|d| d.id == domain)?;
        let competency = parts.next()?;
        let competency = domain.competencies.iter().find(|c| c.id == competency)?;
        parts.next().is_none().then_some((exam, domain, competency))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_official_weights_add_up() {
        let all = Curriculum::official();
        for subject in &all.subjects {
            assert!(all.exams_of(&subject.id).next().is_some(), "{}", subject.id);
        }
        for exam in &all.exams {
            let sum: u32 = exam.domains.iter().map(|d| d.weight).sum();
            assert_eq!(sum, 100, "{}", exam.id);
            assert!(all.subject_of(&exam.id).is_some(), "{}", exam.id);
            assert_eq!(exam.tips.len(), 3, "{}", exam.id);
            for domain in &exam.domains {
                assert!(!domain.competencies.is_empty(), "{}", domain.id);
                assert_eq!(domain.translation.len(), 2, "{}", domain.id);
                let mut ids: Vec<_> = domain.competencies.iter().map(|c| &c.id).collect();
                ids.sort();
                ids.dedup();
                assert_eq!(ids.len(), domain.competencies.len(), "{}", domain.id);
            }
        }
    }

    #[test]
    fn a_topic_is_found_by_its_path() {
        let all = Curriculum::official();
        let (exam, domain, _) = all
            .find("cka/troubleshooting/troubleshoot-services-and-networking")
            .unwrap();
        assert_eq!((exam.short.as_str(), domain.weight), ("CKA", 30));
        assert!(all.find("cka/troubleshooting").is_none());
        assert!(all.find("cka/troubleshooting/nothing").is_none());
    }

    #[test]
    fn every_exam_has_lessons_to_watch() {
        let all = Curriculum::official();
        for exam in &all.exams {
            let own = |language| all.videos_of(&exam.id, language).count();
            assert!(own(Language::English) > 0, "{}", exam.id);
            assert!(own(Language::Russian) > 0, "{}", exam.id);
        }
        for video in &all.videos {
            assert!(
                Language::ALL.iter().any(|l| l.code() == video.language),
                "{}",
                video.title
            );
            assert!(video.exams.iter().all(|e| all.exam(e).is_some()));
            let place = video.url.strip_prefix("https://www.youtube.com/");
            assert!(place.is_some(), "{}", video.url);
            // One of the two, never both.
            assert!((video.lessons == 0) != (video.minutes == 0));
            assert!(!video.title.contains(['\u{2013}', '\u{2014}']));
        }
    }

    /// A command that is there in one language is there in the others too.
    #[test]
    fn every_exam_has_the_same_tips_in_each_language() {
        for exam in Curriculum::official().exams {
            let code = |language: Language| {
                let words = &exam.tips[language.code()];
                assert!(words.lines().count() >= 5, "{}", exam.id);
                assert!(!words.contains(['\u{2013}', '\u{2014}']), "{}", exam.id);
                let parts = words.split('`').skip(1).step_by(2);
                parts.map(String::from).collect::<Vec<_>>()
            };
            let english = code(Language::English);
            assert_eq!(english, code(Language::Ukrainian));
            assert_eq!(english, code(Language::Russian));
        }
    }
}
