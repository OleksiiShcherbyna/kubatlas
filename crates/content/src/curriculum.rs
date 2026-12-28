//! The official domains, weights and competencies of each exam.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Language;

/// All exams.
#[derive(Debug, Clone, Deserialize)]
pub struct Curriculum {
    /// In the order they are shown.
    #[serde(rename = "exam")]
    pub exams: Vec<Exam>,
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

/// One exam.
#[derive(Debug, Clone, Deserialize)]
pub struct Exam {
    /// `cka`.
    pub id: String,
    /// `CKA`.
    pub short: String,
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
    /// The version the exam runs, where it has one.
    #[serde(default)]
    pub kubernetes: Option<String>,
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

impl Curriculum {
    /// The curriculum that comes with the program.
    #[must_use]
    pub fn official() -> Self {
        // Read by a test on every build, so this cannot fail for a user.
        crate::library::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/curriculum")))
            .unwrap_or(Self { exams: Vec::new() })
    }

    /// The exam with this id.
    #[must_use]
    pub fn exam(&self, id: &str) -> Option<&Exam> {
        self.exams.iter().find(|e| e.id == id)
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
        assert_eq!(all.exams.len(), 5);
        for exam in &all.exams {
            let sum: u32 = exam.domains.iter().map(|d| d.weight).sum();
            assert_eq!(sum, 100, "{}", exam.id);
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
}
