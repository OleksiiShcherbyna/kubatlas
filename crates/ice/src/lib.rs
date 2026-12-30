//! A small Linux that lives in memory. It knows folders, files, rights, pipes, processes and
//! services, and answers as the real one does. Nothing on the disk is touched.
//!
//! What it leaves out it says so: whoever types something else is sent to the real terminal.

mod care;
mod edit;
mod hand;
mod line;
mod model;
mod net;
mod script;
mod shell;
mod tools;
mod work;

pub use model::{
    Editor, Host, Kind, Linux, Mount, Node, Package, Process, Spot, State, Timer, Unit, above,
    human, last, within,
};
pub use shell::{Note, Said};
