//! A line taken apart.

/// The words of a line, and where its output goes: `> file` or `>> file`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub words: Vec<String>,
    pub into: Option<(String, bool)>,
}

/// The commands of a line that are joined with `&&` or `;`. Nothing if a quote is never closed.
pub fn commands(line: &str) -> Option<Vec<Line>> {
    let (mut all, mut now) = (Vec::new(), Line::default());
    let (mut word, mut any) = (String::new(), false);
    let mut arrow = None;
    let mut rest = line.trim();
    loop {
        let sign = rest.chars().next();
        let cut = if rest.starts_with("&&") || rest.starts_with(">>") {
            2
        } else {
            1
        };
        let ends = sign.is_none_or(|c| c.is_whitespace() || c == ';' || c == '>')
            || rest.starts_with("&&");
        if ends && any {
            let done = std::mem::take(&mut word);
            match arrow.take() {
                Some(more) => now.into = Some((done, more)),
                None => now.words.push(done),
            }
            any = false;
        }
        let Some(sign) = sign else { break };
        match sign {
            '>' => {
                arrow = Some(cut == 2);
                rest = &rest[cut..];
            }
            ';' => {
                all.push(std::mem::take(&mut now));
                rest = &rest[1..];
            }
            '&' if cut == 2 => {
                all.push(std::mem::take(&mut now));
                rest = &rest[2..];
            }
            '\'' | '"' => {
                let end = rest[1..].find(sign)? + 1;
                word.push_str(&rest[1..end]);
                any = true;
                rest = &rest[end + 1..];
            }
            _ if sign.is_whitespace() => rest = &rest[sign.len_utf8()..],
            _ => {
                word.push(sign);
                any = true;
                rest = &rest[sign.len_utf8()..];
            }
        }
    }
    all.push(now);
    all.retain(|l| !l.words.is_empty());
    Some(all)
}

/// The words of a line as they were, where nothing else is expected.
pub fn words(line: &str) -> Vec<String> {
    let all = commands(line).unwrap_or_default();
    all.into_iter().next().map(|l| l.words).unwrap_or_default()
}

/// A word that a shell would take apart gets quotes.
pub fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "/._-~+=:,%@{}".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{word}'")
    }
}

/// Columns that stand below each other, as Docker prints them.
pub fn table(rows: &[Vec<String>]) -> Vec<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut wide = vec![0; columns];
    for row in rows {
        for (cell, wide) in row.iter().zip(&mut wide) {
            *wide = cell.chars().count().max(*wide);
        }
    }
    let row = |row: &Vec<String>| {
        let mut line = String::new();
        for (cell, wide) in row.iter().zip(&wide) {
            line.push_str(&format!("{cell:<w$}   ", w = *wide));
        }
        line.trim_end().to_owned()
    };
    rows.iter().map(row).collect()
}
