//! Runs a line: pipes, arrows, and what each command says.

use crate::line::{Piece, VARIABLE, fits, pieces};
use crate::model::{Kind, Linux, Node, above, last};

/// Something worth a sentence beside the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// This small Linux does not know it.
    Unknown(String),
    /// Nothing is there.
    Missing(String),
    /// Who I am is not enough: the path, and what was wanted (4 reads, 2 writes, 1 goes through).
    Denied(String, u16),
    /// Only root may do that.
    NeedsRoot,
    Went(String),
    Made(String),
    Wrote(String),
    /// Some words in it are others now.
    Changed(String),
    Added(String),
    Copied(String),
    Moved(String),
    Gone(String),
    Linked(String),
    Rights(String),
    Owner(String),
    Ended(String),
    /// It heard the request and stays.
    Stubborn(String),
    /// A service brings it back.
    Again(String),
    Paused(String),
    Started(String),
    Failed(String),
    Enabled(String),
    Packed(String),
    Unpacked(String),
    /// Somebody else has the port.
    Taken(u16),
    /// Changes in a unit file have not been read.
    NotRead(String),
    Became(String),
    Person(String),
    /// Not empty, or a folder where a file belongs.
    Folder(String),
    /// A service that does its work once and ends.
    Done(String),
    /// A disk hangs in this folder now.
    Mounted(String),
    Unmounted(String),
    /// Somebody still stands there.
    Busy(String),
    /// The disk has no file system yet.
    NoShelves(String),
    /// Now it has one, and nothing else.
    Shelves(String),
    Installed(String),
    Removed(String),
    /// The catalogue is new, the programs are not.
    Catalogue,
    /// A script ended with this number.
    Code(u8),
    Rotated(String),
    /// Letters are commands now, or letters.
    Normal,
    Writing,
    /// Something is not saved.
    Unsaved,
    Closed,
    /// Nobody knows this name.
    NoName(String),
    /// The other computer does not know my key.
    NoKey(String),
    /// Others may read the secret key.
    OpenKey(String),
    Keys(String),
    Entered(String),
}

/// The answer to a line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    pub lines: Vec<String>,
    pub ok: bool,
    pub note: Option<Note>,
}

/// What one command leaves behind.
#[derive(Debug, Default)]
pub(crate) struct Out {
    pub out: String,
    pub err: String,
    pub bad: bool,
    /// The number it leaves behind, if it is bad and not simply 1.
    pub code: u8,
    pub note: Option<Note>,
}

impl Out {
    pub fn say(out: impl Into<String>) -> Self {
        Self {
            out: out.into(),
            ..Self::default()
        }
    }

    pub fn note(note: Note) -> Self {
        Self {
            note: Some(note),
            ..Self::default()
        }
    }

    pub fn fail(err: impl Into<String>, note: Option<Note>) -> Self {
        let mut err = err.into();
        err.push('\n');
        Self {
            err,
            bad: true,
            note,
            ..Self::default()
        }
    }
}

impl Linux {
    /// Does what the line says. A line that fails half way leaves what it has done, as a shell does.
    pub fn run(&mut self, line: &str) -> Said {
        if self.editor.is_some() {
            let said = self.keys(line);
            self.printed = said.lines.join("\n");
            return said;
        }
        let Some(all) = pieces(line) else {
            return Said {
                lines: vec!["unexpected EOF while looking for matching quote".into()],
                ..Said::default()
            };
        };
        let (mut lines, mut ok, mut note) = (Vec::new(), true, None);
        let mut join = ";";
        let mut rest = all.as_slice();
        while !rest.is_empty() {
            let ends = |p: &Piece| matches!(p, Piece::Sign("&&" | "||" | ";" | "&"));
            let end = rest.iter().position(ends).unwrap_or(rest.len());
            let now = &rest[..end];
            let next = match rest.get(end) {
                Some(Piece::Sign(sign)) => sign,
                _ => ";",
            };
            rest = rest.get(end + 1..).unwrap_or_default();
            if match join {
                "&&" => ok,
                "||" => !ok,
                _ => true,
            } && !now.is_empty()
            {
                let out = self.pipe(now, next == "&");
                ok = !out.bad;
                self.code = if ok { 0 } else { out.code.max(1) };
                self.printed.clone_from(&out.out);
                // Mistakes come first, as on most screens.
                lines.extend(out.err.lines().chain(out.out.lines()).map(str::to_owned));
                note = out.note.or(note);
            }
            join = next;
        }
        Said { lines, ok, note }
    }

    /// Commands with `|` between them. The last one says whether it went well.
    fn pipe(&mut self, all: &[Piece], behind: bool) -> Out {
        let mut given: Option<String> = None;
        let (mut err, mut out, mut broken) = (String::new(), Out::default(), false);
        for one in all.split(|p| *p == Piece::Sign("|")) {
            out = self.one(one, given.take(), behind);
            err.push_str(&out.err);
            broken |= out.bad && self.strict.pipe;
            given = Some(std::mem::take(&mut out.out));
        }
        out.out = given.unwrap_or_default();
        out.err = err;
        out.bad |= broken;
        out
    }

    /// Puts the values in the place of the variables.
    fn filled(&self, word: &str) -> Result<String, Out> {
        let mut parts = word.split(VARIABLE);
        let mut out = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let (name, rest) = if let Some(open) = part.strip_prefix('{') {
                open.split_once('}').unwrap_or((open, ""))
            } else if let Some(rest) = part.strip_prefix('?') {
                ("?", rest)
            } else {
                let ends = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
                part.split_at(part.find(ends).unwrap_or(part.len()))
            };
            match name {
                "?" => out.push_str(&self.code.to_string()),
                "HOME" => out.push_str(&self.home()),
                "USER" => out.push_str(&self.me),
                "PWD" => out.push_str(&self.at),
                _ => match self.vars.get(name) {
                    Some(value) => out.push_str(value),
                    None if self.strict.unset => {
                        return Err(Out::fail(format!("bash: {name}: unbound variable"), None));
                    }
                    None => {}
                },
            }
            out.push_str(rest);
        }
        Ok(out)
    }

    /// One command with its arrows.
    fn one(&mut self, all: &[Piece], mut given: Option<String>, behind: bool) -> Out {
        let mut words = Vec::new();
        // Where the output goes, where the mistakes go, and whether they go together.
        let (mut to, mut wrong, mut both) = (None, None, false);
        let mut all = all.iter();
        while let Some(piece) = all.next() {
            let sign = match piece {
                Piece::Word(word, star) => {
                    let word = &match self.filled(word) {
                        Ok(word) => word,
                        Err(out) => return out,
                    };
                    words.extend(self.names(word, *star));
                    continue;
                }
                Piece::Sign("2>&1") => {
                    // It means where the output goes at this moment.
                    both = true;
                    wrong.clone_from(&to);
                    continue;
                }
                Piece::Sign(sign) => *sign,
            };
            let Some(Piece::Word(name, _)) = all.next() else {
                return Out::fail("syntax error near unexpected token `newline'", None);
            };
            let path = match self.filled(name) {
                Ok(name) => self.path(&name),
                Err(out) => return out,
            };
            match sign {
                "<" => match self.read(&path) {
                    Ok(text) => given = Some(text),
                    Err(out) => return out,
                },
                "2>" => wrong = Some((path, false)),
                _ => to = Some((path, sign == ">>")),
            }
        }
        // The shell opens the file before the command begins, and with `>` it is empty by then.
        for (path, more) in [&to, &wrong].into_iter().flatten() {
            if path != "/dev/null"
                && let Err(mut out) = self.open(path, *more)
            {
                out.err.insert_str(0, "bash: ");
                return out;
            }
        }
        // `NAME=value` by itself keeps a value.
        if let [word] = words.as_slice()
            && let Some((name, value)) = word.split_once('=')
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            self.vars.insert(name.to_owned(), value.to_owned());
            return Out::default();
        }
        let mut out = self.call(&words, given, behind);
        if let Some((path, _)) = wrong {
            let text = std::mem::take(&mut out.err);
            self.append(&path, &text);
        }
        if let Some((path, more)) = to {
            let text = std::mem::take(&mut out.out);
            self.append(&path, &text);
            if path != "/dev/null" && !out.bad {
                let name = last(&path).to_owned();
                out.note = Some(if more {
                    Note::Added(name)
                } else {
                    Note::Wrote(name)
                });
            }
        }
        if both && !out.err.is_empty() {
            // They go where the output went when the shell read the sign.
            let err = std::mem::take(&mut out.err);
            out.out.insert_str(0, &err);
        }
        out
    }

    /// A word, or the names of files that fit it.
    fn names(&self, word: &str, star: bool) -> Vec<String> {
        if let Some(rest) = word
            .strip_prefix('~')
            .filter(|r| r.is_empty() || r.starts_with('/'))
        {
            return vec![format!("{}{rest}", self.home())];
        }
        if !star {
            return vec![word.to_owned()];
        }
        let (before, pattern) = word.rsplit_once('/').map_or(("", word), |(b, p)| (b, p));
        let folder = if word.contains('/') {
            self.path(if before.is_empty() { "/" } else { before })
        } else {
            self.at.clone()
        };
        let names = self
            .inside(&self.real(&folder))
            .map(|(p, _)| last(p).to_owned());
        let names =
            names.filter(|n| fits(n, pattern) && (pattern.starts_with('.') || !n.starts_with('.')));
        let all: Vec<String> = names
            .map(|n| {
                if word.contains('/') {
                    format!("{before}/{n}")
                } else {
                    n
                }
            })
            .collect();
        // What fits nothing stays as it was written.
        if all.is_empty() {
            vec![word.to_owned()]
        } else {
            all
        }
    }

    pub(crate) fn denied(&self, path: &str, what: u16) -> Out {
        let word = self.word(path);
        Out::fail(
            format!("{word}: Permission denied"),
            Some(Note::Denied(path.to_owned(), what)),
        )
    }

    /// The text of a file, if it is there and I may read it.
    pub(crate) fn read(&self, path: &str) -> Result<String, Out> {
        let word = self.word(path);
        if !self.way_to(&self.real(path)) {
            return Err(self.denied(path, 1));
        }
        let Some(node) = self.node(path) else {
            return Err(Out::fail(
                format!("{word}: No such file or directory"),
                Some(Note::Missing(word)),
            ));
        };
        if !self.may(node, 4) {
            return Err(self.denied(path, 4));
        }
        match &node.kind {
            Kind::File(text) => Ok(text.clone()),
            Kind::Folder => Err(Out::fail(
                format!("{word}: Is a directory"),
                Some(Note::Folder(word)),
            )),
            _ => Err(Out::fail(format!("{word}: binary file"), None)),
        }
    }

    /// Whether something new can be laid at this path.
    pub(crate) fn room_for(&self, path: &str) -> Result<(), Out> {
        let folder = above(path);
        let Some(node) = self.nodes.get(folder).filter(|n| n.is_folder()) else {
            return Err(Out::fail(
                format!("{}: No such file or directory", self.word(path)),
                Some(Note::Missing(self.word(folder))),
            ));
        };
        if !self.way_to(path) || !self.may(node, 2) {
            return Err(self.denied(folder, 2));
        }
        Ok(())
    }

    /// Makes a file ready to be written: empty, or as it is.
    pub(crate) fn open(&mut self, path: &str, keep: bool) -> Result<(), Out> {
        let path = self.real(path);
        match self.nodes.get(&path) {
            Some(node) if node.is_folder() => Err(Out::fail(
                format!("{}: Is a directory", self.word(&path)),
                Some(Note::Folder(self.word(&path))),
            )),
            Some(node) if !self.way_to(&path) || !self.may(node, 2) => Err(self.denied(&path, 2)),
            Some(_) => {
                if !keep && let Some(node) = self.nodes.get_mut(&path) {
                    node.kind = Kind::File(String::new());
                    node.bulk = 0;
                }
                Ok(())
            }
            None => {
                self.room_for(&path)?;
                self.lay(&path, Kind::File(String::new()));
                Ok(())
            }
        }
    }

    /// Something new that belongs to me.
    pub(crate) fn lay(&mut self, path: &str, kind: Kind) {
        let group = self.users.get(&self.me).and_then(|g| g.first());
        let group = group.cloned().unwrap_or_else(|| self.me.clone());
        self.made += 1;
        // What is written anew in the same place stays the same file.
        let id = self.nodes.get(path).map_or(self.made, |old| old.id);
        let node = Node::new(kind, &self.me, &group);
        self.nodes.insert(path.to_owned(), Node { id, ..node });
    }

    pub(crate) fn append(&mut self, path: &str, more: &str) {
        let path = self.real(path);
        if let Some(node) = self.nodes.get_mut(&path) {
            if let Kind::File(text) = &mut node.kind {
                text.push_str(more);
            }
            node.age = 0;
        }
    }
}
