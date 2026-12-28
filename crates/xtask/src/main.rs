//! Chores of the project: `cargo xtask icons` and `cargo xtask pack`.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod icons;
mod pack;

use std::path::{Path, PathBuf};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The folder of the project.
fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}

fn main() -> Outcome {
    match std::env::args().nth(1).as_deref() {
        Some("icons") => icons::make(&root().join("assets")),
        Some("pack") => pack::make(&root()),
        _ => Err("cargo xtask icons: the icon files from assets/icon.png\n\
                  cargo xtask pack: the files of a release from a finished release build"
            .into()),
    }
}
