//! What is typed, and what happens then.

use std::collections::{BTreeMap, BTreeSet};

use crate::files::{Files, Shelf};
use crate::model::{Act, Clash, Commit, Head, Kind, Mark, Repo, Search, Way};
use crate::replay::{Journey, three};

/// What happened, for the one sentence under the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    Committed {
        at: usize,
        on: Option<String>,
    },
    Amended {
        old: usize,
        new: usize,
    },
    Branched(String),
    Switched(String),
    Detached(usize),
    Forward {
        branch: String,
        by: usize,
    },
    Merged {
        at: usize,
        from: String,
    },
    UpToDate,
    Copied {
        count: usize,
        onto: usize,
    },
    Moved {
        to: usize,
        left: usize,
    },
    Reverted {
        old: usize,
        new: usize,
    },
    Tagged(String),
    Deleted(String),
    Cloned,
    Fetched(usize),
    Pushed(usize),
    Staged(usize),
    Unstaged(String),
    Restored(String),
    Forgotten(String),
    Written(String),
    Searching {
        at: usize,
        left: usize,
    },
    Found(usize),
    SearchOver,
    /// Both sides have changed this file.
    Clashed(String),
    /// The answer to it is given.
    Settled(String),
    /// The merge was called off.
    Aborted,
    /// The list of a rebase is open.
    Listed,
    Stashed(usize),
    Unstashed {
        kept: bool,
    },
    Dropped,
    /// The work of this branch lies in the index.
    Squashed(String),
}

/// Why nothing happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Oops {
    /// This small Git does not know it.
    Unknown(String),
    NoSuch(String),
    Exists(String),
    NotMerged(String),
    StandingOn(String),
    NothingStaged,
    NoServer,
    /// The server has something that is missing here.
    Rejected,
    /// The server has changed since it was last asked.
    Stale,
    /// Something belongs behind it.
    Needs(&'static str),
    NoFile(String),
    NoSearch,
    /// There is no branch to push from.
    NoBranch,
    /// Work that is not saved would be lost.
    InTheWay(String),
    NothingToStash,
    NoStash,
    /// There is nothing to go on with.
    NothingWaits,
    /// The first line of the list has nothing above it to melt into.
    NothingAbove,
    /// The list is open and takes only its own words.
    Editing,
    /// A merge waits for an answer first.
    MidMerge,
    /// The marks of the conflict are still in the file.
    MarksLeft(String),
    /// This file has no answer yet.
    Unsettled(String),
}

/// The answer to a command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    /// What Git itself would print.
    pub lines: Vec<String>,
    pub told: Vec<Told>,
}

impl Said {
    pub(crate) fn told(what: Told) -> Self {
        Self {
            lines: Vec::new(),
            told: vec![what],
        }
    }

    pub(crate) fn lines(lines: Vec<String>) -> Self {
        Self {
            lines,
            told: Vec::new(),
        }
    }
}

pub(crate) type Answer = Result<Said, Oops>;

/// Splits a line as a shell does, without the quotes.
fn split(line: &str) -> Vec<String> {
    let (mut out, mut word, mut open, mut within) = (Vec::new(), String::new(), None, false);
    for sign in line.chars() {
        // `C3'` is the name of a copy.
        let copy = word.strip_prefix(['C', 'c']);
        let copy = copy.is_some_and(|n| n.starts_with(|d: char| d.is_ascii_digit()));
        match (sign, open) {
            ('\'', None) if copy => word.push(sign),
            ('\'' | '"', None) => (open, within) = (Some(sign), true),
            (_, Some(quote)) if sign == quote => open = None,
            (_, None) if sign.is_whitespace() => {
                if within {
                    out.push(std::mem::take(&mut word));
                }
                within = false;
            }
            // `echo a>b` is three words.
            ('>', None) => {
                if within && word != ">" {
                    out.push(std::mem::take(&mut word));
                }
                word.push('>');
                within = true;
            }
            _ => {
                if open.is_none() && within && word.starts_with('>') {
                    out.push(std::mem::take(&mut word));
                }
                word.push(sign);
                within = true;
            }
        }
    }
    if within {
        out.push(word);
    }
    out
}

/// The words of a command, sorted into flags, values and the rest.
pub(crate) struct Words<'a> {
    flags: BTreeSet<&'a str>,
    pub(crate) message: Option<&'a str>,
    pub(crate) rest: Vec<&'a str>,
}

impl<'a> Words<'a> {
    fn read(all: &'a [String]) -> Self {
        let mut out = Self {
            flags: BTreeSet::new(),
            message: None,
            rest: Vec::new(),
        };
        let mut all = all.iter().map(String::as_str);
        while let Some(word) = all.next() {
            match word {
                "-m" | "--message" => out.message = Some(all.next().unwrap_or_default()),
                "-am" => {
                    out.flags.insert("-a");
                    out.message = Some(all.next().unwrap_or_default());
                }
                "--" => out.rest.extend(all.by_ref()),
                "-" => out.rest.push(word),
                _ if word.starts_with('-') => {
                    out.flags.insert(word);
                }
                _ => out.rest.push(word),
            }
        }
        out
    }

    pub(crate) fn has(&self, any: &[&str]) -> bool {
        any.iter().any(|f| self.flags.contains(f))
    }

    /// A flag that is not known here would be silently wrong.
    pub(crate) fn only(&self, known: &[&str]) -> Result<(), Oops> {
        match self.flags.iter().find(|f| !known.contains(f)) {
            Some(other) => Err(Oops::Unknown((*other).to_owned())),
            None => Ok(()),
        }
    }
}

impl Repo {
    /// Does what the line says, or nothing at all.
    ///
    /// # Errors
    /// When Git would refuse too, or when this small one does not know the command.
    pub fn run(&mut self, line: &str) -> Answer {
        let mut next = self.clone();
        let said = next.obey(line)?;
        *self = next;
        Ok(said)
    }

    /// A repository to begin with. Beside the commands there are words for what others have done:
    /// `files` opens the three places, `others main 2` is work of colleagues on the server, and
    /// `broken C4` names the commit that a search is to find.
    ///
    /// # Errors
    /// When one of the lines cannot be done.
    pub fn begin<'a>(lines: impl IntoIterator<Item = &'a str>) -> Result<Self, Oops> {
        let mut repo = Self::default();
        repo.meanwhile(lines)?;
        Ok(repo)
    }

    /// The same for something that happens later, between two steps of a lesson.
    ///
    /// # Errors
    /// When one of the lines cannot be done.
    pub fn meanwhile<'a>(&mut self, lines: impl IntoIterator<Item = &'a str>) -> Result<(), Oops> {
        for line in lines {
            match line.split(' ').collect::<Vec<_>>().as_slice() {
                ["files"] => {
                    self.files = Some(crate::Files::default());
                    self.commits.clear();
                    self.here.clear();
                    self.branches.clear();
                    self.diary.clear();
                }
                ["others", branch, count] => {
                    let count = count.parse().map_err(|_| Oops::Unknown(line.to_owned()))?;
                    self.others(branch, count)?;
                }
                ["broken", name] => self.broken = Some(self.at_word(name)?),
                _ => {
                    self.run(line)?;
                }
            }
        }
        Ok(())
    }

    fn obey(&mut self, line: &str) -> Answer {
        let words = split(line);
        let Some((program, rest)) = words.split_first() else {
            return Ok(Said::default());
        };
        if self.todo.is_some() {
            return self.edit(&words);
        }
        if program != "git" {
            return self
                .shell(program, rest)
                .ok_or_else(|| Oops::Unknown(line.trim().into()))?;
        }
        let Some((verb, rest)) = rest.split_first() else {
            return Err(Oops::Needs("git status"));
        };
        let w = Words::read(rest);
        if self.clash.is_some() {
            match verb.as_str() {
                "merge" | "rebase" | "cherry-pick" if w.has(&["--abort"]) => {
                    let own = self.clash.as_ref().and_then(Clash::abort);
                    if own != Some(format!("git {verb} --abort").as_str()) {
                        return Err(Oops::MidMerge);
                    }
                    return Ok(self.call_off());
                }
                "rebase" | "cherry-pick" if w.has(&["--continue"]) => return self.go_on(verb),
                "rebase" | "cherry-pick" if w.has(&["--skip"]) => return self.skip(verb),
                "checkout" if w.has(&["--ours", "--theirs"]) => return self.take_side(&w),
                "switch" | "checkout" | "merge" | "rebase" | "cherry-pick" | "revert" | "pull"
                | "stash" => {
                    return Err(Oops::MidMerge);
                }
                "reset" => {
                    if self
                        .clash
                        .as_ref()
                        .is_some_and(|c| !matches!(c.way, Way::Merge | Way::Stash))
                    {
                        return Err(Oops::MidMerge);
                    }
                    self.clash = None;
                }
                _ => {}
            }
        }
        match verb.as_str() {
            "commit" => self.commit(&w),
            "branch" => self.branch(&w),
            "switch" => self.switch(&w, &["-c", "--create"]),
            "checkout" => self.switch(&w, &["-b"]),
            "merge" => self.merge(&w),
            "rebase" => self.rebase(&w),
            "cherry-pick" => self.cherry_pick(&w),
            "reset" => self.reset(&w),
            "revert" => self.revert(&w),
            "tag" => self.tag(&w),
            "clone" => self.clone_it(),
            "fetch" => self.fetch(&w),
            "pull" => self.pull(&w),
            "push" => self.push(&w),
            "bisect" => self.bisect(&w),
            "log" => Ok(Said::lines(self.log(&w)?)),
            "reflog" => Ok(Said::lines(self.reflog())),
            "status" => Ok(Said::lines(self.status())),
            "add" => self.add(&w),
            "restore" => self.restore(&w),
            "rm" => self.forget(&w),
            "stash" => self.stash(&w),
            "blame" => self.blame(&w),
            "diff" => {
                w.only(&["--staged", "--cached"])?;
                let last = self.last();
                let files = self
                    .files
                    .as_ref()
                    .ok_or(Oops::Unknown("git diff".into()))?;
                let staged = w.has(&["--staged", "--cached"]);
                Ok(Said::lines(files.diff(&last, staged)))
            }
            _ => Err(Oops::Unknown(format!("git {verb}"))),
        }
    }

    /// The few commands beside Git: writing a file, looking, and the test of a search.
    fn shell(&mut self, program: &str, rest: &[String]) -> Option<Answer> {
        if program == "./test.sh" {
            let broken = self.broken?;
            let bad = self.past(self.at()).contains(&broken);
            let said = if bad { "FAILED" } else { "passed" };
            return Some(Ok(Said::lines(vec![said.into()])));
        }
        let files = self.files.as_mut()?;
        let words: Vec<&str> = rest.iter().map(String::as_str).collect();
        match (program, words.as_slice()) {
            ("echo", [text @ .., arrow @ (">" | ">>"), name]) => {
                let mut line = text.join(" ");
                line.push('\n');
                let file = files.folder.entry((*name).to_owned()).or_default();
                if *arrow == ">" {
                    file.clear();
                }
                // The second arrow of `>>` may have come as a word of its own.
                file.push_str(line.strip_suffix(" >\n").unwrap_or(&line));
                Some(Ok(Said::told(Told::Written((*name).to_owned()))))
            }
            ("touch", names) if !names.is_empty() => {
                for name in names {
                    files.folder.entry((*name).to_owned()).or_default();
                }
                Some(Ok(Said::told(Told::Written(names.join(" ")))))
            }
            ("rm", [name]) => Some(match files.folder.remove(*name) {
                Some(_) => Ok(Said::told(Told::Written((*name).to_owned()))),
                None => Err(Oops::NoFile((*name).to_owned())),
            }),
            ("cat", [name]) => Some(match files.folder.get(*name) {
                Some(text) => Ok(Said::lines(text.lines().map(str::to_owned).collect())),
                None => Err(Oops::NoFile((*name).to_owned())),
            }),
            ("ls", []) => {
                let names = files.folder.keys().filter(|n| !n.starts_with('.'));
                Some(Ok(Said::lines(names.cloned().collect())))
            }
            _ => None,
        }
    }

    /// The files of the commit one stands on.
    pub(crate) fn last(&self) -> Shelf {
        self.commits
            .get(self.at())
            .map(|c| c.files.clone())
            .unwrap_or_default()
    }

    pub(crate) fn message(&self, at: usize) -> &str {
        self.commits.get(at).map_or("", |c| &c.message)
    }

    pub(crate) fn write(
        &mut self,
        parents: Vec<usize>,
        kind: Kind,
        message: &str,
        files: Shelf,
    ) -> usize {
        let on = match &self.head {
            Head::Branch(name) => name.clone(),
            Head::Commit(_) => String::new(),
        };
        self.commits.push(Commit {
            on,
            parents,
            kind,
            message: message.to_owned(),
            files,
        });
        self.here.insert(self.commits.len() - 1);
        self.commits.len() - 1
    }

    /// Moves `HEAD`, and the branch it is on, and writes it into the diary.
    pub(crate) fn go(&mut self, to: usize, why: String) {
        match &self.head {
            Head::Branch(name) => {
                self.branches.insert(name.clone(), to);
            }
            Head::Commit(_) => self.head = Head::Commit(to),
        }
        self.diary.push((to, why));
    }

    fn commit(&mut self, w: &Words) -> Answer {
        w.only(&["-a", "--all", "--amend", "--no-edit"])?;
        let here = self.at();
        let amend = w.has(&["--amend"]);
        if amend && self.commits.is_empty() {
            return Err(Oops::NoSuch("HEAD".into()));
        }
        let last = self.last();
        let mut files = last.clone();
        if let Some(own) = &mut self.files {
            if w.has(&["-a", "--all"]) {
                own.add_known();
            }
            if !amend && self.clash.is_none() && own.nothing_staged(&last) {
                return Err(Oops::NothingStaged);
            }
            files.clone_from(&own.index);
        }
        let old = self.message(here).to_owned();
        if let Some(clash) = self.clash.clone() {
            if let Some(open) = clash.files.keys().next() {
                return Err(Oops::Unsettled(open.clone()));
            }
            let own = format!("Merge branch '{}'", clash.word);
            let message = w.message.unwrap_or(&own);
            let at = self.write(vec![here, clash.with], Kind::Merge, message, files);
            self.go(at, format!("commit (merge): {message}"));
            self.clash = None;
            return Ok(Said::told(Told::Merged {
                at,
                from: clash.word,
            }));
        }
        if amend {
            let message = w.message.unwrap_or(&old);
            let parents = self.commits.get(here).map(|c| c.parents.clone());
            let new = self.write(
                parents.unwrap_or_default(),
                Kind::Amend(here),
                message,
                files,
            );
            self.go(new, format!("commit (amend): {message}"));
            return Ok(Said::told(Told::Amended { old: here, new }));
        }
        let squash = self.squash.take();
        let own = squash.as_ref().map(|(_, word)| format!("All of {word}"));
        let message = w.message.or(own.as_deref()).unwrap_or("work");
        let kind = squash.map_or(Kind::Own, |(of, _)| Kind::Squash(of));
        let parents = if self.commits.is_empty() {
            Vec::new()
        } else {
            vec![here]
        };
        let at = self.write(parents, kind, message, files);
        self.go(at, format!("commit: {message}"));
        let on = match &self.head {
            Head::Branch(name) => Some(name.clone()),
            Head::Commit(_) => None,
        };
        let place = on.as_deref().unwrap_or("detached HEAD");
        Ok(Said {
            lines: vec![format!("[{place} {}] {message}", self.name(at))],
            told: vec![Told::Committed { at, on }],
        })
    }

    pub(crate) fn at_word(&self, word: &str) -> Result<usize, Oops> {
        self.find(word).ok_or_else(|| Oops::NoSuch(word.to_owned()))
    }

    fn branch(&mut self, w: &Words) -> Answer {
        w.only(&["-d", "--delete", "-D", "-f", "--force", "-a", "-r"])?;
        match w.rest.as_slice() {
            [] => {
                let here = |name: &str| self.head == Head::Branch(name.to_owned());
                let own = self.branches.keys().filter(|_| !w.has(&["-r"]));
                let own = own.map(|n| format!("{} {n}", if here(n) { "*" } else { " " }));
                let far = self.remotes.keys().filter(|_| w.has(&["-a", "-r"]));
                let far = far.map(|n| format!("  origin/{n}"));
                Ok(Said::lines(own.chain(far).collect()))
            }
            names if w.has(&["-d", "--delete", "-D"]) => {
                for name in names {
                    if self.head == Head::Branch((*name).to_owned()) {
                        return Err(Oops::StandingOn((*name).to_owned()));
                    }
                    let at = *self
                        .branches
                        .get(*name)
                        .ok_or(Oops::NoSuch((*name).into()))?;
                    if !w.has(&["-D"]) && !self.past(self.at()).contains(&at) {
                        return Err(Oops::NotMerged((*name).to_owned()));
                    }
                    self.branches.remove(*name);
                }
                Ok(Said::told(Told::Deleted(names.join(", "))))
            }
            [name, rest @ ..] => {
                let at = rest
                    .first()
                    .map_or(Ok(self.at()), |word| self.at_word(word))?;
                let force = w.has(&["-f", "--force"]);
                if force && self.head == Head::Branch((*name).to_owned()) {
                    return Err(Oops::StandingOn((*name).to_owned()));
                }
                if self.branches.contains_key(*name) && !force {
                    return Err(Oops::Exists((*name).to_owned()));
                }
                self.branches.insert((*name).to_owned(), at);
                Ok(Said::told(Told::Branched((*name).to_owned())))
            }
        }
    }

    fn switch(&mut self, w: &Words, create: &[&str]) -> Answer {
        let old = matches!(create, ["-b"]);
        let mut known = create.to_vec();
        known.extend(["--detach", "-d"]);
        w.only(&known)?;
        let from = self.head.clone();
        let mut said = Said::default();
        let [name, rest @ ..] = w.rest.as_slice() else {
            return Err(Oops::Needs("git switch main"));
        };
        let was = |head: &Head, repo: &Self| match head {
            Head::Branch(name) => name.clone(),
            Head::Commit(at) => repo.name(*at),
        };
        let told = if w.has(create) {
            if self.branches.contains_key(*name) {
                return Err(Oops::Exists((*name).to_owned()));
            }
            let at = rest
                .first()
                .map_or(Ok(self.at()), |word| self.at_word(word))?;
            self.branches.insert((*name).to_owned(), at);
            self.head = Head::Branch((*name).to_owned());
            said.lines
                .push(format!("Switched to a new branch '{name}'"));
            Told::Branched((*name).to_owned())
        } else if *name == "-" {
            self.head = self.before.clone().ok_or(Oops::NoSuch("-".into()))?;
            match &self.head {
                Head::Branch(name) => Told::Switched(name.clone()),
                Head::Commit(at) => Told::Detached(*at),
            }
        } else if self.branches.contains_key(*name) && !w.has(&["--detach", "-d"]) {
            self.head = Head::Branch((*name).to_owned());
            said.lines.push(format!("Switched to branch '{name}'"));
            Told::Switched((*name).to_owned())
        } else if let Some(at) = self
            .remotes
            .get(*name)
            .copied()
            .filter(|_| !w.has(&["--detach"]))
        {
            // A branch of that name on the server: Git makes one of our own.
            self.branches.insert((*name).to_owned(), at);
            self.head = Head::Branch((*name).to_owned());
            Told::Branched((*name).to_owned())
        } else {
            let at = self.at_word(name)?;
            if !old && !w.has(&["--detach", "-d"]) {
                return Err(Oops::Needs("git switch --detach"));
            }
            self.head = Head::Commit(at);
            Told::Detached(at)
        };
        let why = format!(
            "checkout: moving from {} to {}",
            was(&from, self),
            was(&self.head, self)
        );
        let to = self.at();
        let there = std::mem::replace(&mut self.head, from.clone());
        let files = self.take_along(to)?;
        self.head = there;
        self.files = files;
        self.diary.push((to, why));
        self.before = Some(from);
        said.told.push(told);
        Ok(said)
    }

    /// The folder shows the commit one stands on.
    pub(crate) fn lay_out(&mut self) {
        let last = self.last();
        if let Some(files) = &mut self.files {
            // What Git does not know it does not touch.
            files.folder = files.strange();
            files.folder.extend(last.clone());
            files.index = last;
        }
    }

    /// What is not saved goes along to another commit, unless that one has the file otherwise.
    fn take_along(&mut self, to: usize) -> Result<Option<Files>, Oops> {
        let Some(files) = &self.files else {
            return Ok(None);
        };
        let (last, there) = (self.last(), self.shelf_of(Some(to)));
        let mut out = Files {
            folder: there.clone(),
            index: there.clone(),
        };
        let names: BTreeSet<&String> = files
            .folder
            .keys()
            .chain(files.index.keys())
            .chain(last.keys())
            .collect();
        for name in names {
            let (was, laid, now) = (
                last.get(name),
                files.index.get(name),
                files.folder.get(name),
            );
            if was == laid && laid == now {
                continue;
            }
            if there.get(name) != was {
                return Err(Oops::InTheWay(name.clone()));
            }
            for (shelf, text) in [(&mut out.index, laid), (&mut out.folder, now)] {
                match text {
                    Some(text) => shelf.insert(name.clone(), text.clone()),
                    None => shelf.remove(name),
                };
            }
        }
        Ok(Some(out))
    }

    fn merge(&mut self, w: &Words) -> Answer {
        w.only(&["--no-ff", "--no-edit", "--ff-only", "--squash"])?;
        let [word] = w.rest.as_slice() else {
            return Err(Oops::Needs("git merge fix"));
        };
        let (here, there) = (self.at(), self.at_word(word)?);
        if self.past(here).contains(&there) {
            return Ok(Said {
                lines: vec!["Already up to date.".into()],
                told: vec![Told::UpToDate],
            });
        }
        if w.has(&["--squash"]) {
            return self.squash_in(there, word);
        }
        self.tidy()?;
        if self.past(there).contains(&here) && !w.has(&["--no-ff"]) {
            let by = self.past(there).difference(&self.past(here)).count();
            self.go(there, format!("merge {word}: Fast-forward"));
            self.lay_out();
            let branch = match &self.head {
                Head::Branch(name) => name.clone(),
                Head::Commit(_) => "HEAD".into(),
            };
            return Ok(Said {
                lines: vec!["Fast-forward".into()],
                told: vec![Told::Forward { branch, by }],
            });
        }
        let (files, open) = self.both(here, there);
        if !open.is_empty() {
            return Ok(self.ask(there, word, files, open, Way::Merge));
        }
        let message = format!("Merge branch '{word}'");
        let at = self.write(vec![here, there], Kind::Merge, &message, files);
        self.go(
            at,
            format!("merge {word}: Merge made by the 'ort' strategy."),
        );
        self.lay_out();
        Ok(Said {
            lines: vec!["Merge made by the 'ort' strategy.".into()],
            told: vec![Told::Merged {
                at,
                from: (*word).to_owned(),
            }],
        })
    }

    /// The files of both sides together, and those that both have changed in different ways.
    fn both(&self, ours: usize, theirs: usize) -> (Shelf, BTreeMap<String, (String, String)>) {
        let base = self.shelf_of(self.common(ours, theirs));
        three(
            &base,
            &self.shelf_of(Some(ours)),
            &self.shelf_of(Some(theirs)),
        )
    }

    /// Git stops and asks: the marks stand in the folder.
    pub(crate) fn ask(
        &mut self,
        with: usize,
        word: &str,
        merged: Shelf,
        open: BTreeMap<String, (String, String)>,
        way: Way,
    ) -> Said {
        let mut said = Said::default();
        if let Some(files) = &mut self.files {
            files.folder.clone_from(&merged);
            files.index = merged;
            for (name, (ours, theirs)) in &open {
                let text = format!("<<<<<<< HEAD\n{ours}=======\n{theirs}>>>>>>> {word}\n");
                files.folder.insert(name.clone(), text);
                let line = format!("CONFLICT (content): Merge conflict in {name}");
                said.lines.push(line);
                said.told.push(Told::Clashed(name.clone()));
            }
        }
        let end = match &way {
            Way::Merge | Way::Squash => {
                "Automatic merge failed; fix conflicts and then commit the result."
            }
            Way::Rebase(..) => "Resolve all conflicts, then run git rebase --continue",
            Way::Pick { .. } => "After resolving the conflicts, run git cherry-pick --continue",
            Way::Stash => "",
        };
        if !end.is_empty() {
            said.lines.push(end.into());
        }
        self.clash = Some(Clash {
            way,
            with,
            word: word.to_owned(),
            files: open,
        });
        said
    }

    /// One of the two whole: `git checkout --ours shop.conf`.
    fn take_side(&mut self, w: &Words) -> Answer {
        w.only(&["--ours", "--theirs"])?;
        let [name] = w.rest.as_slice() else {
            return Err(Oops::Needs("git checkout --ours shop.conf"));
        };
        let sides = self.clash.as_ref().and_then(|c| c.files.get(*name));
        let (ours, theirs) = sides.cloned().ok_or(Oops::NoFile((*name).into()))?;
        let text = if w.has(&["--ours"]) { ours } else { theirs };
        if let Some(files) = &mut self.files {
            files.folder.insert((*name).to_owned(), text);
        }
        Ok(Said {
            lines: vec!["Updated 1 path from the index".into()],
            told: vec![Told::Written((*name).to_owned())],
        })
    }

    /// The commits of one side that the other does not have, the oldest first, without merges.
    pub(crate) fn own(&self, side: usize, other: usize) -> Vec<usize> {
        let other = self.past(other);
        let own = self.past(side).into_iter().filter(|at| !other.contains(at));
        let single = |at: &usize| self.commits.get(*at).is_some_and(|c| c.parents.len() < 2);
        own.filter(single).collect()
    }

    fn rebase(&mut self, w: &Words) -> Answer {
        w.only(&["--onto", "-i", "--interactive"])?;
        if w.has(&["--onto"]) {
            // Only what the second one does not have goes onto the first.
            let [onto, without, rest @ ..] = w.rest.as_slice() else {
                return Err(Oops::Needs("git rebase --onto main login"));
            };
            if let Some(branch) = rest.first() {
                self.obey(&format!("git switch {branch}"))?;
            }
            let (at, without) = (self.at_word(onto)?, self.at_word(without)?);
            return self.set_onto(at, without, onto);
        }
        let [word] = w.rest.as_slice() else {
            return Err(Oops::Needs("git rebase main"));
        };
        let onto = self.at_word(word)?;
        if w.has(&["-i", "--interactive"]) {
            return self.plan_rebase(onto, word);
        }
        self.rebase_onto(onto, word)
    }

    fn rebase_onto(&mut self, onto: usize, word: &str) -> Answer {
        let here = self.at();
        if self.past(here).contains(&onto) {
            return Ok(Said {
                lines: vec!["Current branch is up to date.".into()],
                told: vec![Told::UpToDate],
            });
        }
        self.set_onto(onto, onto, word)
    }

    /// Copies what is here and not in `without`, one after another, onto `onto`.
    fn set_onto(&mut self, onto: usize, without: usize, word: &str) -> Answer {
        self.tidy()?;
        let was = self.at();
        let own = self.own(was, without);
        let way = Journey {
            rest: own.into_iter().map(|of| (Act::Pick, of)).collect(),
            from: self.head.clone(),
            was,
            onto,
            word: word.to_owned(),
            fresh: false,
            made: 0,
        };
        self.head = Head::Commit(onto);
        self.travel(way)
    }

    fn reset(&mut self, w: &Words) -> Answer {
        w.only(&["--soft", "--mixed", "--hard"])?;
        // `git reset file` takes a file out of the index.
        if let (Some(files), [name]) = (&self.files, w.rest.as_slice())
            && files.index.contains_key(*name)
        {
            return self.unstage(name);
        }
        let word = w.rest.first().copied().unwrap_or("HEAD");
        let (here, to) = (self.at(), self.at_word(word)?);
        self.go(to, format!("reset: moving to {word}"));
        let last = self.last();
        if let Some(files) = &mut self.files
            && !w.has(&["--soft"])
        {
            if w.has(&["--hard"]) {
                files.folder.clone_from(&last);
            }
            files.index = last;
        }
        let left = self.past(here).difference(&self.past(to)).count();
        Ok(Said::told(Told::Moved { to, left }))
    }

    fn revert(&mut self, w: &Words) -> Answer {
        w.only(&["--no-edit"])?;
        let [word] = w.rest.as_slice() else {
            return Err(Oops::Needs("git revert HEAD"));
        };
        let of = self.at_word(word)?;
        let message = format!("Revert \"{}\"", self.message(of));
        // What it had changed goes back to what stood there before it.
        let mut files = self.last();
        let commit = self.commits.get(of).cloned();
        let before = commit.as_ref().and_then(|c| c.parents.first());
        let before = before.and_then(|at| self.commits.get(*at));
        let before = before.map(|c| c.files.clone()).unwrap_or_default();
        for (name, text) in commit.map(|c| c.files).unwrap_or_default() {
            match before.get(&name) {
                Some(old) if *old != text => files.insert(name, old.clone()),
                None => files.remove(&name),
                Some(_) => None,
            };
        }
        let here = self.at();
        let new = self.write(vec![here], Kind::Revert(of), &message, files);
        self.go(new, format!("revert: {message}"));
        self.lay_out();
        Ok(Said::told(Told::Reverted { old: of, new }))
    }

    fn tag(&mut self, w: &Words) -> Answer {
        w.only(&["-a", "-d"])?;
        let [name, rest @ ..] = w.rest.as_slice() else {
            return Ok(Said::lines(self.tags.keys().cloned().collect()));
        };
        if w.has(&["-d"]) {
            self.tags
                .remove(*name)
                .ok_or(Oops::NoSuch((*name).into()))?;
            return Ok(Said::told(Told::Deleted((*name).to_owned())));
        }
        if self.tags.contains_key(*name) {
            return Err(Oops::Exists((*name).to_owned()));
        }
        let at = rest
            .first()
            .map_or(Ok(self.at()), |word| self.at_word(word))?;
        self.tags.insert((*name).to_owned(), at);
        Ok(Said::told(Told::Tagged((*name).to_owned())))
    }

    fn clone_it(&mut self) -> Answer {
        if self.server.is_some() {
            return Err(Oops::Exists("origin".into()));
        }
        self.server = Some(self.branches.clone());
        self.remotes = self.branches.clone();
        Ok(Said::told(Told::Cloned))
    }

    /// Somebody else has worked on the server meanwhile. Only the beginnings of lessons say so.
    pub(crate) fn others(&mut self, branch: &str, count: usize) -> Result<(), Oops> {
        for _ in 0..count {
            let server = self.server.as_ref().ok_or(Oops::NoServer)?;
            let at = server.get(branch).or_else(|| server.get("main"));
            let at = *at.ok_or(Oops::NoSuch(branch.into()))?;
            let new = self.write(vec![at], Kind::Own, "work of a colleague", BTreeMap::new());
            self.here.remove(&new);
            if let Some(commit) = self.commits.get_mut(new) {
                commit.on = branch.to_owned();
            }
            if let Some(server) = &mut self.server {
                server.insert(branch.to_owned(), new);
            }
        }
        Ok(())
    }

    fn fetch(&mut self, w: &Words) -> Answer {
        w.only(&["-p", "--prune", "--all"])?;
        let server = self.server.clone().ok_or(Oops::NoServer)?;
        let mut new = BTreeSet::new();
        for at in server.values() {
            new.extend(self.past(*at).difference(&self.here));
        }
        self.here.extend(&new);
        if w.has(&["-p", "--prune"]) {
            self.remotes.retain(|name, _| server.contains_key(name));
        }
        self.remotes.extend(server);
        Ok(Said::told(Told::Fetched(new.len())))
    }

    fn on(&self) -> Result<String, Oops> {
        match &self.head {
            Head::Branch(name) => Ok(name.clone()),
            Head::Commit(_) => Err(Oops::NoBranch),
        }
    }

    fn pull(&mut self, w: &Words) -> Answer {
        w.only(&["--rebase", "--no-edit", "--ff-only"])?;
        let branch = self.on()?;
        let empty = Words {
            flags: BTreeSet::new(),
            message: None,
            rest: Vec::new(),
        };
        let mut said = self.fetch(&empty)?;
        let far = format!("origin/{branch}");
        let there = *self.remotes.get(&branch).ok_or(Oops::NoSuch(far.clone()))?;
        let then = if w.has(&["--rebase"]) {
            self.rebase_onto(there, &far)?
        } else {
            let to = Words {
                rest: vec![&far],
                ..empty
            };
            self.merge(&to)?
        };
        said.lines.extend(then.lines);
        said.told.extend(then.told);
        Ok(said)
    }

    fn push(&mut self, w: &Words) -> Answer {
        w.only(&[
            "-u",
            "--set-upstream",
            "-f",
            "--force",
            "--force-with-lease",
            "--tags",
            "-d",
            "--delete",
        ])?;
        let server = self.server.clone().ok_or(Oops::NoServer)?;
        let name = match w.rest.as_slice() {
            [] => self.on()?,
            ["origin"] => self.on()?,
            ["origin", name] => (*name).to_owned(),
            [other, ..] => return Err(Oops::NoSuch((*other).to_owned())),
        };
        if w.has(&["-d", "--delete"]) {
            if let Some(server) = &mut self.server {
                server.remove(&name).ok_or(Oops::NoSuch(name.clone()))?;
            }
            self.remotes.remove(&name);
            return Ok(Said::told(Told::Deleted(format!("origin/{name}"))));
        }
        if self.tags.contains_key(&name) || w.has(&["--tags"]) {
            return Ok(Said {
                lines: vec![format!(" * [new tag]  {name} -> {name}")],
                told: vec![Told::Pushed(0)],
            });
        }
        let at = *self.branches.get(&name).ok_or(Oops::NoSuch(name.clone()))?;
        let mut there = BTreeSet::new();
        for far in server.values() {
            there.extend(self.past(*far));
        }
        if let Some(far) = server.get(&name)
            && !self.past(at).contains(far)
        {
            let seen = self.remotes.get(&name) == Some(far);
            match () {
                () if w.has(&["-f", "--force"]) => {}
                () if w.has(&["--force-with-lease"]) && seen => {}
                () if w.has(&["--force-with-lease"]) => return Err(Oops::Stale),
                () => return Err(Oops::Rejected),
            }
        }
        let count = self.past(at).difference(&there).count();
        if let Some(server) = &mut self.server {
            server.insert(name.clone(), at);
        }
        self.remotes.insert(name.clone(), at);
        Ok(Said {
            lines: vec![format!("   {name} -> {name}")],
            told: vec![Told::Pushed(count)],
        })
    }

    fn bisect(&mut self, w: &Words) -> Answer {
        match w.rest.as_slice() {
            ["start", rest @ ..] => {
                let [bad, good] = rest else {
                    return Err(Oops::Needs("git bisect start HEAD C1"));
                };
                let (bad, good) = (self.at_word(bad)?, self.at_word(good)?);
                self.search = Some(Search {
                    bad,
                    good,
                    from: self.head.clone(),
                    marks: BTreeMap::from([(bad, Mark::Bad), (good, Mark::Good)]),
                    found: None,
                });
                Ok(self.narrow())
            }
            [word @ ("good" | "bad"), rest @ ..] => {
                let at = rest
                    .first()
                    .map_or(Ok(self.at()), |word| self.at_word(word))?;
                let search = self.search.as_mut().ok_or(Oops::NoSearch)?;
                if *word == "good" {
                    search.good = at;
                    search.marks.insert(at, Mark::Good);
                } else {
                    search.bad = at;
                    search.marks.insert(at, Mark::Bad);
                }
                Ok(self.narrow())
            }
            ["run", "./test.sh"] => {
                let broken = self.broken.ok_or(Oops::NoFile("test.sh".into()))?;
                let mut said = Said::default();
                loop {
                    let search = self.search.as_mut().ok_or(Oops::NoSearch)?;
                    if search.found.is_some() {
                        return Ok(said);
                    }
                    let Head::Commit(at) = self.head else {
                        return Ok(said);
                    };
                    let bad = self.past(at).contains(&broken);
                    if let Some(search) = &mut self.search {
                        let mark = if bad { Mark::Bad } else { Mark::Good };
                        search.marks.insert(at, mark);
                        *(if bad {
                            &mut search.bad
                        } else {
                            &mut search.good
                        }) = at;
                    }
                    let word = if bad { "FAILED" } else { "passed" };
                    said.lines.push(format!("{}: {word}", self.name(at)));
                    let next = self.narrow();
                    said.lines.extend(next.lines);
                    said.told = next.told;
                }
            }
            ["reset"] => {
                let search = self.search.take().ok_or(Oops::NoSearch)?;
                self.head = search.from;
                let why = "checkout: moving back after a bisect".to_owned();
                self.diary.push((self.at(), why));
                Ok(Said::told(Told::SearchOver))
            }
            _ => Err(Oops::Needs("git bisect start HEAD C1")),
        }
    }

    /// Goes to the middle of what is left, or says which one it was.
    fn narrow(&mut self) -> Said {
        let Some(search) = &self.search else {
            return Said::default();
        };
        let good = self.past(search.good);
        let left = self.past(search.bad);
        let left: Vec<usize> = left.difference(&good).copied().collect();
        // The bad one itself is among them.
        let told = if left.len() <= 1 {
            let found = search.bad;
            if let Some(search) = &mut self.search {
                search.found = Some(found);
            }
            self.head = Head::Commit(found);
            Told::Found(found)
        } else {
            let at = left[(left.len() - 1) / 2];
            self.head = Head::Commit(at);
            Told::Searching {
                at,
                left: left.len(),
            }
        };
        let line = match told {
            Told::Found(at) => format!("{} is the first bad commit", self.name(at)),
            _ => format!(
                "Bisecting: {} revisions left to test after this",
                left.len() / 2
            ),
        };
        self.diary.push((self.at(), "checkout: bisecting".into()));
        Said {
            lines: vec![line],
            told: vec![told],
        }
    }

    /// The names that stand on a commit, as Git writes them.
    fn signs(&self, at: usize) -> String {
        let mut all = Vec::new();
        match &self.head {
            Head::Commit(here) if *here == at => all.push("HEAD".to_owned()),
            Head::Branch(name) if self.branches.get(name) == Some(&at) => {
                all.push(format!("HEAD -> {name}"));
            }
            _ => {}
        }
        let own = self
            .branches
            .iter()
            .filter(|(name, to)| **to == at && self.head != Head::Branch((*name).clone()));
        all.extend(own.map(|(name, _)| name.clone()));
        let tags = self.tags.iter().filter(|(_, to)| **to == at);
        all.extend(tags.map(|(name, _)| format!("tag: {name}")));
        let far = self.remotes.iter().filter(|(_, to)| **to == at);
        all.extend(far.map(|(name, _)| format!("origin/{name}")));
        if all.is_empty() {
            String::new()
        } else {
            format!("({}) ", all.join(", "))
        }
    }

    fn log(&self, w: &Words) -> Result<Vec<String>, Oops> {
        let from = if w.has(&["--all"]) {
            self.alive().into_iter().collect()
        } else {
            let mut all = BTreeSet::new();
            let words = if w.rest.is_empty() {
                &["HEAD"][..]
            } else {
                &w.rest
            };
            for word in words {
                match word.split_once("..") {
                    Some((not, yes)) => {
                        let not = if not.is_empty() { "HEAD" } else { not };
                        let yes = if yes.is_empty() { "HEAD" } else { yes };
                        let not = self.past(self.at_word(not)?);
                        all.extend(self.past(self.at_word(yes)?).difference(&not));
                    }
                    None => all.extend(self.past(self.at_word(word)?)),
                }
            }
            all
        };
        let most = w.flags.iter().find_map(|f| f[1..].parse().ok());
        let line = |at: usize| format!("{} {}{}", self.name(at), self.signs(at), self.message(at));
        let lines = from.into_iter().rev().map(line);
        Ok(lines.take(most.unwrap_or(usize::MAX)).collect())
    }

    fn reflog(&self) -> Vec<String> {
        let all = self.diary.iter().rev().enumerate();
        all.map(|(i, (at, why))| format!("{} HEAD@{{{i}}}: {why}", self.name(*at)))
            .collect()
    }

    fn status(&self) -> Vec<String> {
        let place = match &self.head {
            Head::Branch(name) => format!("On branch {name}"),
            Head::Commit(at) => format!("HEAD detached at {}", self.name(*at)),
        };
        let open = self
            .files
            .as_ref()
            .map(|f| f.status(&self.last()))
            .unwrap_or_default();
        let mut lines = vec![place];
        if let Some(clash) = &self.clash {
            lines.push("You have unmerged paths.".into());
            lines.extend(clash.files.keys().map(|n| format!("UU {n}")));
            let settled = |l: &String| !clash.files.keys().any(|n| l.ends_with(n.as_str()));
            lines.extend(open.into_iter().filter(settled));
            return lines;
        }
        if open.is_empty() {
            lines.push("nothing to commit, working tree clean".into());
        }
        lines.extend(open);
        lines
    }

    fn add(&mut self, w: &Words) -> Answer {
        let files = self.files.as_mut().ok_or(Oops::Unknown("git add".into()))?;
        let mut which = w.rest.clone();
        which.extend(w.flags.iter().filter(|f| matches!(**f, "-A" | "--all")));
        if which.is_empty() {
            return Err(Oops::Needs("git add ."));
        }
        let before = files.index.clone();
        files.add(&which).map_err(Oops::NoFile)?;
        if let Some(clash) = &mut self.clash {
            let all = which.iter().any(|n| matches!(*n, "." | "-A" | "--all"));
            let mut names: Vec<String> = clash.files.keys().cloned().collect();
            names.retain(|n| all || which.contains(&n.as_str()));
            // Git itself would take the marks along without a word.
            let marked = |n: &&String| files.folder.get(*n).is_some_and(|t| t.contains("<<<<<<<"));
            if let Some(name) = names.iter().find(marked) {
                return Err(Oops::MarksLeft(name.clone()));
            }
            for name in &names {
                clash.files.remove(name);
            }
            if !names.is_empty() {
                // What was put aside has come back, nothing else waits.
                if clash.way == Way::Stash && clash.files.is_empty() {
                    self.clash = None;
                }
                return Ok(Said::told(Told::Settled(names.join(", "))));
            }
        }
        let new = files
            .index
            .iter()
            .filter(|(k, v)| before.get(*k) != Some(*v))
            .count();
        let gone = before
            .keys()
            .filter(|k| !files.index.contains_key(*k))
            .count();
        Ok(Said::told(Told::Staged(new + gone)))
    }

    fn unstage(&mut self, name: &str) -> Answer {
        let last = self.last();
        let files = self
            .files
            .as_mut()
            .ok_or(Oops::Unknown("git restore".into()))?;
        if !files.index.contains_key(name) && !last.contains_key(name) {
            return Err(Oops::NoFile(name.to_owned()));
        }
        match last.get(name) {
            Some(text) => files.index.insert(name.to_owned(), text.clone()),
            None => files.index.remove(name),
        };
        Ok(Said::told(Told::Unstaged(name.to_owned())))
    }

    fn restore(&mut self, w: &Words) -> Answer {
        w.only(&["--staged", "-S"])?;
        let [name] = w.rest.as_slice() else {
            return Err(Oops::Needs("git restore --staged shop.conf"));
        };
        if w.has(&["--staged", "-S"]) {
            return self.unstage(name);
        }
        let files = self
            .files
            .as_mut()
            .ok_or(Oops::Unknown("git restore".into()))?;
        let text = files
            .index
            .get(*name)
            .cloned()
            .ok_or(Oops::NoFile((*name).into()))?;
        files.folder.insert((*name).to_owned(), text);
        Ok(Said::told(Told::Restored((*name).to_owned())))
    }

    fn forget(&mut self, w: &Words) -> Answer {
        w.only(&["--cached"])?;
        let files = self.files.as_mut().ok_or(Oops::Unknown("git rm".into()))?;
        let [name] = w.rest.as_slice() else {
            return Err(Oops::Needs("git rm --cached app.log"));
        };
        files
            .index
            .remove(*name)
            .ok_or(Oops::NoFile((*name).into()))?;
        if !w.has(&["--cached"]) {
            files.folder.remove(*name);
        }
        Ok(Said {
            lines: vec![format!("rm '{name}'")],
            told: vec![Told::Forgotten((*name).to_owned())],
        })
    }
}
