//! What a board is about: a repository of Git, a small Linux, a small Docker or a small
//! Kubernetes. All are typed into, pressed and carried about in the same way.

use kubatlas_dock::Harbor;
use kubatlas_hive::Cluster;
use kubatlas_ice::{Linux, Note, Spot};

use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum World {
    Git(Box<Repo>),
    Ice(Box<Linux>),
    Dock(Box<Harbor>),
    Hive(Box<Cluster>),
}

/// What a hand has hold of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    Git(Target),
    Ice(Spot),
    Dock(kubatlas_dock::Spot),
    Hive(kubatlas_hive::Spot),
}

/// What a line led to.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub ok: bool,
    pub lines: Vec<String>,
    pub say: Say,
    /// What stood before the line that was typed.
    pub sign: String,
}

/// What is worth a sentence.
#[derive(Debug, Clone, PartialEq)]
pub enum Say {
    Nothing,
    Told(Told),
    Oops(Oops),
    Note(Note),
    Dock(kubatlas_dock::Note),
    Hive(kubatlas_hive::Note),
}

impl World {
    /// Nothing if the beginning cannot be made, which a test rules out.
    pub fn begin(tree: &Tree) -> Option<Self> {
        let lines = lines(&tree.start);
        if tree.ice {
            Some(Self::Ice(Box::new(Linux::begin(lines).ok()?)))
        } else if tree.dock {
            Some(Self::Dock(Box::new(Harbor::begin(lines).ok()?)))
        } else if tree.hive {
            Some(Self::Hive(Box::new(Cluster::begin(lines).ok()?)))
        } else {
            Some(Self::Git(Box::new(Repo::begin(lines).ok()?)))
        }
    }

    pub fn meanwhile(&mut self, all: &[String]) -> Option<()> {
        match self {
            Self::Git(repo) => repo.meanwhile(lines(all)).ok(),
            Self::Ice(linux) => linux.meanwhile(lines(all)).ok(),
            Self::Dock(harbor) => harbor.meanwhile(lines(all)).ok(),
            Self::Hive(cluster) => cluster.meanwhile(lines(all)).ok(),
        }
    }

    /// Whether something here goes on by itself.
    pub fn moves(&self) -> bool {
        matches!(self, Self::Hive(cluster) if cluster.moves())
    }

    /// One small step of what goes on by itself. Says whether there was one.
    pub fn tick(&mut self) -> bool {
        match self {
            Self::Hive(cluster) => cluster.tick(),
            _ => false,
        }
    }

    /// Lets everything come to rest.
    pub fn settle(&mut self) {
        if let Self::Hive(cluster) = self {
            cluster.settle();
        }
    }

    /// What stands before the line: whose shell it is, or that an editor is open.
    pub fn sign(&self) -> String {
        match self {
            Self::Ice(linux) if linux.editor.is_some() => "·".into(),
            Self::Ice(linux) => {
                let end = if linux.me == "root" { "#" } else { "$" };
                format!("{} {end}", linux.host).trim_start().to_owned()
            }
            Self::Git(_) | Self::Dock(_) | Self::Hive(_) => "$".into(),
        }
    }

    pub fn run(&mut self, line: &str) -> Answer {
        let sign = self.sign();
        match self {
            Self::Git(repo) => match repo.run(line) {
                Ok(said) => Answer {
                    ok: true,
                    say: said.told.last().cloned().map_or(Say::Nothing, Say::Told),
                    lines: said.lines,
                    sign,
                },
                Err(why) => Answer {
                    ok: false,
                    lines: Vec::new(),
                    say: Say::Oops(why),
                    sign,
                },
            },
            Self::Ice(linux) => {
                let said = linux.run(line);
                Answer {
                    ok: said.ok,
                    lines: said.lines,
                    sign,
                    say: said.note.map_or(Say::Nothing, Say::Note),
                }
            }
            Self::Dock(harbor) => {
                let said = harbor.run(line);
                Answer {
                    ok: said.ok,
                    lines: said.lines,
                    sign,
                    say: said.note.map_or(Say::Nothing, Say::Dock),
                }
            }
            Self::Hive(cluster) => {
                let said = cluster.run(line);
                Answer {
                    ok: said.ok,
                    lines: said.lines,
                    sign,
                    say: said.note.map_or(Say::Nothing, Say::Hive),
                }
            }
        }
    }

    /// Whether nothing worth taking back has happened since `before`.
    pub fn same(&self, before: &Self) -> bool {
        match (self, before) {
            (Self::Ice(a), Self::Ice(b)) => a.like(b) && a.at == b.at && a.me == b.me,
            (Self::Dock(a), Self::Dock(b)) => a.like(b),
            (Self::Hive(a), Self::Hive(b)) => a.same(b),
            _ => self == before,
        }
    }

    /// Whether the step that began as `begun` is done.
    pub fn reached(&self, begun: &Self, goal: &Self) -> bool {
        match (self, begun, goal) {
            (Self::Git(repo), _, Self::Git(goal)) => repo.like(goal),
            (Self::Ice(linux), Self::Ice(begun), Self::Ice(goal)) => {
                // Where I stand and who I am counts only where the step is about that.
                let went = goal.at == begun.at || goal.at == linux.at;
                let me = goal.me == begun.me || goal.me == linux.me;
                let looks = goal.like(begun) && goal.at == begun.at && goal.me == begun.me;
                linux.like(goal) && went && me && (!looks || linux.says_like(goal))
            }
            (Self::Dock(harbor), Self::Dock(begun), Self::Dock(goal)) => {
                harbor.like(goal) && (!goal.like(begun) || harbor.says_like(goal))
            }
            (Self::Hive(cluster), Self::Hive(begun), Self::Hive(goal)) => {
                // Whoever only looked has to have asked, and so has whoever took a pod away: another
                // one is there already, as if nothing had been.
                let looks = goal.like(begun);
                !cluster.moves() && cluster.like(goal) && (!looks || cluster.says_like(goal))
            }
            _ => false,
        }
    }

    /// Whether what was broken works again, whatever way it was mended.
    pub fn mended(&self, goal: &Self, proof: &[String]) -> bool {
        let whole = match (self, goal) {
            (Self::Hive(cluster), Self::Hive(goal)) => !cluster.moves() && cluster.serves(goal),
            _ => true,
        };
        let says = |of: &Self, line: &String| {
            let said = of.clone().run(line);
            (said.ok, said.lines)
        };
        whole
            && proof
                .iter()
                .all(|line| says(self, line) == says(goal, line))
    }

    pub fn offers(&self, what: &Who, goal: &Self) -> Vec<String> {
        match (self, what, goal) {
            (Self::Git(repo), Who::Git(what), Self::Git(goal)) => repo.offers(what, goal),
            (Self::Ice(linux), Who::Ice(what), Self::Ice(goal)) => linux.offers(what, goal),
            (Self::Dock(harbor), Who::Dock(what), Self::Dock(goal)) => harbor.offers(what, goal),
            (Self::Hive(cluster), Who::Hive(what), Self::Hive(goal)) => cluster.offers(what, goal),
            _ => Vec::new(),
        }
    }

    pub fn at_hand(&self, goal: &Self) -> Vec<String> {
        match (self, goal) {
            (Self::Git(repo), Self::Git(goal)) => repo.at_hand(goal),
            (Self::Ice(linux), Self::Ice(goal)) => linux.at_hand(goal),
            (Self::Dock(harbor), Self::Dock(goal)) => harbor.at_hand(goal),
            (Self::Hive(cluster), Self::Hive(goal)) => cluster.at_hand(goal),
            _ => Vec::new(),
        }
    }

    pub fn carried(&self, what: &Who, onto: &Who, goal: &Self) -> Option<String> {
        match (self, what, onto) {
            (Self::Git(repo), Who::Git(what), Who::Git(onto)) => repo.carried(what, onto),
            (Self::Ice(linux), Who::Ice(what), Who::Ice(onto)) => linux.carried(what, onto),
            (Self::Dock(harbor), Who::Dock(what), Who::Dock(onto)) => match goal {
                Self::Dock(goal) => harbor.carried(what, onto, goal),
                _ => None,
            },
            (Self::Hive(cluster), Who::Hive(what), Who::Hive(onto)) => cluster.carried(what, onto),
            _ => None,
        }
    }

    /// Everything that can be pressed.
    #[cfg(test)]
    pub fn all(&self) -> Vec<Who> {
        match self {
            Self::Git(repo) => repo.targets().into_iter().map(Who::Git).collect(),
            Self::Ice(linux) => linux.spots().into_iter().map(Who::Ice).collect(),
            Self::Dock(harbor) => harbor.spots().into_iter().map(Who::Dock).collect(),
            Self::Hive(cluster) => cluster.spots().into_iter().map(Who::Hive).collect(),
        }
    }

    /// The open list of a rebase.
    pub fn todo(&self) -> Option<(&Repo, &Todo)> {
        match self {
            Self::Git(repo) => Some((repo, repo.todo.as_ref()?)),
            Self::Ice(_) | Self::Dock(_) | Self::Hive(_) => None,
        }
    }

    pub fn git(&self) -> Option<&Repo> {
        match self {
            Self::Git(repo) => Some(repo),
            Self::Ice(_) | Self::Dock(_) | Self::Hive(_) => None,
        }
    }

    /// How the card of a thing is called.
    pub fn name_of(&self, what: &Who, language: Language) -> String {
        match (self, what) {
            (Self::Git(repo), Who::Git(what)) => workshop::name_of(repo, what, language),
            (Self::Ice(linux), Who::Ice(what)) => ice::name_of(linux, what, language),
            (Self::Dock(harbor), Who::Dock(what)) => dock::name_of(harbor, what, language),
            (Self::Hive(cluster), Who::Hive(what)) => hive::name_of(cluster, what, language),
            _ => String::new(),
        }
    }

    /// The sentence for what just happened.
    pub fn words(&self, say: &Say, language: Language) -> Option<String> {
        match (self, say) {
            (Self::Git(repo), Say::Told(what)) => Some(told(repo, what, language)),
            (_, Say::Oops(why)) => Some(oops(why, language)),
            (Self::Ice(linux), Say::Note(note)) => Some(ice::noted(linux, note, language)),
            (Self::Dock(_), Say::Dock(note)) => Some(dock::noted(note, language)),
            (Self::Hive(_), Say::Hive(note)) => Some(hive::noted(note, language)),
            _ => None,
        }
    }

    /// What a command does.
    pub fn about(&self, line: &str, language: Language) -> &'static str {
        match self {
            Self::Git(_) => workshop::about(line, language),
            Self::Ice(_) => ice::about(line, language),
            Self::Dock(_) => dock::about(line, language),
            Self::Hive(_) => hive::about(line, language),
        }
    }
}
