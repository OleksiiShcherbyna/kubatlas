//! What the browser keeps between two visits: what was done, and where one stopped. It stays on
//! the computer of the visitor and goes nowhere.
//!
//! One thing on a line, so that an older or a broken note is read as far as it makes sense.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use kubatlas_content::Language;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Kept {
    pub language: Option<Language>,
    pub dark: Option<bool>,
    /// The lesson that was open last.
    pub last: String,
    /// Done to the end, at least once.
    pub done: BTreeSet<String>,
    /// The step at which a lesson was left.
    pub steps: BTreeMap<String, usize>,
}

impl Kept {
    pub fn read(note: &str) -> Self {
        let mut kept = Self::default();
        for line in note.lines() {
            let mut words = line.split(' ');
            match (words.next(), words.next(), words.next()) {
                (Some("language"), Some(code), None) => {
                    kept.language = Language::ALL.into_iter().find(|l| l.code() == code);
                }
                (Some("dark"), Some(dark), None) => kept.dark = dark.parse().ok(),
                (Some("last"), Some(id), None) => id.clone_into(&mut kept.last),
                (Some("done"), Some(id), None) => {
                    kept.done.insert(id.to_owned());
                }
                (Some("step"), Some(id), Some(step)) => {
                    if let Ok(step) = step.parse() {
                        kept.steps.insert(id.to_owned(), step);
                    }
                }
                _ => {}
            }
        }
        kept
    }

    pub fn written(&self) -> String {
        let mut note = String::new();
        if let Some(language) = self.language {
            let _ = writeln!(note, "language {}", language.code());
        }
        if let Some(dark) = self.dark {
            let _ = writeln!(note, "dark {dark}");
        }
        if !self.last.is_empty() {
            let _ = writeln!(note, "last {}", self.last);
        }
        for id in &self.done {
            let _ = writeln!(note, "done {id}");
        }
        for (id, step) in &self.steps {
            let _ = writeln!(note, "step {id} {step}");
        }
        note
    }
}
