//! Three places for files: the folder, the index and the last commit.

use std::collections::BTreeMap;

/// A place with files in it, and what stands in them.
pub type Shelf = BTreeMap<String, String>;

/// The folder and the index. The third place is the commit one stands on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Files {
    pub folder: Shelf,
    pub index: Shelf,
}

/// How a file differs between two places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    New,
    Changed,
    Gone,
}

impl Change {
    fn letter(self) -> char {
        match self {
            Self::New => 'A',
            Self::Changed => 'M',
            Self::Gone => 'D',
        }
    }
}

fn changes(from: &Shelf, to: &Shelf) -> BTreeMap<String, Change> {
    let gone = from.keys().filter(|k| !to.contains_key(*k));
    let gone = gone.map(|k| (k.clone(), Change::Gone));
    let rest = to.iter().filter_map(|(k, v)| match from.get(k) {
        None => Some((k.clone(), Change::New)),
        Some(old) if old != v => Some((k.clone(), Change::Changed)),
        Some(_) => None,
    });
    gone.chain(rest).collect()
}

impl Files {
    /// Whether `.gitignore` names it.
    pub(crate) fn ignored(&self, name: &str) -> bool {
        let rules = self.folder.get(".gitignore");
        rules.is_some_and(|r| {
            r.lines().any(|rule| {
                rule == name
                    || rule
                        .strip_prefix('*')
                        .is_some_and(|end| name.ends_with(end))
            })
        })
    }

    /// Whether nothing waits for a commit.
    pub(crate) fn nothing_staged(&self, last: &Shelf) -> bool {
        changes(last, &self.index).is_empty()
    }

    /// What differs, in two columns as `git status --short` has them.
    pub(crate) fn status(&self, last: &Shelf) -> Vec<String> {
        let (staged, open) = (
            changes(last, &self.index),
            changes(&self.index, &self.folder),
        );
        let mut names: Vec<&String> = staged.keys().chain(open.keys()).collect();
        names.sort();
        names.dedup();
        let line = |name: &String| {
            let left = staged.get(name).map_or(' ', |c| c.letter());
            match open.get(name) {
                // Git does not know it: neither here nor there.
                Some(Change::New) if left == ' ' => {
                    (!self.ignored(name)).then(|| format!("?? {name}"))
                }
                Some(Change::New) => Some(format!("{left}  {name}")),
                change => {
                    let right = change.map_or(' ', |c| c.letter());
                    Some(format!("{left}{right} {name}"))
                }
            }
        };
        names.into_iter().filter_map(line).collect()
    }

    /// Lays a file, or all of them, into the index. What is not there says its name.
    pub(crate) fn add(&mut self, which: &[&str]) -> Result<(), String> {
        let all = which.iter().any(|w| matches!(*w, "." | "-A" | "--all"));
        let mut names: Vec<String> = Vec::new();
        if all {
            let new = |name: &&String| self.index.contains_key(*name) || !self.ignored(name);
            names.extend(self.folder.keys().filter(new).cloned());
            let gone = self.index.keys().filter(|k| !self.folder.contains_key(*k));
            names.extend(gone.cloned());
        }
        for name in which
            .iter()
            .filter(|w| !matches!(**w, "." | "-A" | "--all"))
        {
            if !self.folder.contains_key(*name) && !self.index.contains_key(*name) {
                return Err((*name).to_owned());
            }
            names.push((*name).to_owned());
        }
        for name in names {
            match self.folder.get(&name) {
                Some(text) => self.index.insert(name, text.clone()),
                None => self.index.remove(&name),
            };
        }
        Ok(())
    }

    /// Everything Git knows already, for `git commit -a`.
    pub(crate) fn add_known(&mut self) {
        for name in self.index.keys().cloned().collect::<Vec<_>>() {
            match self.folder.get(&name) {
                Some(text) => self.index.insert(name, text.clone()),
                None => self.index.remove(&name),
            };
        }
    }

    /// The lines that differ, as `git diff` shows them.
    pub(crate) fn diff(&self, last: &Shelf, staged: bool) -> Vec<String> {
        let (from, to) = if staged {
            (last, &self.index)
        } else {
            (&self.index, &self.folder)
        };
        let mut said = Vec::new();
        for (name, change) in changes(from, to) {
            if !staged && change == Change::New {
                continue;
            }
            said.push(format!("diff --git a/{name} b/{name}"));
            let text = |shelf: &Shelf| shelf.get(&name).cloned().unwrap_or_default();
            let (old, new) = (text(from), text(to));
            let gone = old.lines().filter(|l| !new.lines().any(|n| n == *l));
            said.extend(gone.map(|l| format!("-{l}")));
            let fresh = new.lines().filter(|l| !old.lines().any(|o| o == *l));
            said.extend(fresh.map(|l| format!("+{l}")));
        }
        said
    }
}
