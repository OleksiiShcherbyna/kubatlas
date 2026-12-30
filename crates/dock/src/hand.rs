//! What a hand can do: the commands for a thing that is pressed, and for one that is carried onto
//! another.

use crate::model::{Freight, Harbor, Mount, Spot, State, short};
use crate::words::quoted;

impl Harbor {
    /// Everything that can be pressed.
    #[must_use]
    pub fn spots(&self) -> Vec<Spot> {
        let mut all = vec![Spot::Shore, Spot::Shelf, Spot::Quay, Spot::Scrap];
        all.extend(self.papers.keys().cloned().map(Spot::Paper));
        all.extend(self.images.iter().map(|i| Spot::Image(Self::called(i))));
        all.extend(self.freight.iter().map(|f| Spot::Freight(f.name.clone())));
        all.extend(self.nets.iter().map(|n| Spot::Net(n.name.clone())));
        all.extend(self.volumes.keys().cloned().map(Spot::Volume));
        all
    }

    /// How an image is named among the things that can be pressed.
    #[must_use]
    pub fn called(image: &crate::Image) -> String {
        let name = image.names.first().cloned();
        name.unwrap_or_else(|| format!("#{}", short(image.mark())))
    }

    /// What an image is called on a line.
    fn on_line(name: &str) -> String {
        name.trim_start_matches('#')
            .trim_end_matches(":latest")
            .to_owned()
    }

    /// The containers that the goal has and we have not, or that are different there.
    fn wanted<'a>(&'a self, goal: &'a Self) -> impl Iterator<Item = &'a Freight> {
        let here = |f: &&Freight| {
            let same = |mine: &&Freight| mine.name == f.name || mine.origin == f.origin;
            !f.origin.is_empty() && !self.freight.iter().any(|m| same(&m))
        };
        goal.freight.iter().filter(here)
    }

    /// The line that builds what the goal has and we have not.
    fn building(&self, goal: &Self) -> String {
        let new = goal.images.iter().find(|i| {
            let known = self.images.iter().any(|m| m.mark() == i.mark());
            let bought = i
                .sheets
                .first()
                .is_some_and(|s| i.sheets.len() <= 3 && s.line.starts_with("ADD rootfs"));
            !known && !bought && !i.names.is_empty()
        });
        let name = new.map_or_else(|| "app".into(), |i| Self::on_line(i.name()));
        format!("docker build -t {name} .")
    }

    /// The commands for a thing. Names of what is still to be made come from the goal.
    #[must_use]
    pub fn offers(&self, what: &Spot, goal: &Self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        match what {
            Spot::Image(name) => {
                let Some(image) = self.image(name) else {
                    return all;
                };
                let line = Self::on_line(name);
                let from = self.wanted(goal).filter(|f| f.mark == image.mark());
                all.extend(from.map(|f| f.origin.clone()));
                if all.is_empty() {
                    all.push(format!("docker run -d {line}"));
                }
                all.push(format!("docker history {line}"));
                let named = goal.images.iter().find(|i| i.mark() == image.mark());
                for name in named.into_iter().flat_map(|i| &i.names) {
                    if !image.names.contains(name) {
                        all.push(format!("docker tag {line} {}", quoted(name)));
                    }
                }
                all.extend(
                    image
                        .names
                        .iter()
                        .filter(|n| n.contains('/'))
                        .map(|n| format!("docker push {n}")),
                );
                all.push(format!("docker rmi {line}"));
            }
            Spot::Freight(name) => {
                let Some(one) = self.at(name) else {
                    return all;
                };
                match one.state {
                    State::Running => {
                        all.push(format!("docker logs {name}"));
                        all.push(format!("docker stop {name}"));
                        all.extend(one.ports.iter().map(|(o, _)| format!("curl localhost:{o}")));
                        all.push(format!("docker exec {name} env"));
                        all.push(format!("docker inspect {name}"));
                    }
                    State::Paused => all.push(format!("docker unpause {name}")),
                    _ => {
                        all.push(format!("docker logs {name}"));
                        all.push(format!("docker start {name}"));
                        all.push(format!("docker inspect {name}"));
                        all.push(format!("docker rm {name}"));
                    }
                }
                let there = goal.at(name).map(|g| g.nets.clone()).unwrap_or_default();
                all.extend(
                    there
                        .difference(&one.nets)
                        .map(|n| format!("docker network connect {n} {name}")),
                );
                all.extend(
                    one.nets
                        .difference(&there)
                        .filter(|_| !there.is_empty())
                        .map(|n| format!("docker network disconnect {n} {name}")),
                );
                all.push(format!("docker diff {name}"));
            }
            Spot::Net(name) => {
                all.push(format!("docker network inspect {name}"));
                if name != "bridge" {
                    all.push(format!("docker network rm {name}"));
                }
                all.push("docker network ls".into());
            }
            Spot::Volume(name) => {
                all.push("docker volume ls".into());
                all.push(format!("docker volume rm {name}"));
            }
            Spot::Paper(name) => {
                all.push(format!("cat {name}"));
                if name == "Dockerfile" {
                    all.push(self.building(goal));
                }
                if name == "compose.yaml" {
                    all.extend(
                        ["up -d", "ps", "logs", "down"].map(|w| format!("docker compose {w}")),
                    );
                }
            }
            Spot::Shore => {
                let new = goal.images.iter().flat_map(|i| &i.names);
                let new = new.filter(|n| self.image(n).is_none());
                all.extend(new.map(|n| format!("docker pull {}", Self::on_line(n))));
            }
            Spot::Shelf => all.extend(["docker images".into(), "docker system df".into()]),
            Spot::Quay => {
                all.extend(["docker ps".into(), "docker ps -a".into()]);
                all.extend(self.wanted(goal).map(|f| f.origin.clone()));
                let nets = goal.nets.iter().filter(|n| !self.nets.contains(n));
                all.extend(
                    nets.filter(|n| !n.name.starts_with("shop_"))
                        .map(|n| format!("docker network create {}", n.name)),
                );
                let volumes = goal
                    .volumes
                    .keys()
                    .filter(|v| !self.volumes.contains_key(*v));
                all.extend(
                    volumes
                        .filter(|v| !v.starts_with("shop_"))
                        .map(|v| format!("docker volume create {v}")),
                );
            }
            Spot::Scrap => {
                all.extend(["container", "image", "volume"].map(|w| format!("docker {w} prune -f")))
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        all.retain(|l| seen.insert(l.clone()));
        all
    }

    /// What is always at hand.
    #[must_use]
    pub fn at_hand(&self, goal: &Self) -> Vec<String> {
        let mut all: Vec<String> = self.offers(&Spot::Quay, goal);
        all.push("docker images".into());
        all
    }

    /// What it means to carry one thing onto another.
    #[must_use]
    pub fn carried(&self, what: &Spot, onto: &Spot, goal: &Self) -> Option<String> {
        let started = |fits: &dyn Fn(&Freight) -> bool| {
            self.wanted(goal)
                .find(|f| fits(f))
                .map(|f| f.origin.clone())
        };
        Some(match (what, onto) {
            (Spot::Image(name), Spot::Quay) => {
                let mark = self.image(name)?.mark();
                started(&|f| f.mark == mark)
                    .unwrap_or_else(|| format!("docker run -d {}", Self::on_line(name)))
            }
            (Spot::Image(name), Spot::Net(net)) => {
                let mark = self.image(name)?.mark();
                started(&|f| f.mark == mark && f.nets.contains(net)).unwrap_or_else(|| {
                    format!("docker run -d --network {net} {}", Self::on_line(name))
                })
            }
            (Spot::Volume(volume), Spot::Image(name))
            | (Spot::Image(name), Spot::Volume(volume)) => {
                let mark = self.image(name)?.mark();
                let uses = |m: &Mount| m.from == *volume;
                started(&|f| f.mark == mark && f.mounts.iter().any(uses)).unwrap_or_else(|| {
                    format!("docker run -d -v {volume}:/data {}", Self::on_line(name))
                })
            }
            (Spot::Image(name), Spot::Shore) => format!("docker push {}", Self::on_line(name)),
            (Spot::Image(name), Spot::Scrap) => format!("docker rmi {}", Self::on_line(name)),
            (Spot::Freight(name), Spot::Net(net)) => {
                if self.at(name)?.nets.contains(net) {
                    return None;
                }
                format!("docker network connect {net} {name}")
            }
            (Spot::Freight(name), Spot::Scrap) => {
                let force = if self.at(name)?.runs() { "-f " } else { "" };
                format!("docker rm {force}{name}")
            }
            (Spot::Net(name), Spot::Scrap) if name != "bridge" => {
                format!("docker network rm {name}")
            }
            (Spot::Volume(name), Spot::Scrap) => format!("docker volume rm {name}"),
            (Spot::Paper(name), Spot::Shelf) if name == "Dockerfile" => self.building(goal),
            (Spot::Paper(name), Spot::Quay) if name == "compose.yaml" => {
                "docker compose up -d".into()
            }
            (Spot::Paper(paper), Spot::Freight(name)) => {
                let one = self.at(name)?;
                let to = if one.cmd.first().is_some_and(|c| c == "nginx") {
                    "/usr/share/nginx/html/"
                } else {
                    "/app/"
                };
                format!("docker cp {} {name}:{to}", quoted(paper))
            }
            _ => return None,
        })
    }
}
