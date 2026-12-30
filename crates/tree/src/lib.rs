//! A small Git that lives in memory. It knows commits, branches, tags, a server and three places
//! for files, and answers as the real one does. Nothing is written to the disk.
//!
//! What it leaves out it says so: whoever types something else is sent to the real terminal.

mod files;
mod hand;
mod model;
mod plan;
mod replay;
mod run;

pub use files::{Files, Shelf};
pub use hand::Target;
pub use model::{Act, Clash, Commit, Head, Kind, Mark, Put, Repo, Stash, Todo, Way};
pub use plan::{Flag, Node, Plan, Sort};
pub use replay::Journey;
pub use run::{Oops, Said, Told};
