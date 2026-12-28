//! What is good to know before each exam, on the page of the practice exam.

use kubatlas_content::Language;

macro_rules! three {
    ($name:literal) => {
        [
            include_str!(concat!("../../../content/tips/", $name, ".en.md")),
            include_str!(concat!("../../../content/tips/", $name, ".uk.md")),
            include_str!(concat!("../../../content/tips/", $name, ".ru.md")),
        ]
    };
}

/// For every exam that is solved in a terminal.
const HANDS_ON: [&str; 3] = three!("hands-on");

/// As Markdown. An exam that is not known has none.
pub fn of(exam: &str, language: Language) -> String {
    let (own, hands_on) = match exam {
        "cka" => (three!("cka"), true),
        "ckad" => (three!("ckad"), true),
        "cks" => (three!("cks"), true),
        "kcna" => (three!("kcna"), false),
        "kcsa" => (three!("kcsa"), false),
        _ => return String::new(),
    };
    let at = match language {
        Language::English => 0,
        Language::Ukrainian => 1,
        Language::Russian => 2,
    };
    if hands_on {
        format!("{}{}", HANDS_ON[at], own[at])
    } else {
        own[at].into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command that is there in one language is there in the others too.
    #[test]
    fn every_exam_has_the_same_tips_in_each_language() {
        for exam in kubatlas_content::Curriculum::official().exams {
            let code = |language| {
                let words = of(&exam.id, language);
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
