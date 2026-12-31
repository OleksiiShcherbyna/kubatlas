//! The breakage of the day: the same one for everybody on the same date, and what is told to others
//! when it is mended.

use std::collections::BTreeSet;

use kubatlas_content::lesson::Tree;
use kubatlas_content::{Language, Lesson};

use crate::board::Board;
use crate::view::pick;

/// The day before the first one, in days since 1970: 30 December 2026.
const BEFORE: usize = 20_817;
/// The course under which they stand.
pub const COURSE: &str = "daily";

/// The number of a day since the first breakage. A clock that goes wrong gets the first one.
fn number(day: usize) -> usize {
    day.saturating_sub(BEFORE).max(1)
}

/// Those of the last days, the newest first. None comes twice.
pub fn lessons(day: usize) -> Vec<Lesson> {
    let all = Tree::alarms();
    let today = number(day);
    let days = (1..=today).rev().take(all.len());
    days.filter_map(|n| Some(Lesson::of_day(n, all.get((n - 1) % all.len())?.clone())))
        .collect()
}

/// `commands`, `command`: in Ukrainian and Russian there are three forms.
fn counted(language: Language, n: usize) -> String {
    let one = n % 10 == 1 && n % 100 != 11;
    let few = (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100));
    let word = match language {
        Language::English if n == 1 => "command",
        Language::English => "commands",
        Language::Ukrainian | Language::Russian if one => "команда",
        Language::Ukrainian | Language::Russian if few => "команди",
        Language::Ukrainian | Language::Russian => "команд",
    };
    let word = if language == Language::Russian && few {
        "команды"
    } else {
        word
    };
    format!("{n} {word}")
}

/// The number of a breakage, or nothing for any other lesson.
pub fn number_of(lesson: &Lesson) -> Option<usize> {
    lesson.id.strip_prefix("daily-")?.parse().ok()
}

/// So many days in a row until today, or until yesterday while today is still broken.
fn streak(lessons: &[Lesson], done: &BTreeSet<String>) -> usize {
    let days = lessons.iter().filter(|l| l.exam == COURSE);
    let mut days = days.map(|l| done.contains(&l.id)).peekable();
    if days.peek() == Some(&false) {
        days.next();
    }
    days.take_while(|done| *done).count()
}

/// What stands beside the check mark when it is mended.
pub fn score(
    language: Language,
    board: &Board,
    took: Option<u32>,
    lessons: &[Lesson],
    done: &BTreeSet<String>,
) -> String {
    let mut score = counted(language, board.marks.len());
    if let Some(took) = took {
        score += &format!(" · {}:{:02}", took / 60, took % 60);
    }
    if board.helped > 0 {
        let hint = pick(language, ["with a hint", "з підказкою", "с подсказкой"]);
        score += &format!(" · {hint}");
    }
    let streak = streak(lessons, done);
    if streak > 1 {
        let row = pick(language, ["streak", "серія", "серия"]);
        score += &format!(" · {row} {streak}");
    }
    score
}

/// The result for others. It tells nothing about what was broken.
pub fn result(language: Language, day: usize, board: &Board, link: &str) -> String {
    let name = pick(
        language,
        ["breakage of the day", "аварія дня", "авария дня"],
    );
    let mut marks = String::new();
    // A long search must not become a wall.
    for changed in board.marks.iter().take(20) {
        marks.push(if *changed { '🔧' } else { '🔍' });
    }
    if board.marks.len() > 20 {
        marks.push('…');
    }
    marks.push('✅');
    let score = &board.score;
    format!("Kubatlas, {name} № {day}\n{marks}\n{score}\n{link}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_day_has_its_own_and_none_comes_twice() {
        assert_eq!(number(0), 1);
        assert_eq!(number(BEFORE + 1), 1);
        assert_eq!(number(BEFORE + 40), 40);
        let first = lessons(BEFORE + 1);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].id, "daily-1");
        let later = lessons(BEFORE + 100);
        assert_eq!(later.len(), Tree::alarms().len());
        assert_eq!(later[0].id, "daily-100");
        let mut names: Vec<String> = later
            .iter()
            .map(|l| {
                l.title(Language::Russian)
                    .split_once(". ")
                    .unwrap()
                    .1
                    .into()
            })
            .collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), later.len());
    }

    #[test]
    fn commands_are_counted_as_people_do() {
        let ru = |n| counted(Language::Russian, n);
        assert_eq!(ru(1), "1 команда");
        assert_eq!(ru(3), "3 команды");
        assert_eq!(ru(11), "11 команд");
        assert_eq!(ru(22), "22 команды");
        assert_eq!(counted(Language::Ukrainian, 4), "4 команди");
        assert_eq!(counted(Language::English, 1), "1 command");
    }
}
