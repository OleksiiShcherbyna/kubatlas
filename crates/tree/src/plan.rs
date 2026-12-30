//! Where everything stands on the board: a commit in a column and a lane, and the names on it.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Head, Kind, Mark, Repo};

/// What a commit looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Plain,
    Copy,
    Revert,
    Merge,
    /// Several became one.
    Joined,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub commit: usize,
    pub name: String,
    pub message: String,
    pub sort: Sort,
    pub column: usize,
    pub lane: usize,
    /// Which colour: one for every branch.
    pub tone: usize,
    /// No name leads to it any more.
    pub lost: bool,
    pub mark: Option<Mark>,
    pub parents: Vec<usize>,
    /// The commit it repeats.
    pub origin: Option<usize>,
}

/// A name on a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flag {
    /// Where one stands. It is above, the others are below.
    Head,
    Branch {
        name: String,
        tone: usize,
        here: bool,
    },
    Remote {
        name: String,
        tone: usize,
    },
    Tag(String),
}

/// A tree with everything in its place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub nodes: Vec<Node>,
    /// The commit, and what stands on it, in this order.
    pub flags: Vec<(usize, Flag)>,
}

impl Plan {
    /// The repository at hand.
    #[must_use]
    pub fn of(repo: &Repo) -> Self {
        let alive = repo.alive();
        let shown: BTreeSet<usize> = alive.union(&repo.here).copied().collect();
        let mut plan = Self {
            nodes: place(repo, &shown, &alive),
            flags: Vec::new(),
        };
        if repo.commits.is_empty() {
            return plan;
        }
        plan.flags.push((repo.at(), Flag::Head));
        let tones = tones(repo);
        let tone = |name: &str| tones.get(name).copied().unwrap_or_default();
        for (name, at) in &repo.branches {
            let flag = Flag::Branch {
                name: name.clone(),
                tone: tone(name),
                here: repo.head == Head::Branch(name.clone()),
            };
            plan.flags.push((*at, flag));
        }
        for (name, at) in &repo.remotes {
            let flag = Flag::Remote {
                name: format!("origin/{name}"),
                tone: tone(name),
            };
            plan.flags.push((*at, flag));
        }
        for (name, at) in &repo.tags {
            plan.flags.push((*at, Flag::Tag(name.clone())));
        }
        plan
    }

    /// The server, if there is one.
    #[must_use]
    pub fn server(repo: &Repo) -> Option<Self> {
        let server = repo.server.as_ref()?;
        let mut shown = BTreeSet::new();
        for at in server.values() {
            shown.extend(repo.past(*at));
        }
        let tones = tones(repo);
        let flag = |(name, at): (&String, &usize)| {
            let tone = tones.get(name).copied().unwrap_or_default();
            let name = name.clone();
            (
                *at,
                Flag::Branch {
                    name,
                    tone,
                    here: false,
                },
            )
        };
        Some(Self {
            nodes: place(repo, &shown, &shown),
            flags: server.iter().map(flag).collect(),
        })
    }

    #[must_use]
    pub fn columns(&self) -> usize {
        self.nodes.iter().map(|n| n.column + 1).max().unwrap_or(0)
    }

    #[must_use]
    pub fn lanes(&self) -> usize {
        self.nodes.iter().map(|n| n.lane + 1).max().unwrap_or(0)
    }

    #[must_use]
    pub fn node(&self, commit: usize) -> Option<&Node> {
        self.nodes.iter().find(|n| n.commit == commit)
    }
}

/// Every branch keeps its colour for as long as the board stands.
fn tones(repo: &Repo) -> BTreeMap<String, usize> {
    let mut all = BTreeMap::from([("main".to_owned(), 0)]);
    let made = repo
        .commits
        .iter()
        .map(|c| &c.on)
        .filter(|on| !on.is_empty());
    for name in made.chain(repo.branches.keys()) {
        let next = all.len();
        all.entry(name.clone()).or_insert(next);
    }
    all
}

fn place(repo: &Repo, shown: &BTreeSet<usize>, alive: &BTreeSet<usize>) -> Vec<Node> {
    let tones = tones(repo);
    let parents = |at: usize| repo.commits.get(at).map_or(&[][..], |c| &c.parents);
    let mut columns: BTreeMap<usize, usize> = BTreeMap::new();
    for commit in shown {
        let before = parents(*commit).iter().filter_map(|p| columns.get(p));
        let column = before.max().map_or(0, |c| c + 1);
        columns.insert(*commit, column);
    }
    // The line of `main` comes first, then the rest, and what is lost makes room for all of them.
    let mut order: Vec<usize> = Vec::new();
    let mut next = repo.branches.get("main").copied();
    while let Some(commit) = next.filter(|c| shown.contains(c)) {
        order.push(commit);
        next = parents(commit).first().copied();
    }
    order.reverse();
    let rest = alive.intersection(shown).chain(shown.difference(alive));
    for commit in rest {
        if !order.contains(commit) {
            order.push(*commit);
        }
    }
    let mut at: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    // A lane for every branch, in the order in which they came.
    let mut lanes: Vec<&str> = vec!["main"];
    let mut taken: BTreeSet<(usize, usize)> = BTreeSet::new();
    for commit in order {
        let (Some(it), Some(column)) = (repo.commits.get(commit), columns.get(&commit)) else {
            continue;
        };
        let own = lanes.iter().position(|l| *l == it.on);
        let own = own.unwrap_or_else(|| {
            lanes.push(&it.on);
            lanes.len() - 1
        });
        let near: Vec<(usize, usize)> = at
            .iter()
            .filter(|(other, _)| it.parents.contains(other) || parents(**other).contains(&commit))
            .map(|(_, place)| *place)
            .collect();
        // The cells of this commit and of the lines that run straight to it.
        let cells = |lane: usize| {
            let mut cells = vec![(*column, lane)];
            for (c, _) in near.iter().filter(|(_, l)| *l == lane) {
                cells.extend((c.min(column) + 1..*c.max(column)).map(|c| (c, lane)));
            }
            cells
        };
        let free = |lane: &usize| cells(*lane).iter().all(|cell| !taken.contains(cell));
        let lane = (own..).find(free).unwrap_or(own);
        taken.extend(cells(lane));
        at.insert(commit, (*column, lane));
    }
    // Lanes without anything on them close up.
    let used: BTreeSet<usize> = at.values().map(|(_, lane)| *lane).collect();
    let nodes = at.iter().filter_map(|(commit, (column, lane))| {
        let it = repo.commits.get(*commit)?;
        Some(Node {
            commit: *commit,
            name: repo.name(*commit),
            message: it.message.clone(),
            sort: match it.kind {
                Kind::Own => Sort::Plain,
                Kind::Squash(_) | Kind::Join { .. } => Sort::Joined,
                Kind::Copy(_) | Kind::Amend(_) => Sort::Copy,
                Kind::Revert(_) => Sort::Revert,
                Kind::Merge => Sort::Merge,
            },
            column: *column,
            lane: used.iter().position(|l| l == lane).unwrap_or(0),
            tone: tones.get(&it.on).copied().unwrap_or(*lane),
            lost: !alive.contains(commit),
            mark: repo
                .search
                .as_ref()
                .and_then(|s| s.marks.get(commit).copied()),
            parents: it.parents.clone(),
            origin: match it.kind {
                Kind::Copy(of)
                | Kind::Amend(of)
                | Kind::Revert(of)
                | Kind::Squash(of)
                | Kind::Join { last: of, .. } => Some(of),
                _ => None,
            },
        })
    });
    nodes.collect()
}
