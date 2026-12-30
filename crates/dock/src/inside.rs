//! What goes on inside a container: its program, its files, and who hears whom.

use crate::model::{Files, Freight, Harbor, Note, Said, State};
use crate::words::commands;

const PAGE: &str = "Welcome to nginx!";
const HTML: &str = "/usr/share/nginx/html/index.html";

impl Harbor {
    /// What becomes of a container when its program begins: how it is, where it listens, what it says.
    pub(crate) fn live(&mut self, one: &Freight) -> (State, Option<u16>, Vec<String>) {
        let program = one.cmd.first().map_or("", String::as_str);
        let port = self.image(&one.image).and_then(|i| i.port);
        let said = |all: &[&str]| all.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>();
        match program {
            "nginx" => {
                // Whoever is not root may not take a port below 1024.
                (
                    State::Running,
                    Some(80),
                    said(&["nginx/1.29.4", "start worker processes"]),
                )
            }
            "redis-server" => (
                State::Running,
                Some(6379),
                said(&["Ready to accept connections tcp"]),
            ),
            "postgres" => {
                let old = self
                    .read(one, "/var/lib/postgresql/18/docker/PG_VERSION")
                    .is_some();
                if !old && !one.env.contains_key("POSTGRES_PASSWORD") {
                    return (
                        State::Exited(1),
                        None,
                        said(&[
                            "Error: Database is uninitialized and superuser password is not specified.",
                            "       You must specify POSTGRES_PASSWORD to a non-empty value for the superuser.",
                        ]),
                    );
                }
                self.write(one, "/var/lib/postgresql/18/docker/PG_VERSION", "18".into());
                (
                    State::Running,
                    Some(5432),
                    said(&["database system is ready to accept connections"]),
                )
            }
            "/hello" => (
                State::Exited(0),
                None,
                said(&[
                    "Hello from Docker!",
                    "This message shows that your installation appears to be working correctly.",
                ]),
            ),
            "sleep" => (State::Running, None, Vec::new()),
            // Without somebody at the keyboard a shell has nothing to do and goes home.
            "sh" | "/bin/sh" | "bash" | "/bin/bash" if one.cmd.len() == 1 => {
                let seen = one.origin.contains(" -it") || one.origin.contains(" -dit");
                (
                    if seen {
                        State::Running
                    } else {
                        State::Exited(0)
                    },
                    None,
                    Vec::new(),
                )
            }
            "python" | "python3" | "node" => {
                let Some(file) = one.cmd.get(1) else {
                    return (State::Exited(0), None, Vec::new());
                };
                let files = self.whole(one);
                let found = files
                    .iter()
                    .find(|(path, _)| path.ends_with(&format!("/{file}")) || *path == file);
                let Some((_, text)) = found else {
                    let line = if program == "node" {
                        format!("Error: Cannot find module '/app/{file}'")
                    } else {
                        format!(
                            "python: can't open file '/app/{file}': [Errno 2] No such file or directory"
                        )
                    };
                    return (
                        State::Exited(if program == "node" { 1 } else { 2 }),
                        None,
                        vec![line],
                    );
                };
                // `# needs NAME`: the program does not begin without this setting.
                let needs = text
                    .lines()
                    .filter_map(|l| l.split_once("needs "))
                    .map(|(_, n)| n.trim());
                let lacks = needs.clone().find(|n| !one.env.contains_key(*n));
                if let Some(lacks) = lacks {
                    return (State::Exited(1), None, vec![format!("KeyError: '{lacks}'")]);
                }
                if let Some(words) = text.strip_prefix("print ") {
                    return (
                        State::Exited(0),
                        None,
                        vec![words.lines().next().unwrap_or("").to_owned()],
                    );
                }
                let port = port.unwrap_or(8000);
                (
                    State::Running,
                    Some(port),
                    vec![format!("listening on port {port}")],
                )
            }
            "/app" | "./app" | "/app/app" => {
                let port = port.unwrap_or(8080);
                (
                    State::Running,
                    Some(port),
                    vec![format!("listening on port {port}")],
                )
            }
            _ => {
                let words = one.cmd.clone();
                let mut one = one.clone();
                one.state = State::Running;
                let said = self.inside(&one, &words);
                match said {
                    Some(said) => (State::Exited(u8::from(!said.ok)), None, said.lines),
                    None => (State::Exited(127), None, Vec::new()),
                }
            }
        }
    }

    /// Everything a container sees: its image, what was written, and what is hung into it.
    fn whole(&self, one: &Freight) -> Files {
        let mut all = self
            .images
            .iter()
            .find(|i| i.mark() == one.mark)
            .map(|i| i.files.clone())
            .unwrap_or_default();
        if one.image.starts_with("nginx")
            || self
                .image(&one.image)
                .is_some_and(|i| i.cmd.first().is_some_and(|c| c == "nginx"))
        {
            all.entry(HTML.into()).or_insert_with(|| PAGE.into());
        }
        all.extend(one.files.clone());
        for mount in &one.mounts {
            // What is hung in covers what lies beneath.
            let to = mount.to.trim_end_matches('/');
            all.retain(|p, _| p != to && !p.starts_with(&format!("{to}/")));
            if mount.is_volume() {
                let files = self.volumes.get(&mount.from).into_iter().flatten();
                all.extend(files.map(|(p, t)| (format!("{to}/{p}"), t.clone())));
            } else {
                let from = mount
                    .from
                    .trim_start_matches("./")
                    .trim_start_matches('.')
                    .trim_matches('/');
                for (path, text) in &self.papers {
                    if path == from {
                        all.insert(to.to_owned(), text.clone());
                    } else if from.is_empty() {
                        all.insert(format!("{to}/{path}"), text.clone());
                    } else if let Some(rest) = path.strip_prefix(&format!("{from}/")) {
                        all.insert(format!("{to}/{rest}"), text.clone());
                    }
                }
            }
        }
        all
    }

    pub(crate) fn read(&self, one: &Freight, path: &str) -> Option<String> {
        self.whole(one).get(path).cloned()
    }

    /// Into the volume, the folder beside us, or the container itself. Whether it was allowed.
    pub(crate) fn write(&mut self, one: &Freight, path: &str, text: String) -> bool {
        let mount = one.mounts.iter().find(|m| {
            let to = m.to.trim_end_matches('/');
            path == to || path.starts_with(&format!("{to}/"))
        });
        let Some(mount) = mount else {
            if let Some(one) = self.at_mut(&one.name) {
                one.files.insert(path.into(), text);
            }
            return true;
        };
        if mount.fixed {
            return false;
        }
        let rest = path[mount.to.trim_end_matches('/').len()..].trim_start_matches('/');
        if mount.is_volume() {
            let volume = self.volumes.entry(mount.from.clone()).or_default();
            volume.insert(rest.into(), text);
        } else {
            let from = mount
                .from
                .trim_start_matches("./")
                .trim_start_matches('.')
                .trim_matches('/');
            let path = if rest.is_empty() {
                from.to_owned()
            } else if from.is_empty() {
                rest.to_owned()
            } else {
                format!("{from}/{rest}")
            };
            self.papers.insert(path, text);
        }
        true
    }

    /// `docker exec`
    pub(crate) fn exec(&mut self, rest: &[String]) -> Said {
        let mut rest = rest;
        while rest.first().is_some_and(|w| w.starts_with('-')) {
            let two = rest[0] == "-u" || rest[0] == "-e" || rest[0] == "-w";
            rest = rest.get(if two { 2 } else { 1 }..).unwrap_or_default();
        }
        let Some((name, words)) = rest.split_first() else {
            return Said::bad("docker: 'docker exec' requires at least 2 arguments", None);
        };
        let Some(one) = self.at(name).cloned() else {
            return Said::bad(
                format!("Error response from daemon: No such container: {name}"),
                Some(Note::Missing(name.clone())),
            );
        };
        if !one.runs() {
            return Said::bad(
                format!(
                    "Error response from daemon: container {} is not running",
                    one.id
                ),
                Some(Note::Missing(one.name)),
            );
        }
        let program = words.first().cloned().unwrap_or_default();
        self.inside(&one, words).unwrap_or_else(|| {
            Said::bad(
                format!("OCI runtime exec failed: exec failed: unable to start container process: exec: \"{program}\": executable file not found in $PATH"),
                Some(Note::Unknown(program)),
            )
        })
    }

    /// A command within a container. Nothing if it does not exist there.
    fn inside(&mut self, one: &Freight, words: &[String]) -> Option<Said> {
        let (program, rest) = words.split_first()?;
        let good = |lines: Vec<String>| Some(Said::good(lines, None));
        let last = rest.last().cloned().unwrap_or_default();
        match program.rsplit('/').next().unwrap_or(program) {
            "sh" | "bash" => {
                let Some(line) = rest
                    .iter()
                    .position(|w| w == "-c")
                    .and_then(|n| rest.get(n + 1))
                else {
                    return good(Vec::new());
                };
                let mut lines = Vec::new();
                let mut said = Said::good(Vec::new(), None);
                for part in commands(line)? {
                    said = self.inside(one, &part.words)?;
                    if let Some((path, more)) = &part.into {
                        let mut text = said.lines.join("\n");
                        if *more && let Some(old) = self.read(one, path) {
                            text = format!("{old}\n{text}");
                        }
                        if !self.write(one, path, text) {
                            return Some(Said::bad(
                                format!("sh: can't create {path}: Read-only file system"),
                                None,
                            ));
                        }
                        said.lines.clear();
                    }
                    lines.append(&mut said.lines);
                    if !said.ok {
                        break;
                    }
                }
                Some(Said { lines, ..said })
            }
            "true" => good(Vec::new()),
            "false" => Some(Said::bad("", None)),
            "echo" => good(vec![rest.join(" ")]),
            "date" => good(vec!["Wed Dec 30 12:00:00 UTC 2026".into()]),
            "whoami" => good(vec![if one.user.is_empty() {
                "root".into()
            } else {
                one.user.clone()
            }]),
            "id" => good(vec![if one.user.is_empty() {
                "uid=0(root) gid=0(root)".into()
            } else {
                format!("uid=1000({0}) gid=1000({0})", one.user)
            }]),
            "hostname" => good(vec![one.id.clone()]),
            "env" => {
                let mut lines = vec![format!("HOSTNAME={}", one.id)];
                lines.extend(one.env.iter().map(|(k, v)| format!("{k}={v}")));
                good(lines)
            }
            "ps" => good(vec![
                "PID   USER     COMMAND".into(),
                format!(
                    "    1 {:<8} {}",
                    if one.user.is_empty() {
                        "root"
                    } else {
                        &one.user
                    },
                    one.cmd.join(" ")
                ),
            ]),
            "cat" => match self.read(one, &last) {
                Some(text) => good(text.lines().map(str::to_owned).collect()),
                None => Some(Said::bad(
                    format!("cat: can't open '{last}': No such file or directory"),
                    Some(Note::Missing(last)),
                )),
            },
            "ls" => {
                let folder = if last.starts_with('/') {
                    last.trim_end_matches('/').to_owned()
                } else {
                    "/app".into()
                };
                let files = self.whole(one);
                let inside = files
                    .keys()
                    .filter_map(|p| p.strip_prefix(&format!("{folder}/")));
                let mut all: Vec<String> = inside
                    .map(|p| p.split('/').next().unwrap_or(p).to_owned())
                    .collect();
                all.dedup();
                good(all)
            }
            "touch" => {
                self.write(one, &last, String::new());
                good(Vec::new())
            }
            "rm" => {
                if let Some(one) = self.at_mut(&one.name) {
                    one.files.remove(&last);
                }
                for mount in one.mounts.iter().filter(|m| m.is_volume()) {
                    let rest = last
                        .strip_prefix(&mount.to)
                        .map(|r| r.trim_start_matches('/').to_owned());
                    if let (Some(rest), Some(volume)) = (rest, self.volumes.get_mut(&mount.from)) {
                        volume.remove(&rest);
                    }
                }
                good(Vec::new())
            }
            "redis-cli" => {
                let key = rest.get(1).cloned().unwrap_or_default();
                match rest.first().map(|w| w.to_uppercase()).as_deref() {
                    Some("PING") => good(vec!["PONG".into()]),
                    Some("SET") => {
                        self.write(one, &format!("/data/{key}"), last);
                        good(vec!["OK".into()])
                    }
                    Some("GET") => good(vec![match self.read(one, &format!("/data/{key}")) {
                        Some(text) => format!("\"{text}\""),
                        None => "(nil)".into(),
                    }]),
                    _ => None,
                }
            }
            "ping" | "wget" | "curl" => Some(self.call(one, program, rest)),
            _ => None,
        }
    }

    /// Two containers hear each other by name in a network that somebody has made.
    fn call(&mut self, one: &Freight, program: &str, rest: &[String]) -> Said {
        let last = rest.last().cloned().unwrap_or_default();
        let address = last.trim_start_matches("http://");
        let host = address
            .split(['/', ':'])
            .next()
            .unwrap_or(address)
            .to_owned();
        let other = self.freight.iter().find(|f| {
            let mut shared = f.nets.intersection(&one.nets);
            f.runs() && f.name == host && shared.any(|n| n != "bridge")
                || f.runs() && (f.name == host && f.name == one.name || host == "localhost" && f.name == one.name)
                // Compose knows its services by their short names.
                || f.runs() && f.project.is_some() && f.project == one.project && f.name.split('-').nth(1) == Some(&host)
        });
        let Some(other) = other.cloned() else {
            let line = match program {
                "ping" => format!("ping: bad address '{host}'"),
                "wget" => format!("wget: bad address '{host}'"),
                _ => format!("curl: (6) Could not resolve host: {host}"),
            };
            return Said::bad(line, Some(Note::Stranger(host)));
        };
        if program == "ping" {
            return Said::good(
                vec![
                    format!("PING {host} (172.18.0.2): 56 data bytes"),
                    "64 bytes from 172.18.0.2: seq=0 ttl=64 time=0.09 ms".into(),
                ],
                None,
            );
        }
        let port = address
            .split('/')
            .next()
            .and_then(|a| a.split_once(':'))
            .and_then(|(_, p)| p.parse().ok())
            .unwrap_or(80);
        if other.listens != Some(port) {
            let line = if program == "wget" {
                "wget: can't connect to remote host (172.18.0.2): Connection refused".to_owned()
            } else {
                format!("curl: (7) Failed to connect to {host} port {port}: Connection refused")
            };
            return Said::bad(
                line,
                Some(Note::Wrong {
                    name: other.name,
                    inside: port,
                    listens: other.listens.unwrap_or(0),
                }),
            );
        }
        Said::good(self.answer(&other), None)
    }

    /// What its program answers to somebody who knocks.
    fn answer(&mut self, one: &Freight) -> Vec<String> {
        if let Some(one) = self.at_mut(&one.name) {
            one.logs.push("172.17.0.1 \"GET / HTTP/1.1\" 200".into());
        }
        let files = self.whole(one);
        let program = one.cmd.first().map_or("", String::as_str);
        let text = match program {
            "nginx" => files.get(HTML).cloned(),
            _ => {
                let file = one.cmd.get(1).cloned().unwrap_or_default();
                let text = files
                    .iter()
                    .find(|(p, _)| p.ends_with(&file))
                    .map(|(_, t)| t.clone());
                // `answer words` in the program is what it says.
                let line = text
                    .as_ref()
                    .and_then(|t| t.lines().find_map(|l| l.strip_prefix("answer ")));
                Some(line.unwrap_or("hello").to_owned())
            }
        };
        match text {
            Some(text) => text.lines().map(str::to_owned).collect(),
            None => vec!["403 Forbidden".into()],
        }
    }

    /// `curl localhost:8080`
    pub(crate) fn curl(&mut self, rest: &[String]) -> Said {
        let last = rest.last().cloned().unwrap_or_default();
        let address = last.trim_start_matches("http://");
        let (host, port) = address
            .split('/')
            .next()
            .unwrap_or(address)
            .split_once(':')
            .unwrap_or((address, "80"));
        let port: u16 = port.parse().unwrap_or(80);
        if host != "localhost" && host != "127.0.0.1" {
            return Said::bad(
                format!("curl: (6) Could not resolve host: {host}"),
                Some(Note::Stranger(host.to_owned())),
            );
        }
        let door = self.freight.iter().filter(|f| f.runs()).find_map(|f| {
            let (_, inside) = f.ports.iter().find(|(o, _)| *o == port)?;
            Some((f.clone(), *inside))
        });
        let Some((one, inside)) = door else {
            return Said::bad(
                format!(
                    "curl: (7) Failed to connect to localhost port {port} after 0 ms: Could not connect to server"
                ),
                Some(Note::Closed(port)),
            );
        };
        if one.listens != Some(inside) {
            return Said::bad(
                "curl: (56) Recv failure: Connection reset by peer",
                Some(Note::Wrong {
                    name: one.name,
                    inside,
                    listens: one.listens.unwrap_or(0),
                }),
            );
        }
        Said::good(self.answer(&one), None)
    }
}
