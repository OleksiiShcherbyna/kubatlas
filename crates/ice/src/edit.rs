//! `vim` and `nano`. A line that is typed stands for the keys, and is followed by Enter.

use crate::model::{Editor, Kind, Linux, last};
use crate::shell::{Note, Out, Said};
use crate::tools::{operand, replaced};

impl Linux {
    pub(crate) fn open_editor(&mut self, name: &str, words: &[String]) -> Result<Out, Out> {
        let word = words.iter().find(|w| !w.starts_with('-'));
        let path = self.real(&self.path(word.ok_or_else(operand)?));
        self.edit(path, name == "nano")
    }

    /// Opens a file, or a new one.
    pub(crate) fn edit(&mut self, path: String, nano: bool) -> Result<Out, Out> {
        let text = match self.nodes.get(&path) {
            Some(_) => self.read(&path)?,
            None => {
                self.room_for(&path)?;
                String::new()
            }
        };
        self.editor = Some(Editor {
            path,
            nano,
            writes: nano,
            changed: false,
            who: self.me.clone(),
            lines: text.lines().map(str::to_owned).collect(),
            row: 0,
            asks: false,
            was: Vec::new(),
        });
        Ok(Out {
            note: Some(if nano { Note::Writing } else { Note::Normal }),
            ..Out::say(self.screen())
        })
    }

    /// The file as it stands on the screen, with a sign at the line of the cursor.
    fn screen(&self) -> String {
        let Some(e) = &self.editor else {
            return String::new();
        };
        let mut out = String::new();
        // While something is written, the cursor stands in the line that is still to come.
        for (nth, line) in e.lines.iter().enumerate() {
            if nth == e.row && e.writes {
                out.push_str("> _\n");
            }
            let sign = if nth == e.row && !e.writes { '>' } else { ' ' };
            out.push_str(format!("{sign} {line}").trim_end());
            out.push('\n');
        }
        if e.writes && e.row >= e.lines.len() {
            out.push_str("> _\n");
        }
        out.push_str(match (e.nano, e.writes) {
            _ if e.asks => "Save modified buffer?  Y Yes   N No",
            (true, _) => "^O Write Out   ^X Exit   ^K Cut",
            (_, true) => "-- INSERT --",
            _ => return out + &format!("\"{}\" {}L", last(&e.path), e.lines.len()),
        });
        out
    }

    /// Writes the file under the name of whoever opened the editor.
    fn save(&mut self) -> Result<(), Out> {
        let Some(e) = self.editor.clone() else {
            return Ok(());
        };
        let me = std::mem::replace(&mut self.me, e.who.clone());
        let done = self.open(&e.path, false);
        if done.is_ok() {
            let text: String = e.lines.iter().map(|l| format!("{l}\n")).collect();
            if let Some(node) = self.nodes.get_mut(&e.path) {
                node.kind = Kind::File(text);
            }
            if let Some(e) = self.editor.as_mut() {
                e.changed = false;
            }
        }
        self.me = me;
        done
    }

    fn close(&mut self) -> Note {
        self.editor = None;
        Note::Closed
    }

    /// One line of keys.
    pub(crate) fn keys(&mut self, line: &str) -> Said {
        let nano = self.editor.as_ref().is_some_and(|e| e.nano);
        let done = if nano {
            self.in_nano(line)
        } else {
            self.in_vim(line)
        };
        match done {
            Ok(note) => Said {
                lines: self.screen().lines().map(str::to_owned).collect(),
                ok: true,
                note,
            },
            Err(out) => Said {
                lines: out.err.lines().map(str::to_owned).collect(),
                ok: false,
                note: out.note,
            },
        }
    }

    fn in_nano(&mut self, line: &str) -> Result<Option<Note>, Out> {
        let key = line.to_lowercase().replace("ctrl+", "^");
        let Some(e) = self.editor.as_mut() else {
            return Ok(None);
        };
        if e.asks {
            match key.as_str() {
                "y" => self.save()?,
                "n" => {}
                _ => return Ok(None),
            }
            return Ok(Some(self.close()));
        }
        match key.as_str() {
            "^o" => {
                let name = last(&e.path).to_owned();
                self.save()?;
                Ok(Some(Note::Wrote(name)))
            }
            "^x" if e.changed => {
                e.asks = true;
                Ok(Some(Note::Unsaved))
            }
            "^x" => Ok(Some(self.close())),
            "^k" => {
                if e.row < e.lines.len() {
                    e.lines.remove(e.row);
                    e.changed = true;
                }
                Ok(None)
            }
            _ => {
                write(e, line);
                Ok(None)
            }
        }
    }

    fn in_vim(&mut self, line: &str) -> Result<Option<Note>, Out> {
        let Some(e) = self.editor.as_mut() else {
            return Ok(None);
        };
        let escape = matches!(line.to_lowercase().as_str(), "esc" | "escape" | "^[");
        if e.writes {
            if escape {
                e.writes = false;
                e.row = e.row.saturating_sub(1);
                return Ok(Some(Note::Normal));
            }
            write(e, line);
            // Whoever wants to leave has to press Esc first.
            return Ok(line.starts_with(':').then_some(Note::Writing));
        }
        let most = e.lines.len().saturating_sub(1);
        match line {
            _ if escape => {}
            "i" | "o" | "O" | "a" => {
                e.was.push(e.lines.clone());
                e.writes = true;
                if line == "o" && !e.lines.is_empty() {
                    e.row += 1;
                }
                return Ok(Some(Note::Writing));
            }
            "dd" => {
                e.was.push(e.lines.clone());
                if e.row < e.lines.len() {
                    e.lines.remove(e.row);
                    e.changed = true;
                }
                e.row = e.row.min(e.lines.len().saturating_sub(1));
            }
            "u" => {
                if let Some(was) = e.was.pop() {
                    e.lines = was;
                    e.row = e.row.min(e.lines.len().saturating_sub(1));
                }
            }
            "j" => e.row = (e.row + 1).min(most),
            "k" => e.row = e.row.saturating_sub(1),
            "gg" => e.row = 0,
            "G" => e.row = most,
            ":w" => {
                let name = last(&e.path).to_owned();
                self.save()?;
                return Ok(Some(Note::Wrote(name)));
            }
            ":wq" | ":x" | ":wq!" | "ZZ" => {
                self.save()?;
                return Ok(Some(self.close()));
            }
            ":q" if e.changed => {
                let what = "E37: No write since last change (add ! to override)";
                return Err(Out::fail(what, Some(Note::Unsaved)));
            }
            ":q" | ":q!" | "ZQ" => return Ok(Some(self.close())),
            _ => {
                if let Some(word) = line.strip_prefix('/') {
                    let rows = e.lines.iter().enumerate();
                    let mut hits = rows.filter(|(_, l)| l.contains(word)).map(|(at, _)| at);
                    let next = hits.clone().find(|at| *at > e.row).or_else(|| hits.next());
                    e.row = next.ok_or_else(|| {
                        Out::fail(format!("E486: Pattern not found: {word}"), None)
                    })?;
                } else if let Some(row) = line.strip_prefix(':').and_then(|n| n.parse().ok()) {
                    let row: usize = row;
                    e.row = row.saturating_sub(1).min(most);
                } else if let Some(rest) = line.strip_prefix(":%s/") {
                    let mut parts = rest.split('/');
                    let (old, new) = (parts.next(), parts.next());
                    let (Some(old), Some(new)) = (old, new) else {
                        return Err(Out::fail("E486: Pattern not found", None));
                    };
                    let all = parts.next().is_some_and(|f| f.contains('g'));
                    e.was.push(e.lines.clone());
                    for line in &mut e.lines {
                        *line = replaced(line, old, new, all);
                    }
                    e.changed = true;
                } else {
                    let what = format!("E492: Not an editor command: {line}");
                    return Err(Out::fail(what, Some(Note::Normal)));
                }
            }
        }
        Ok(None)
    }
}

fn write(e: &mut Editor, line: &str) {
    let at = e.row.min(e.lines.len());
    e.lines.insert(at, line.to_owned());
    e.row = at + 1;
    e.changed = true;
}
