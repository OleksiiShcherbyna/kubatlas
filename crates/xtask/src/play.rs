//! The living lessons as a page: the program of `crates/play` for a browser, and what loads it.

use std::path::Path;
use std::process::Command;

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
    std::fs::write(out.join("index.html"), include_str!("play.html"))?;
    // The page of the questions brings it as well; alone, this folder still has its sign.
    std::fs::copy(root.join("assets/icon-256.png"), out.join("../icon.png"))?;
    let size = std::fs::metadata(out.join("play_bg.wasm"))?.len();
    println!("{}: {} KB", out.display(), size / 1024);
    Ok(())
}
