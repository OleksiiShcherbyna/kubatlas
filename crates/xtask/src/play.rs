//! The living lessons as a page: the program of `crates/play` for a browser, and what loads it.

use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};
use wasm_bindgen_cli_support::Bindgen;

use crate::Outcome;

const TARGET: &str = "wasm32-unknown-unknown";

pub fn make(root: &Path, out: &Path) -> Outcome {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let built = Command::new(cargo)
        .current_dir(root)
        .args(["build", "--release", "--locked", "-p", "kubatlas-play"])
        .args(["--target", TARGET])
        // wasm-bindgen reads the notes that are stripped elsewhere, and then removes them itself.
        .args(["--config", "profile.release.strip='debuginfo'"])
        .status()?;
    if !built.success() {
        return Err(format!("not built; is the target there? rustup target add {TARGET}").into());
    }
    std::fs::create_dir_all(out)?;
    let program = root.join(format!("target/{TARGET}/release/kubatlas-play.wasm"));
    Bindgen::new()
        .input_path(program)
        .out_name("play")
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(out)?;
    // A browser keeps files for a while. The program and what loads it fit only each other, so the
    // page asks for both by the number of this very build.
    let program = std::fs::read(out.join("play_bg.wasm"))?;
    let version: String = Sha256::digest(&program)[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let page = include_str!("play.html").replace("VERSION", &version);
    std::fs::write(out.join("index.html"), page)?;
    // The page of the questions brings it as well; alone, this folder still has its sign.
    std::fs::copy(root.join("assets/icon-256.png"), out.join("../icon.png"))?;
    println!("{}: {} KB", out.display(), program.len() / 1024);
    Ok(())
}
