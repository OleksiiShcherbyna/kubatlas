//! What a hand can do on the board. Whatever is pressed or carried somewhere becomes the command
//! that Git has for it, so that nobody plays past the commands.

use crate::model::{Act, Head, Repo, Todo, Way};

/// Something on the board that can be pressed, and mostly be carried too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Commit(usize),
    Branch(String),
    /// `origin/…`, by its short name.
    Remote(String),
    Tag(String),
    Head,
    /// A branch of the server, or the server itself with an empty name.
    Server(String),
    /// A file in the folder (0), in the index (1), in the last commit (2) or put aside (3).
    Paper {
        place: usize,
        name: String,
    },
}

/// The names of `goal` that are missing here. Without any there is one to go on with.
fn missing(goal: Vec<&String>, here: impl Fn(&str) -> bool, or: &str) -> Vec<String> {
    let mut names: Vec<String> = goal.into_iter().filter(|n| !here(n)).cloned().collect();
    if names.is_empty() && !here(or) {
        names.push(or.to_owned());
    }
    names
}

impl Repo {
    fn new_branches(&self, goal: &Self) -> Vec<String> {
        let here = |n: &str| self.branches.contains_key(n);
        missing(goal.branches.keys().collect(), here, "idea")
    }

    fn new_tags(&self, goal: &Self) -> Vec<String> {
        let here = |n: &str| self.tags.contains_key(n);
        missing(goal.tags.keys().collect(), here, "v1.0.0")
    }

    /// What can be written into a file: what the goal has in it, in any of the three places.
    fn to_write(&self, name: &str, goal: &Self) -> Vec<String> {
        let (Some(own), Some(goal)) = (&self.files, &goal.files) else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        for shelf in [&goal.folder, &goal.index] {
            if let Some(text) = shelf.get(name)
                && own.folder.get(name) != Some(text)
                && text.lines().count() == 1
            {
                let line = format!("echo '{}' > {name}", text.trim_end());
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
        }
        lines
    }

    /// The commands for one thing on the board, the most likely ones first. `goal` lends its names.
    #[must_use]
    pub fn offers(&self, what: &Target, goal: &Self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        if let Some(todo) = &self.todo {
            if let Target::Commit(at) = what {
                self.for_line(todo, *at, &mut all);
            }
            return all;
        }
        let on_branch = matches!(self.head, Head::Branch(_));
        match what {
            Target::Commit(at) if *at == self.at() => {
                all.push("git commit --amend -m 'Better words'".into());
                all.push("git revert HEAD".into());
                for name in self.new_branches(goal) {
                    all.push(format!("git branch {name}"));
                    all.push(format!("git switch -c {name}"));
                }
                all.extend(self.new_tags(goal).iter().map(|n| format!("git tag {n}")));
            }
            Target::Commit(at) => {
                let word = self.name(*at);
                let past = self.past(self.at()).contains(at);
                all.push(format!("git switch --detach {word}"));
                if past {
                    all.push(format!("git revert {word}"));
                    if on_branch {
                        all.push(format!("git rebase -i {word}"));
                        all.push(format!("git reset --soft {word}"));
                    }
                } else {
                    all.push(format!("git cherry-pick {word}"));
                }
                if on_branch {
                    all.push(format!("git reset --hard {word}"));
                }
                for name in self.new_branches(goal) {
                    all.push(format!("git branch {name} {word}"));
                    all.push(format!("git switch -c {name} {word}"));
                }
                let tags = self.new_tags(goal);
                all.extend(tags.iter().map(|n| format!("git tag {n} {word}")));
            }
            Target::Branch(name) if self.head == Head::Branch(name.clone()) => {
                if self.files.is_none() {
                    all.push("git commit".into());
                }
                if self.server.is_some() {
                    all.push("git push".into());
                    all.push("git push --force-with-lease".into());
                }
                for new in self.new_branches(goal) {
                    all.push(format!("git branch {new}"));
                    all.push(format!("git switch -c {new}"));
                }
            }
            Target::Branch(name) => {
                all.push(format!("git switch {name}"));
                all.push(format!("git merge {name}"));
                all.push(format!("git merge --squash {name}"));
                all.push(format!("git rebase {name}"));
                // Where this branch began on top of that one, only its own commits are wanted.
                let (here, there) = (self.at(), self.branches.get(name).copied());
                let main = self.branches.get("main").copied();
                if let (Some(there), Some(main)) = (there, main)
                    && name != "main"
                    && self.past(here).contains(&there)
                    && !self.past(here).contains(&main)
                {
                    all.push(format!("git rebase --onto main {name}"));
                }
                all.push(format!("git cherry-pick {name}"));
                all.push(format!("git branch -d {name}"));
                all.push(format!("git branch -D {name}"));
            }
            Target::Remote(name) => {
                all.push("git fetch".into());
                all.push(format!("git merge origin/{name}"));
                all.push(format!("git rebase origin/{name}"));
                all.push(format!("git reset --soft origin/{name}"));
                if !self.branches.contains_key(name) {
                    all.push(format!("git switch {name}"));
                }
                all.push(format!("git reset --hard origin/{name}"));
            }
            Target::Tag(name) => {
                all.push(format!("git switch --detach {name}"));
                for new in self.new_branches(goal) {
                    all.push(format!("git switch -c {new} {name}"));
                }
                if self.server.is_some() {
                    all.push(format!("git push origin {name}"));
                }
            }
            Target::Head => {
                let others = self.branches.keys();
                let others = others.filter(|n| self.head != Head::Branch((*n).clone()));
                all.extend(others.map(|n| format!("git switch {n}")));
                if self.diary.len() > 1 {
                    all.push("git reflog".into());
                    if on_branch {
                        all.push("git reset --hard HEAD@{1}".into());
                    }
                }
                all.push("git log --oneline".into());
            }
            Target::Server(_) => {
                for line in [
                    "git fetch",
                    "git pull",
                    "git pull --rebase",
                    "git push",
                    "git push --force-with-lease",
                ] {
                    all.push(line.into());
                }
            }
            Target::Paper { place, name } => self.for_paper(*place, name, goal, &mut all),
        }
        all
    }

    fn for_paper(&self, place: usize, name: &str, goal: &Self, all: &mut Vec<String>) {
        let clash = self.clash.as_ref();
        let asked = clash.is_some_and(|c| c.files.contains_key(name));
        match place {
            0 => {
                all.extend(self.to_write(name, goal));
                if asked {
                    all.push(format!("git checkout --ours {name}"));
                    all.push(format!("git checkout --theirs {name}"));
                }
                all.push(format!("git add {name}"));
                let known = self.files.as_ref();
                if known.is_some_and(|f| f.index.contains_key(name)) && !asked {
                    all.push("git diff".into());
                    all.push(format!("git restore {name}"));
                }
                if clash.is_none() {
                    let strange = known.is_some_and(|f| f.strange().contains_key(name));
                    all.push(if strange { "git stash -u" } else { "git stash" }.into());
                }
                all.push(format!("cat {name}"));
            }
            1 => {
                let way = clash.map(|c| &c.way);
                if !matches!(way, Some(Way::Rebase(..))) {
                    all.push("git commit -m 'My work'".into());
                }
                all.push("git diff --staged".into());
                all.push(format!("git restore --staged {name}"));
                all.push(format!("git rm --cached {name}"));
            }
            2 => {
                all.push(format!("git blame {name}"));
                all.push("git log --oneline".into());
            }
            _ if clash.is_some() => {}
            _ => {
                all.push("git stash pop".into());
                all.push("git stash apply".into());
                all.push("git stash list".into());
                all.push("git stash drop".into());
            }
        }
        all.extend(clash.and_then(|c| c.abort()).map(str::to_owned));
    }

    /// What a line of the open list can become, and where it can go.
    fn for_line(&self, todo: &Todo, at: usize, all: &mut Vec<String>) {
        let Some(nth) = todo.lines.iter().position(|(_, of)| *of == at) else {
            return;
        };
        let name = self.name(at);
        for act in Act::ALL {
            if todo.lines.get(nth).is_some_and(|(a, _)| *a != act) {
                all.push(format!("{} {name}", act.word()));
            }
        }
        if nth > 0 {
            all.push(format!("up {name}"));
        }
        if nth + 1 < todo.lines.len() {
            all.push(format!("down {name}"));
        }
    }

    /// What can be done without pointing at anything.
    #[must_use]
    pub fn at_hand(&self, goal: &Self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        if self.todo.is_some() {
            return vec![":wq".into(), ":q!".into()];
        }
        if let Some(clash) = &self.clash {
            for name in clash.files.keys() {
                all.push(format!("git add {name}"));
            }
            all.extend(clash.further().map(str::to_owned));
            if let Way::Rebase(..) = clash.way {
                all.push("git rebase --skip".into());
            }
            all.extend(clash.abort().map(str::to_owned));
            return all;
        }
        if self.broken.is_some() {
            let lines: &[&str] = match &self.search {
                None => &["./test.sh", "git bisect start HEAD C1"],
                Some(s) if s.found.is_some() => &["git bisect reset"],
                Some(_) => &["./test.sh", "git bisect good", "git bisect bad"],
            };
            return lines.iter().map(|l| (*l).to_owned()).collect();
        }
        if let (Some(own), Some(to_be)) = (&self.files, &goal.files) {
            let new = to_be.folder.keys();
            for name in new.filter(|n| !own.folder.contains_key(*n)) {
                all.extend(self.to_write(name, goal));
            }
            all.push("git status".into());
            all.push("git add .".into());
            all.push("git commit -m 'My work'".into());
            if self.unsaved().is_some() {
                all.push("git stash".into());
            }
            if !self.stash.is_empty() {
                all.push("git stash pop".into());
                all.push("git stash drop".into());
            }
        } else {
            all.push("git commit".into());
        }
        if self.server.is_some() {
            for line in ["git fetch", "git pull", "git pull --rebase", "git push"] {
                all.push(line.into());
            }
        } else if goal.server.is_some() {
            all.push("git clone".into());
        }
        if self.here.iter().any(|c| !self.alive().contains(c)) {
            all.push("git reflog".into());
        }
        all
    }

    /// The command for carrying one thing onto another, if Git has one.
    #[must_use]
    pub fn carried(&self, what: &Target, onto: &Target) -> Option<String> {
        if let Some(todo) = &self.todo {
            // Onto the one before it: melt together. Further back: move there.
            let (Target::Commit(a), Target::Commit(b)) = (what, onto) else {
                return None;
            };
            let place = |at: &usize| todo.lines.iter().position(|(_, of)| of == at);
            let (from, to) = (place(a)?, place(b)?);
            return match from.checked_sub(to)? {
                0 => None,
                1 => Some(format!("squash {}", self.name(*a))),
                _ => Some(format!("up {}", self.name(*a))),
            };
        }
        let here = |name: &str| self.head == Head::Branch(name.to_owned());
        // What stands for the place where one is.
        let home = match onto {
            Target::Head => true,
            Target::Branch(name) => here(name),
            Target::Commit(at) => *at == self.at(),
            _ => false,
        };
        match (what, onto) {
            (Target::Head, Target::Branch(name)) if !here(name) => {
                Some(format!("git switch {name}"))
            }
            (Target::Head, Target::Commit(at))
                if *at != self.at() || matches!(self.head, Head::Branch(_)) =>
            {
                Some(format!("git switch --detach {}", self.name(*at)))
            }
            (Target::Head, Target::Tag(name)) => Some(format!("git switch --detach {name}")),
            (Target::Head, Target::Remote(name)) => {
                Some(format!("git switch --detach origin/{name}"))
            }
            (Target::Branch(name), Target::Server(_)) => Some(if here(name) {
                "git push".into()
            } else {
                format!("git push origin {name}")
            }),
            (Target::Branch(name), Target::Commit(at)) if here(name) => {
                (*at != self.at()).then(|| format!("git reset --hard {}", self.name(*at)))
            }
            (Target::Branch(name), Target::Branch(other)) if here(name) && name != other => {
                Some(format!("git rebase {other}"))
            }
            (Target::Branch(name), Target::Remote(other)) if here(name) => {
                Some(format!("git rebase origin/{other}"))
            }
            (Target::Branch(name), _) if home && !here(name) => Some(format!("git merge {name}")),
            (Target::Remote(name), _) if home => Some(format!("git merge origin/{name}")),
            (Target::Commit(at), _) if home && !self.past(self.at()).contains(at) => {
                Some(format!("git cherry-pick {}", self.name(*at)))
            }
            (Target::Server(_), Target::Remote(_)) => Some("git fetch".into()),
            (Target::Server(_), _) if home => Some("git pull".into()),
            (Target::Paper { place, name }, Target::Paper { place: to, .. }) => match (place, to) {
                (0, 1) => Some(format!("git add {name}")),
                (1, 2) => Some("git commit -m 'My work'".into()),
                (1, 0) => Some(format!("git restore {name}")),
                (2, 1) => Some(format!("git restore --staged {name}")),
                (0, 3) => Some("git stash".into()),
                (3, 0) => Some("git stash pop".into()),
                _ => None,
            },
            _ => None,
        }
    }

    /// Everything on the board that can be pressed.
    #[must_use]
    pub fn targets(&self) -> Vec<Target> {
        let commits = self.here.iter().map(|at| Target::Commit(*at));
        let branches = self.branches.keys().cloned().map(Target::Branch);
        let remotes = self.remotes.keys().cloned().map(Target::Remote);
        let tags = self.tags.keys().cloned().map(Target::Tag);
        let mut all = vec![Target::Head];
        all.extend(commits.chain(branches).chain(remotes).chain(tags));
        if let Some(server) = &self.server {
            all.extend(server.keys().cloned().map(Target::Server));
        }
        if let Some(files) = &self.files {
            let last = self.commits.get(self.at()).map(|c| c.files.clone());
            let shelves = [&files.folder, &files.index, &last.unwrap_or_default()].map(|s| {
                let names: Vec<String> = s.keys().cloned().collect();
                names
            });
            if let Some(stash) = self.stash.first() {
                let kept = stash.puts.iter().filter(|(_, put)| put.now.is_some());
                all.extend(kept.map(|(name, _)| Target::Paper {
                    place: 3,
                    name: name.clone(),
                }));
            }
            for (place, names) in shelves.into_iter().enumerate() {
                all.extend(names.into_iter().map(|name| Target::Paper { place, name }));
            }
        }
        all
    }
}
