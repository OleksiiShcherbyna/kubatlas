//! Puts every task into the program, so that it is one file to install.
//!
//! Compressed they take a fifth of their size. JSON, because reading it needs less code than TOML.

use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    println!("cargo::rerun-if-changed={}", dir.display());
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join("../../content");
    let mut files = Vec::new();
    collect(&content.join("tasks"), &mut files)?;
    collect(&content.join("imported"), &mut files)?;
    let read = |file: &Path| -> Result<toml::Value, Box<dyn std::error::Error>> {
        println!("cargo::rerun-if-changed={}", file.display());
        let text = std::fs::read_to_string(file)?;
        toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()).into())
    };
    let mut tasks = files
        .iter()
        .map(|file| read(file))
        .collect::<Result<Vec<_>, _>>()?;
    // The program looks for a task by halves.
    tasks.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let put = |name: &str, json: Vec<u8>| {
        std::fs::write(
            out.join(name),
            miniz_oxide::deflate::compress_to_vec(&json, 9),
        )
    };
    put("tasks", serde_json::to_vec(&tasks)?)?;
    let curriculum = read(&content.join("curriculum.toml"))?;
    put("curriculum", serde_json::to_vec(&curriculum)?)?;
    Ok(())
}
