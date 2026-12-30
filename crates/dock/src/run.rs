//! The commands of `docker`, and the few others one needs beside it.

use std::collections::{BTreeMap, BTreeSet};

use crate::image::no_image;
use crate::model::{Freight, Harbor, Image, Mount, Net, Note, Said, State, full, sum};
use crate::words::{Line, commands};

/// What stands behind `docker run` and `docker create`.
#[derive(Default)]
struct Wish {
    name: Option<String>,
    image: String,
    ports: Vec<(u16, u16)>,
    net: Option<String>,
    mounts: Vec<Mount>,
    env: BTreeMap<String, String>,
    cmd: Vec<String>,
    user: Option<String>,
    memory: Option<String>,
    restart: Option<String>,
    away: bool,
    remove: bool,
}

const ADJECTIVES: [&str; 8] = [
    "brave", "calm", "eager", "gentle", "happy", "jolly", "keen", "quirky",
];
const PEOPLE: [&str; 8] = [
    "curie", "darwin", "euler", "hopper", "kepler", "lovelace", "noether", "turing",
];

fn missing(name: &str) -> Said {
    Said::bad(
        format!("Error response from daemon: No such container: {name}"),
        Some(Note::Missing(name.to_owned())),
    )
}

fn usage(what: &str) -> Said {
    Said::bad(
        format!("docker: unknown command or option: {what}"),
        Some(Note::Unknown(what.to_owned())),
    )
}

fn port(text: &str) -> Option<(u16, u16)> {
    let (outside, inside) = text.rsplit_once(':')?;
    let outside = outside.rsplit(':').next()?;
    Some((
        outside.parse().ok()?,
        inside.split('/').next()?.parse().ok()?,
    ))
}

pub fn mount(text: &str) -> Option<Mount> {
    let mut all = text.split(':');
    let from = all.next()?.to_owned();
    let to = all.next()?.to_owned();
    let fixed = all.next() == Some("ro");
    let from = if from.starts_with("$PWD") || from.starts_with("$(pwd)") {
        let rest = from.trim_start_matches("$PWD").trim_start_matches("$(pwd)");
        format!(".{rest}")
    } else {
        from
    };
    Some(Mount { from, to, fixed })
}

fn wish(words: &[String]) -> Result<Wish, Said> {
    let mut wish = Wish::default();
    let mut all = words.iter();
    while let Some(word) = all.next() {
        if !word.starts_with('-') {
            wish.image.clone_from(word);
            wish.cmd = all.cloned().collect();
            break;
        }
        let (flag, mut value) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_owned())),
            _ => (word.as_str(), None),
        };
        match flag {
            "-d" | "--detach" => wish.away = true,
            "-i" | "-t" | "-it" | "-ti" | "--interactive" | "--tty" => {}
            "-dit" | "-itd" => wish.away = true,
            "--rm" => wish.remove = true,
            "--init" | "--read-only" => {}
            _ => {
                let mut value = || value.take().or_else(|| all.next().cloned());
                let Some(value) = value() else {
                    return Err(usage(word));
                };
                let wrong = || usage(&format!("{flag} {value}"));
                match flag {
                    "--name" => wish.name = Some(value),
                    "-p" | "--publish" => wish.ports.push(port(&value).ok_or_else(wrong)?),
                    "--network" | "--net" => wish.net = Some(value),
                    "-v" | "--volume" => wish.mounts.push(mount(&value).ok_or_else(wrong)?),
                    "--mount" => {
                        let part = |key: &str| {
                            let mut all = value.split(',').filter_map(|p| p.split_once('='));
                            all.find(|(k, _)| *k == key).map(|(_, v)| v.to_owned())
                        };
                        let from = part("source").or_else(|| part("src"));
                        let to = part("target").or_else(|| part("dst"));
                        let (Some(from), Some(to)) = (from, to) else {
                            return Err(wrong());
                        };
                        let fixed = value.split(',').any(|p| p == "readonly" || p == "ro");
                        wish.mounts.push(Mount { from, to, fixed });
                    }
                    "-e" | "--env" => {
                        let (key, value) = value.split_once('=').unwrap_or((&value, ""));
                        wish.env.insert(key.into(), value.into());
                    }
                    "-u" | "--user" => wish.user = Some(value),
                    "-m" | "--memory" => wish.memory = Some(value),
                    "--restart" => wish.restart = Some(value),
                    "--cpus" | "-w" | "--workdir" | "--hostname" | "-h" | "--entrypoint"
                    | "--label" | "-l" | "--cap-drop" | "--cap-add" | "--security-opt" => {}
                    _ => return Err(usage(word)),
                }
            }
        }
    }
    if wish.image.is_empty() {
        return Err(Said::bad(
            "docker: 'docker run' requires at least 1 argument",
            None,
        ));
    }
    Ok(wish)
}

impl Harbor {
    pub(crate) fn carry_out(&mut self, line: &str) -> Said {
        let Some(all) = commands(line) else {
            return Said::bad("unexpected EOF while looking for matching quote", None);
        };
        let mut said = Said::good(Vec::new(), None);
        let mut lines = Vec::new();
        for one in &all {
            said = self.one(one);
            lines.append(&mut said.lines);
            if !said.ok {
                break;
            }
        }
        Said { lines, ..said }
    }

    fn one(&mut self, line: &Line) -> Said {
        let words = &line.words;
        let rest = words.get(1..).unwrap_or_default();
        let mut said = match words.first().map_or("", String::as_str) {
            "docker" => self.docker(rest),
            "curl" => self.curl(rest),
            "ls" => Said::good(self.papers.keys().cloned().collect(), None),
            "cat" => {
                let mut lines = Vec::new();
                for name in rest {
                    let Some(text) = self.papers.get(name.trim_start_matches("./")) else {
                        let words = format!("cat: {name}: No such file or directory");
                        return Said::bad(words, Some(Note::Missing(name.clone())));
                    };
                    lines.extend(text.lines().map(str::to_owned));
                }
                Said::good(lines, None)
            }
            "echo" => {
                let words = rest.iter().filter(|w| *w != "-e").cloned();
                let text = words.collect::<Vec<_>>().join(" ").replace("\\n", "\n");
                Said::good(text.lines().map(str::to_owned).collect(), None)
            }
            "rm" => {
                for name in rest.iter().filter(|w| !w.starts_with('-')) {
                    self.papers.remove(name);
                }
                Said::good(Vec::new(), None)
            }
            // The only use of it that is needed: `sed -i 's/a/b/' file`.
            "sed" if rest.len() == 3 && rest[0] == "-i" => {
                let mut parts = rest[1].split(rest[1].chars().nth(1).unwrap_or('/'));
                let (_, from, to) = (parts.next(), parts.next(), parts.next());
                match (from, to, self.papers.get_mut(&rest[2])) {
                    (Some(from), Some(to), Some(text)) => {
                        *text = text.replace(from, to);
                        Said::good(Vec::new(), Some(Note::Wrote(rest[2].clone())))
                    }
                    _ => Said::bad(
                        format!("sed: can't read {}: No such file or directory", rest[2]),
                        None,
                    ),
                }
            }
            other => Said::bad(
                format!("{other}: command not found"),
                Some(Note::Unknown(other.to_owned())),
            ),
        };
        if let Some((name, more)) = &line.into
            && said.ok
        {
            let text = said.lines.join("\n");
            let name = name.trim_start_matches("./").to_owned();
            let paper = self.papers.entry(name.clone()).or_default();
            if *more && !paper.is_empty() {
                paper.push('\n');
                paper.push_str(&text);
            } else {
                *paper = text;
            }
            said = Said::good(Vec::new(), Some(Note::Wrote(name)));
        }
        said
    }

    fn docker(&mut self, words: &[String]) -> Said {
        // The long way of saying it: `docker container ls`.
        let (mut what, mut rest) = match words {
            [] => return usage(""),
            [what, rest @ ..] => (what.as_str(), rest),
        };
        if matches!(what, "container" | "image") {
            let Some((next, after)) = rest.split_first() else {
                return usage(what);
            };
            let is_image = what == "image";
            rest = after;
            what = match next.as_str() {
                "ls" | "list" if is_image => "images",
                "ls" | "list" => "ps",
                "rm" if is_image => "rmi",
                "prune" if is_image => return self.prune_images(rest),
                "prune" => return self.prune_freight(),
                other => other,
            };
        }
        let has = |flags: &[&str]| rest.iter().any(|w| flags.contains(&w.as_str()));
        let names: Vec<String> = rest
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect();
        let name = names.first().cloned().unwrap_or_default();
        match what {
            "run" | "create" => match wish(rest) {
                Ok(wish) => self.start_new(wish, what == "create", words),
                Err(said) => said,
            },
            "ps" => self.ps(has(&["-a", "--all", "-aq"]), has(&["-q", "-aq"])),
            "images" => self.list_images(),
            "pull" => self.pull(&name),
            "push" => self.push(&name),
            "tag" => match names.as_slice() {
                [from, to] => self.tag(from, to),
                _ => usage("tag"),
            },
            "build" => {
                let after = |flags: [&str; 2]| {
                    let at = rest.iter().position(|w| flags.contains(&w.as_str()))?;
                    rest.get(at + 1).cloned()
                };
                if !rest.last().is_some_and(|w| w == ".") {
                    return Said::bad(
                        "ERROR: docker buildx build requires 1 argument",
                        Some(Note::Missing(".".into())),
                    );
                }
                let file = after(["-f", "--file"]).unwrap_or_else(|| "Dockerfile".into());
                let name = after(["-t", "--tag"]).unwrap_or_default();
                self.build(&name, &file, has(&["--no-cache"]))
            }
            "rmi" => self.each(&names, |h, n| h.unload(n, has(&["-f", "--force"]))),
            "stop" | "kill" => self.each(&names, |h, n| h.stop(n, what == "kill")),
            "start" => self.each(&names, Self::start),
            "restart" => self.each(&names, |h, n| {
                let said = h.stop(n, false);
                if said.ok { h.start(n) } else { said }
            }),
            "pause" | "unpause" => self.each(&names, |h, n| {
                let Some(one) = h.at_mut(n) else {
                    return missing(n);
                };
                one.state = if what == "pause" {
                    State::Paused
                } else {
                    State::Running
                };
                Said::line(n, None)
            }),
            "rm" => {
                let force = has(&["-f", "--force", "-fv", "-vf"]);
                self.each(&names, |h, n| h.remove(n, force))
            }
            "rename" => match names.as_slice() {
                [from, to] if self.at(to).is_none() => match self.at_mut(from) {
                    Some(one) => {
                        one.name.clone_from(to);
                        Said::good(Vec::new(), None)
                    }
                    None => missing(from),
                },
                _ => usage("rename"),
            },
            // The number behind `--tail` is no name.
            "logs" => self.logs(names.last().map_or("", String::as_str), rest),
            "exec" => self.exec(rest),
            "inspect" => self.inspect(rest),
            "port" => self.ports(&name),
            "top" => self.top(&name),
            "stats" => self.stats(),
            "diff" => self.diff(&name),
            "history" => self.history(&name),
            "cp" => match names.as_slice() {
                [from, to] => self.copy(from, to),
                _ => usage("cp"),
            },
            "network" => self.network(rest),
            "volume" => self.volume(rest),
            "system" => match rest.first().map(String::as_str) {
                Some("df") => self.df(),
                Some("prune") => {
                    let mut lines = self.prune_freight().lines;
                    lines.extend(self.prune_images(rest).lines);
                    self.prune_nets();
                    Said::good(lines, Some(Note::Cleaned))
                }
                _ => usage("system"),
            },
            "compose" => self.compose(rest),
            "version" | "--version" => Said::line("Docker version 29.1.3", None),
            other => usage(other),
        }
    }

    fn each(&mut self, names: &[String], mut one: impl FnMut(&mut Self, &str) -> Said) -> Said {
        if names.is_empty() {
            return Said::bad("docker: requires at least 1 argument", None);
        }
        // `$(docker ps -aq)` comes as three words.
        let all: Vec<String> = if names[0] == "$(docker" {
            let every = names.iter().any(|n| n.contains("ps"));
            let all = self.freight.iter().filter(|_| every);
            all.map(|f| f.name.clone()).collect()
        } else {
            names.to_vec()
        };
        let (mut lines, mut last) = (Vec::new(), Said::good(Vec::new(), None));
        for name in &all {
            last = one(self, name);
            lines.append(&mut last.lines);
            if !last.ok {
                break;
            }
        }
        Said { lines, ..last }
    }

    fn start_new(&mut self, wish: Wish, only: bool, words: &[String]) -> Said {
        if let Some(name) = &wish.name
            && let Some(other) = self.freight.iter().find(|f| f.name == *name)
        {
            return Said::bad(
                format!(
                    "docker: Error response from daemon: Conflict. The container name \"/{name}\" is already in use by container \"{}\". You have to remove (or rename) that container to be able to reuse that name.",
                    other.id
                ),
                Some(Note::Named(name.clone())),
            );
        }
        let net = wish.net.clone().unwrap_or_else(|| "bridge".into());
        if !self.nets.iter().any(|n| n.name == net) && net != "none" && net != "host" {
            return Said::bad(
                format!("docker: Error response from daemon: network {net} not found"),
                Some(Note::Missing(net)),
            );
        }
        let (image, mut lines) = match self.fetched(&wish.image) {
            Ok(found) => found,
            Err(said) => return said,
        };
        let fetched = !lines.is_empty();
        let id = self.new_id();
        let made: Vec<String> = words.iter().map(|w| crate::words::quoted(w)).collect();
        let origin = format!("docker {}", made.join(" "));
        let one = self.packed(&wish, &image, &net, id.clone(), origin);
        let name = one.name.clone();
        self.freight.push(one);
        if only {
            lines.push(id);
            return Said::good(lines, None);
        }
        let begun = self.start(&name);
        if !begun.ok {
            lines.extend(begun.lines.iter().map(|l| format!("docker: {l}")));
            return Said { lines, ..begun };
        }
        let one = self.at(&name).cloned();
        let ended = one.as_ref().and_then(|o| match o.state {
            State::Exited(code) => Some(code),
            _ => None,
        });
        if wish.away {
            lines.push(id);
        } else if let Some(one) = &one {
            lines.extend(one.logs.iter().cloned());
        }
        if wish.remove && ended.is_some() {
            self.freight.retain(|f| f.name != name);
        }
        let note = match ended {
            Some(code) => Note::Ended { name, code },
            None => Note::Started { name, fetched },
        };
        // Whoever stays with it sees the number, whoever sends it away only the ID.
        Said {
            ok: wish.away || ended.is_none_or(|c| c == 0),
            lines,
            note: Some(note),
        }
    }

    /// A container as the wish says, not started yet.
    fn packed(
        &mut self,
        wish: &Wish,
        image: &Image,
        net: &str,
        id: String,
        origin: String,
    ) -> Freight {
        let mut env = image.env.clone();
        env.extend(wish.env.clone());
        for mount in wish.mounts.iter().filter(|m| m.is_volume()) {
            self.fill(mount, image);
        }
        // A database brings a place for its data, even when nobody asks for it.
        let name = wish.name.clone().unwrap_or_else(|| {
            let n = sum(&id) as usize;
            format!("{}_{}", ADJECTIVES[n % 8], PEOPLE[n / 8 % 8])
        });
        Freight {
            name,
            id,
            image: full(&wish.image),
            mark: image.mark(),
            state: State::Created,
            ports: wish.ports.clone(),
            listens: None,
            nets: BTreeSet::from([net.to_owned()]),
            mounts: wish.mounts.clone(),
            env,
            cmd: if wish.cmd.is_empty() {
                image.cmd.clone()
            } else {
                wish.cmd.clone()
            },
            user: wish.user.clone().unwrap_or_else(|| image.user.clone()),
            logs: Vec::new(),
            files: BTreeMap::new(),
            memory: wish.memory.clone(),
            restart: wish.restart.clone(),
            remove: wish.remove,
            project: None,
            origin,
        }
    }

    /// An empty volume takes over what the image has at this place.
    pub(crate) fn fill(&mut self, mount: &Mount, image: &Image) {
        if self.volumes.get(&mount.from).is_some_and(|v| !v.is_empty()) {
            return;
        }
        let files = image.files.iter().filter_map(|(path, text)| {
            let rest = path.strip_prefix(&mount.to)?.trim_start_matches('/');
            Some((rest.to_owned(), text.clone()))
        });
        let files = files.collect();
        self.volumes.insert(mount.from.clone(), files);
    }

    pub(crate) fn start(&mut self, name: &str) -> Said {
        let Some(one) = self.at(name).cloned() else {
            return missing(name);
        };
        if one.runs() {
            return Said::line(name, None);
        }
        let taken = one.ports.iter().find(|(outside, _)| {
            let others = self
                .freight
                .iter()
                .filter(|f| f.runs() && f.name != one.name);
            let mut ports = others.flat_map(|f| &f.ports);
            ports.any(|(o, _)| o == outside)
        });
        if let Some((outside, _)) = taken {
            return Said::bad(
                format!(
                    "Error response from daemon: failed to set up container networking: driver failed programming external connectivity on endpoint {}: Bind for 0.0.0.0:{outside} failed: port is already allocated",
                    one.name
                ),
                Some(Note::Taken(*outside)),
            );
        }
        let (state, listens, mut logs) = self.live(&one);
        let name = one.name.clone();
        if let Some(one) = self.at_mut(&name) {
            (one.state, one.listens) = (state, listens);
            one.logs.append(&mut logs);
        }
        // Nobody has found the program: Docker itself says so.
        if state == State::Exited(127) {
            let program = one.cmd.first().cloned().unwrap_or_default();
            return Said::bad(
                format!(
                    "Error response from daemon: failed to create task for container: exec: \"{program}\": executable file not found in $PATH"
                ),
                Some(Note::Ended { name, code: 127 }),
            );
        }
        Said::line(
            &name,
            Some(match state {
                State::Exited(code) => Note::Ended {
                    name: name.clone(),
                    code,
                },
                _ => Note::Started {
                    name: name.clone(),
                    fetched: false,
                },
            }),
        )
    }

    fn stop(&mut self, name: &str, hard: bool) -> Said {
        let Some(one) = self.at_mut(name) else {
            return missing(name);
        };
        if one.runs() || one.state == State::Paused {
            // Whoever does not listen to the polite word is killed after ten seconds.
            let polite = matches!(
                one.cmd.first().map(String::as_str),
                Some("nginx" | "redis-server" | "postgres")
            );
            one.state = State::Exited(if hard || !polite { 137 } else { 0 });
        }
        let (full, gone) = (one.name.clone(), one.remove);
        if gone {
            self.freight.retain(|f| f.name != full);
        }
        Said::line(name, Some(Note::Stopped(full)))
    }

    pub(crate) fn remove(&mut self, name: &str, force: bool) -> Said {
        let Some(one) = self.at(name).cloned() else {
            return missing(name);
        };
        if (one.runs() || one.state == State::Paused) && !force {
            return Said::bad(
                format!(
                    "Error response from daemon: cannot remove container \"{}\": container is running: stop the container before removing or force remove",
                    one.name
                ),
                Some(Note::Alive(one.name)),
            );
        }
        self.freight.retain(|f| f.name != one.name);
        Said::line(name, Some(Note::Removed(one.name)))
    }

    fn network(&mut self, rest: &[String]) -> Said {
        let names: Vec<&String> = rest.iter().filter(|w| !w.starts_with('-')).collect();
        match names.as_slice() {
            [what] if *what == "ls" => self.list_nets(),
            [what] if *what == "prune" => {
                self.prune_nets();
                Said::good(Vec::new(), Some(Note::Cleaned))
            }
            [what, name] if *what == "create" => {
                if self.nets.iter().any(|n| n.name == **name) {
                    return Said::bad(
                        format!(
                            "Error response from daemon: network with name {name} already exists"
                        ),
                        Some(Note::Named((*name).clone())),
                    );
                }
                self.nets.push(Net {
                    name: (*name).clone(),
                    inner: rest.iter().any(|w| w == "--internal"),
                });
                let id = self.new_id();
                Said::line(id, Some(Note::Nets((*name).clone())))
            }
            [what, name] if *what == "rm" => {
                if let Some(user) = self.in_net(name).next() {
                    return Said::bad(
                        format!(
                            "Error response from daemon: error while removing network: network {name} has active endpoints (name:\"{}\")",
                            user.name
                        ),
                        Some(Note::Used(user.name.clone())),
                    );
                }
                let before = self.nets.len();
                self.nets.retain(|n| n.name != **name || n.name == "bridge");
                if self.nets.len() == before {
                    return Said::bad(
                        format!("Error response from daemon: network {name} not found"),
                        Some(Note::Missing((*name).clone())),
                    );
                }
                Said::line(*name, Some(Note::Removed((*name).clone())))
            }
            [what, net, name] if *what == "connect" || *what == "disconnect" => {
                if !self.nets.iter().any(|n| n.name == **net) {
                    return Said::bad(
                        format!("Error response from daemon: network {net} not found"),
                        Some(Note::Missing((*net).clone())),
                    );
                }
                let (net, joins) = ((*net).clone(), *what == "connect");
                let Some(one) = self.at_mut(name) else {
                    return missing(name);
                };
                let name = one.name.clone();
                if joins {
                    one.nets.insert(net.clone());
                    Said::good(Vec::new(), Some(Note::Joined { name, net }))
                } else {
                    one.nets.remove(&net);
                    Said::good(Vec::new(), Some(Note::Left { name, net }))
                }
            }
            [what, name] if *what == "inspect" => self.inspect_net(name),
            _ => usage("network"),
        }
    }

    fn volume(&mut self, rest: &[String]) -> Said {
        let names: Vec<&String> = rest.iter().filter(|w| !w.starts_with('-')).collect();
        match names.as_slice() {
            [what] if *what == "ls" => self.list_volumes(),
            [what] if *what == "prune" => {
                let used = |v: &String| {
                    self.freight
                        .iter()
                        .any(|f| f.mounts.iter().any(|m| m.from == *v))
                };
                let away: Vec<String> = self.volumes.keys().filter(|v| !used(v)).cloned().collect();
                self.volumes.retain(|v, _| !away.contains(v));
                Said::good(away, Some(Note::Cleaned))
            }
            [what, name] if *what == "create" => {
                self.volumes.entry((*name).clone()).or_default();
                Said::line(*name, Some(Note::Volumes((*name).clone())))
            }
            [what, name] if *what == "rm" => {
                if let Some(user) = self.users(name).next() {
                    return Said::bad(
                        format!(
                            "Error response from daemon: remove {name}: volume is in use - [{}]",
                            user.id
                        ),
                        Some(Note::Used(user.name.clone())),
                    );
                }
                if self.volumes.remove(*name).is_none() {
                    return Said::bad(
                        format!("Error response from daemon: get {name}: no such volume"),
                        Some(Note::Missing((*name).clone())),
                    );
                }
                Said::line(*name, Some(Note::Removed((*name).clone())))
            }
            _ => usage("volume"),
        }
    }

    fn prune_freight(&mut self) -> Said {
        let still = |f: &Freight| f.runs() || f.state == State::Paused;
        let away: Vec<String> = self
            .freight
            .iter()
            .filter(|f| !still(f))
            .map(|f| f.id.clone())
            .collect();
        self.freight.retain(still);
        let mut lines = Vec::new();
        if !away.is_empty() {
            lines.push("Deleted Containers:".to_owned());
            lines.extend(away);
        }
        Said::good(lines, Some(Note::Cleaned))
    }

    fn prune_images(&mut self, rest: &[String]) -> Said {
        let all = rest
            .iter()
            .any(|w| matches!(w.as_str(), "-a" | "-af" | "-fa" | "--all"));
        let used: BTreeSet<u32> = self.freight.iter().map(|f| f.mark).collect();
        let mut lines = Vec::new();
        self.images.retain(|i| {
            let keep = used.contains(&i.mark()) || !i.names.is_empty() && !all;
            if !keep {
                lines.push(format!("deleted: sha256:{}", crate::model::short(i.mark())));
            }
            keep
        });
        Said::good(lines, Some(Note::Cleaned))
    }

    fn prune_nets(&mut self) {
        let used: BTreeSet<String> = self.freight.iter().flat_map(|f| f.nets.clone()).collect();
        self.nets
            .retain(|n| n.name == "bridge" || used.contains(&n.name));
    }

    /// `docker cp`
    fn copy(&mut self, from: &str, to: &str) -> Said {
        if let Some((name, path)) = to.split_once(':') {
            let Some(text) = self.papers.get(from.trim_start_matches("./")).cloned() else {
                return Said::bad(
                    format!("lstat {from}: no such file or directory"),
                    Some(Note::Missing(from.into())),
                );
            };
            let Some(one) = self.at(name).cloned() else {
                return missing(name);
            };
            let path = if path.ends_with('/') {
                format!("{path}{from}")
            } else {
                path.to_owned()
            };
            self.write(&one, &path, text);
            return Said::line(
                format!("Successfully copied 2.05kB to {to}"),
                Some(Note::Wrote(path)),
            );
        }
        let Some((name, path)) = from.split_once(':') else {
            return usage("cp");
        };
        let Some(one) = self.at(name) else {
            return missing(name);
        };
        let Some(text) = self.read(one, path) else {
            return Said::bad(
                format!(
                    "Error response from daemon: Could not find the file {path} in container {name}"
                ),
                Some(Note::Missing(path.into())),
            );
        };
        let last = path.rsplit('/').next().unwrap_or(path);
        let to = if to == "." || to == "./" {
            last.to_owned()
        } else {
            to.trim_start_matches("./").to_owned()
        };
        self.papers.insert(to.clone(), text);
        Said::line(
            format!("Successfully copied 2.05kB to {to}"),
            Some(Note::Wrote(to)),
        )
    }

    pub(crate) fn image_or(&self, name: &str) -> Result<&Image, Said> {
        self.image(name).ok_or_else(|| no_image(name))
    }
}
