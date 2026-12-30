//! What a repository is made of.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::files::Files;
use crate::replay::Journey;

/// How a commit came to be. Two trees are alike if this and the parents are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// It was there from the beginning, or made with `git commit`.
    Own,
    /// The work of another one, once more.
    Copy(usize),
    /// Takes another one back.
    Revert(usize),
    /// Closes another one anew.
    Amend(usize),
    Merge,
    /// The work of a whole branch in one commit: `git merge --squash`.
    Squash(usize),
    /// Several commits made into one, by a list. Named by the last of them.
    Join {
        last: usize,
        count: usize,
    },
}

/// What a line of `git rebase -i` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    Pick,
    /// Melts into the one above it, and both messages stay.
    Squash,
    /// The same, and its message goes.
    Fixup,
    Drop,
}

impl Act {
    pub const ALL: [Self; 4] = [Self::Pick, Self::Squash, Self::Fixup, Self::Drop];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Squash => "squash",
            Self::Fixup => "fixup",
            Self::Drop => "drop",
        }
    }
}

/// The open list of `git rebase -i`, the oldest commit first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub onto: usize,
    pub word: String,
    pub lines: Vec<(Act, usize)>,
}

/// A file that was put aside: what it was, what it became, and whether Git knew it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Put {
    pub was: Option<String>,
    pub now: Option<String>,
    pub known: bool,
}

/// Work that is not finished, out of the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stash {
    pub words: String,
    pub puts: BTreeMap<String, Put>,
}

/// What was going on when both sides had changed the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Way {
    Merge,
    Squash,
    Rebase(Act, Journey),
    Pick { rest: Vec<usize>, from: usize },
    Stash,
}

/// Where somebody stands.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Head {
    Branch(String),
    Commit(usize),
}

/// What a search has found out about a commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Good,
    Bad,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub parents: Vec<usize>,
    pub kind: Kind,
    pub message: String,
    /// The branch it was made on, for its place on the board.
    pub on: String,
    /// What the files looked like, where a lesson is about files.
    pub files: BTreeMap<String, String>,
}

/// The search for the commit that broke something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub bad: usize,
    pub good: usize,
    /// Where one stood before.
    pub from: Head,
    pub marks: BTreeMap<usize, Mark>,
    pub found: Option<usize>,
}

/// Git waits for an answer: both sides have changed the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    pub way: Way,
    /// The commit that is merged or copied, and the word it was called by.
    pub with: usize,
    pub word: String,
    /// The files that are still open: what stood in ours and in theirs.
    pub files: BTreeMap<String, (String, String)>,
}

/// A repository, and the server beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    /// Every commit that ever was, here or on the server. None is ever thrown away.
    pub commits: Vec<Commit>,
    /// Which of them are here.
    pub here: BTreeSet<usize>,
    pub branches: BTreeMap<String, usize>,
    /// `origin/main` and its like: where the server stood when it was last asked.
    pub remotes: BTreeMap<String, usize>,
    pub tags: BTreeMap<String, usize>,
    pub head: Head,
    /// Where `HEAD` has been and why, the newest last.
    pub diary: Vec<(usize, String)>,
    /// The branches of the server.
    pub server: Option<BTreeMap<String, usize>>,
    pub files: Option<Files>,
    pub search: Option<Search>,
    pub clash: Option<Clash>,
    pub todo: Option<Todo>,
    /// The newest first.
    pub stash: Vec<Stash>,
    /// The branch whose work waits in the index for one commit.
    pub squash: Option<(usize, String)>,
    /// The commit that broke the program, for a search.
    pub broken: Option<usize>,
    /// The branch before this one, for `git switch -`.
    pub(crate) before: Option<Head>,
}

impl Default for Repo {
    fn default() -> Self {
        let first = Commit {
            parents: Vec::new(),
            kind: Kind::Own,
            message: "first commit".into(),
            on: "main".into(),
            files: BTreeMap::new(),
        };
        Self {
            commits: vec![first],
            here: BTreeSet::from([0]),
            branches: BTreeMap::from([("main".into(), 0)]),
            remotes: BTreeMap::new(),
            tags: BTreeMap::new(),
            head: Head::Branch("main".into()),
            diary: vec![(0, "commit (initial): first commit".into())],
            server: None,
            files: None,
            search: None,
            clash: None,
            todo: None,
            stash: Vec::new(),
            squash: None,
            broken: None,
            before: None,
        }
    }
}

impl Repo {
    /// The commit one stands on.
    #[must_use]
    pub fn at(&self) -> usize {
        match &self.head {
            Head::Branch(name) => self.branches.get(name).copied().unwrap_or_default(),
            Head::Commit(at) => *at,
        }
    }

    /// Its short name on the board: `C4`, and `C2'` for a copy of `C2`.
    #[must_use]
    pub fn name(&self, at: usize) -> String {
        let Some(commit) = self.commits.get(at) else {
            return String::new();
        };
        // The third of its kind has two marks.
        let before = self.commits.iter().take(at);
        let times = before.filter(|c| c.kind == commit.kind).count() + 1;
        match commit.kind {
            Kind::Copy(of) | Kind::Amend(of) => self.name(of) + &"'".repeat(times),
            _ => {
                let own = self.commits.iter().take(at + 1);
                let own = own.filter(|c| !matches!(c.kind, Kind::Copy(_) | Kind::Amend(_)));
                format!("C{}", own.count())
            }
        }
    }

    /// This commit and all before it.
    #[must_use]
    pub fn past(&self, at: usize) -> BTreeSet<usize> {
        let (mut seen, mut open) = (BTreeSet::new(), vec![at]);
        while let Some(next) = open.pop() {
            if seen.insert(next)
                && let Some(commit) = self.commits.get(next)
            {
                open.extend(&commit.parents);
            }
        }
        seen
    }

    /// Everything a name still leads to.
    #[must_use]
    pub fn alive(&self) -> BTreeSet<usize> {
        let names = self.branches.values().chain(self.remotes.values());
        let names = names.chain(self.tags.values()).copied();
        let mut all = BTreeSet::new();
        let search = self.search.iter().flat_map(|s| [s.bad, s.good]);
        for at in names.chain([self.at()]).chain(search) {
            all.extend(self.past(at));
        }
        all
    }

    /// The last commit two of them have in common.
    #[must_use]
    pub fn common(&self, a: usize, b: usize) -> Option<usize> {
        self.past(a).intersection(&self.past(b)).max().copied()
    }

    /// What a commit is, whatever number it got.
    fn shape(&self, at: usize) -> u64 {
        let mut hash = DefaultHasher::new();
        if let Some(commit) = self.commits.get(at) {
            let of = |of: usize| self.origin(of);
            match commit.kind {
                Kind::Own => 0_u8.hash(&mut hash),
                Kind::Copy(it) => (1_u8, of(it)).hash(&mut hash),
                Kind::Revert(it) => (2_u8, of(it)).hash(&mut hash),
                Kind::Amend(it) => (3_u8, of(it)).hash(&mut hash),
                Kind::Merge => 4_u8.hash(&mut hash),
                Kind::Squash(it) => (5_u8, of(it)).hash(&mut hash),
                Kind::Join { last, count } => (6_u8, of(last), count).hash(&mut hash),
            }
            for parent in &commit.parents {
                self.shape(*parent).hash(&mut hash);
            }
            if self.files.is_some() {
                commit.files.hash(&mut hash);
            }
        }
        hash.finish()
    }

    /// What was copied in the first place, by its place in the tree it came from.
    fn origin(&self, at: usize) -> (u8, u64) {
        match self.commits.get(at).map(|c| c.kind) {
            Some(Kind::Copy(of)) => self.origin(of),
            Some(Kind::Amend(of)) => (1, self.origin(of).1),
            _ => (0, self.shape(at)),
        }
    }

    /// Whether two trees show the same: the same names on commits of the same kind.
    #[must_use]
    pub fn like(&self, other: &Self) -> bool {
        let names = |all: &BTreeMap<String, usize>, of: &Self| -> Vec<(String, u64)> {
            let all = all.iter();
            all.map(|(name, at)| (name.clone(), of.shape(*at)))
                .collect()
        };
        let head = |of: &Self| match &of.head {
            Head::Branch(name) => (name.clone(), 0),
            Head::Commit(at) => (String::new(), of.shape(*at)),
        };
        let server = |of: &Self| of.server.as_ref().map(|s| names(s, of));
        let found = |of: &Self| of.search.as_ref().map(|s| s.found);
        let open = |of: &Self| of.clash.as_ref().map(|c| c.files.clone());
        let list = |of: &Self| {
            let lines = of.todo.as_ref().map(|t| &t.lines);
            lines.map(|l| {
                l.iter()
                    .map(|(a, at)| (*a, of.shape(*at)))
                    .collect::<Vec<_>>()
            })
        };
        let aside = |of: &Self| of.stash.iter().map(|s| s.puts.clone()).collect::<Vec<_>>();
        let waits = |of: &Self| of.squash.as_ref().map(|(at, _)| of.shape(*at));
        names(&self.branches, self) == names(&other.branches, other)
            && names(&self.remotes, self) == names(&other.remotes, other)
            && names(&self.tags, self) == names(&other.tags, other)
            && head(self) == head(other)
            && server(self) == server(other)
            && found(self) == found(other)
            && open(self) == open(other)
            && list(self) == list(other)
            && aside(self) == aside(other)
            && waits(self) == waits(other)
            && self.files == other.files
    }

    /// The commit a word means: a branch, a tag, `HEAD~2`, `HEAD@{1}`, `origin/main`, `C3`.
    #[must_use]
    pub fn find(&self, word: &str) -> Option<usize> {
        if let Some((name, back)) = word.split_once("@{") {
            let back: usize = back.strip_suffix('}')?.parse().ok()?;
            if !matches!(name, "" | "HEAD") {
                return None;
            }
            let at = self.diary.len().checked_sub(back + 1)?;
            return self.diary.get(at).map(|(at, _)| *at);
        }
        let end = word.find(['~', '^']).unwrap_or(word.len());
        let (name, mut steps) = word.split_at(end);
        let mut at = self.named(name)?;
        while let Some(sign) = steps.chars().next() {
            steps = &steps[1..];
            let digits = steps.find(|c: char| !c.is_ascii_digit());
            let (number, rest) = steps.split_at(digits.unwrap_or(steps.len()));
            steps = rest;
            let number = if number.is_empty() {
                1
            } else {
                number.parse().ok()?
            };
            let parents = |at: usize| self.commits.get(at).map(|c| c.parents.as_slice());
            match sign {
                '~' => {
                    for _ in 0..number {
                        at = *parents(at)?.first()?;
                    }
                }
                '^' if number > 0 => at = *parents(at)?.get(number - 1)?,
                '^' => {}
                _ => return None,
            }
        }
        Some(at)
    }

    fn named(&self, name: &str) -> Option<usize> {
        if matches!(name, "HEAD" | "@") {
            return Some(self.at());
        }
        let known = self.branches.get(name).or_else(|| self.tags.get(name));
        let known = known.or_else(|| self.remotes.get(name.strip_prefix("origin/")?));
        let same = |at: &&usize| self.name(**at).eq_ignore_ascii_case(name);
        known.or_else(|| self.here.iter().find(same)).copied()
    }
}
