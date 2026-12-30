//! `docker compose`: everything out of one file.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Freight, Harbor, Net, Note, Said, State, full};
use crate::run::mount;
use crate::words::{table, words};

/// What the folder is called, and with it everything that Compose makes in it.
const PROJECT: &str = "shop";

#[derive(Debug, Clone, Default)]
struct Service {
    name: String,
    image: Option<String>,
    build: bool,
    ports: Vec<(u16, u16)>,
    env: BTreeMap<String, String>,
    volumes: Vec<String>,
    nets: Vec<String>,
    after: Vec<String>,
    cmd: Vec<String>,
}

#[derive(Debug, Clone, Default)]
struct Plan {
    services: Vec<Service>,
    volumes: Vec<String>,
    nets: Vec<String>,
}

fn plain(text: &str) -> String {
    text.trim().trim_matches(['"', '\'']).to_owned()
}

/// `[a, b]` or one word.
fn list(text: &str) -> Vec<String> {
    match text
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
    {
        Some(inner) => inner
            .split(',')
            .map(plain)
            .filter(|w| !w.is_empty())
            .collect(),
        None => words(text),
    }
}

/// The part of Compose that the lessons use. The number of the line that is not understood.
fn plan(text: &str) -> Result<Plan, usize> {
    let mut plan = Plan::default();
    let (mut top, mut key) = (String::new(), String::new());
    for (at, line) in text.lines().enumerate() {
        let line = line.split(" #").next().unwrap_or(line).trim_end();
        let word = line.trim_start();
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        let deep = line.len() - word.len();
        let item = word.strip_prefix("- ");
        let (name, value) = word.split_once(':').unwrap_or((word, ""));
        let (name, value) = (plain(name), value.trim());
        match (deep, item) {
            (0, None) => top = name,
            (2, None) => match top.as_str() {
                "services" => plan.services.push(Service {
                    name,
                    ..Service::default()
                }),
                "volumes" => plan.volumes.push(name),
                "networks" => plan.nets.push(name),
                _ => return Err(at + 1),
            },
            (4, None) if top == "services" => {
                let Some(one) = plan.services.last_mut() else {
                    return Err(at + 1);
                };
                match name.as_str() {
                    "image" => one.image = Some(plain(value)),
                    "build" => one.build = true,
                    "command" => one.cmd = list(value),
                    "depends_on" => one.after = list(value),
                    "networks" => one.nets = list(value),
                    "ports" | "environment" | "volumes" | "restart" | "healthcheck" => {}
                    _ => return Err(at + 1),
                }
                key = name;
            }
            (4.., Some(item)) if top == "services" => {
                let Some(one) = plan.services.last_mut() else {
                    return Err(at + 1);
                };
                let item = plain(item);
                match key.as_str() {
                    "ports" => {
                        let (outside, inside) = item.split_once(':').ok_or(at + 1)?;
                        let door = outside.parse().ok().zip(inside.parse().ok());
                        one.ports.push(door.ok_or(at + 1)?);
                    }
                    "volumes" => one.volumes.push(item),
                    "networks" => one.nets.push(item),
                    "depends_on" => one.after.push(item),
                    "environment" => {
                        let (k, v) = item.split_once('=').unwrap_or((&item, ""));
                        one.env.insert(k.into(), v.into());
                    }
                    _ => return Err(at + 1),
                }
            }
            (6.., None) if top == "services" => {
                let Some(one) = plan.services.last_mut() else {
                    return Err(at + 1);
                };
                match key.as_str() {
                    "environment" => {
                        one.env.insert(name, plain(value));
                    }
                    "depends_on" if deep == 6 => one.after.push(name),
                    _ => {}
                }
            }
            _ if top != "services" && deep > 2 => {}
            _ => return Err(at + 1),
        }
    }
    Ok(plan)
}

impl Plan {
    /// Whoever is waited for comes first.
    fn in_order(&self) -> Vec<Service> {
        let mut left = self.services.clone();
        let mut done: Vec<Service> = Vec::new();
        while !left.is_empty() {
            let ready = |s: &Service| s.after.iter().all(|a| done.iter().any(|d| d.name == *a));
            let at = left.iter().position(ready).unwrap_or(0);
            done.push(left.remove(at));
        }
        done
    }
}

impl Harbor {
    pub(crate) fn compose(&mut self, rest: &[String]) -> Said {
        let has = |flag: &str| rest.iter().any(|w| w == flag);
        let all: Vec<&String> = rest.iter().filter(|w| !w.starts_with('-')).collect();
        let Some(what) = all.first().map(|w| w.as_str()) else {
            return Said::bad("docker: 'docker compose' requires a command", None);
        };
        let file = ["compose.yaml", "docker-compose.yml"];
        let Some(text) = file.iter().find_map(|f| self.papers.get(*f)) else {
            return Said::bad(
                "no configuration file provided: not found",
                Some(Note::Missing("compose.yaml".into())),
            );
        };
        let plan = match plan(text) {
            Ok(plan) => plan,
            Err(at) => {
                return Said::bad(
                    format!("yaml: line {at}: did not find expected key"),
                    Some(Note::Unknown(format!("compose.yaml:{at}"))),
                );
            }
        };
        let service = all.get(1).map(|w| format!("{PROJECT}-{w}-1"));
        match what {
            "up" => self.up(&plan, has("--build")),
            "down" => self.down(&plan, has("-v") || has("--volumes")),
            "ps" => {
                let mut rows = vec![["NAME", "SERVICE", "STATUS"].map(str::to_owned).to_vec()];
                for one in self.crew().filter(|f| f.runs()) {
                    let service = one.name.split('-').nth(1).unwrap_or_default();
                    rows.push(vec![
                        one.name.clone(),
                        service.into(),
                        "Up About a minute".into(),
                    ]);
                }
                Said::good(table(&rows), None)
            }
            "logs" => {
                let mut lines = Vec::new();
                for one in self
                    .crew()
                    .filter(|f| service.as_ref().is_none_or(|s| *s == f.name))
                {
                    let short = one.name.trim_start_matches("shop-");
                    lines.extend(one.logs.iter().map(|l| format!("{short}  | {l}")));
                }
                Said::good(lines, None)
            }
            "exec" => {
                let mut words: Vec<String> = rest[1..].to_vec();
                if let (Some(at), Some(name)) =
                    (words.iter().position(|w| !w.starts_with('-')), service)
                {
                    words[at] = name;
                }
                self.exec(&words)
            }
            "stop" | "start" | "restart" => {
                let names: Vec<String> = match service {
                    Some(name) => vec![name],
                    None => self.crew().map(|f| f.name.clone()).collect(),
                };
                let mut line = vec!["docker".to_owned(), what.to_owned()];
                line.extend(names);
                self.carry_out(&line.join(" "))
            }
            "config" => Said::good(text_of(&plan), None),
            other => Said::bad(
                format!("unknown docker command: \"compose {other}\""),
                Some(Note::Unknown(other.to_owned())),
            ),
        }
    }

    /// The containers that Compose has made.
    fn crew(&self) -> impl Iterator<Item = &Freight> {
        self.freight.iter().filter(|f| f.project.is_some())
    }

    fn up(&mut self, plan: &Plan, build: bool) -> Said {
        let mut lines = Vec::new();
        let usual = "default".to_owned();
        let open = plan.services.iter().any(|s| s.nets.is_empty());
        for net in plan.nets.iter().chain(open.then_some(&usual)) {
            let name = format!("{PROJECT}_{net}");
            if !self.nets.iter().any(|n| n.name == name) {
                lines.push(format!(" ✔ Network {name}  Created"));
                self.nets.push(Net { name, inner: false });
            }
        }
        for volume in &plan.volumes {
            let name = format!("{PROJECT}_{volume}");
            if let std::collections::btree_map::Entry::Vacant(place) = self.volumes.entry(name) {
                lines.push(format!(" ✔ Volume {}  Created", place.key()));
                place.insert(BTreeMap::new());
            }
        }
        let mut count = 0;
        for one in plan.in_order() {
            let image = one
                .image
                .clone()
                .unwrap_or_else(|| format!("{PROJECT}-{}", one.name));
            if one.build && (build || self.image(&image).is_none()) {
                let said = self.build(&image, "Dockerfile", false);
                if !said.ok {
                    return said;
                }
            }
            let image = match self.fetched(&image) {
                Ok((image, _)) => image,
                Err(said) => return said,
            };
            let name = format!("{PROJECT}-{}-1", one.name);
            let next = match self.crewman(&one, plan, &name, &image) {
                Ok(next) => next,
                Err(said) => return said,
            };
            // What is already as the file says stays untouched.
            let old = self.at(&name).cloned();
            let same = |o: &Freight| {
                o.mark == next.mark
                    && (&o.ports, &o.env, &o.mounts, &o.nets)
                        == (&next.ports, &next.env, &next.mounts, &next.nets)
                    && o.cmd == next.cmd
            };
            if old.as_ref().is_some_and(|o| o.runs() && same(o)) {
                lines.push(format!(" ✔ Container {name}  Running"));
                count += 1;
                continue;
            }
            if let Some(old) = old {
                if !same(&old) {
                    self.freight.retain(|f| f.name != name);
                    self.freight.push(next);
                }
            } else {
                self.freight.push(next);
            }
            let said = self.start(&name);
            if !said.ok {
                lines.extend(said.lines);
                return Said { lines, ..said };
            }
            if self.at(&name).is_some_and(Freight::runs) {
                lines.push(format!(" ✔ Container {name}  Started"));
                count += 1;
            } else {
                lines.push(format!(" ✘ Container {name}  Exited"));
            }
        }
        Said::good(lines, Some(Note::Up(count)))
    }

    fn crewman(
        &mut self,
        one: &Service,
        plan: &Plan,
        name: &str,
        image: &crate::Image,
    ) -> Result<Freight, Said> {
        let mut mounts = Vec::new();
        for line in &one.volumes {
            let Some(mut mount) = mount(line) else {
                return Err(Said::bad(format!("invalid volume: {line}"), None));
            };
            if mount.is_volume() {
                if !plan.volumes.contains(&mount.from) {
                    return Err(Said::bad(
                        format!(
                            "service \"{}\" refers to undefined volume {}: invalid compose project",
                            one.name, mount.from
                        ),
                        Some(Note::Missing(mount.from)),
                    ));
                }
                mount.from = format!("{PROJECT}_{}", mount.from);
                self.fill(&mount, image);
            }
            mounts.push(mount);
        }
        let nets: BTreeSet<String> = if one.nets.is_empty() {
            BTreeSet::from([format!("{PROJECT}_default")])
        } else {
            one.nets.iter().map(|n| format!("{PROJECT}_{n}")).collect()
        };
        if let Some(net) = nets
            .iter()
            .find(|n| !self.nets.iter().any(|m| m.name == **n))
        {
            return Err(Said::bad(
                format!(
                    "service \"{}\" refers to undefined network {net}: invalid compose project",
                    one.name
                ),
                Some(Note::Missing(net.clone())),
            ));
        }
        let mut env = image.env.clone();
        env.extend(one.env.clone());
        let own = one
            .image
            .clone()
            .unwrap_or_else(|| format!("{PROJECT}-{}", one.name));
        Ok(Freight {
            name: name.to_owned(),
            id: self.new_id(),
            image: full(&own),
            mark: image.mark(),
            state: State::Created,
            ports: one.ports.clone(),
            listens: None,
            nets,
            mounts,
            env,
            cmd: if one.cmd.is_empty() {
                image.cmd.clone()
            } else {
                one.cmd.clone()
            },
            user: image.user.clone(),
            logs: Vec::new(),
            files: BTreeMap::new(),
            memory: None,
            restart: None,
            remove: false,
            project: Some(PROJECT.into()),
            origin: String::new(),
        })
    }

    fn down(&mut self, plan: &Plan, volumes: bool) -> Said {
        let mut lines: Vec<String> = self
            .crew()
            .map(|f| format!(" ✔ Container {}  Removed", f.name))
            .collect();
        self.freight.retain(|f| f.project.is_none());
        let ours = |n: &Net| n.name.starts_with("shop_");
        lines.extend(
            self.nets
                .iter()
                .filter(|n| ours(n))
                .map(|n| format!(" ✔ Network {}  Removed", n.name)),
        );
        self.nets.retain(|n| !ours(n));
        if volumes {
            for volume in &plan.volumes {
                let name = format!("{PROJECT}_{volume}");
                if self.volumes.remove(&name).is_some() {
                    lines.push(format!(" ✔ Volume {name}  Removed"));
                }
            }
        }
        Said::good(lines, Some(Note::Down))
    }
}

fn text_of(plan: &Plan) -> Vec<String> {
    let mut lines = vec![format!("name: {PROJECT}"), "services:".to_owned()];
    for one in &plan.services {
        lines.push(format!("  {}:", one.name));
        if let Some(image) = &one.image {
            lines.push(format!("    image: {image}"));
        }
        lines.extend(one.ports.iter().map(|(o, i)| format!("    port: {o}:{i}")));
    }
    lines
}
