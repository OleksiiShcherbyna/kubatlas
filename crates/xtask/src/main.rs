//! Chores of the project. Without a name `cargo xtask` lists them.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod check;
mod frame;
mod fresh;
mod icons;
mod key;
mod lab;
mod pack;
#[cfg(feature = "play")]
mod play;
mod web;

use std::path::{Path, PathBuf};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The folder of the project.
fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}

fn main() -> Outcome {
    match std::env::args().nth(1).as_deref() {
        Some("check") => check::all(&root()),
        Some("icons") => icons::make(&root().join("assets")),
        Some("lab") => lab::make(&root().join("dist/lab"), std::env::args().nth(2).as_deref()),
        Some("fresh") => fresh::look(&root(), std::env::args().nth(2).as_deref() == Some("fix")),
        Some("frame") => match (std::env::args().nth(2), std::env::args().nth(3)) {
            (Some(from), Some(to)) => frame::make(Path::new(&from), Path::new(&to)),
            _ => Err("cargo xtask frame <picture> <finished picture>".into()),
        },
        Some("web") => web::make(&root(), &root().join("dist/web")),
        #[cfg(feature = "play")]
        Some("play") => play::make(&root(), &root().join("dist/web/play")),
        Some("describe") => pack::describe(
            &root().join("dist"),
            std::env::args().nth(2).as_deref() == Some("signed"),
        ),
        Some("key") => key::make(&root().join("crates/update/release.pub")),
        Some("app") => pack::open(&root()),
        Some("pack") => pack::make(&root()),
        _ => Err("cargo xtask check: all that this computer can find out before a push\n\
                  cargo xtask icons: the icon files from assets/icon.png\n\
                  cargo xtask lab: the files of a lab in dist/lab, so that nothing is downloaded later;\n\
                  \x20                with `cluster` only those of Kubernetes\n\
                  cargo xtask app: builds the program and opens it, on a Mac with its icon\n\
                  cargo xtask pack: the files of a release from a finished release build\n\
                  cargo xtask describe: latest.json for the files in dist;\n\
                  \x20                with `signed` it fails without the key\n\
                  cargo xtask key: the pair of keys that releases are signed with, once and for all\n\
                  cargo xtask fresh: versions, links, videos and curricula that have grown old;\n\
                  \x20                with `fix` small new versions are taken over\n\
                  cargo xtask frame: a picture of a page as it is in the README\n\
                  cargo xtask web: the pages to try it in a browser, in dist/web\n\
                  cargo play: the living lessons for a browser, in dist/web/play"
            .into()),
    }
}
