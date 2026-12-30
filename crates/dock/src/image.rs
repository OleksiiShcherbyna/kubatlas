//! Images: from the registry, and built from a Dockerfile.

use std::collections::BTreeMap;

use crate::model::{Files, Harbor, Image, Note, Said, Sheet, full, short, sum};
use crate::words::words;

fn made(base: &[Sheet], line: &str, size: u32, content: &str) -> Sheet {
    let below = base.last().map_or(0, |s| s.mark);
    Sheet {
        line: line.to_owned(),
        mark: sum(&format!("{below}/{line}/{content}")),
        size,
    }
}

/// The images that everybody knows, as they lie in the registry.
fn known(name: &str) -> Option<Image> {
    let full = full(name);
    let (short, tag) = full.rsplit_once(':')?;
    let system = |tag: &str, size| ("ADD rootfs.tar.gz", size, tag.to_owned());
    // Lines, port, command and environment.
    type Known = (
        Vec<(&'static str, u32, String)>,
        Option<u16>,
        Vec<&'static str>,
    );
    let (sheets, port, cmd): Known = match short {
        "nginx" => {
            let small = tag.contains("alpine");
            let (a, b) = if small { (9, 53) } else { (85, 107) };
            let sheets = vec![
                system(if small { "alpine" } else { "debian" }, a),
                ("RUN install nginx", b, tag.into()),
                ("COPY entrypoint", 1, tag.into()),
            ];
            (sheets, Some(80), vec!["nginx", "-g", "daemon off;"])
        }
        "redis" => {
            let sheets = vec![system("debian", 85), ("RUN install redis", 52, tag.into())];
            (sheets, Some(6379), vec!["redis-server"])
        }
        "postgres" => {
            let sheets = vec![
                system("debian", 85),
                ("RUN install postgresql", 360, tag.into()),
            ];
            (sheets, Some(5432), vec!["postgres"])
        }
        "python" => {
            let small = tag.contains("slim");
            let (a, b) = if small { (85, 45) } else { (320, 780) };
            let sheets = vec![
                system(if small { "debian" } else { "buildpack" }, a),
                ("RUN build python", b, tag.into()),
            ];
            (sheets, None, vec!["python3"])
        }
        "node" => {
            let sheets = vec![system("debian", 85), ("RUN install node", 160, tag.into())];
            (sheets, None, vec!["node"])
        }
        "alpine" => (vec![system("alpine", 9)], None, vec!["/bin/sh"]),
        "busybox" => (vec![system("busybox", 4)], None, vec!["sh"]),
        "ubuntu" => (vec![system("ubuntu", 78)], None, vec!["/bin/bash"]),
        "hello-world" => (vec![("COPY hello /", 1, tag.into())], None, vec!["/hello"]),
        _ => return None,
    };
    let mut image = Image {
        names: vec![full.clone()],
        port,
        cmd: cmd.into_iter().map(str::to_owned).collect(),
        ..Image::default()
    };
    for (line, size, content) in sheets {
        let sheet = made(&image.sheets, line, size, &content);
        image.sheets.push(sheet);
    }
    Some(image)
}

impl Harbor {
    /// The image, fetched if it is not here. The lines are what is said about it.
    pub(crate) fn fetched(&mut self, name: &str) -> Result<(Image, Vec<String>), Said> {
        if let Some(image) = self.image(name) {
            return Ok((image.clone(), Vec::new()));
        }
        let mut lines = vec![format!("Unable to find image '{}' locally", full(name))];
        let said = self.pull(name);
        lines.extend(said.lines.clone());
        match self.image(name) {
            Some(image) if said.ok => Ok((image.clone(), lines)),
            _ => Err(Said { lines, ..said }),
        }
    }

    pub(crate) fn pull(&mut self, name: &str) -> Said {
        let full = full(name);
        let Some(image) = known(name) else {
            return Said::bad(
                format!(
                    "Error response from daemon: pull access denied for {}, repository does not exist or may require 'docker login'",
                    full.rsplit_once(':').map_or(name, |(n, _)| n)
                ),
                Some(Note::Missing(full)),
            );
        };
        let (repo, tag) = full.rsplit_once(':').unwrap_or((&full, "latest"));
        let mut lines = vec![format!("{tag}: Pulling from library/{repo}")];
        let here = |mark| {
            let mut all = self.images.iter().flat_map(|i| &i.sheets);
            all.any(|s| s.mark == mark)
        };
        for sheet in &image.sheets {
            let what = if here(sheet.mark) {
                "Already exists"
            } else {
                "Pull complete"
            };
            lines.push(format!("{}: {what}", short(sheet.mark)));
        }
        if self.images.iter().any(|i| i.names.contains(&full)) {
            lines.truncate(1);
            lines.push(format!("Status: Image is up to date for {full}"));
            return Said::good(lines, Some(Note::Pulled(full)));
        }
        lines.push(format!("Status: Downloaded newer image for {full}"));
        self.put(image);
        Said::good(lines, Some(Note::Pulled(full)))
    }

    /// The names of a new image are taken away from the older ones.
    fn put(&mut self, image: Image) {
        for old in &mut self.images {
            old.names.retain(|n| !image.names.contains(n));
        }
        if let Some(same) = self.images.iter_mut().find(|i| i.mark() == image.mark()) {
            same.cached = image.cached;
            for name in image.names {
                same.names.push(name);
            }
        } else {
            self.images.push(image);
        }
    }

    pub(crate) fn tag(&mut self, from: &str, to: &str) -> Said {
        let Some(mark) = self.image(from).map(Image::mark) else {
            return no_image(from);
        };
        let to = full(to);
        for old in &mut self.images {
            old.names.retain(|n| *n != to);
            if old.mark() == mark {
                old.names.push(to.clone());
            }
        }
        Said::good(Vec::new(), Some(Note::Tagged(to)))
    }

    pub(crate) fn push(&mut self, name: &str) -> Said {
        let full = full(name);
        let Some(image) = self.image(name).filter(|i| i.names.contains(&full)) else {
            return Said::bad(
                format!("An image does not exist locally with the tag: {name}"),
                Some(Note::Missing(full)),
            );
        };
        // Without a place in front the shelf of the makers would be meant.
        if !full.contains('/') {
            return Said::bad(
                "denied: requested access to the resource is denied",
                Some(Note::Stranger(full)),
            );
        }
        let (repo, tag) = full.rsplit_once(':').unwrap_or((&full, "latest"));
        let mut lines = vec![format!("The push refers to repository [{repo}]")];
        let rows = image.sheets.iter().rev();
        lines.extend(rows.map(|s| format!("{}: Pushed", short(s.mark))));
        let mark = image.mark();
        lines.push(format!("{tag}: digest: sha256:{}", short(mark)));
        self.shore.insert(full.clone(), mark);
        Said::good(lines, Some(Note::Pushed(full)))
    }

    /// `docker rmi`
    pub(crate) fn unload(&mut self, name: &str, by_force: bool) -> Said {
        let Some(image) = self.image(name).cloned() else {
            return no_image(name);
        };
        let full = full(name);
        let whole = image.names.len() <= 1 || !image.names.contains(&full);
        if whole {
            let mark = image.mark();
            let user = self.freight.iter().find(|f| f.mark == mark);
            if let Some(user) = user.filter(|u| !by_force || u.runs()) {
                let how = if user.runs() { "running" } else { "stopped" };
                return Said::bad(
                    format!(
                        "Error response from daemon: conflict: unable to delete {name} - image is being used by {how} container {}",
                        user.id
                    ),
                    Some(Note::Used(user.name.clone())),
                );
            }
            self.images.retain(|i| i.mark() != mark);
            let mut lines: Vec<String> = image
                .names
                .iter()
                .map(|n| format!("Untagged: {n}"))
                .collect();
            lines.push(format!("Deleted: sha256:{}", short(mark)));
            return Said::good(lines, Some(Note::Removed(image.name().to_owned())));
        }
        for old in &mut self.images {
            old.names.retain(|n| *n != full);
        }
        Said::line(format!("Untagged: {full}"), Some(Note::Removed(full)))
    }

    /// `docker build -t name .`
    pub(crate) fn build(&mut self, name: &str, file: &str, fresh: bool) -> Said {
        let Some(text) = self.papers.get(file).cloned() else {
            return Said::bad(
                "ERROR: failed to build: failed to read dockerfile: open Dockerfile: no such file or directory",
                Some(Note::Missing(file.to_owned())),
            );
        };
        let text = text.replace("\\\n", " ");
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let lines: Vec<&str> = lines
            .into_iter()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        let mut stages: BTreeMap<String, Image> = BTreeMap::new();
        let mut image = Image::default();
        let (mut said, mut folder) = (vec!["[+] Building".to_owned()], "/".to_owned());
        let (mut step, mut cached, mut still) = (0, 0, !fresh);
        let mut own = 0;
        for line in &lines {
            let (what, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            step += 1;
            let shown = |how: &str| format!(" => {how}[{step}/{}] {line}", lines.len());
            let mut sheet = made(&image.sheets, line, 0, "");
            match what.to_uppercase().as_str() {
                "FROM" => {
                    let all = words(rest);
                    let from = all.first().cloned().unwrap_or_default();
                    image = if let Some(stage) = stages.get(&from) {
                        stage.clone()
                    } else {
                        // Its base is used, and does not appear among my images.
                        let here = self.image(&from).cloned();
                        match here.or_else(|| known(&from)) {
                            Some(base) => base,
                            None => {
                                return Said::bad(
                                    format!(
                                        "ERROR: failed to solve: {from}: pull access denied, repository does not exist"
                                    ),
                                    Some(Note::Missing(from)),
                                );
                            }
                        }
                    };
                    folder = "/".into();
                    own = 0;
                    if let Some(name) = all.get(2) {
                        stages.insert(name.clone(), image.clone());
                    }
                    said.push(shown(""));
                    // What a stage is called is known to the ones that follow.
                    if let Some(name) = all.get(2) {
                        image.names = vec![format!("stage {name}")];
                    }
                    continue;
                }
                "WORKDIR" => folder = under(&folder, rest),
                "COPY" | "ADD" => {
                    let mut all = words(rest);
                    let stage = all
                        .first()
                        .and_then(|w| w.strip_prefix("--from="))
                        .map(str::to_owned);
                    if stage.is_some() {
                        all.remove(0);
                    }
                    let Some(to) = all.pop() else { continue };
                    let to = under(&folder, &to);
                    let source: Files = match &stage {
                        Some(stage) => stages
                            .get(stage)
                            .map(|i| i.files.clone())
                            .unwrap_or_default(),
                        None => self.sent(),
                    };
                    let mut content = String::new();
                    for from in &all {
                        let found: Files = chosen(&source, from);
                        if found.is_empty() {
                            return Said::bad(
                                format!("ERROR: failed to solve: \"/{from}\": not found"),
                                Some(Note::Missing(from.clone())),
                            );
                        }
                        for (path, text) in found {
                            content += &format!("{path}\n{text}\n");
                            let last = path.rsplit('/').next().unwrap_or(&path).to_owned();
                            let many = to.ends_with('/')
                                || from == "."
                                || all.len() > 1
                                || rest.ends_with('.')
                                || rest.ends_with('/');
                            let inside = if many {
                                format!(
                                    "{}/{}",
                                    to.trim_end_matches('/'),
                                    if from == "." { &path } else { &last }
                                )
                            } else {
                                to.clone()
                            };
                            image.files.insert(inside, text);
                        }
                    }
                    sheet = made(&image.sheets, line, 1, &content);
                }
                "RUN" => {
                    sheet = made(&image.sheets, line, weight(rest), "");
                    if rest.starts_with("go build") || rest.starts_with("npm run build") {
                        let name = if rest.starts_with("go") {
                            "app"
                        } else {
                            "dist/index.html"
                        };
                        image.files.insert(under(&folder, name), "built".into());
                    }
                }
                "ENV" => {
                    if let Some((key, value)) = rest.split_once('=') {
                        image.env.insert(key.into(), value.trim_matches('"').into());
                    }
                }
                "EXPOSE" => image.port = rest.split(['/', ' ']).next().and_then(|p| p.parse().ok()),
                "USER" => image.user = rest.into(),
                "CMD" | "ENTRYPOINT" => image.cmd = list(rest),
                "LABEL" | "HEALTHCHECK" | "ARG" | "VOLUME" | "STOPSIGNAL" => {}
                _ => {
                    return Said::bad(
                        format!(
                            "ERROR: dockerfile parse error on line {step}: unknown instruction: {what}"
                        ),
                        Some(Note::Unknown(what.to_owned())),
                    );
                }
            }
            self.lay(
                &mut image,
                sheet,
                &mut still,
                &mut cached,
                &mut said,
                &shown,
            );
            own += 1;
            let stage = image.names.first().and_then(|n| n.strip_prefix("stage "));
            if let Some(stage) = stage.map(str::to_owned) {
                stages.insert(stage, image.clone());
            }
        }
        if image.sheets.is_empty() {
            return Said::bad(
                "ERROR: failed to solve: the Dockerfile cannot be empty",
                None,
            );
        }
        // A later stage that stands on an earlier one sees what was made there.
        image.cached = cached;
        image.names = if name.is_empty() {
            Vec::new()
        } else {
            vec![full(name)]
        };
        said.push(format!(
            " => => writing image sha256:{}",
            short(image.mark())
        ));
        if !name.is_empty() {
            said.push(format!(" => => naming to docker.io/library/{}", full(name)));
        }
        let shown = image.name().to_owned();
        self.put(image);
        Said::good(
            said,
            Some(Note::Built {
                name: shown,
                cached,
                all: own,
            }),
        )
    }

    /// One more sheet: from the cache as long as everything below it is from there too.
    fn lay(
        &mut self,
        image: &mut Image,
        sheet: Sheet,
        still: &mut bool,
        cached: &mut usize,
        said: &mut Vec<String>,
        shown: &dyn Fn(&str) -> String,
    ) {
        *still = *still && self.kept.contains(&sheet.mark);
        if *still {
            *cached += 1;
        }
        said.push(shown(if *still { "CACHED " } else { "" }));
        self.kept.insert(sheet.mark);
        image.sheets.push(sheet);
    }

    /// The files that `COPY` can see: `.dockerignore` keeps the others away.
    fn sent(&self) -> Files {
        let not: Vec<&str> = self
            .papers
            .get(".dockerignore")
            .map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).collect())
            .unwrap_or_default();
        let away = |path: &str| {
            path == ".dockerignore"
                || not.iter().any(|n| {
                    let n = n.trim_end_matches('/');
                    path == n
                        || path.starts_with(&format!("{n}/"))
                        || n.strip_prefix('*').is_some_and(|end| path.ends_with(end))
                })
        };
        let all = self.papers.iter().filter(|(p, _)| !away(p));
        all.map(|(p, t)| (p.clone(), t.clone())).collect()
    }
}

pub fn no_image(name: &str) -> Said {
    Said::bad(
        format!("Error response from daemon: No such image: {}", full(name)),
        Some(Note::Missing(name.to_owned())),
    )
}

fn under(folder: &str, path: &str) -> String {
    let path = path.trim_start_matches("./");
    if path.starts_with('/') {
        path.to_owned()
    } else if path.is_empty() || path == "." {
        folder.to_owned()
    } else {
        format!("{}/{path}", folder.trim_end_matches('/'))
    }
}

fn chosen(source: &Files, from: &str) -> Files {
    let from = from.trim_start_matches("./").trim_end_matches('/');
    let all = source.iter().filter(|(path, _)| {
        from.is_empty()
            || from == "."
            || *path == from
            || path.starts_with(&format!("{from}/"))
            || from
                .split_once('*')
                .is_some_and(|(a, b)| path.starts_with(a) && path.ends_with(b))
    });
    all.map(|(p, t)| (p.clone(), t.clone())).collect()
}

/// `["python", "app.py"]`, or a line for a shell.
fn list(rest: &str) -> Vec<String> {
    match rest.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        Some(inner) => {
            let all = inner
                .split(',')
                .map(|w| w.trim().trim_matches('"').to_owned());
            all.filter(|w| !w.is_empty()).collect()
        }
        None => words(rest),
    }
}

/// How many megabytes a command brings.
fn weight(line: &str) -> u32 {
    let clean = line.contains("rm -rf") || line.contains("--no-cache");
    if line.contains("pip install") || line.contains("npm ci") || line.contains("npm install") {
        if clean { 24 } else { 38 }
    } else if line.contains("apt-get install") || line.contains("apk add") {
        if clean { 30 } else { 75 }
    } else if line.contains("build") {
        12
    } else {
        1
    }
}
