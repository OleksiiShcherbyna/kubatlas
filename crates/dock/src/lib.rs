//! A small Docker that lives in memory: images made of sheets, containers, networks, volumes, a
//! registry and Compose. It answers as the real one does, and nothing on the computer is touched.

mod compose;
mod hand;
mod image;
mod inside;
mod model;
mod run;
mod show;
pub mod words;

pub use model::{Freight, Harbor, Image, Mount, Net, Note, Said, Sheet, Spot, State, sum};
