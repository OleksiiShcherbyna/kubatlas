//! What a hand can do: the commands for a thing that is pressed, and for one that is carried onto
//! another.

use crate::model::{Cluster, Phase, Spot};
use crate::show::written;

impl Cluster {
    /// Everything that can be pressed.
    #[must_use]
    pub fn spots(&self) -> Vec<Spot> {
        let mut all = vec![Spot::Field, Spot::Queue, Spot::Scrap];
        all.extend(self.papers.keys().cloned().map(Spot::Paper));
        all.extend(self.nodes.iter().map(|n| Spot::Node(n.name.clone())));
        all.extend(self.deploys.iter().map(|d| Spot::Deploy(d.name.clone())));
        all.extend(self.services.iter().map(|s| Spot::Service(s.name.clone())));
        all.extend(self.configs.keys().cloned().map(Spot::Config));
        let pods = self.pods.iter().filter(|p| !p.leaves());
        all.extend(pods.map(|p| Spot::Pod(p.name.clone())));
        all
    }

    /// The lines that lead on and that name this thing.
    fn ahead<'a>(&'a self, goal: &'a Self, name: &'a str) -> impl Iterator<Item = String> + 'a {
        let new = goal.journal.iter().filter(|l| !self.journal.contains(l));
        new.filter(move |l| {
            let mut words = l.split([' ', '/', '=']);
            words.any(|w| w == name)
        })
        .cloned()
    }

    /// The commands for a thing. What is still to be done comes from the goal.
    #[must_use]
    pub fn offers(&self, what: &Spot, goal: &Self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        match what {
            Spot::Pod(name) => {
                let Some(pod) = self.pod(name) else {
                    return all;
                };
                all.push(format!("kubectl describe pod {name}"));
                all.extend(self.ahead(goal, name));
                all.push(format!("kubectl logs {name}"));
                if pod.restarts > 0 {
                    all.push(format!("kubectl logs {name} --previous"));
                }
                if pod.phase == Phase::Running && pod.owner.is_none() {
                    let to = self.services.iter().map(|s| &s.name);
                    all.extend(to.map(|s| format!("kubectl exec {name} -- curl -s http://{s}")));
                }
                all.push(format!("kubectl delete pod {name}"));
            }
            Spot::Deploy(name) => {
                let Some(deploy) = self.deploy(name) else {
                    return all;
                };
                all.extend(self.ahead(goal, name));
                all.push(format!("kubectl rollout status deployment {name}"));
                let more = deploy.replicas + 1;
                all.push(format!("kubectl scale deployment {name} --replicas={more}"));
                if deploy.replicas > 0 {
                    let less = deploy.replicas - 1;
                    all.push(format!("kubectl scale deployment {name} --replicas={less}"));
                }
                all.push(format!("kubectl rollout history deployment {name}"));
                if deploy.past.len() > 1 {
                    all.push(format!("kubectl rollout undo deployment {name}"));
                }
                all.push(format!("kubectl logs deploy/{name}"));
                all.push(format!("kubectl rollout restart deployment {name}"));
            }
            Spot::Service(name) => {
                all.push(format!("kubectl get service {name} -o wide"));
                all.push(format!(
                    "kubectl get endpointslices -l kubernetes.io/service-name={name}"
                ));
                let alone = self.pods.iter().find(|p| p.owner.is_none() && p.ready);
                if let Some(pod) = alone {
                    all.push(format!(
                        "kubectl exec {} -- curl -s http://{name}",
                        pod.name
                    ));
                }
                all.extend(self.ahead(goal, name));
                all.push(format!("kubectl describe service {name}"));
            }
            Spot::Node(name) => {
                all.push(format!("kubectl describe node {name}"));
                if self.node(name).is_some_and(|n| n.closed) {
                    all.push(format!("kubectl uncordon {name}"));
                } else {
                    all.push(format!("kubectl cordon {name}"));
                }
                all.push(format!("kubectl drain {name} --ignore-daemonsets"));
            }
            Spot::Config(name) => {
                let secret = self.configs.get(name).is_some_and(|c| c.secret);
                let kind = if secret { "secret" } else { "configmap" };
                all.push(format!("kubectl describe {kind} {name}"));
                all.extend(self.ahead(goal, name));
                all.push(format!("kubectl delete {kind} {name}"));
            }
            Spot::Paper(name) => {
                all.push(format!("cat {name}"));
                all.extend(self.ahead(goal, name));
                all.push(format!("kubectl apply -f {name}"));
            }
            Spot::Queue => {
                all.push("kubectl get pods".into());
                let waits = self.pods.iter().filter(|p| p.phase == Phase::Waiting);
                all.extend(waits.map(|p| format!("kubectl describe pod {}", p.name)));
            }
            Spot::Field => {
                all.push("kubectl get pods".into());
                let made = |l: &&String| !self.journal.contains(l);
                all.extend(goal.journal.iter().filter(made).cloned());
                all.push("kubectl get pods -o wide".into());
                all.push("kubectl get deployments".into());
                all.push("kubectl get services".into());
                all.push("kubectl get nodes".into());
            }
            Spot::Scrap => {
                let bad = |p: &&crate::Pod| matches!(p.phase, Phase::Failed(_) | Phase::Backing(_));
                let pods = self.pods.iter().filter(bad);
                all.extend(pods.map(|p| format!("kubectl delete pod {}", p.name)));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        all.retain(|l| seen.insert(l.clone()));
        all
    }

    /// What is always at hand.
    #[must_use]
    pub fn at_hand(&self, goal: &Self) -> Vec<String> {
        self.offers(&Spot::Field, goal)
    }

    /// What it means to carry one thing onto another.
    #[must_use]
    pub fn carried(&self, what: &Spot, onto: &Spot) -> Option<String> {
        Some(match (what, onto) {
            (Spot::Pod(name), Spot::Scrap) => format!("kubectl delete pod {name}"),
            (Spot::Deploy(name), Spot::Scrap) => format!("kubectl delete deployment {name}"),
            (Spot::Service(name), Spot::Scrap) => format!("kubectl delete service {name}"),
            (Spot::Config(name), Spot::Scrap) => {
                let secret = self.configs.get(name)?.secret;
                let kind = if secret { "secret" } else { "configmap" };
                format!("kubectl delete {kind} {name}")
            }
            (Spot::Node(name), Spot::Scrap) => {
                format!("kubectl drain {name} --ignore-daemonsets")
            }
            // The Service looks for the labels of the pod it is led to.
            (Spot::Service(name), Spot::Pod(pod)) => {
                let labels = written(&self.pod(pod)?.labels);
                format!("kubectl set selector service {name} {labels}")
            }
            (Spot::Service(name), Spot::Deploy(deploy)) => {
                let labels = written(&self.deploy(deploy)?.selector);
                format!("kubectl set selector service {name} {labels}")
            }
            (Spot::Pod(name), Spot::Service(service)) if self.pod(name)?.owner.is_none() => {
                format!("kubectl exec {name} -- curl -s http://{service}")
            }
            (Spot::Config(name), Spot::Deploy(deploy)) => {
                let secret = self.configs.get(name)?.secret;
                let kind = if secret { "secret" } else { "configmap" };
                format!("kubectl set env deployment {deploy} --from={kind}/{name}")
            }
            (Spot::Paper(name), Spot::Field | Spot::Queue | Spot::Node(_)) => {
                format!("kubectl apply -f {name}")
            }
            _ => return None,
        })
    }
}
