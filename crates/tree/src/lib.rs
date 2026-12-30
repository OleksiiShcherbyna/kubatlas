//! A small Git that lives in memory. It knows commits, branches, tags, a server and three places
//! for files, and answers as the real one does. Nothing is written to the disk.
//!
//! What it leaves out it says so: whoever types something else is sent to the real terminal.

mod files;

mod model;
mod plan;
mod run;

pub use files::{Files, Shelf};

pub use model::{Commit, Head, Kind, Mark, Repo};
pub use plan::{Flag, Node, Plan, Sort};
pub use run::{Oops, Said, Told};
