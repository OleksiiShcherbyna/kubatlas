//! Commits that are made once more in another place: `rebase`, also by a list, and `cherry-pick`.
//! And work that is put aside: `stash`.

use std::collections::BTreeMap;

use crate::files::{Files, Shelf};
use crate::model::{Act, Clash, Head, Kind, Put, Repo, Stash, Todo, Way};
use crate::run::{Answer, Oops, Said, Told, Words};

type Open = BTreeMap<String, (String, String)>;

/// Commits on their way, and where everything stood before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    /// What is still to be done, the next one first.
    pub rest: Vec<(Act, usize)>,
    pub from: Head,
    /// Where one stood.
    pub was: usize,
    pub onto: usize,
    pub word: String,
    /// The last commit was made on this way, so another one may melt into it.
    pub fresh: bool,
    pub made: usize,
}

/// Three states of files made into one: where both have changed the same, both are named.
pub fn three(base: &Shelf, own: &Shelf, other: &Shelf) -> (Shelf, Open) {
    let (mut files, mut open) = (own.clone(), BTreeMap::new());
    let names: std::collections::BTreeSet<&String> = base.keys().chain(other.keys()).collect();
    for name in names {
        let (was, mine, new) = (base.get(name), own.get(name), other.get(name));
        if mine == new || new == was {
            continue;
        }
        if mine != was {
            let text = |t: Option<&String>| t.cloned().unwrap_or_default();
            open.insert(name.clone(), (text(mine), text(new)));
            continue;
        }
        match new {
            Some(text) => files.insert(name.clone(), text.clone()),
            None => files.remove(name),
        };
    }
    (files, open)
}

impl Repo {
    pub(crate) fn shelf_of(&self, at: Option<usize>) -> Shelf {
        let commit = at.and_then(|at| self.commits.get(at));
        commit.map(|c| c.files.clone()).unwrap_or_default()
    }

    /// What one commit has changed, once more on top of another one.
    fn change_onto(&self, of: usize, onto: usize) -> (Shelf, Open) {
        let before = self.commits.get(of).and_then(|c| c.parents.first());
        let (base, other) = (self.shelf_of(before.copied()), self.shelf_of(Some(of)));
        three(&base, &self.shelf_of(Some(onto)), &other)
    }

    /// A file that Git knows and that differs from the last commit. Other people's commits would
    /// go over it.
    pub(crate) fn unsaved(&self) -> Option<String> {
        let files = self.files.as_ref()?;
        let last = self.last();
        let mut names = last.keys().chain(files.index.keys());
        names
            .find(|n| {
                last.get(*n) != files.index.get(*n) || files.index.get(*n) != files.folder.get(*n)
            })
            .cloned()
    }

    /// Nothing that is not saved lies in the way.
    pub(crate) fn tidy(&self) -> Result<(), Oops> {
        self.unsaved().map_or(Ok(()), |n| Err(Oops::InTheWay(n)))
    }

    /// The next commits of a journey, until its end or until both sides have changed the same.
    pub(crate) fn travel(&mut self, mut way: Journey) -> Answer {
        let branch = match &way.from {
            Head::Branch(name) => name.clone(),
            Head::Commit(_) => String::new(),
        };
        let mut at = self.at();
        while !way.rest.is_empty() {
            let (act, of) = way.rest.remove(0);
            if act == Act::Drop {
                continue;
            }
            let parents = self.commits.get(of).map(|c| c.parents.clone());
            // Where nothing changes the commit stays the same one.
            if act == Act::Pick && parents.is_some_and(|p| p == [at]) {
                (at, way.fresh) = (of, false);
                self.head = Head::Commit(at);
                continue;
            }
            let (files, open) = self.change_onto(of, at);
            if open.is_empty() {
                at = self.join(act, of, at, files, &mut way, &branch);
                self.head = Head::Commit(at);
                continue;
            }
            self.head = Head::Commit(at);
            self.diary
                .push((at, format!("rebase: stopped at {}", self.name(of))));
            let word = self.name(of);
            return Ok(self.ask(of, &word, files, open, Way::Rebase(act, way)));
        }
        let Journey {
            from,
            was,
            onto,
            word,
            made,
            ..
        } = way;
        self.head = from;
        self.go(at, format!("rebase (finish): onto {word}"));
        self.lay_out();
        let told = if made > 0 {
            Told::Copied { count: made, onto }
        } else if self.past(at).contains(&was) {
            let by = self.past(at).difference(&self.past(was)).count();
            Told::Forward { branch: word, by }
        } else {
            let left = self.past(was).difference(&self.past(at)).count();
            Told::Moved { to: at, left }
        };
        Ok(Said {
            lines: vec!["Successfully rebased and updated.".into()],
            told: vec![told],
        })
    }

    /// One commit more on this way: a copy, or one that melts into the last.
    fn join(
        &mut self,
        act: Act,
        of: usize,
        at: usize,
        files: Shelf,
        way: &mut Journey,
        branch: &str,
    ) -> usize {
        let own = self.message(of).to_owned();
        let new = if act == Act::Pick {
            self.write(vec![at], Kind::Copy(of), &own, files)
        } else {
            let last = self.commits.get(at).cloned();
            let (parents, before, kind) = last.map_or((Vec::new(), String::new(), None), |c| {
                (c.parents, c.message, Some(c.kind))
            });
            let count = match kind {
                Some(Kind::Join { count, .. }) => count + 1,
                _ => 2,
            };
            let words = if act == Act::Squash {
                format!("{before} + {own}")
            } else {
                before
            };
            // Nobody has to see what was only made half way.
            if way.fresh && at + 1 == self.commits.len() {
                self.commits.pop();
                self.here.remove(&at);
                way.made = way.made.saturating_sub(1);
            }
            self.write(parents, Kind::Join { last: of, count }, &words, files)
        };
        if let Some(commit) = self.commits.get_mut(new) {
            branch.clone_into(&mut commit.on);
        }
        way.fresh = true;
        way.made += 1;
        new
    }

    /// `git rebase --continue`: the answers lie in the index.
    pub(crate) fn go_on(&mut self, verb: &str) -> Answer {
        let Some(clash) = self.clash.clone() else {
            return Err(Oops::NothingWaits);
        };
        if let Some(open) = clash.files.keys().next() {
            return Err(Oops::Unsettled(open.clone()));
        }
        let files = self.files.as_ref().map(|f| f.index.clone());
        let files = files.unwrap_or_default();
        match (clash.way, verb) {
            (Way::Rebase(act, mut way), "rebase") => {
                self.clash = None;
                let branch = match &way.from {
                    Head::Branch(name) => name.clone(),
                    Head::Commit(_) => String::new(),
                };
                let here = self.at();
                let at = self.join(act, clash.with, here, files, &mut way, &branch);
                self.head = Head::Commit(at);
                self.travel(way)
            }
            (Way::Pick { rest, from }, "cherry-pick") => {
                self.clash = None;
                let here = self.at();
                let message = self.message(clash.with).to_owned();
                let at = self.write(vec![here], Kind::Copy(clash.with), &message, files);
                self.go(at, format!("cherry-pick: {message}"));
                self.pick_all(rest, from)
            }
            _ => Err(Oops::NothingWaits),
        }
    }

    /// `git rebase --skip`: this one is left out.
    pub(crate) fn skip(&mut self, verb: &str) -> Answer {
        match (self.clash.clone().map(|c| c.way), verb) {
            (Some(Way::Rebase(_, way)), "rebase") => {
                self.clash = None;
                self.travel(way)
            }
            (Some(Way::Pick { rest, from }), "cherry-pick") => {
                self.clash = None;
                self.lay_out();
                self.pick_all(rest, from)
            }
            _ => Err(Oops::NothingWaits),
        }
    }

    pub(crate) fn cherry_pick(&mut self, w: &Words) -> Answer {
        w.only(&["-x"])?;
        if w.rest.is_empty() {
            return Err(Oops::Needs("git cherry-pick C2"));
        }
        self.tidy()?;
        let mut all = Vec::new();
        for word in &w.rest {
            match word.split_once("..") {
                Some((not, yes)) => {
                    let (not, yes) = (self.at_word(not)?, self.at_word(yes)?);
                    all.extend(self.own(yes, not));
                }
                None => all.push(self.at_word(word)?),
            }
        }
        self.pick_all(all, self.at())
    }

    fn pick_all(&mut self, mut all: Vec<usize>, from: usize) -> Answer {
        while !all.is_empty() {
            let of = all.remove(0);
            let here = self.at();
            let (files, open) = self.change_onto(of, here);
            if !open.is_empty() {
                let word = self.name(of);
                return Ok(self.ask(of, &word, files, open, Way::Pick { rest: all, from }));
            }
            let message = self.message(of).to_owned();
            let at = self.write(vec![here], Kind::Copy(of), &message, files);
            self.go(at, format!("cherry-pick: {message}"));
        }
        self.lay_out();
        let count = self.past(self.at()).difference(&self.past(from)).count();
        Ok(Said::told(Told::Copied { count, onto: from }))
    }

    /// Everything as it was before Git asked.
    pub(crate) fn call_off(&mut self) -> Said {
        match self.clash.take().map(|c| c.way) {
            Some(Way::Rebase(_, way)) => {
                self.head = way.from;
                self.go(way.was, "rebase (abort)".into());
            }
            Some(Way::Pick { from, .. }) => self.go(from, "cherry-pick (abort)".into()),
            _ => {}
        }
        self.lay_out();
        Said::told(Told::Aborted)
    }

    /// `git rebase -i C1`: the list opens and waits.
    pub(crate) fn plan_rebase(&mut self, onto: usize, word: &str) -> Answer {
        self.tidy()?;
        let lines = self.own(self.at(), onto);
        if lines.is_empty() {
            return Err(Oops::NothingWaits);
        }
        self.todo = Some(Todo {
            onto,
            word: word.to_owned(),
            lines: lines.into_iter().map(|of| (Act::Pick, of)).collect(),
        });
        Ok(Said::told(Told::Listed))
    }

    /// While the list is open every line belongs to the editor.
    pub(crate) fn edit(&mut self, words: &[String]) -> Answer {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let act = |word: &str| match word {
            "pick" | "p" => Some(Act::Pick),
            "squash" | "s" => Some(Act::Squash),
            "fixup" | "f" => Some(Act::Fixup),
            "drop" | "d" => Some(Act::Drop),
            _ => None,
        };
        match words.as_slice() {
            [":q!" | ":cq"] | ["git", "rebase", "--abort"] => {
                self.todo = None;
                Ok(Said::told(Told::Aborted))
            }
            [":wq" | ":x" | ":wq!"] => {
                let todo = self.todo.clone().ok_or(Oops::NothingWaits)?;
                let first = todo.lines.iter().find(|(act, _)| *act != Act::Drop);
                if first.is_some_and(|(act, _)| *act != Act::Pick) {
                    return Err(Oops::NothingAbove);
                }
                self.todo = None;
                let way = Journey {
                    rest: todo.lines,
                    was: self.at(),
                    from: self.head.clone(),
                    onto: todo.onto,
                    word: todo.word,
                    fresh: false,
                    made: 0,
                };
                self.head = Head::Commit(way.onto);
                self.travel(way)
            }
            [word, which] => {
                let change = act(word);
                if change.is_none() && !matches!(*word, "up" | "down") {
                    return Err(Oops::Editing);
                }
                let of = self.find(which).ok_or(Oops::NoSuch((*which).into()))?;
                let todo = self.todo.as_mut().ok_or(Oops::NothingWaits)?;
                let place = todo.lines.iter().position(|(_, at)| *at == of);
                let place = place.ok_or(Oops::NoSuch((*which).into()))?;
                match *word {
                    "up" if place > 0 => todo.lines.swap(place, place - 1),
                    "down" if place + 1 < todo.lines.len() => todo.lines.swap(place, place + 1),
                    "up" | "down" => {}
                    _ => {
                        let act = change.ok_or(Oops::Editing)?;
                        if let Some(line) = todo.lines.get_mut(place) {
                            line.0 = act;
                        }
                    }
                }
                Ok(Said::default())
            }
            _ => Err(Oops::Editing),
        }
    }

    pub(crate) fn stash(&mut self, w: &Words) -> Answer {
        if self.files.is_none() {
            return Err(Oops::Unknown("git stash".into()));
        }
        let nth = |word: Option<&&str>| -> Result<usize, Oops> {
            let Some(word) = word else { return Ok(0) };
            let number = word
                .strip_prefix("stash@{")
                .and_then(|n| n.strip_suffix('}'));
            number
                .unwrap_or(word)
                .parse()
                .ok()
                .filter(|n| *n < self.stash.len())
                .ok_or(Oops::NoSuch((*word).to_owned()))
        };
        match w.rest.as_slice() {
            [] | ["push", ..] => {
                w.only(&["-u", "--include-untracked"])?;
                self.put_aside(w.message, w.has(&["-u", "--include-untracked"]))
            }
            ["list"] => {
                let line = |(nth, s): (usize, &Stash)| format!("stash@{{{nth}}}: {}", s.words);
                Ok(Said::lines(
                    self.stash.iter().enumerate().map(line).collect(),
                ))
            }
            ["show", rest @ ..] => {
                let nth = nth(rest.first())?;
                let stash = self.stash.get(nth).ok_or(Oops::NoStash)?;
                Ok(Said::lines(
                    stash.puts.keys().map(|n| format!(" {n}")).collect(),
                ))
            }
            [verb @ ("pop" | "apply"), rest @ ..] => {
                let nth = nth(rest.first())?;
                self.take_back(nth, *verb == "pop")
            }
            ["drop", rest @ ..] => {
                let nth = nth(rest.first())?;
                if nth >= self.stash.len() {
                    return Err(Oops::NoStash);
                }
                self.stash.remove(nth);
                Ok(Said::told(Told::Dropped))
            }
            _ => Err(Oops::Needs("git stash pop")),
        }
    }

    fn put_aside(&mut self, words: Option<&str>, all: bool) -> Answer {
        let last = self.last();
        let place = match &self.head {
            Head::Branch(name) => name.clone(),
            Head::Commit(_) => "(no branch)".into(),
        };
        let words = match words {
            Some(words) => format!("On {place}: {words}"),
            None => format!("WIP on {place}: {}", self.message(self.at())),
        };
        let Some(files) = &mut self.files else {
            return Err(Oops::Unknown("git stash".into()));
        };
        let mut puts = BTreeMap::new();
        let names: std::collections::BTreeSet<String> = files
            .folder
            .keys()
            .chain(files.index.keys())
            .chain(last.keys())
            .cloned()
            .collect();
        for name in names {
            let known = files.index.contains_key(&name) || last.contains_key(&name);
            let now = files.folder.get(&name).cloned();
            let was = last.get(&name).cloned();
            let new = !known && !(all && !files.ignored(&name));
            if new || (now == was && files.index.get(&name) == last.get(&name)) {
                continue;
            }
            puts.insert(name, Put { was, now, known });
        }
        if puts.is_empty() {
            return Err(Oops::NothingToStash);
        }
        for (name, put) in &puts {
            match &put.was {
                Some(text) => files.folder.insert(name.clone(), text.clone()),
                None => files.folder.remove(name),
            };
        }
        files.index = last;
        let count = puts.len();
        self.stash.insert(
            0,
            Stash {
                words: words.clone(),
                puts,
            },
        );
        Ok(Said {
            lines: vec![format!("Saved working directory and index state {words}")],
            told: vec![Told::Stashed(count)],
        })
    }

    fn take_back(&mut self, nth: usize, pop: bool) -> Answer {
        let stash = self.stash.get(nth).cloned().ok_or(Oops::NoStash)?;
        let last = self.last();
        let Some(files) = &mut self.files else {
            return Err(Oops::NoStash);
        };
        for (name, put) in &stash.puts {
            let clean = files.folder.get(name) == last.get(name);
            if !clean && files.folder.get(name) != put.now.as_ref() {
                return Err(Oops::InTheWay(name.clone()));
            }
        }
        let (mut other, mut base) = (last.clone(), last.clone());
        for (name, put) in &stash.puts {
            for (shelf, text) in [(&mut base, &put.was), (&mut other, &put.now)] {
                match text {
                    Some(text) => shelf.insert(name.clone(), text.clone()),
                    None => shelf.remove(name),
                };
            }
        }
        let (merged, open) = three(&base, &last, &other);
        if !open.is_empty() {
            let mut said = self.ask(self.at(), "Stashed changes", merged, open, Way::Stash);
            let kept = "The stash entry is kept in case you need it again.";
            said.lines.push(kept.into());
            return Ok(said);
        }
        for (name, put) in &stash.puts {
            match merged.get(name) {
                Some(text) => {
                    files.folder.insert(name.clone(), text.clone());
                    // A new file that Git knew already it knows again.
                    if put.known && put.was.is_none() {
                        files.index.insert(name.clone(), text.clone());
                    }
                }
                None => {
                    files.folder.remove(name);
                }
            }
        }
        if pop {
            self.stash.remove(nth);
        }
        Ok(Said::told(Told::Unstashed { kept: !pop }))
    }

    /// `git merge --squash`: the work of all of them, without their commits.
    pub(crate) fn squash_in(&mut self, there: usize, word: &str) -> Answer {
        self.tidy()?;
        let here = self.at();
        let base = self.shelf_of(self.common(here, there));
        let (files, open) = three(&base, &self.last(), &self.shelf_of(Some(there)));
        if !open.is_empty() {
            return Ok(self.ask(there, word, files, open, Way::Squash));
        }
        if let Some(own) = &mut self.files {
            own.index.clone_from(&files);
            own.folder.extend(files);
        }
        self.squash = Some((there, word.to_owned()));
        Ok(Said {
            lines: vec!["Squash commit -- not updating HEAD".into()],
            told: vec![Told::Squashed(word.to_owned())],
        })
    }

    /// Who wrote which line: the last commit that has changed it.
    pub(crate) fn blame(&self, w: &Words) -> Answer {
        let [name] = w.rest.as_slice() else {
            return Err(Oops::Needs("git blame shop.conf"));
        };
        let missing = || Oops::NoFile((*name).to_owned());
        let last = self.last();
        let text = last.get(*name).ok_or_else(missing)?;
        let has = |at: usize, line: &str| {
            let files = self.commits.get(at).map(|c| &c.files);
            let text = files.and_then(|f| f.get(*name));
            text.is_some_and(|t| t.lines().any(|l| l == line))
        };
        let from = |line: &str| {
            let mut at = self.at();
            while let Some(before) = self
                .commits
                .get(at)
                .and_then(|c| c.parents.iter().copied().find(|p| has(*p, line)))
            {
                at = before;
            }
            at
        };
        let line = |(nth, line): (usize, &str)| {
            let at = from(line);
            format!(
                "{} ({}) {}) {line}",
                self.name(at),
                self.message(at),
                nth + 1
            )
        };
        Ok(Said::lines(text.lines().enumerate().map(line).collect()))
    }
}

impl Clash {
    /// The command that calls it off.
    #[must_use]
    pub fn abort(&self) -> Option<&'static str> {
        match self.way {
            Way::Merge => Some("git merge --abort"),
            Way::Rebase(..) => Some("git rebase --abort"),
            Way::Pick { .. } => Some("git cherry-pick --abort"),
            Way::Squash | Way::Stash => None,
        }
    }

    /// The command that goes on once every file has its answer.
    #[must_use]
    pub fn further(&self) -> Option<&'static str> {
        match self.way {
            Way::Merge | Way::Squash => Some("git commit"),
            Way::Rebase(..) => Some("git rebase --continue"),
            Way::Pick { .. } => Some("git cherry-pick --continue"),
            Way::Stash => None,
        }
    }
}

impl Files {
    /// The files Git does not know.
    pub(crate) fn strange(&self) -> Shelf {
        let all = self.folder.iter();
        let all = all.filter(|(name, _)| !self.index.contains_key(*name));
        all.map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}
