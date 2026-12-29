//! What has grown old: versions the lab is made of, links, videos and the official curricula.
//!
//! What a machine can renew is renewed with `fix`: a small new version and its checksum. All else
//! is told, because somebody has to read it. A workflow asks once a week.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::SystemTime;

use kubatlas_lab::{K3S, Supply};
use serde_json::Value;

use crate::Outcome;
use crate::lab::{curl, read};

/// Material that nobody has looked at for so many months is worth a look.
const OLD: i64 = 4;

/// What was found.
#[derive(Default)]
struct Report {
    renewed: Vec<String>,
    look: Vec<String>,
}

/// Looks at everything. The report is printed, in Markdown.
pub fn look(root: &Path, fix: bool) -> Outcome {
    let mut report = Report::default();
    // One source that does not answer today must not hide the others.
    for (name, step) in [
        (
            "Kubernetes",
            kubernetes as fn(&Path, bool, &mut Report) -> Outcome,
        ),
        ("Go", go),
        ("Multipass", multipass),
        ("yq", yq),
        ("Ubuntu", ubuntu),
        ("curricula", curricula),
        ("links", links),
        ("videos", videos),
        ("age", age),
    ] {
        if let Err(e) = step(root, fix, &mut report) {
            report.look.push(format!("{name} could not be asked: {e}"));
        }
    }
    let mut text = String::new();
    for (title, lines) in [
        (
            if fix { "Renewed" } else { "Can be renewed" },
            &report.renewed,
        ),
        ("Needs a look", &report.look),
    ] {
        if !lines.is_empty() {
            writeln!(text, "### {title}\n")?;
            for line in lines {
                writeln!(text, "- {line}")?;
            }
            writeln!(text)?;
        }
    }
    print!("{text}");
    if text.is_empty() {
        eprintln!("Everything is fresh.");
    }
    Ok(())
}

/// `v1.37.4+k3s1` as numbers, so that 1.9 comes before 1.10.
fn numbers(version: &str) -> Vec<u64> {
    let parts = version.split(|c: char| !c.is_ascii_digit());
    parts.filter_map(|p| p.parse().ok()).collect()
}

fn newer(a: &str, than: &str) -> bool {
    numbers(a) > numbers(than)
}

fn same_line(a: &str, b: &str) -> bool {
    numbers(a).get(..2) == numbers(b).get(..2)
}

/// Replaces texts in a file. All of them have to be there.
fn put(file: &Path, pairs: &[(&str, &str)]) -> Outcome {
    let mut text = fs::read_to_string(file)?;
    for (old, new) in pairs {
        if !text.contains(old) {
            return Err(format!("{}: there is no {old}", file.display()).into());
        }
        text = text.replace(old, new);
    }
    Ok(fs::write(file, text)?)
}

fn json(url: &str) -> Outcome<Value> {
    Ok(serde_json::from_str(&read(url)?)?)
}

/// GitHub answers a machine of its own only with its token.
fn github(path: &str) -> Outcome<Value> {
    let url = format!("https://api.github.com/{path}");
    let answer = match std::env::var("GH_TOKEN") {
        Ok(token) => curl(&["-H", &format!("Authorization: Bearer {token}"), &url])?,
        Err(_) => curl(&[&url])?,
    };
    Ok(serde_json::from_slice(&answer)?)
}

fn text<'a>(value: &'a Value, key: &str) -> Outcome<&'a str> {
    let found = value[key].as_str();
    found.ok_or_else(|| format!("the answer has no {key}").into())
}

/// What stands between two marks for the first time.
fn between<'a>(all: &'a str, from: &str, to: &str) -> Outcome<&'a str> {
    let rest = all.split_once(from).map(|(_, rest)| rest);
    let found = rest.and_then(|r| r.split_once(to)).map(|(found, _)| found);
    found.ok_or_else(|| format!("nothing after {from}").into())
}

fn kubernetes(root: &Path, fix: bool, report: &mut Report) -> Outcome {
    let all = json("https://update.k3s.io/v1-release/channels")?;
    let channels = all["data"].as_array().ok_or("no channels")?;
    let latest = |id: &str| -> Outcome<&str> {
        let channel = channels.iter().find(|c| c["id"] == id);
        text(channel.ok_or_else(|| format!("no channel {id}"))?, "latest")
    };
    let line: Vec<_> = K3S.split('.').take(2).collect();
    let small = latest(&line.join("."))?;
    if newer(small, K3S) {
        if fix {
            put(&root.join("crates/lab/src/lib.rs"), &[(K3S, small)])?;
        }
        report.renewed.push(format!("Kubernetes {K3S} → {small}"));
    }
    let stable = latest("stable")?;
    if newer(stable, K3S) && !same_line(stable, K3S) {
        report.look.push(format!(
            "Kubernetes {stable} is out and the lab has {K3S}. Move when the exams do: \
             https://docs.linuxfoundation.org/tc-docs/certification/faq-cka-ckad-cks"
        ));
    }
    Ok(())
}

fn go(root: &Path, fix: bool, report: &mut Report) -> Outcome {
    let file = root.join("crates/lab/src/go.rs");
    let ours = fs::read_to_string(&file)?;
    let version = between(&ours, "\nversion=", "\n")?;
    let all = json("https://go.dev/dl/?mode=json")?;
    let all = all.as_array().ok_or("no versions of Go")?;
    for release in all {
        let name = text(release, "version")?.trim_start_matches("go");
        if !newer(name, version) {
            continue;
        }
        if !same_line(name, version) {
            report.look.push(format!(
                "Go {name} is out and the course has {version}: https://go.dev/doc/devel/release"
            ));
            continue;
        }
        let mut pairs = vec![(format!("version={version}"), format!("version={name}"))];
        for arch in ["arm64", "amd64"] {
            let old = between(&ours, &format!("arch={arch} sum="), ";")?;
            let files = release["files"].as_array().ok_or("no files")?;
            let file = files
                .iter()
                .find(|f| f["os"] == "linux" && f["arch"] == arch && f["kind"] == "archive");
            let new = text(file.ok_or("no file for Linux")?, "sha256")?;
            pairs.push((old.to_owned(), new.to_owned()));
        }
        if fix {
            let pairs: Vec<_> = pairs.iter().map(|(a, b)| (&**a, &**b)).collect();
            put(&file, &pairs)?;
        }
        report.renewed.push(format!("Go {version} → {name}"));
    }
    Ok(())
}

/// The checksum GitHub has for a file of a release.
fn digest(release: &Value, ending: &str) -> Outcome<(String, String)> {
    let files = release["assets"].as_array().ok_or("no files")?;
    for file in files {
        let name = text(file, "name")?;
        if name.ends_with(ending) {
            let sum = text(file, "digest")?.trim_start_matches("sha256:");
            return Ok((name.replace('+', "%2B"), sum.to_owned()));
        }
    }
    Err(format!("no file {ending}").into())
}

fn multipass(root: &Path, fix: bool, report: &mut Report) -> Outcome {
    let release = github("repos/canonical/multipass/releases/latest")?;
    let tag = text(&release, "tag_name")?;
    let ours = Supply::MULTIPASS.rsplit('/').next().unwrap_or_default();
    if !newer(tag, ours) {
        return Ok(());
    }
    let mut pairs = vec![(format!("download/{ours}"), format!("download/{tag}"))];
    for ((_, old, old_sum), ending) in Supply::INSTALLERS.iter().zip(["Darwin.pkg", "win64.msi"]) {
        let (new, sum) = digest(&release, ending)?;
        pairs.push(((*old).to_owned(), new));
        pairs.push(((*old_sum).to_owned(), sum));
    }
    if fix {
        let pairs: Vec<_> = pairs.iter().map(|(a, b)| (&**a, &**b)).collect();
        put(&root.join("crates/lab/src/supply.rs"), &pairs)?;
    }
    report.renewed.push(format!("Multipass {ours} → {tag}"));
    Ok(())
}

fn yq(root: &Path, fix: bool, report: &mut Report) -> Outcome {
    let file = root.join("crates/lab/src/cluster.rs");
    let ours = fs::read_to_string(&file)?;
    let version = between(&ours, "\nversion=", "\n")?;
    let release = github("repos/mikefarah/yq/releases/latest")?;
    let tag = text(&release, "tag_name")?;
    if !newer(tag, version) {
        return Ok(());
    }
    if numbers(tag).first() != numbers(version).first() {
        report
            .look
            .push(format!("yq {tag} is out, a large step from {version}"));
        return Ok(());
    }
    let mut pairs = vec![(format!("version={version}"), format!("version={tag}"))];
    for name in ["yq_linux_arm64", "yq_linux_amd64"] {
        let old = between(&ours, &format!("file={name} sum="), ";")?;
        pairs.push((old.to_owned(), digest(&release, name)?.1));
    }
    if fix {
        let pairs: Vec<_> = pairs.iter().map(|(a, b)| (&**a, &**b)).collect();
        put(&file, &pairs)?;
    }
    report.renewed.push(format!("yq {version} → {tag}"));
    Ok(())
}

fn ubuntu(root: &Path, fix: bool, report: &mut Report) -> Outcome {
    let (page, ours) = crate::lab::UBUNTU.rsplit_once('/').ok_or("no address")?;
    let list = read(&format!("{page}/"))?;
    let dates = list.split("release-").skip(1);
    let dates = dates
        .filter_map(|d| d.get(..8))
        .filter(|d| d.parse::<u32>().is_ok());
    let last = format!("release-{}", dates.max().ok_or("no release")?);
    if newer(&last, ours) {
        if fix {
            put(&root.join("crates/xtask/src/lab.rs"), &[(ours, &last)])?;
        }
        report.renewed.push(format!("Ubuntu {ours} → {last}"));
    }
    Ok(())
}

fn curricula(root: &Path, _: bool, report: &mut Report) -> Outcome {
    let known = fs::read_to_string(root.join("crates/xtask/curricula.txt"))?;
    let all = github("repos/cncf/curriculum/contents/")?;
    let all = all.as_array().ok_or("no list of files")?;
    for line in known.lines().filter(|l| !l.starts_with('#')) {
        let (name, sum) = line.split_once(' ').ok_or("a line without a hash")?;
        if !all.iter().any(|f| f["name"] == name && f["sha"] == sum) {
            report.look.push(format!(
                "The official {name} has changed. Hold content/curriculum.toml against it, then \
                 renew crates/xtask/curricula.txt: https://github.com/cncf/curriculum"
            ));
        }
    }
    Ok(())
}

/// Everything in quotes that begins so, in all files of the content.
fn addresses(folder: &Path, out: &mut Vec<String>) -> Outcome {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            addresses(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            let all = fs::read_to_string(&path)?;
            let urls = all.split("url = \"").skip(1);
            out.extend(urls.filter_map(|u| u.split('"').next()).map(str::to_owned));
        }
    }
    out.sort();
    out.dedup();
    Ok(())
}

/// What each address answers, and where it leads in the end.
fn answers(urls: &[String]) -> Outcome<Vec<(String, String, String)>> {
    let mut list = String::new();
    for url in urls {
        // Only the end of each answer matters: the pages themselves are thrown away.
        writeln!(list, "url = \"{url}\"\noutput = \"{}\"", null())?;
    }
    let mut child = Command::new("curl")
        .args([
            "-sL",
            "--parallel",
            "--parallel-max",
            "12",
            "--max-time",
            "40",
        ])
        .args(["--retry", "2", "-A", "Mozilla/5.0 (link check)"])
        .args(["-w", "%{http_code} %{url} %{url_effective}\\n", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("no way in")?
        .write_all(list.as_bytes())?;
    let out = child.wait_with_output()?;
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines = out.lines().map(|l| {
        let mut parts = l.splitn(3, ' ').map(str::to_owned);
        let mut next = || parts.next().unwrap_or_default();
        (next(), next(), next())
    });
    Ok(lines.collect())
}

fn null() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

/// An address without what makes no difference.
fn plain(url: &str) -> &str {
    let url = url.split('#').next().unwrap_or(url);
    url.trim_end_matches('/')
}

fn links(root: &Path, _: bool, report: &mut Report) -> Outcome {
    let mut urls = Vec::new();
    addresses(&root.join("content"), &mut urls)?;
    urls.retain(|u| !u.contains("youtube.com") && !u.contains("youtu.be"));
    let all = answers(&urls)?;
    let mut silent = 0;
    for (code, url, end) in &all {
        match code.as_str() {
            "404" | "410" => report.look.push(format!("This page is gone: {url}")),
            // `docs` that opens `docs/home`, or `latest` that opens the latest, is no move.
            "200" if !plain(end).starts_with(plain(url)) && !url.contains("latest") => {
                report
                    .look
                    .push(format!("This page has moved: {url} → {end}"));
            }
            "200" => {}
            // A site that is tired of questions says nothing about its page.
            _ => silent += 1,
        }
    }
    if all.len() < urls.len() || silent > 20 {
        let said = all.len() - silent;
        return Err(format!("only {said} of {} pages answered", urls.len()).into());
    }
    Ok(())
}

fn videos(root: &Path, _: bool, report: &mut Report) -> Outcome {
    let mut urls = Vec::new();
    addresses(&root.join("content"), &mut urls)?;
    urls.retain(|u| u.contains("youtube.com") || u.contains("youtu.be"));
    let ask = |u: &String| {
        let u = u
            .replace('&', "%26")
            .replace('?', "%3F")
            .replace('=', "%3D");
        format!("https://www.youtube.com/oembed?format=json&url={u}")
    };
    let asked: Vec<_> = urls.iter().map(ask).collect();
    for (code, url, _) in answers(&asked)? {
        if matches!(code.as_str(), "400" | "401" | "403" | "404") {
            let nth = asked.iter().position(|a| *a == url);
            let url = nth.map_or(&url, |i| &urls[i]);
            report
                .look
                .push(format!("This video cannot be played any more: {url}"));
        }
    }
    Ok(())
}

/// Year and month as one number of months.
fn months(date: &str) -> Option<i64> {
    let (year, month) = date.split_once('-')?;
    Some(year.parse::<i64>().ok()? * 12 + month.get(..2)?.parse::<i64>().ok()?)
}

fn age(root: &Path, _: bool, report: &mut Report) -> Outcome {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
    // The mean length of a month is near enough here.
    let now = 1970 * 12 + 1 + (since.as_secs() as f64 / 86400.0 / 30.436_875) as i64;
    let all = fs::read_to_string(root.join("content/curriculum.toml"))?;
    for part in all.split("[[exam]]").skip(1) {
        let id = between(part, "id = \"", "\"")?;
        let checked = between(part, "checked = \"", "\"")?;
        if months(checked).is_none_or(|then| now - then > OLD) {
            report.look.push(format!(
                "The material of `{id}` was last held against its sources in {checked}."
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(newer("v1.37.10+k3s1", "v1.37.9+k3s2"));
        assert!(newer("release-20270103", "release-20261213"));
        assert!(!newer("1.27.5", "1.27.5"));
        assert!(same_line("1.27.6", "1.27.5") && !same_line("1.28.0", "1.27.5"));
    }

    #[test]
    fn the_marks_in_the_sources_are_where_they_are_looked_for() {
        let root = crate::root();
        let go = fs::read_to_string(root.join("crates/lab/src/go.rs")).unwrap();
        let yq = fs::read_to_string(root.join("crates/lab/src/cluster.rs")).unwrap();
        assert!(numbers(between(&go, "\nversion=", "\n").unwrap()).len() == 3);
        assert!(between(&yq, "\nversion=", "\n").unwrap().starts_with("v4."));
        for (file, mark) in [
            (&go, "arch=arm64 sum="),
            (&go, "arch=amd64 sum="),
            (&yq, "file=yq_linux_arm64 sum="),
            (&yq, "file=yq_linux_amd64 sum="),
        ] {
            assert_eq!(between(file, mark, ";").unwrap().len(), 64);
        }
    }

    #[test]
    fn an_end_of_a_page_is_no_move() {
        assert_eq!(plain("https://go.dev/doc/#x"), plain("https://go.dev/doc"));
        assert_eq!(months("2026-12"), Some(2026 * 12 + 12));
    }
}
