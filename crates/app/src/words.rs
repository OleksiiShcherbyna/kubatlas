//! Words that depend on a number, on a check, or on what went wrong.

use kubatlas_content::{Language, Matcher};
use kubatlas_grader::Said;
use kubatlas_lab::Part;

pub use crate::say::*;

impl Words {
    /// A part of the lab, and what to do when it could not be mended.
    pub fn part(&self, part: Part) -> (&'static str, &'static str) {
        match part {
            Part::Clock => (self.part_clock, self.help_clock),
            Part::Disk => (self.part_disk, self.help_disk),
            Part::Memory => (self.part_memory, self.help_memory),
            Part::Kubernetes => ("Kubernetes", self.help_kubernetes),
            Part::Names => (self.part_names, self.help_kubernetes),
            Part::Image => (self.part_image, self.help_image),
            Part::Internet => (self.part_internet, self.help_internet),
        }
    }
}

/// Which form of a word goes with a number in Ukrainian and Russian: `1`, `2` to `4`, the rest.
fn form(n: usize) -> usize {
    match (n % 10, n % 100) {
        (_, 11..=14) => 2,
        (1, _) => 0,
        (2..=4, _) => 1,
        _ => 2,
    }
}

/// `1 task`, `2 tasks`; only the word.
pub fn tasks(language: Language, n: usize) -> &'static str {
    match language {
        Language::English if n == 1 => "task",
        Language::English => "tasks",
        Language::Ukrainian => ["завдання", "завдання", "завдань"][form(n)],
        Language::Russian => ["задание", "задания", "заданий"][form(n)],
    }
}

/// `49 lessons`.
pub fn lessons(language: Language, n: usize) -> String {
    let word = match language {
        Language::English if n == 1 => "lesson",
        Language::English => "lessons",
        Language::Ukrainian => ["урок", "уроки", "уроків"][form(n)],
        Language::Russian => ["урок", "урока", "уроков"][form(n)],
    };
    format!("{n} {word}")
}

/// `3 h 2 min`.
pub fn hours(language: Language, minutes: u32) -> String {
    let (h, min) = match language {
        Language::English => ("h", "min"),
        Language::Ukrainian => ("год", "хв"),
        Language::Russian => ("ч", "мин"),
    };
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} {min}"),
        (n, 0) => format!("{n} {h}"),
        (n, m) => format!("{n} {h} {m} {min}"),
    }
}

/// `30 minutes`; only the word.
pub fn minutes(language: Language, n: usize) -> &'static str {
    match language {
        Language::English if n == 1 => "minute",
        Language::English => "minutes",
        Language::Ukrainian => ["хвилина", "хвилини", "хвилин"][form(n)],
        Language::Russian => ["минута", "минуты", "минут"][form(n)],
    }
}

/// What a solved task brings: `30 XP`, the same in every language.
pub const POINTS: &str = "XP";

/// `21 days to the exam`.
pub fn days_left(language: Language, n: usize) -> String {
    match language {
        Language::English if n == 1 => "1 day to the exam".into(),
        Language::English => format!("{n} days to the exam"),
        Language::Ukrainian => {
            format!("До іспиту {n} {}", ["день", "дні", "днів"][form(n)])
        }
        Language::Russian => {
            format!("До экзамена {n} {}", ["день", "дня", "дней"][form(n)])
        }
    }
}

/// `4 of 8 points`.
pub fn points(language: Language, earned: u32, total: u32) -> String {
    // After "of" there are only two forms: that for one and that for all others.
    let one = form(total as usize) == 0;
    match language {
        Language::English => {
            let word = if total == 1 { "point" } else { "points" };
            format!("{earned} of {total} {word}")
        }
        Language::Ukrainian => {
            format!("{earned} з {total} {}", if one { "бала" } else { "балів" })
        }
        Language::Russian => {
            format!(
                "{earned} из {total} {}",
                if one { "балла" } else { "баллов" }
            )
        }
    }
}

impl Words {
    /// What a check wanted or found.
    pub fn said(&self, said: &Said) -> String {
        match said {
            Said::Raw(text) => text.clone(),
            Said::Like(matcher) => self.like(matcher),
            Said::Without(what) => format!("{what}: {}", self.absent),
            Said::Ready(count) if count.is_empty() => self.all_ready.into(),
            Said::Ready(count) => format!("{}: {count}", self.ready_count),
            Said::Allowed(yes) => if *yes { self.may } else { self.may_not }.into(),
            Said::Through(yes) => if *yes { self.through } else { self.blocked }.into(),
            Said::Answer(part) if part.is_empty() => self.an_answer.into(),
            Said::Answer(part) => format!("{} {part:?}", self.answer_with),
            Said::Origin => self.origin.into(),
        }
    }

    fn like(&self, matcher: &Matcher) -> String {
        let not = matcher.not.iter().map(|x| (self.other_than, x));
        let has = matcher.contains.iter().map(|x| (self.containing, x));
        let lacks = matcher.lacks.iter().map(|x| (self.lacking, x));
        let equals = matcher.equals.iter().map(|x| format!("{x:?}"));
        let rest = not.chain(has).chain(lacks);
        equals
            .chain(rest.map(|(word, x)| format!("{word} {x:?}")))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// What went wrong with the lab.
    pub fn trouble(&self, error: &kubatlas_lab::Error) -> String {
        use kubatlas_lab::Error;
        match error {
            Error::Missing(program) => format!("{program} {}", self.not_installed),
            Error::Timeout(_) => self.too_long.into(),
            Error::NotOurs => self.not_ours.into(),
            Error::Fetch(it, why) => {
                format!("{} {why}", self.no_extra.replace("{it}", it))
            }
            Error::Failed(why) if without_virtual(why) => format!("{}\n\n{why}", self.no_virtual),
            // The words of another program, which has only its own.
            Error::Failed(_) | Error::Io(_) => error.to_string(),
        }
    }
}

/// Whether another program complains that no virtual machine can run here.
fn without_virtual(why: &str) -> bool {
    let why = why.to_lowercase();
    let signs = [
        "virtualization",
        "virtualisation",
        "vt-x",
        "amd-v",
        "svm",
        "/dev/kvm",
        "hyper-v",
        "hypervisor",
    ];
    signs.iter().any(|sign| why.contains(sign))
}

/// The language of the system, or English.
pub fn system() -> Language {
    let named = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .unwrap_or_default();
    Language::ALL
        .into_iter()
        .find(|l| named.starts_with(l.code()))
        .unwrap_or(Language::English)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_get_the_right_form_of_a_word() {
        let ru = |n| tasks(Language::Russian, n);
        assert_eq!([1, 21, 101].map(ru), ["задание"; 3]);
        assert_eq!([2, 3, 24, 102].map(ru), ["задания"; 4]);
        assert_eq!([0, 5, 11, 12, 14, 20, 111].map(ru), ["заданий"; 7]);
        assert_eq!(points(Language::Ukrainian, 1, 1), "1 з 1 бала");
        assert_eq!(points(Language::Ukrainian, 4, 8), "4 з 8 балів");
        assert_eq!(points(Language::Russian, 0, 21), "0 из 21 балла");
        assert_eq!(points(Language::English, 1, 2), "1 of 2 points");
    }
}
