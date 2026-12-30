//! What the commands for files and text do.

use std::collections::BTreeMap;

use crate::line::{fits, found};
use crate::model::{Kind, Linux, Node, above, bytes, human, last, within};
use crate::shell::{Note, Out};

/// What `find` asks of each file.
type Test<'a> = Box<dyn Fn(&str, &Node) -> bool + 'a>;

/// The options of a command and what is left of its words.
pub(crate) struct Flags {
    set: Vec<(char, String)>,
    pub rest: Vec<String>,
}

impl Flags {
    /// `known` are the letters it takes, `valued` those that are followed by a value.
    pub fn of(words: &[String], known: &str, valued: &str) -> Result<Self, Out> {
        let (mut set, mut rest) = (Vec::new(), Vec::new());
        let mut words = words.iter();
        while let Some(word) = words.next() {
            let long = match word.as_str() {
                "--recursive" => Some('r'),
                "--all" => Some('a'),
                "--human-readable" => Some('h'),
                "--parents" => Some('p'),
                "--force" => Some('f'),
                "--count" => Some('c'),
                "--reverse" => Some('r'),
                "--symbolic" => Some('s'),
                "--create-home" => Some('m'),
                "--now" => Some('N'),
                _ => None,
            };
            if let Some(long) = long.filter(|l| known.contains(*l)) {
                set.push((long, String::new()));
                continue;
            }
            let Some(letters) = word.strip_prefix('-').filter(|l| !l.is_empty()) else {
                rest.push(word.clone());
                continue;
            };
            // `head -5` is short for `head -n 5`.
            if valued.contains('n') && letters.chars().all(|c| c.is_ascii_digit()) {
                set.push(('n', letters.to_owned()));
                continue;
            }
            for (at, letter) in letters.char_indices() {
                if valued.contains(letter) {
                    let value = &letters[at + letter.len_utf8()..];
                    let value = if value.is_empty() {
                        words.next().cloned().unwrap_or_default()
                    } else {
                        value.to_owned()
                    };
                    set.push((letter, value));
                    break;
                }
                if !known.contains(letter) {
                    let what = format!("invalid option -- '{letter}'");
                    return Err(Out::fail(what, Some(Note::Unknown(word.clone()))));
                }
                set.push((letter, String::new()));
            }
        }
        Ok(Self { set, rest })
    }

    pub fn has(&self, letter: char) -> bool {
        self.set.iter().any(|(l, _)| *l == letter)
    }

    pub fn get(&self, letter: char) -> Option<&str> {
        let one = self.set.iter().rev().find(|(l, _)| *l == letter);
        one.map(|(_, value)| value.as_str())
    }
}

pub(crate) fn joined(lines: impl IntoIterator<Item = String>) -> String {
    lines.into_iter().map(|l| l + "\n").collect()
}

pub(crate) fn operand() -> Out {
    Out::fail("missing operand", None)
}

/// The number a line begins with, for `sort -n`.
fn number(line: &str) -> i64 {
    let line = line.trim_start();
    let end = line
        .char_indices()
        .find(|(at, c)| !(c.is_ascii_digit() || *at == 0 && *c == '-'))
        .map_or(line.len(), |(at, _)| at);
    line[..end].parse().unwrap_or(0)
}

impl Linux {
    /// Looks a command up and runs it. Mistakes begin with its name.
    pub(crate) fn call(&mut self, words: &[String], given: Option<String>, behind: bool) -> Out {
        let Some((name, words)) = words.split_first() else {
            return Out::default();
        };
        if name == "sudo" {
            return self.sudo(words, given, behind);
        }
        if let Some(out) = self.runs(name, words) {
            return out;
        }
        // Programs of the system are known by their short name too.
        let name = &match name.rsplit_once('/') {
            Some(("/usr/bin" | "/usr/sbin" | "/bin" | "/sbin", short)) => short.to_owned(),
            _ => name.clone(),
        };
        if matches!(name.as_str(), "rm" | "rmdir" | "mv")
            && let Some(at) = self.mounts.keys().find(|at| {
                let mut paths = words.iter().map(|w| self.path(w));
                paths.any(|p| within(at, &p))
            })
        {
            let what = format!("{name}: {at}: Device or resource busy");
            return Out::fail(what, Some(Note::Busy(at.clone())));
        }
        let mut out = match self.tool(name, words, given) {
            Some(out) => out,
            None => match self.work(name, words, behind) {
                Some(out) => out,
                None => match self.care(name, words) {
                    Some(out) => out,
                    None => {
                        let what = format!("bash: {name}: command not found");
                        let out = Out::fail(what, Some(Note::Unknown(name.clone())));
                        return Out { code: 127, ..out };
                    }
                },
            },
        };
        if out.bad && !out.err.is_empty() && matches!(name.as_str(), "ls" | "grep") {
            out.code = 2;
        }
        out.err = joined(out.err.lines().map(|l| format!("{name}: {l}")));
        out
    }

    fn tool(&mut self, name: &str, words: &[String], given: Option<String>) -> Option<Out> {
        let out = match name {
            "pwd" => Ok(Out::say(format!("{}\n", self.at))),
            "cd" => self.cd(words),
            "ls" => self.ls(words),
            "echo" => Ok(Out::say(format!("{}\n", words.join(" ")))),
            "touch" => self.touch(words),
            "mkdir" => self.mkdir(words),
            "rmdir" => self.rmdir(words),
            "rm" => self.rm(words),
            "cp" => self.cp(words),
            "mv" => self.mv(words),
            "ln" => self.ln(words),
            "readlink" => self.readlink(words),
            "chmod" => self.chmod(words),
            "chown" => self.chown(words),
            "find" => self.find(words),
            "du" => self.du(words),
            "df" => Ok(self.df()),
            "tar" => self.tar(words),
            "tee" => self.tee(words, given),
            "sed" => self.sed(words, given),
            "cat" | "head" | "tail" | "grep" | "sort" | "uniq" | "wc" | "cut" | "tr" => {
                self.text(name, words, given)
            }
            _ => return None,
        };
        Some(out.unwrap_or_else(|out| out))
    }

    fn lost(&self, how: &str, path: &str) -> Out {
        let word = self.word(path);
        let what = if how.is_empty() {
            format!("{word}: No such file or directory")
        } else {
            format!("{how} '{word}': No such file or directory")
        };
        Out::fail(what, Some(Note::Missing(word)))
    }

    /// Something that is there and to which the way is open.
    pub(crate) fn there(&self, how: &str, word: &str) -> Result<(String, &Node), Out> {
        let path = self.path(word);
        // The last link itself is meant, not what it points to.
        let folder = self.real(above(&path));
        let path = match (path.as_str(), folder.as_str()) {
            ("/", _) => path,
            (_, "/") => format!("/{}", last(&path)),
            _ => format!("{folder}/{}", last(&path)),
        };
        if !self.way_to(&path) {
            return Err(self.denied(&path, 1));
        }
        match self.nodes.get(&path) {
            Some(node) => Ok((path, node)),
            None => Err(self.lost(how, &path)),
        }
    }

    fn cd(&mut self, words: &[String]) -> Result<Out, Out> {
        let word = words.first().map_or("~", String::as_str);
        let to = if word == "-" {
            match &self.before {
                Some(before) => before.clone(),
                None => return Err(Out::fail("OLDPWD not set", None)),
            }
        } else {
            self.real(&self.path(word))
        };
        if !self.way_to(&to) {
            return Err(self.denied(&to, 1));
        }
        let Some(node) = self.nodes.get(&to) else {
            return Err(self.lost("", &to));
        };
        if !node.is_folder() {
            let what = format!("{word}: Not a directory");
            return Err(Out::fail(what, Some(Note::Folder(word.to_owned()))));
        }
        if !self.may(node, 1) {
            return Err(self.denied(&to, 1));
        }
        self.before = Some(std::mem::replace(&mut self.at, to.clone()));
        Ok(Out {
            out: if word == "-" {
                format!("{to}\n")
            } else {
                String::new()
            },
            ..Out::note(Note::Went(to))
        })
    }

    fn ls(&self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "lahdtS1r", "")?;
        let here = [".".to_owned()];
        let rest = if flags.rest.is_empty() {
            &here[..]
        } else {
            &flags.rest
        };
        let row = |name: &str, node: &Node| {
            if !flags.has('l') {
                return name.to_owned();
            }
            let size = if flags.has('h') {
                human(node.size())
            } else {
                node.size().to_string()
            };
            let to = match &node.kind {
                Kind::Link(to) => format!(" -> {to}"),
                _ => String::new(),
            };
            let (bits, owner, group) = (node.bits(), &node.owner, &node.group);
            format!("{bits} {owner:<6} {group:<6} {size:>6} {name}{to}")
        };
        let mut lines = Vec::new();
        for word in rest {
            let (path, node) = self.there("cannot access", word)?;
            let real = self.real(&path);
            let folder = self.nodes.get(&real).filter(|n| n.is_folder());
            let Some(folder) = folder.filter(|_| !flags.has('d')) else {
                lines.push(row(word, node));
                continue;
            };
            if !self.may(folder, 4) {
                return Err(self.denied(&real, 4));
            }
            if rest.len() > 1 {
                lines.push(format!("{word}:"));
            }
            let mut all: Vec<_> = self.inside(&real).collect();
            if flags.has('S') {
                all.sort_by_key(|(_, n)| std::cmp::Reverse(n.size()));
            }
            if flags.has('t') {
                all.sort_by_key(|(_, n)| n.age);
            }
            if flags.has('r') {
                all.reverse();
            }
            let all = all.into_iter().map(|(p, n)| (last(p), n));
            let shown = all.filter(|(n, _)| flags.has('a') || !n.starts_with('.'));
            let shown: Vec<String> = shown.map(|(n, node)| row(n, node)).collect();
            if flags.has('l') || flags.has('1') {
                lines.extend(shown);
            } else if !shown.is_empty() {
                lines.push(shown.join("  "));
            }
        }
        Ok(Out::say(joined(lines)))
    }

    fn touch(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "", "")?;
        let mut note = None;
        for word in &flags.rest {
            let path = self.real(&self.path(word));
            if let Some(node) = self.nodes.get(&path) {
                if !self.may(node, 2) {
                    return Err(self.denied(&path, 2));
                }
                if let Some(node) = self.nodes.get_mut(&path) {
                    node.age = 0;
                }
            } else {
                self.room_for(&path)?;
                self.lay(&path, Kind::File(String::new()));
                note = Some(Note::Made(last(&path).to_owned()));
            }
        }
        if flags.rest.is_empty() {
            return Err(operand());
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn mkdir(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "p", "")?;
        let mut note = None;
        for word in &flags.rest {
            let path = self.path(word);
            if self.nodes.contains_key(&path) {
                if flags.has('p') {
                    continue;
                }
                let what = format!("cannot create directory '{word}': File exists");
                return Err(Out::fail(what, None));
            }
            let mut missing = vec![path.clone()];
            if flags.has('p') {
                let mut at = above(&path);
                while !self.nodes.contains_key(at) {
                    missing.push(at.to_owned());
                    at = above(at);
                }
            }
            for one in missing.iter().rev() {
                self.room_for(one)?;
                self.lay(one, Kind::Folder);
            }
            note = Some(Note::Made(last(&path).to_owned()));
        }
        if flags.rest.is_empty() {
            return Err(operand());
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn rmdir(&mut self, words: &[String]) -> Result<Out, Out> {
        let mut note = None;
        for word in words {
            let (path, node) = self.there("failed to remove", word)?;
            if !node.is_folder() {
                return Err(Out::fail(
                    format!("failed to remove '{word}': Not a directory"),
                    None,
                ));
            }
            if self.inside(&path).next().is_some() {
                let what = format!("failed to remove '{word}': Directory not empty");
                return Err(Out::fail(what, Some(Note::Folder(word.clone()))));
            }
            self.room_for(&path)?;
            self.nodes.remove(&path);
            note = Some(Note::Gone(last(&path).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    /// Takes a path away. A file that somebody has open keeps its room on the disk.
    pub(crate) fn take(&mut self, path: &str) {
        for process in &mut self.processes {
            if let Some(held) = &process.holds
                && within(held, path)
                && let Some(node) = self.nodes.get(held)
            {
                process.holds = Some(format!("deleted:{}", node.size()));
            }
        }
        self.nodes.retain(|p, _| !within(p, path));
    }

    fn rm(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "rRfv", "")?;
        let mut note = None;
        for word in &flags.rest {
            let (path, node) = match self.there("cannot remove", word) {
                Ok(found) => found,
                Err(out) if matches!(out.note, Some(Note::Missing(_))) && flags.has('f') => {
                    continue;
                }
                Err(out) => return Err(out),
            };
            if node.is_folder() && !flags.has('r') && !flags.has('R') {
                let what = format!("cannot remove '{word}': Is a directory");
                return Err(Out::fail(what, Some(Note::Folder(word.clone()))));
            }
            // The place where I stand, or one above it, does not go.
            if within(&self.at, &path) {
                let what = format!("refusing to remove '.' or '..' directory: skipping '{word}'");
                return Err(Out::fail(what, None));
            }
            // It is the folder that has to allow it, not the file.
            self.room_for(&path)?;
            let mut inner = self
                .nodes
                .iter()
                .filter(|(p, n)| within(p, &path) && n.is_folder());
            if let Some((shut, _)) =
                inner.find(|(p, n)| !self.may(n, 3) && self.inside(p).next().is_some())
            {
                return Err(self.denied(shut, 2));
            }
            self.take(&path);
            note = Some(Note::Gone(last(&path).to_owned()));
        }
        if flags.rest.is_empty() && !flags.has('f') {
            return Err(operand());
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    /// Where something lands: inside a folder, or under the new name.
    fn target(&self, word: &str, from: &str, many: bool) -> Result<String, Out> {
        let to = self.real(&self.path(word));
        match self.nodes.get(&to) {
            Some(node) if node.is_folder() => Ok(match to.as_str() {
                "/" => format!("/{}", last(from)),
                _ => format!("{to}/{}", last(from)),
            }),
            _ if many || word.ends_with('/') => {
                let what = format!("target '{word}': No such file or directory");
                Err(Out::fail(what, Some(Note::Missing(word.to_owned()))))
            }
            _ => Ok(to),
        }
    }

    fn cp(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "rRap", "")?;
        let Some((to, from)) = flags.rest.split_last().filter(|(_, f)| !f.is_empty()) else {
            return Err(operand());
        };
        let deep = flags.has('r') || flags.has('R') || flags.has('a');
        let keep = flags.has('p') || flags.has('a');
        let mut note = None;
        for word in from {
            let (path, _) = self.there("cannot stat", word)?;
            let path = if deep { path } else { self.real(&path) };
            let Some(node) = self.nodes.get(&path) else {
                return Err(self.lost("cannot stat", &path));
            };
            if node.is_folder() && !deep {
                let what = format!("-r not specified; omitting directory '{word}'");
                return Err(Out::fail(what, Some(Note::Folder(word.clone()))));
            }
            let target = self.target(to, &path, from.len() > 1)?;
            if within(&target, &path) {
                let what = format!("cannot copy '{word}' into itself, '{to}'");
                return Err(Out::fail(what, None));
            }
            let mut copies = Vec::new();
            for (p, n) in self.nodes.iter().filter(|(p, _)| within(p, &path)) {
                if !self.may(n, 4) {
                    return Err(self.denied(p, 4));
                }
                copies.push((format!("{target}{}", &p[path.len()..]), n.clone()));
            }
            match self.nodes.get(&target) {
                Some(old) if !self.may(old, 2) => return Err(self.denied(&target, 2)),
                Some(_) => {}
                None => self.room_for(&target)?,
            }
            for (p, n) in copies {
                if let Some(old) = self.nodes.get_mut(&p) {
                    // What was there keeps its owner and its rights.
                    if !n.is_folder() {
                        (old.kind, old.bulk, old.age) = (n.kind, n.bulk, 0);
                    }
                    continue;
                }
                self.lay(&p, n.kind);
                if let Some(new) = self.nodes.get_mut(&p) {
                    (new.mode, new.bulk, new.twin) = (n.mode, n.bulk, Some(n.id));
                    if keep {
                        new.age = n.age;
                    }
                }
            }
            note = Some(Note::Copied(last(&target).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn mv(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "fv", "")?;
        let Some((to, from)) = flags.rest.split_last().filter(|(_, f)| !f.is_empty()) else {
            return Err(operand());
        };
        let mut note = None;
        for word in from {
            let (path, _) = self.there("cannot stat", word)?;
            let target = self.target(to, &path, from.len() > 1)?;
            if target == path {
                let what = format!("'{word}' and '{to}' are the same file");
                return Err(Out::fail(what, None));
            }
            if within(&target, &path) {
                let what = format!("cannot move '{word}' to a subdirectory of itself, '{to}'");
                return Err(Out::fail(what, None));
            }
            self.room_for(&path)?;
            self.room_for(&target)?;
            self.nodes.remove(&target);
            let moved: Vec<String> = self
                .nodes
                .keys()
                .filter(|p| within(p, &path))
                .cloned()
                .collect();
            for old in moved {
                if let Some(node) = self.nodes.remove(&old) {
                    self.nodes
                        .insert(format!("{target}{}", &old[path.len()..]), node);
                }
            }
            // An open file stays open under its new name, and I stay in my folder.
            let new = |p: &str| within(p, &path).then(|| format!("{target}{}", &p[path.len()..]));
            for process in &mut self.processes {
                if let Some(held) = process.holds.as_deref().and_then(new) {
                    process.holds = Some(held);
                }
            }
            if let Some(at) = new(&self.at) {
                self.at = at;
            }
            note = Some(Note::Moved(last(&target).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn ln(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "sfn", "")?;
        let [to, name] = flags.rest.as_slice() else {
            return Err(operand());
        };
        if !flags.has('s') {
            return Err(Out::fail(
                "only 'ln -s' is known here",
                Some(Note::Unknown("ln".into())),
            ));
        }
        let mut path = self.path(name);
        // Without `-n` a link to a folder is a folder, and the new link lands inside it.
        let old = self.nodes.get(&path);
        let link = old.is_some_and(|n| matches!(n.kind, Kind::Link(_)));
        if !(link && flags.has('n')) && self.node(&path).is_some_and(Node::is_folder) {
            path = format!("{}/{}", self.real(&path), last(to));
        }
        if self.nodes.contains_key(&path) && !flags.has('f') {
            let what = format!("failed to create symbolic link '{name}': File exists");
            return Err(Out::fail(what, None));
        }
        self.room_for(&path)?;
        self.lay(&path, Kind::Link(to.clone()));
        Ok(Out::note(Note::Linked(last(&path).to_owned())))
    }

    fn readlink(&self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "f", "")?;
        let word = flags.rest.first().ok_or_else(operand)?;
        let (path, node) = self.there("", word)?;
        Ok(match &node.kind {
            _ if flags.has('f') => Out::say(format!("{}\n", self.real(&path))),
            Kind::Link(to) => Out::say(format!("{to}\n")),
            _ => Out {
                bad: true,
                ..Out::default()
            },
        })
    }

    /// All the paths a command with `-R` means.
    fn deep(&self, path: &str, deep: bool) -> Vec<String> {
        let all = self.nodes.keys();
        all.filter(|p| if deep { within(p, path) } else { *p == path })
            .cloned()
            .collect()
    }

    fn chmod(&mut self, words: &[String]) -> Result<Out, Out> {
        // `-x` is a mode here and no option.
        let (deep, rest): (Vec<&String>, Vec<&String>) = words
            .iter()
            .partition(|w| matches!(w.as_str(), "-R" | "--recursive"));
        let Some((mode, files)) = rest.split_first().filter(|(_, f)| !f.is_empty()) else {
            return Err(operand());
        };
        let mut note = None;
        for word in files {
            let (path, _) = self.there("cannot access", word)?;
            let path = self.real(&path);
            for one in self.deep(&path, !deep.is_empty()) {
                let Some(node) = self.nodes.get(&one) else {
                    continue;
                };
                if self.me != "root" && node.owner != self.me {
                    let what = format!("changing permissions of '{word}': Operation not permitted");
                    return Err(Out::fail(what, Some(Note::NeedsRoot)));
                }
                let new = changed(mode, node.mode, node.is_folder());
                let new = new.ok_or_else(|| Out::fail(format!("invalid mode: '{mode}'"), None))?;
                if let Some(node) = self.nodes.get_mut(&one) {
                    node.mode = new;
                }
            }
            note = Some(Note::Rights(last(&path).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn chown(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "R", "")?;
        let Some((who, files)) = flags.rest.split_first().filter(|(_, f)| !f.is_empty()) else {
            return Err(operand());
        };
        let (owner, group) = who.split_once(':').unwrap_or((who, ""));
        if !owner.is_empty() && !self.users.contains_key(owner) {
            return Err(Out::fail(format!("invalid user: '{who}'"), None));
        }
        if !group.is_empty() && !self.groups.contains(group) {
            return Err(Out::fail(format!("invalid group: '{who}'"), None));
        }
        let mut note = None;
        for word in files {
            let (path, _) = self.there("cannot access", word)?;
            let path = self.real(&path);
            if self.me != "root" {
                let what = format!("changing ownership of '{word}': Operation not permitted");
                return Err(Out::fail(what, Some(Note::NeedsRoot)));
            }
            for one in self.deep(&path, flags.has('R')) {
                if let Some(node) = self.nodes.get_mut(&one) {
                    if !owner.is_empty() {
                        owner.clone_into(&mut node.owner);
                    }
                    if !group.is_empty() {
                        group.clone_into(&mut node.group);
                    }
                }
            }
            note = Some(Note::Owner(last(&path).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn find(&mut self, words: &[String]) -> Result<Out, Out> {
        let tests = words
            .iter()
            .position(|w| w.starts_with('-'))
            .unwrap_or(words.len());
        let (from, tests) = words.split_at(tests);
        let from = from.first().map_or(".", String::as_str);
        let (start, _) = self.there("", from)?;
        let mut all: Vec<String> = self.deep(&start, true);
        // What lies behind a shut door is not found.
        let shut: Vec<String> = all
            .iter()
            .filter(|p| {
                self.nodes
                    .get(*p)
                    .is_some_and(|n| n.is_folder() && !self.may(n, 5))
            })
            .cloned()
            .collect();
        all.retain(|p| !shut.iter().any(|s| s != p && within(p, s)));
        let mut delete = false;
        let mut tests = tests.iter();
        while let Some(test) = tests.next() {
            if test == "-delete" {
                delete = true;
                continue;
            }
            let value = tests.next().map_or("", String::as_str);
            let wrong = || {
                Out::fail(
                    format!("unknown predicate '{test} {value}'"),
                    Some(Note::Unknown(test.clone())),
                )
            };
            let (sign, amount) = match value.chars().next() {
                Some(sign @ ('+' | '-')) => (sign, &value[1..]),
                _ => ('=', value),
            };
            let measure = |have: u64, want: u64| match sign {
                '+' => have > want,
                '-' => have < want,
                _ => have == want,
            };
            let keep: Test<'_> = match test.as_str() {
                "-name" => Box::new(|p, _| fits(last(p), value)),
                "-iname" => Box::new(|p, _| fits(&last(p).to_lowercase(), &value.to_lowercase())),
                "-type" if value == "f" => {
                    Box::new(|_, n| matches!(n.kind, Kind::File(_) | Kind::Pack(_)))
                }
                "-type" if value == "d" => Box::new(|_, n| n.is_folder()),
                "-type" if value == "l" => Box::new(|_, n| matches!(n.kind, Kind::Link(_))),
                "-user" => Box::new(|_, n| n.owner == value),
                "-size" => {
                    let want = bytes(amount).ok_or_else(wrong)?;
                    Box::new(move |_, n| !n.is_folder() && measure(n.size(), want))
                }
                "-mtime" => {
                    let want = amount.parse().map_err(|_| wrong())?;
                    Box::new(move |_, n| measure(n.age.into(), want))
                }
                _ => return Err(wrong()),
            };
            all.retain(|p| self.nodes.get(p).is_some_and(|n| keep(p, n)));
        }
        if delete {
            let many = all.len();
            for path in all.iter().rev() {
                if *path == start {
                    continue;
                }
                self.room_for(path)?;
                if self.inside(path).next().is_some() {
                    let what = format!("cannot delete '{}': Directory not empty", self.word(path));
                    return Err(Out::fail(what, None));
                }
                self.take(path);
            }
            let note = (many > 0).then(|| Note::Gone(many.to_string()));
            return Ok(Out {
                note,
                ..Out::default()
            });
        }
        let begin = from.trim_end_matches('/');
        let below = if start == "/" { "" } else { start.as_str() };
        let shown = all.iter().map(|p| match p.strip_prefix(below) {
            Some("" | "/") => from.to_owned(),
            Some(rest) => format!("{begin}{rest}"),
            None => p.clone(),
        });
        let mut out = Out::say(joined(shown));
        for path in &shut {
            out.err
                .push_str(&format!("'{}': Permission denied\n", self.word(path)));
        }
        out.bad = !shut.is_empty();
        Ok(out)
    }

    fn du(&self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "shac", "d")?;
        let here = [".".to_owned()];
        let rest = if flags.rest.is_empty() {
            &here[..]
        } else {
            &flags.rest
        };
        let size = |path: &str| {
            let weight = self.weight(path);
            if flags.has('h') {
                human(weight)
            } else {
                weight.div_ceil(1024).to_string()
            }
        };
        let mut lines = Vec::new();
        for word in rest {
            let (path, _) = self.there("cannot access", word)?;
            if !flags.has('s') {
                let depth = |p: &str| p.matches('/').count() - usize::from(p == "/");
                let most = flags
                    .get('d')
                    .and_then(|d| d.parse::<usize>().ok())
                    .unwrap_or(99);
                let mut inner = self.deep(&path, true);
                inner.retain(|p| {
                    *p != path
                        && depth(p) - depth(&path) <= most
                        && (flags.has('a') || self.nodes.get(p).is_some_and(Node::is_folder))
                });
                lines.extend(
                    inner
                        .iter()
                        .map(|p| format!("{}\t{}", size(p), self.word(p))),
                );
            }
            lines.push(format!("{}\t{word}", size(&path)));
        }
        Ok(Out::say(joined(lines)))
    }

    fn df(&self) -> Out {
        let whole = self.disk.unwrap_or(20 << 30);
        let taken = self.taken().min(whole);
        let share = (taken * 100).div_ceil(whole.max(1));
        let (size, used, free) = (human(whole), human(taken), human(whole - taken));
        let mut out = format!(
            "Filesystem  Size  Used Avail Use% Mounted on\n/dev/sda1  {size:>5} {used:>5} {free:>5} {share:>3}% /\n"
        );
        for (at, mount) in &self.mounts {
            let size = match self.nodes.get(&mount.disk).map(|n| &n.kind) {
                Some(Kind::Disk { size, .. }) => *size,
                _ => 0,
            };
            let taken = self.weight(at);
            let share = (taken * 100).div_ceil(size.max(1));
            let (free, used) = (human(size.saturating_sub(taken)), human(taken));
            let (disk, size) = (&mount.disk, human(size));
            out.push_str(&format!(
                "{disk}  {size:>5} {used:>5} {free:>5} {share:>3}% {at}\n"
            ));
        }
        Out::say(out)
    }

    fn tar(&mut self, words: &[String]) -> Result<Out, Out> {
        let Some((how, rest)) = words.split_first() else {
            return Err(operand());
        };
        // `-C folder` says where to unpack.
        let mut into = self.at.clone();
        let mut names = Vec::new();
        let mut rest = rest.iter();
        while let Some(word) = rest.next() {
            if word == "-C" {
                let (path, _) = self.there("", rest.next().map_or("", String::as_str))?;
                into = self.real(&path);
            } else {
                names.push(word.clone());
            }
        }
        let Some((pack, names)) = names.split_first() else {
            return Err(operand());
        };
        let path = self.real(&self.path(pack));
        let how = how.trim_start_matches('-');
        if how.contains('c') {
            let mut all = BTreeMap::new();
            for word in names {
                let (from, _) = self.there("", word)?;
                for one in self.deep(&from, true) {
                    let Some(node) = self.nodes.get(&one) else {
                        continue;
                    };
                    if !self.may(node, 4) {
                        return Err(self.denied(&one, 4));
                    }
                    let name = format!("{}{}", word.trim_matches('/'), &one[from.len()..]);
                    match &node.kind {
                        Kind::File(text) => all.insert(name, text.clone()),
                        Kind::Folder => all.insert(format!("{name}/"), String::new()),
                        _ => None,
                    };
                }
            }
            if all.is_empty() {
                return Err(Out::fail(
                    "Cowardly refusing to create an empty archive",
                    None,
                ));
            }
            self.room_for(&path)?;
            self.lay(&path, Kind::Pack(all));
            return Ok(Out::note(Note::Packed(last(&path).to_owned())));
        }
        let (_, node) = self.there("", pack)?;
        let Kind::Pack(all) = &node.kind else {
            return Err(Out::fail("This does not look like a tar archive", None));
        };
        if !self.may(node, 4) {
            return Err(self.denied(&path, 4));
        }
        let all = all.clone();
        if how.contains('t') {
            return Ok(Out::say(joined(all.into_keys())));
        }
        if !how.contains('x') {
            return Err(Out::fail(
                "You must specify one of the '-ctx' options",
                None,
            ));
        }
        for (name, text) in all {
            let at = format!(
                "{}/{}",
                into.trim_end_matches('/'),
                name.trim_end_matches('/')
            );
            let mut missing = Vec::new();
            let mut folder = above(&at);
            while !self.nodes.contains_key(folder) {
                missing.push(folder.to_owned());
                folder = above(folder);
            }
            for one in missing.iter().rev() {
                self.room_for(one)?;
                self.lay(one, Kind::Folder);
            }
            self.room_for(&at)?;
            if name.ends_with('/') {
                if !self.nodes.contains_key(&at) {
                    self.lay(&at, Kind::Folder);
                }
            } else {
                self.lay(&at, Kind::File(text));
            }
        }
        Ok(Out::note(Note::Unpacked(last(&path).to_owned())))
    }

    fn tee(&mut self, words: &[String], given: Option<String>) -> Result<Out, Out> {
        let flags = Flags::of(words, "a", "")?;
        let text = given.unwrap_or_default();
        let mut note = None;
        for word in &flags.rest {
            let path = self.path(word);
            if path == "/dev/null" {
                continue;
            }
            self.open(&path, flags.has('a'))?;
            self.append(&path, &text);
            let name = last(&path).to_owned();
            note = Some(if flags.has('a') {
                Note::Added(name)
            } else {
                Note::Wrote(name)
            });
        }
        Ok(Out {
            out: text,
            note,
            ..Out::default()
        })
    }

    /// `s/old/new/`, `/word/d`, `3p` with `-n`, and `-i` for the file itself.
    fn sed(&mut self, words: &[String], given: Option<String>) -> Result<Out, Out> {
        let flags = Flags::of(words, "in", "")?;
        let Some((script, files)) = flags.rest.split_first() else {
            return Err(operand());
        };
        let unknown = || {
            Out::fail(
                format!("unknown command: '{script}'"),
                Some(Note::Unknown("sed".into())),
            )
        };
        let change = |text: &str| -> Option<String> {
            if let Some(rest) = script.strip_prefix('s') {
                let sign = rest.chars().next()?;
                let mut parts = rest[sign.len_utf8()..].split(sign);
                let (old, new, all) = (parts.next()?, parts.next()?, parts.next()? == "g");
                return Some(joined(text.lines().map(|l| replaced(l, old, new, all))));
            }
            if let Some(word) = script.strip_prefix('/').and_then(|s| s.strip_suffix("/d")) {
                return Some(joined(
                    text.lines()
                        .filter(|l| !found(l, word, false))
                        .map(String::from),
                ));
            }
            // `1a words` puts a line after the first.
            if let Some((nth, more)) = script.split_once('a')
                && let Ok(nth) = nth.parse::<usize>()
            {
                let mut all: Vec<String> = text.lines().map(String::from).collect();
                all.insert(nth.min(all.len()), more.trim_start().to_owned());
                return Some(joined(all));
            }
            let range = script.strip_suffix('p').filter(|_| flags.has('n'))?;
            let (from, to) = range.split_once(',').unwrap_or((range, range));
            let (from, to): (usize, usize) = (from.parse().ok()?, to.parse().ok()?);
            let lines = text.lines().skip(from.max(1) - 1);
            Some(joined(
                lines.take((to + 1).saturating_sub(from)).map(String::from),
            ))
        };
        if !flags.has('i') {
            let text = self.given(files, given)?;
            return change(&text).map(Out::say).ok_or_else(unknown);
        }
        let mut note = None;
        for word in files {
            let path = self.path(word);
            let text = change(&self.read(&path)?).ok_or_else(unknown)?;
            // It writes a new file and puts it in the place of the old one.
            self.room_for(&self.real(&path))?;
            if let Some(node) = self.nodes.get_mut(&self.real(&path)) {
                (node.kind, node.age) = (Kind::File(text), 0);
            }
            note = Some(Note::Changed(last(&path).to_owned()));
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    /// The text of the files, or what came through the pipe.
    fn given(&self, files: &[String], given: Option<String>) -> Result<String, Out> {
        if files.is_empty() {
            return given.ok_or_else(|| Out::fail("no file and nothing in the pipe", None));
        }
        files
            .iter()
            .map(|word| self.read(&self.path(word)))
            .collect()
    }

    /// The commands that read text and print text.
    fn text(&self, name: &str, words: &[String], given: Option<String>) -> Result<Out, Out> {
        let (known, valued) = match name {
            "head" | "tail" => ("f", "n"),
            "grep" => ("ivcnrElowq", ""),
            "sort" => ("nru", "kt"),
            "uniq" => ("cd", ""),
            "wc" => ("lwc", ""),
            "cut" => ("", "dfc"),
            "tr" => ("ds", ""),
            _ => ("n", ""),
        };
        let mut flags = Flags::of(words, known, valued)?;
        if name == "grep" {
            return self.grep(&mut flags, given);
        }
        if name == "tr" {
            let text = given.unwrap_or_default();
            let (from, to) = match flags.rest.as_slice() {
                [from] if flags.has('d') || flags.has('s') => (signs(from), Vec::new()),
                [from, to] => (signs(from), signs(to)),
                _ => return Err(operand()),
            };
            let mut before = None;
            let turned = text.chars().filter_map(|c| {
                let nth = from.iter().position(|f| *f == c);
                let new = match nth {
                    Some(_) if flags.has('d') => return None,
                    Some(nth) if !to.is_empty() => to.get(nth).or(to.last()).copied().unwrap_or(c),
                    _ => c,
                };
                let twice = flags.has('s') && nth.is_some() && before == Some(new);
                before = Some(new);
                (!twice).then_some(new)
            });
            return Ok(Out::say(turned.collect::<String>()));
        }
        let text = self.given(&flags.rest, given)?;
        let lines: Vec<&str> = text.lines().collect();
        let many = |flags: &Flags| flags.get('n').unwrap_or("10").parse::<usize>();
        let wrong = |_| Out::fail("invalid number of lines", None);
        let out = match name {
            "head" => joined(
                lines
                    .iter()
                    .take(many(&flags).map_err(wrong)?)
                    .map(|l| (*l).to_owned()),
            ),
            "tail" => {
                // `-n +2` begins with the second line.
                let from = match flags.get('n').and_then(|n| n.strip_prefix('+')) {
                    Some(from) => from.parse::<usize>().map_err(wrong)?.max(1) - 1,
                    None => lines.len().saturating_sub(many(&flags).map_err(wrong)?),
                };
                joined(lines.iter().skip(from).map(|l| (*l).to_owned()))
            }
            "sort" => {
                let mut lines: Vec<String> = lines.iter().map(|l| (*l).to_owned()).collect();
                let nth = flags
                    .get('k')
                    .map(|k| k.trim_end_matches(|c: char| !c.is_ascii_digit()));
                let nth = nth.and_then(|k| k.split(',').next()?.parse::<usize>().ok());
                let by = flags.get('t').and_then(|t| t.chars().next());
                let key = |line: &str| -> String {
                    match (nth, by) {
                        (Some(nth), Some(by)) => line
                            .split(by)
                            .skip(nth.max(1) - 1)
                            .collect::<Vec<_>>()
                            .join(" "),
                        (Some(nth), None) => line
                            .split_whitespace()
                            .skip(nth.max(1) - 1)
                            .collect::<Vec<_>>()
                            .join(" "),
                        _ => line.to_owned(),
                    }
                };
                let numbers = flags.has('n') || flags.get('k').is_some_and(|k| k.contains('n'));
                let turned = flags.has('r') || flags.get('k').is_some_and(|k| k.contains('r'));
                lines.sort_by(|a, b| {
                    let (x, y) = (key(a), key(b));
                    let order = if numbers {
                        number(&x).cmp(&number(&y))
                    } else {
                        x.cmp(&y)
                    };
                    let order = order.then_with(|| a.cmp(b));
                    if turned { order.reverse() } else { order }
                });
                if flags.has('u') {
                    lines.dedup();
                }
                joined(lines)
            }
            "uniq" => {
                let mut all: Vec<(usize, &str)> = Vec::new();
                for line in lines {
                    match all.last_mut() {
                        Some((n, before)) if *before == line => *n += 1,
                        _ => all.push((1, line)),
                    }
                }
                let all = all.into_iter().filter(|(n, _)| !flags.has('d') || *n > 1);
                joined(all.map(|(n, l)| {
                    if flags.has('c') {
                        format!("{n:>7} {l}")
                    } else {
                        l.to_owned()
                    }
                }))
            }
            "wc" => {
                let counts = [
                    ('l', lines.len()),
                    ('w', text.split_whitespace().count()),
                    ('c', text.len()),
                ];
                let any = counts.iter().any(|(l, _)| flags.has(*l));
                let mut row: Vec<String> = counts
                    .iter()
                    .filter(|(l, _)| !any || flags.has(*l))
                    .map(|(_, n)| n.to_string())
                    .collect();
                if let [file] = flags.rest.as_slice() {
                    row.push(file.clone());
                }
                joined([row.join(" ")])
            }
            "cut" => {
                let by = flags
                    .get('d')
                    .and_then(|d| d.chars().next())
                    .unwrap_or('\t');
                let (list, letters) = match (flags.get('f'), flags.get('c')) {
                    (Some(list), _) => (list, false),
                    (None, Some(list)) => (list, true),
                    _ => return Err(Out::fail("you must specify a list of fields", None)),
                };
                let wanted = |nth: usize| {
                    list.split(',').any(|part| match part.split_once('-') {
                        Some((from, to)) => {
                            from.parse().unwrap_or(1) <= nth
                                && nth <= to.parse().unwrap_or(usize::MAX)
                        }
                        None => part.parse() == Ok(nth),
                    })
                };
                joined(lines.iter().map(|line| {
                    if letters {
                        let signs = line.chars().enumerate();
                        return signs
                            .filter(|(n, _)| wanted(n + 1))
                            .map(|(_, c)| c)
                            .collect();
                    }
                    if !line.contains(by) {
                        return (*line).to_owned();
                    }
                    let parts = line.split(by).enumerate().filter(|(n, _)| wanted(n + 1));
                    parts
                        .map(|(_, p)| p)
                        .collect::<Vec<_>>()
                        .join(&by.to_string())
                }))
            }
            _ if flags.has('n') => joined(
                lines
                    .iter()
                    .enumerate()
                    .map(|(n, l)| format!("{:>6}  {l}", n + 1)),
            ),
            _ => text,
        };
        Ok(Out::say(out))
    }

    fn grep(&self, flags: &mut Flags, given: Option<String>) -> Result<Out, Out> {
        if flags.rest.is_empty() {
            return Err(operand());
        }
        let mut pattern = flags.rest.remove(0);
        if flags.has('E') {
            pattern = pattern.replace('|', "\\|");
        }
        // Each text with the name it is shown under.
        let mut texts = Vec::new();
        let mut err = String::new();
        if flags.has('r') {
            let from = flags.rest.first().map_or(".", String::as_str);
            let (start, _) = self.there("", from)?;
            let below = start.trim_end_matches('/');
            for path in self.deep(&start, true) {
                if !self
                    .nodes
                    .get(&path)
                    .is_some_and(|n| matches!(n.kind, Kind::File(_)))
                {
                    continue;
                }
                match self.read(&path) {
                    Ok(text) => {
                        let rest = path.strip_prefix(below).unwrap_or(&path);
                        texts.push((format!("{}{rest}", from.trim_end_matches('/')), text));
                    }
                    Err(out) => err.push_str(&out.err),
                }
            }
        } else if flags.rest.is_empty() {
            texts.push((String::new(), self.given(&[], given)?));
        } else {
            for word in &flags.rest {
                match self.read(&self.path(word)) {
                    Ok(text) => texts.push((word.clone(), text)),
                    Err(out) if flags.rest.len() == 1 => return Err(out),
                    Err(out) => err.push_str(&out.err),
                }
            }
        }
        let named = flags.has('r') || flags.rest.len() > 1;
        let (mut lines, mut any) = (Vec::new(), false);
        for (name, text) in &texts {
            let hits = text.lines().enumerate();
            let hits = hits.filter(|(_, l)| found(l, &pattern, flags.has('i')) != flags.has('v'));
            let hits: Vec<(usize, &str)> = hits.collect();
            any |= !hits.is_empty();
            let before = if named {
                format!("{name}:")
            } else {
                String::new()
            };
            if flags.has('l') {
                if !hits.is_empty() {
                    lines.push(name.clone());
                }
            } else if flags.has('c') {
                lines.push(format!("{before}{}", hits.len()));
            } else {
                lines.extend(hits.iter().map(|(nth, line)| {
                    if flags.has('n') {
                        format!("{before}{}:{line}", nth + 1)
                    } else {
                        format!("{before}{line}")
                    }
                }));
            }
        }
        Ok(Out {
            out: if flags.has('q') {
                String::new()
            } else {
                joined(lines)
            },
            err,
            bad: !any,
            ..Out::default()
        })
    }
}

/// `a-z` as all its letters.
fn signs(word: &str) -> Vec<char> {
    let word = word
        .replace("\\n", "\n")
        .replace("[:upper:]", "A-Z")
        .replace("[:lower:]", "a-z");
    let all: Vec<char> = word.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < all.len() {
        if at + 2 < all.len() && all[at + 1] == '-' {
            out.extend(all[at]..=all[at + 2]);
            at += 3;
        } else {
            out.push(all[at]);
            at += 1;
        }
    }
    out
}

/// A line with one word in the place of another. `^` at the front means the beginning.
pub(crate) fn replaced(line: &str, old: &str, new: &str, all: bool) -> String {
    let old = old.replace("\\.", ".").replace("\\/", "/");
    if let Some(old) = old.strip_prefix('^') {
        return match line.strip_prefix(old) {
            Some(rest) => format!("{new}{rest}"),
            None => line.to_owned(),
        };
    }
    // `port=.*` takes everything up to the end.
    if let Some(old) = old.strip_suffix(".*") {
        return match line.find(old) {
            Some(at) => format!("{}{new}", &line[..at]),
            None => line.to_owned(),
        };
    }
    if old.is_empty() {
        line.to_owned()
    } else if all {
        line.replace(&old, new)
    } else {
        line.replacen(&old, new, 1)
    }
}

/// A mode after `640` or `u+x,o-r`.
fn changed(how: &str, mut mode: u16, folder: bool) -> Option<u16> {
    if how.chars().all(|c| c.is_ascii_digit()) {
        return u16::from_str_radix(how, 8).ok().filter(|m| *m <= 0o777);
    }
    for part in how.split(',') {
        let at = part.find(['+', '-', '='])?;
        let (who, what) = part.split_at(at);
        let who = if who.is_empty() || who.contains('a') {
            "ugo"
        } else {
            who
        };
        let mut bits = 0;
        for letter in what[1..].chars() {
            bits |= match letter {
                'r' => 4,
                'w' => 2,
                'x' => 1,
                // Only where going through makes sense.
                'X' if folder || mode & 0o111 != 0 => 1,
                'X' => 0,
                _ => return None,
            };
        }
        for one in who.chars() {
            let shift = match one {
                'u' => 6,
                'g' => 3,
                'o' => 0,
                _ => return None,
            };
            mode = match &what[..1] {
                "+" => mode | bits << shift,
                "-" => mode & !(bits << shift),
                _ => mode & !(7 << shift) | bits << shift,
            };
        }
    }
    Some(mode)
}
