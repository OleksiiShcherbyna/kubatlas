//! What Docker shows when it is asked.

use crate::model::{Freight, Harbor, Note, Said, Sheet, State, short};
use crate::words::table;

fn cells<const N: usize>(all: [&str; N]) -> Vec<String> {
    all.iter().map(|c| (*c).to_owned()).collect()
}

fn megabytes(size: u32) -> String {
    if size == 0 {
        "0B".into()
    } else if size >= 1000 {
        format!("{}.{:02}GB", size / 1000, size % 1000 / 10)
    } else {
        format!("{size}MB")
    }
}

/// How a container is, in the words of `docker ps`.
fn status(one: &Freight) -> String {
    match one.state {
        State::Created => "Created".into(),
        State::Running => "Up About a minute".into(),
        State::Paused => "Up About a minute (Paused)".into(),
        State::Exited(code) => format!("Exited ({code}) About a minute ago"),
    }
}

fn doors(one: &Freight) -> String {
    let port = one.listens.filter(|_| one.runs());
    let mut all: Vec<String> = Vec::new();
    if one.runs() {
        all.extend(
            one.ports
                .iter()
                .map(|(o, i)| format!("0.0.0.0:{o}->{i}/tcp")),
        );
    }
    if let Some(port) = port.filter(|p| !one.ports.iter().any(|(_, i)| i == p)) {
        all.push(format!("{port}/tcp"));
    }
    all.join(", ")
}

impl Harbor {
    fn known(&self, name: &str) -> Result<&Freight, Said> {
        self.at(name).ok_or_else(|| {
            Said::bad(
                format!("Error response from daemon: No such container: {name}"),
                Some(Note::Missing(name.to_owned())),
            )
        })
    }

    pub(crate) fn ps(&self, all: bool, quiet: bool) -> Said {
        let shown = |f: &&Freight| all || f.runs() || f.state == State::Paused;
        // The newest stands on top.
        let shown = self.freight.iter().rev().filter(shown);
        if quiet {
            return Said::good(shown.map(|f| f.id.clone()).collect(), None);
        }
        let mut rows = vec![cells([
            "CONTAINER ID",
            "IMAGE",
            "COMMAND",
            "STATUS",
            "PORTS",
            "NAMES",
        ])];
        for one in shown {
            let command = one.cmd.join(" ");
            let command = if command.chars().count() > 20 {
                format!("\"{}…\"", command.chars().take(19).collect::<String>())
            } else {
                format!("\"{command}\"")
            };
            let image = one.image.trim_end_matches(":latest");
            rows.push(cells([
                &one.id,
                image,
                &command,
                &status(one),
                &doors(one),
                &one.name,
            ]));
        }
        Said::good(table(&rows), None)
    }

    pub(crate) fn list_images(&self) -> Said {
        let mut rows = vec![cells(["REPOSITORY", "TAG", "IMAGE ID", "SIZE"])];
        for image in self.images.iter().rev() {
            let (id, size) = (short(image.mark()), megabytes(image.size()));
            if image.names.is_empty() {
                rows.push(cells(["<none>", "<none>", &id, &size]));
            }
            for name in &image.names {
                let (repo, tag) = name.rsplit_once(':').unwrap_or((name, "latest"));
                rows.push(cells([repo, tag, &id, &size]));
            }
        }
        Said::good(table(&rows), None)
    }

    pub(crate) fn logs(&self, name: &str, rest: &[String]) -> Said {
        let one = match self.known(name) {
            Ok(one) => one,
            Err(said) => return said,
        };
        let tail = rest.iter().position(|w| w == "--tail" || w == "-n");
        let tail = tail.and_then(|n| rest.get(n + 1)?.parse().ok());
        let skip = tail.map_or(0, |n: usize| one.logs.len().saturating_sub(n));
        Said::good(one.logs[skip..].to_vec(), None)
    }

    pub(crate) fn inspect(&self, rest: &[String]) -> Said {
        let mut names = rest.iter().filter(|w| !w.starts_with('-'));
        let format = rest.iter().position(|w| w == "-f" || w == "--format");
        let format = format.and_then(|n| rest.get(n + 1));
        let Some(name) = names.find(|n| Some(*n) != format) else {
            return Said::bad(
                "docker: 'docker inspect' requires at least 1 argument",
                None,
            );
        };
        let Some(one) = self.at(name) else {
            return match self.image_or(name) {
                Ok(image) => {
                    let env = image.env.iter().map(|(k, v)| format!("  Env:   {k}={v}"));
                    let mut lines = vec![
                        format!("  Id:    sha256:{}", short(image.mark())),
                        format!("  Cmd:   {:?}", image.cmd),
                        format!("  User:  \"{}\"", image.user),
                    ];
                    lines.extend(env);
                    Said::good(lines, None)
                }
                Err(_) => Said::bad(
                    format!("error: no such object: {name}"),
                    Some(Note::Missing(name.clone())),
                ),
            };
        };
        let (word, code) = match one.state {
            State::Created => ("created", 0),
            State::Running => ("running", 0),
            State::Paused => ("paused", 0),
            State::Exited(code) => ("exited", code),
        };
        if let Some(format) = format {
            let line = match format.trim_matches(['{', '}', ' ']) {
                ".State.Status" => word.to_owned(),
                ".State.ExitCode" => code.to_string(),
                ".State.OOMKilled" => "false".into(),
                ".Config.Image" => one.image.clone(),
                ".Config.User" => one.user.clone(),
                ".HostConfig.RestartPolicy.Name" => {
                    one.restart.clone().unwrap_or_else(|| "no".into())
                }
                _ => {
                    return Said::bad(
                        "template parsing error",
                        Some(Note::Unknown(format.clone())),
                    );
                }
            };
            return Said::line(line, None);
        }
        let mut lines = vec![
            format!("  Name:      /{}", one.name),
            format!("  Image:     {}", one.image),
            format!("  Status:    {word}"),
            format!("  ExitCode:  {code}"),
            format!("  Cmd:       {:?}", one.cmd),
        ];
        lines.extend(one.env.iter().map(|(k, v)| format!("  Env:       {k}={v}")));
        lines.extend(one.mounts.iter().map(|m| {
            let how = if m.fixed { "ro" } else { "rw" };
            format!("  Mount:     {} -> {} ({how})", m.from, m.to)
        }));
        lines.extend(one.nets.iter().map(|n| format!("  Network:   {n}")));
        lines.extend(
            one.ports
                .iter()
                .map(|(o, i)| format!("  Port:      {o} -> {i}/tcp")),
        );
        Said::good(lines, None)
    }

    pub(crate) fn ports(&self, name: &str) -> Said {
        match self.known(name) {
            Ok(one) => {
                let all = one.ports.iter().filter(|_| one.runs());
                Said::good(
                    all.map(|(o, i)| format!("{i}/tcp -> 0.0.0.0:{o}"))
                        .collect(),
                    None,
                )
            }
            Err(said) => said,
        }
    }

    pub(crate) fn top(&self, name: &str) -> Said {
        match self.known(name) {
            Ok(one) if one.runs() => {
                let user = if one.user.is_empty() {
                    "root"
                } else {
                    &one.user
                };
                let rows = [
                    cells(["UID", "PID", "CMD"]),
                    cells([user, "4711", &one.cmd.join(" ")]),
                ];
                Said::good(table(&rows), None)
            }
            Ok(one) => Said::bad(
                format!(
                    "Error response from daemon: container {} is not running",
                    one.id
                ),
                None,
            ),
            Err(said) => said,
        }
    }

    pub(crate) fn stats(&self) -> Said {
        let mut rows = vec![cells(["NAME", "CPU %", "MEM USAGE / LIMIT"])];
        for one in self.freight.iter().filter(|f| f.runs()) {
            let limit = one.memory.clone().unwrap_or_else(|| "7.6GiB".into());
            rows.push(cells([&one.name, "0.02%", &format!("12MiB / {limit}")]));
        }
        Said::good(table(&rows), None)
    }

    /// `docker diff`: what was written into the container itself.
    pub(crate) fn diff(&self, name: &str) -> Said {
        let one = match self.known(name) {
            Ok(one) => one,
            Err(said) => return said,
        };
        let old = self.images.iter().find(|i| i.mark() == one.mark);
        let line = |path: &String| {
            let was = old.is_some_and(|i| i.files.contains_key(path));
            format!("{} {path}", if was { "C" } else { "A" })
        };
        Said::good(one.files.keys().map(line).collect(), None)
    }

    pub(crate) fn history(&self, name: &str) -> Said {
        let image = match self.image_or(name) {
            Ok(image) => image,
            Err(said) => return said,
        };
        let mut rows = vec![cells(["CREATED BY", "SIZE"])];
        let row = |s: &Sheet| cells([&s.line, &megabytes(s.size)]);
        rows.extend(image.sheets.iter().rev().map(row));
        Said::good(table(&rows), None)
    }

    pub(crate) fn df(&self) -> Said {
        // A sheet that two images share lies on the disk once.
        let mut sheets: Vec<&Sheet> = self.images.iter().flat_map(|i| &i.sheets).collect();
        sheets.sort_by_key(|s| s.mark);
        sheets.dedup_by_key(|s| s.mark);
        let size: u32 = sheets.iter().map(|s| s.size).sum();
        let count = |n: usize| n.to_string();
        let active = self.freight.iter().filter(|f| f.runs()).count();
        let used = |i: &&crate::model::Image| self.freight.iter().any(|f| f.mark == i.mark());
        let hung = self
            .volumes
            .keys()
            .filter(|v| self.users(v).next().is_some());
        let rows = [
            cells(["TYPE", "TOTAL", "ACTIVE", "SIZE"]),
            cells([
                "Images",
                &count(self.images.len()),
                &count(self.images.iter().filter(used).count()),
                &megabytes(size),
            ]),
            cells([
                "Containers",
                &count(self.freight.len()),
                &count(active),
                "2kB",
            ]),
            cells([
                "Local Volumes",
                &count(self.volumes.len()),
                &count(hung.count()),
                "8kB",
            ]),
        ];
        Said::good(table(&rows), None)
    }

    pub(crate) fn list_nets(&self) -> Said {
        let mut rows = vec![cells(["NAME", "DRIVER", "SCOPE"])];
        rows.extend(
            self.nets
                .iter()
                .map(|n| cells([&n.name, "bridge", "local"])),
        );
        rows.push(cells(["host", "host", "local"]));
        rows.push(cells(["none", "null", "local"]));
        Said::good(table(&rows), None)
    }

    pub(crate) fn inspect_net(&self, name: &str) -> Said {
        let Some(net) = self.nets.iter().find(|n| n.name == name) else {
            return Said::bad(
                format!("Error response from daemon: network {name} not found"),
                Some(Note::Missing(name.to_owned())),
            );
        };
        let mut lines = vec![
            format!("  Name:       {}", net.name),
            format!("  Internal:   {}", net.inner),
        ];
        let all = self.in_net(name).filter(|f| f.runs());
        lines.extend(all.map(|f| format!("  Container:  {}", f.name)));
        Said::good(lines, None)
    }

    pub(crate) fn list_volumes(&self) -> Said {
        let mut rows = vec![cells(["DRIVER", "VOLUME NAME"])];
        rows.extend(self.volumes.keys().map(|v| cells(["local", v])));
        Said::good(table(&rows), None)
    }
}
