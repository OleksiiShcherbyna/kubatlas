//! What there is to learn: the official curriculum, the tasks and the values drawn for them.
//!
//! A task is one TOML file. Nothing here talks to a cluster, and nothing here is ever copied
//! into one: solutions and checks stay on the side of the program.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod art;
mod curriculum;
pub mod drill;
pub mod lesson;
mod library;
pub mod own;
mod params;
pub mod picture;
pub mod scene;
mod task;

pub use curriculum::{
    Competency, Curriculum, Domain, Exam, ExamKind, Place, Station, Subject, Video,
};
pub use drill::{Drill, Slip};
pub use lesson::{Lesson, Part};
pub use library::{Library, Problem};
pub use params::{Param, Seed, Values, fill};
pub use picture::Picture;
pub use task::{
    Check, Choice, Doc, Kind, Language, Level, Matcher, Need, Rule, Source, Task, Translation,
    is_note,
};

/// What can go wrong while reading tasks.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file or folder could not be read or written.
    #[error("{path}: {source}")]
    Io {
        /// Which one.
        path: String,
        /// Why.
        source: std::io::Error,
    },
    /// A file is not what it should be.
    #[error("{path}: {message}")]
    Format {
        /// Which one.
        path: String,
        /// Why.
        message: String,
    },
}

impl Error {
    pub(crate) fn io(path: &std::path::Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            source,
        }
    }

    pub(crate) fn format(path: &std::path::Path, message: impl ToString) -> Self {
        Self::Format {
            path: path.display().to_string(),
            message: message.to_string(),
        }
    }
}

/// The result of reading tasks.
pub type Result<T> = std::result::Result<T, Error>;
