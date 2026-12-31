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
    let read = |file: &Path| -> Result<toml::Value, Box<dyn std::error::Error>> {
        println!("cargo::rerun-if-changed={}", file.display());
        let text = std::fs::read_to_string(file)?;
        toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()).into())
    };
    let levels = |name: &str| -> Result<Vec<toml::Value>, Box<dyn std::error::Error>> {
        let sheet = read(&content.join(format!("trees/{name}.toml")))?;
        Ok(sheet["tree"].as_array().cloned().unwrap_or_default())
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
    let mut sheets = Vec::new();
    collect(&content.join("drills"), &mut sheets)?;
    let sheets = sheets
        .iter()
        .map(|file| read(file))
        .collect::<Result<Vec<_>, _>>()?;
    put("drills", serde_json::to_vec(&sheets)?)?;
    let mut files = Vec::new();
    collect(&content.join("lessons"), &mut files)?;
    files.sort();
    // The levels on the living tree and in the small Linux: some belong to a lesson, some to a task.
    let (mut tasks, mut trees) = (Vec::new(), Vec::new());
    for name in ["git-tasks", "linux-tasks"] {
        tasks.extend(levels(name)?);
    }
    put("trees", serde_json::to_vec(&tasks)?)?;
    put("alarms", serde_json::to_vec(&levels("alarms")?)?)?;
    for name in ["git", "linux", "docker", "kube"] {
        trees.extend(levels(name)?);
    }
    let mut lessons = Vec::new();
    for file in &files {
        let exam = file.parent().and_then(Path::file_name);
        let exam = exam.and_then(|e| e.to_str()).unwrap_or_default();
        let mut sheet = read(file)?;
        for lesson in sheet["lesson"].as_array_mut().into_iter().flatten() {
            if let Some(lesson) = lesson.as_table_mut() {
                lesson.insert("exam".into(), exam.into());
                let own = trees
                    .iter()
                    .position(|t| t.get("lesson") == lesson.get("id"));
                if let Some(mut tree) = own.map(|at| trees.remove(at)) {
                    if let Some(tree) = tree.as_table_mut() {
                        tree.remove("lesson");
                    }
                    lesson.insert("tree".into(), tree);
                }
            }
        }
        lessons.extend(sheet["lesson"].as_array().cloned().unwrap_or_default());
    }
    if let Some(tree) = trees.first() {
        return Err(format!("a tree without its lesson: {:?}", tree.get("lesson")).into());
    }
    put("lessons", serde_json::to_vec(&lessons)?)?;
    let mut curriculum = read(&content.join("curriculum.toml"))?;
    let tips = content.join("tips");
    println!("cargo::rerun-if-changed={}", tips.display());
    for exam in curriculum["exam"].as_array_mut().into_iter().flatten() {
        // Those of the subject come first where there is something to do by hand.
        let hands_on = exam["kind"].as_str() == Some("tasks");
        let names = [&exam["subject"], &exam["id"]].map(|n| n.as_str().unwrap_or("").to_owned());
        let mut all = toml::Table::new();
        for language in ["en", "uk", "ru"] {
            let mut words = String::new();
            for name in names.iter().skip(usize::from(!hands_on)) {
                let file = tips.join(format!("{name}.{language}.md"));
                println!("cargo::rerun-if-changed={}", file.display());
                words += &std::fs::read_to_string(&file)
                    .map_err(|e| format!("{}: {e}", file.display()))?;
            }
            all.insert(language.into(), words.into());
        }
        if let Some(exam) = exam.as_table_mut() {
            exam.insert("tips".into(), all.into());
        }
    }
    put("curriculum", serde_json::to_vec(&curriculum)?)?;
    Ok(())
}
