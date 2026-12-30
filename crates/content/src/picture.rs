//! Pictures in lessons, drawn from a few words: `Browser -> Service / port 80 -x Pod`.
//!
//! Each line is a row of boxes. `->` is a way, `-x` a way that ends, `|` puts boxes side by side.
//! What stands after ` / ` is the small line in the box, `*` in front of a box marks it. A line
//! that begins with `# ` is a heading for the rows below it. `@pod Name` puts a drawing over the
//! name, see `art`.

use serde::Deserialize;

use crate::Language;

/// The same picture in the three languages.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    en: String,
    uk: String,
    ru: String,
}

/// How a box hangs together with the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// It only stands beside it, or is the first.
    Beside,
    /// The way leads on.
    Way,
    /// The way ends before it.
    Broken,
}

/// One box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The name of its drawing in `art`, or nothing.
    pub art: Option<String>,
    /// What it is.
    pub name: String,
    /// The small line below, or nothing.
    pub note: String,
    /// It is the one the lesson is about.
    pub marked: bool,
    /// How it is reached.
    pub join: Join,
}

/// One line of a picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// A heading for what follows.
    Heading(String),
    /// Boxes from left to right.
    Boxes(Vec<Block>),
}

fn block(words: &str, join: Join) -> Block {
    let words = words.trim();
    let (marked, words) = match words.strip_prefix('*') {
        Some(rest) => (true, rest),
        None => (false, words),
    };
    let (art, words) = match words.strip_prefix('@').and_then(|w| w.split_once(' ')) {
        Some((art, rest)) => (Some(art.to_owned()), rest),
        None => (None, words),
    };
    let (name, note) = words.split_once(" / ").unwrap_or((words, ""));
    Block {
        art,
        name: name.trim().to_owned(),
        note: note.trim().to_owned(),
        marked,
        join,
    }
}

fn row(line: &str) -> Row {
    if let Some(heading) = line.strip_prefix("# ") {
        return Row::Heading(heading.trim().to_owned());
    }
    const SIGNS: [(&str, Join); 3] = [
        (" -> ", Join::Way),
        (" -x ", Join::Broken),
        (" | ", Join::Beside),
    ];
    let (mut rest, mut join, mut boxes) = (line, Join::Beside, Vec::new());
    loop {
        let next = SIGNS
            .iter()
            .filter_map(|(sign, join)| Some((rest.find(sign)?, sign.len(), *join)))
            .min_by_key(|(at, ..)| *at);
        let Some((at, long, after)) = next else {
            boxes.push(block(rest, join));
            return Row::Boxes(boxes);
        };
        boxes.push(block(&rest[..at], join));
        rest = &rest[at + long..];
        join = after;
    }
}

impl Picture {
    /// What is to be drawn, from top to bottom.
    #[must_use]
    pub fn rows(&self, language: Language) -> Vec<Row> {
        let words = match language {
            Language::English => &self.en,
            Language::Ukrainian => &self.uk,
            Language::Russian => &self.ru,
        };
        let lines = words.lines().map(str::trim).filter(|l| !l.is_empty());
        lines.map(row).collect()
    }

    /// What the picture looks like without its words. It has to be the same in every language.
    #[must_use]
    pub fn shape(&self, language: Language) -> Vec<Vec<Block>> {
        let rows = self.rows(language).into_iter();
        rows.map(|row| match row {
            Row::Heading(_) => Vec::new(),
            Row::Boxes(all) => {
                let bare = all.into_iter().map(|b| Block {
                    name: String::new(),
                    note: if b.note.is_empty() { "" } else { "…" }.into(),
                    ..b
                });
                bare.collect()
            }
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_becomes_boxes_and_ways() {
        let Row::Boxes(all) = row("@browser Browser -> *Service / port 80 -x Pod | Pod") else {
            panic!("no boxes");
        };
        let joins: Vec<_> = all.iter().map(|b| b.join).collect();
        assert_eq!(joins, [Join::Beside, Join::Way, Join::Broken, Join::Beside]);
        assert_eq!((all[1].name.as_str(), all[1].marked), ("Service", true));
        assert_eq!(
            (all[0].art.as_deref(), all[0].name.as_str()),
            (Some("browser"), "Browser")
        );
        assert_eq!(all[1].note, "port 80");
        assert_eq!(row("# Now"), Row::Heading("Now".into()));
    }

    #[test]
    fn a_picture_is_the_same_in_every_language() {
        for lesson in crate::Lesson::built_in() {
            for picture in lesson.pieces().filter_map(|p| p.picture.as_ref()) {
                let shape = picture.shape(Language::English);
                assert!(!shape.is_empty(), "{}", lesson.id);
                for language in Language::ALL {
                    assert_eq!(picture.shape(language), shape, "{}", lesson.id);
                    for row in picture.rows(language) {
                        let Row::Boxes(all) = row else { continue };
                        assert!(all.len() <= 5, "{}: too many in a row", lesson.id);
                        for b in all {
                            assert!(!b.name.is_empty(), "{}", lesson.id);
                            let known = b
                                .art
                                .as_deref()
                                .is_none_or(|a| crate::art::file(a).is_some());
                            assert!(known, "{}: no drawing {:?}", lesson.id, b.art);
                            assert!(b.name.chars().count() <= 30, "{}: {}", lesson.id, b.name);
                        }
                    }
                }
            }
        }
    }
}
