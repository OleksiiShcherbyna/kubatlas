//! What the cluster does by itself, one small step after the other.

use crate::model::{Cluster, Deploy, Fault, Phase, Pod, Template, program, signs};
use kubatlas_dock::sum;

/// A cluster that has not come to rest by then never does.
const LONG: usize = 200;

impl Cluster {
    /// One small step. Says whether anything has changed.
    pub fn tick(&mut self) -> bool {
        let before = (self.pods.clone(), self.count);
        self.pods.retain(|p| !p.leaves());
        for at in 0..self.pods.len() {
            self.further(at);
        }
        for deploy in self.deploys.clone() {
            self.care(&deploy);
        }
        let changed = before != (self.pods.clone(), self.count);
        if changed {
            self.clock += 1;
        }
        changed
    }

    /// Whether something is still on its way.
    #[must_use]
    pub fn moves(&self) -> bool {
        self.clone().tick()
    }

    /// Lets it go on until nothing changes any more.
    pub fn settle(&mut self) {
        for _ in 0..LONG {
            if !self.tick() {
                return;
            }
        }
    }

    /// One pod does its next step.
    fn further(&mut self, at: usize) {
        let pod = self.pods[at].clone();
        let mut next = pod.clone();
        let missing = pod
            .template
            .needs
            .iter()
            .find(|n| !self.configs.contains_key(*n));
        match &pod.phase {
            Phase::Waiting => {
                if let Some(node) = self.room_for(&pod.template) {
                    let taken = |cell: &usize| {
                        let here = |p: &&Pod| p.node.as_ref() == Some(&node);
                        self.pods.iter().filter(here).any(|p| p.place == *cell)
                    };
                    next.place = (0..).find(|cell| !taken(cell)).unwrap_or(0);
                    next.node = Some(node);
                    next.phase = Phase::Coming;
                }
            }
            Phase::Coming => {
                next.phase = match (program(&pod.template), missing) {
                    (None, _) => Phase::Failed(Fault::Image),
                    (_, Some(name)) => Phase::Failed(Fault::Config(name.clone())),
                    (Some(it), _) => match (it.ends, pod.template.memory) {
                        (Some(code), _) => Phase::Failed(Fault::Crash(code)),
                        (_, Some(most)) if most < it.takes => Phase::Failed(Fault::Memory),
                        _ => Phase::Running,
                    },
                };
            }
            Phase::Running if !pod.ready => next.ready = answers(&pod.template),
            // What was missing is there now.
            Phase::Failed(Fault::Config(_)) | Phase::Backing(Fault::Config(_))
                if missing.is_none() =>
            {
                next.phase = Phase::Running;
            }
            Phase::Failed(fault) => {
                if matches!(fault, Fault::Crash(_) | Fault::Memory) {
                    next.restarts = 3;
                }
                next.phase = Phase::Backing(fault.clone());
            }
            _ => {}
        }
        self.pods[at] = next;
    }

    /// What is already promised on a node.
    #[must_use]
    pub fn promised(&self, node: &str) -> u32 {
        let here = self.pods.iter().filter(|p| p.node.as_deref() == Some(node));
        here.filter(|p| !p.leaves()).map(|p| p.template.cpu).sum()
    }

    /// The node with the most room, if one has enough.
    fn room_for(&self, template: &Template) -> Option<String> {
        let open = self.nodes.iter().filter(|n| !n.closed && n.alive);
        let open = open.filter(|n| self.promised(&n.name) + template.cpu <= n.cpu);
        let full = |name: &str| {
            let here = |p: &&Pod| p.node.as_deref() == Some(name);
            self.pods.iter().filter(here).count()
        };
        open.min_by_key(|n| (full(&n.name), self.promised(&n.name)))
            .map(|n| n.name.clone())
    }

    /// Sees that a Deployment has as many pods as it should, and of the right version.
    fn care(&mut self, deploy: &Deploy) {
        let mark = deploy.template.mark();
        let own = |p: &&Pod| p.owner.as_deref() == Some(&deploy.name) && !p.leaves();
        let all: Vec<&Pod> = self.pods.iter().filter(own).collect();
        let new = all.iter().filter(|p| p.mark == mark).count();
        let mut old: Vec<&&Pod> = all.iter().filter(|p| p.mark != mark).collect();
        let want = deploy.replicas;
        let whole = all.len();
        let ready = all.iter().filter(|p| p.ready).count();
        // A quarter more, a quarter less: rounded up and down.
        let (above, below) = (want.div_ceil(4), want / 4);
        // Too many: the youngest go first.
        if old.is_empty() && new > want {
            let mut names: Vec<(bool, u32, String)> = all
                .iter()
                .map(|p| (p.ready, u32::MAX - p.number, p.name.clone()))
                .collect();
            names.sort();
            for (_, _, name) in names.into_iter().take(new - want) {
                self.dismiss(&name);
            }
            return;
        }
        // An old one that does nothing goes at once, a working one when there are enough.
        old.sort_by_key(|p| (p.ready, p.number));
        let spare = old
            .first()
            .filter(|p| !p.ready || ready + below > want)
            .map(|p| p.name.clone());
        let lacking = want.saturating_sub(new);
        let room = if old.is_empty() {
            lacking
        } else {
            (want + above).saturating_sub(whole).min(lacking).min(1)
        };
        if let Some(name) = spare {
            self.dismiss(&name);
        }
        for _ in 0..room {
            self.bear(Some(deploy), &deploy.template);
        }
    }

    /// Asks a pod to go.
    pub(crate) fn dismiss(&mut self, name: &str) {
        if let Some(pod) = self.pods.iter_mut().find(|p| p.name == name) {
            pod.phase = Phase::Leaving;
            pod.ready = false;
        }
    }

    pub(crate) fn bear(&mut self, owner: Option<&Deploy>, template: &Template) {
        self.count += 1;
        let mark = template.mark();
        let name = match owner {
            Some(deploy) => {
                let end = signs(sum(&format!("{} {}", deploy.name, self.count)), 5);
                format!("{}-{}-{end}", deploy.name, signs(mark, 10))
            }
            None => template.container.clone(),
        };
        self.pods.push(Pod {
            name,
            owner: owner.map(|d| d.name.clone()),
            mark,
            template: template.clone(),
            labels: template.labels.clone(),
            node: None,
            place: 0,
            phase: Phase::Waiting,
            ready: false,
            restarts: 0,
            number: self.count,
            born: self.clock,
        });
    }
}

/// Whether the program gives the probe a good answer.
fn answers(template: &Template) -> bool {
    let Some((path, port)) = &template.probe else {
        return true;
    };
    let listens = program(template).and_then(|p| p.listens);
    listens == Some(*port) && path == "/"
}
