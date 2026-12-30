//! A line as a shell takes it apart: words, quotes, pipes and arrows.

/// A piece of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// A word, and whether a star in it means names of files.
    Word(String, bool),
    /// `|`, `>`, `>>`, `<`, `2>`, `2>&1`, `&&`, `||`, `;`, `&`
    Sign(&'static str),
}

const SIGNS: [&str; 10] = ["2>&1", "2>", "&&", "||", ">>", ">", "<", "|", ";", "&"];

/// Stands in a word for a `$` that means the name of a variable.
pub const VARIABLE: char = '\u{1}';

/// Marks the variables: `$HOME`, `${HOME}`, `$?`, `$1`. A lonely `$` stays what it is.
fn marked(text: &str) -> String {
    let mut out = String::new();
    let mut signs = text.chars().peekable();
    while let Some(sign) = signs.next() {
        let next = signs.peek().copied().unwrap_or(' ');
        let name = next.is_ascii_alphanumeric() || matches!(next, '_' | '?' | '{');
        out.push(if sign == '$' && name { VARIABLE } else { sign });
    }
    out
}

/// Nothing if a quote is never closed.
pub fn pieces(line: &str) -> Option<Vec<Piece>> {
    let mut all = Vec::new();
    let (mut word, mut any, mut star) = (String::new(), false, false);
    let mut rest = line;
    while let Some(sign) = rest.chars().next() {
        let begins = !any;
        let found = SIGNS
            .iter()
            .find(|s| rest.starts_with(**s) && (begins || !s.starts_with('2')));
        if let Some(found) = found {
            if any {
                all.push(Piece::Word(std::mem::take(&mut word), star));
                (any, star) = (false, false);
            }
            all.push(Piece::Sign(found));
            rest = &rest[found.len()..];
            continue;
        }
        rest = &rest[sign.len_utf8()..];
        match sign {
            '#' if begins => break,
            '\'' | '"' => {
                let end = rest.find(sign)?;
                if sign == '"' {
                    word.push_str(&marked(&rest[..end]));
                } else {
                    word.push_str(&rest[..end]);
                }
                rest = &rest[end + 1..];
                any = true;
            }
            '\\' => {
                let next = rest.chars().next()?;
                word.push(next);
                rest = &rest[next.len_utf8()..];
                any = true;
            }
            _ if sign.is_whitespace() => {
                if any {
                    all.push(Piece::Word(std::mem::take(&mut word), star));
                    (any, star) = (false, false);
                }
            }
            _ => {
                star |= matches!(sign, '*' | '?');
                let next = rest.chars().next().unwrap_or(' ');
                let name = next.is_ascii_alphanumeric() || matches!(next, '_' | '?' | '{');
                word.push(if sign == '$' && name { VARIABLE } else { sign });
                any = true;
            }
        }
    }
    if any {
        all.push(Piece::Word(word, star));
    }
    Some(all)
}

/// Whether a name fits a pattern with `*` and `?`.
pub fn fits(name: &str, pattern: &str) -> bool {
    match (pattern.chars().next(), name.chars().next()) {
        (None, None) => true,
        (Some('*'), _) => {
            fits(name, &pattern[1..])
                || name
                    .chars()
                    .next()
                    .is_some_and(|c| fits(&name[c.len_utf8()..], pattern))
        }
        (Some('?'), Some(c)) => fits(&name[c.len_utf8()..], &pattern[1..]),
        (Some(p), Some(c)) if p == c => fits(&name[c.len_utf8()..], &pattern[p.len_utf8()..]),
        _ => false,
    }
}

/// Whether a line contains what `grep` looks for: words, `^`, `$`, `.` and `.*`.
pub fn found(line: &str, pattern: &str, blind: bool) -> bool {
    let (line, pattern) = if blind {
        (line.to_lowercase(), pattern.to_lowercase())
    } else {
        (line.to_owned(), pattern.to_owned())
    };
    let signs: Vec<char> = line.chars().collect();
    pattern.split("\\|").any(|one| {
        let (from, one) = match one.strip_prefix('^') {
            Some(rest) => (true, rest),
            None => (false, one),
        };
        let one: Vec<char> = one.chars().collect();
        let starts = if from { 0..1 } else { 0..signs.len() + 1 };
        starts.into_iter().any(|at| here(&signs[at..], &one))
    })
}

fn here(line: &[char], pattern: &[char]) -> bool {
    match pattern {
        [] => true,
        ['$'] => line.is_empty(),
        [one, '*', rest @ ..] => {
            let same = |c: &char| *one == '.' || c == one;
            let most = line.iter().take_while(|c| same(c)).count();
            (0..=most).any(|n| here(&line[n..], rest))
        }
        ['\\', one, rest @ ..] => line.first() == Some(one) && here(&line[1..], rest),
        [one, rest @ ..] => {
            line.first().is_some_and(|c| *one == '.' || c == one) && here(&line[1..], rest)
        }
    }
}
