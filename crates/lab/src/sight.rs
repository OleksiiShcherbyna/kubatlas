//! What there is in the cluster and what leads where: the data of the live map.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::Value;

use crate::{Error, Host, Lab, Result};

/// Everything a learner has to do with. What belongs to the cluster itself is left out.
const WHERE: &str = "metadata.namespace!=kube-system,metadata.namespace!=kube-public,\
                     metadata.namespace!=kube-node-lease";
const KINDS: &str = "pods,services,deployments.apps,replicasets.apps,statefulsets.apps,\
                     daemonsets.apps,jobs.batch,cronjobs.batch,ingresses.networking.k8s.io,\
                     networkpolicies.networking.k8s.io";
const ROUTES: &str = "httproutes.gateway.networking.k8s.io";

/// The whole picture, by namespace.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sight {
    pub places: Vec<Place>,
}

/// A namespace with something in it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Place {
    pub name: String,
    pub doors: Vec<Door>,
    pub services: Vec<Service>,
    pub groups: Vec<Group>,
}

/// What lets requests in from outside: an Ingress or an `HTTPRoute`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    pub kind: &'static str,
    pub name: String,
    /// `shop.local/cart`, or empty when it takes everything.
    pub host: String,
    pub ways: Vec<Way>,
}

/// One Service a door leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    pub service: String,
    pub fault: Option<Fault>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    /// `80`, or `80, 443`.
    pub ports: String,
    /// The groups its selector finds, by their number in the place.
    pub leads: Vec<usize>,
    pub fault: Option<Fault>,
}

/// Pods that belong together, or a pod alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// `Deployment`, `Pod`.
    pub kind: String,
    pub name: String,
    pub want: usize,
    pub pods: Vec<Pod>,
    /// A `NetworkPolicy` chooses who may talk to them.
    pub guarded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pod {
    pub name: String,
    pub state: Health,
    /// What Kubernetes says, in its own word: `CrashLoopBackOff`. Empty when all is well.
    pub why: String,
    pub restarts: u64,
    pub node: String,
    labels: BTreeMap<String, String>,
    ports: Vec<(String, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// Takes requests.
    Good,
    /// On its way up or down.
    Waiting,
    Bad,
    /// Has done its work.
    Done,
}

/// Why a request does not get further.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The selector finds no pod. `has` is what the most similar pods carry instead.
    Label { wants: String, has: Option<String> },
    /// There are pods, but none of them is ready.
    NotReady,
    /// The Service sends to a port on which the container does not listen, as far as it says.
    Port { wants: String, has: String },
    /// There is no Service of this name.
    NoService { name: String },
    /// The Service has no such port.
    NoPort { name: String, wants: String },
}

impl Group {
    pub fn ready(&self) -> usize {
        let good = |p: &&Pod| matches!(p.state, Health::Good | Health::Done);
        self.pods.iter().filter(good).count()
    }
}

fn text(at: &Value, path: &str) -> String {
    match at.pointer(path) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn list<'a>(at: &'a Value, path: &str) -> &'a [Value] {
    at.pointer(path)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn number(at: &Value, path: &str) -> Option<u64> {
    at.pointer(path).and_then(Value::as_u64)
}

fn count(at: &Value, path: &str, or: u64) -> usize {
    usize::try_from(number(at, path).unwrap_or(or)).unwrap_or(0)
}

fn labels(at: Option<&Value>) -> BTreeMap<String, String> {
    let all = at.and_then(Value::as_object).into_iter().flatten();
    all.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
        .collect()
}

/// Whether a selector with `matchLabels` and `matchExpressions` finds these labels.
fn selects(selector: &Value, has: &BTreeMap<String, String>) -> bool {
    let same = labels(selector.get("matchLabels"));
    let rules = list(selector, "/matchExpressions").iter().all(|rule| {
        let mine = has.get(&text(rule, "/key"));
        let among = || {
            let mut values = list(rule, "/values").iter().filter_map(Value::as_str);
            mine.is_some_and(|m| values.any(|v| v == m))
        };
        match text(rule, "/operator").as_str() {
            "In" => among(),
            "NotIn" => !among(),
            "Exists" => mine.is_some(),
            _ => mine.is_none(),
        }
    });
    rules && same.iter().all(|(k, v)| has.get(k) == Some(v))
}

fn pod(it: &Value) -> Pod {
    let containers = list(it, "/status/containerStatuses");
    let first = list(it, "/status/initContainerStatuses");
    // The usual way up is no fault.
    let usual = ["", "ContainerCreating", "PodInitializing"];
    let stuck = first
        .iter()
        .chain(containers)
        .map(|s| text(s, "/state/waiting/reason"))
        .find(|why| !usual.contains(&why.as_str()));
    // Between two starts a program that failed is not waiting yet: it has just ended.
    let fell = containers
        .iter()
        .filter(|s| number(s, "/state/terminated/exitCode").is_some_and(|code| code != 0))
        .map(|s| text(s, "/state/terminated/reason"))
        .next();
    let stuck = stuck.or(fell);
    let killed = containers
        .iter()
        .map(|s| text(s, "/lastState/terminated/reason"))
        .any(|why| why == "OOMKilled");
    let nowhere = list(it, "/status/conditions")
        .iter()
        .find(|s| text(s, "/type") == "PodScheduled" && text(s, "/status") == "False")
        .map(|s| text(s, "/reason"));
    let ready = !containers.is_empty()
        && containers
            .iter()
            .all(|s| s.get("ready").and_then(Value::as_bool) == Some(true));
    let (state, why) = if it.pointer("/metadata/deletionTimestamp").is_some() {
        (Health::Waiting, "Terminating".to_owned())
    } else {
        match (text(it, "/status/phase").as_str(), stuck, nowhere) {
            ("Succeeded", ..) => (Health::Done, "Completed".into()),
            ("Failed", ..) => {
                let why = text(it, "/status/reason");
                let ended = containers.iter();
                let why = ended
                    .map(|s| text(s, "/state/terminated/reason"))
                    .chain([why])
                    .find(|w| !w.is_empty() && w != "Completed");
                (Health::Bad, why.unwrap_or_else(|| "Error".into()))
            }
            (_, Some(_), _) if killed => (Health::Bad, "OOMKilled".into()),
            (_, Some(why), _) => (Health::Bad, why),
            (_, _, Some(why)) => (Health::Bad, why),
            ("Running", ..) if ready => (Health::Good, String::new()),
            ("Running", ..) => (Health::Waiting, "NotReady".into()),
            _ => (Health::Waiting, "ContainerCreating".into()),
        }
    };
    // Helpers that keep running beside the others stand among the first containers.
    let ports = list(it, "/spec/containers")
        .iter()
        .chain(list(it, "/spec/initContainers"))
        .flat_map(|c| list(c, "/ports"))
        .filter_map(|p| Some((text(p, "/name"), number(p, "/containerPort")?)))
        .collect();
    Pod {
        name: text(it, "/metadata/name"),
        state,
        why,
        restarts: containers
            .iter()
            .filter_map(|s| number(s, "/restartCount"))
            .sum(),
        node: text(it, "/spec/nodeName"),
        labels: labels(it.pointer("/metadata/labels")),
        ports,
    }
}

/// `app=web,tier=front`, without what is the same on the other side.
fn differing(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> String {
    let own = a.iter().filter(|(k, v)| b.get(*k) != Some(*v));
    let own: Vec<_> = own.map(|(k, v)| format!("{k}={v}")).collect();
    own.join(",")
}

impl Service {
    fn of(it: &Value, groups: &[Group]) -> Self {
        let wants = labels(it.pointer("/spec/selector"));
        let ports = list(it, "/spec/ports");
        let names: Vec<_> = ports.iter().map(|p| text(p, "/port")).collect();
        let mut service = Self {
            name: text(it, "/metadata/name"),
            ports: names.join(", "),
            leads: Vec::new(),
            fault: None,
        };
        // Without a selector somebody else says where it leads.
        if wants.is_empty() {
            return service;
        }
        let fits = |p: &Pod| wants.iter().all(|(k, v)| p.labels.get(k) == Some(v));
        service.leads = (0..groups.len())
            .filter(|i| groups[*i].pods.iter().any(fits))
            .collect();
        let found: Vec<_> = groups
            .iter()
            .flat_map(|g| &g.pods)
            .filter(|p| fits(p))
            .collect();
        if found.is_empty() {
            // The pods that come closest: with the same name for a label, or the same value.
            let near = |p: &Pod| {
                let same = wants.iter().filter(|(k, v)| p.labels.get(*k) == Some(*v));
                let keys = wants.keys().filter(|k| p.labels.contains_key(*k));
                2 * same.count() + keys.count()
            };
            let closest = groups
                .iter()
                .flat_map(|g| &g.pods)
                .max_by_key(|p| near(p))
                .filter(|p| near(p) > 0);
            let has = closest.map(|p| {
                let asked = p.labels.iter().filter(|(k, _)| wants.contains_key(*k));
                let asked = asked.map(|(k, v)| (k.clone(), v.clone())).collect();
                differing(&asked, &wants)
            });
            let wants = closest.map_or_else(
                || differing(&wants, &BTreeMap::new()),
                |p| differing(&wants, &p.labels),
            );
            let has = has.filter(|h| !h.is_empty());
            service.fault = Some(Fault::Label { wants, has });
            return service;
        }
        for port in ports {
            let target = match text(port, "/targetPort") {
                same if same.is_empty() => text(port, "/port"),
                other => other,
            };
            let own = |p: &&&Pod| {
                let named = p.ports.iter().any(|(n, _)| *n == target);
                named || p.ports.iter().any(|(_, n)| n.to_string() == target)
            };
            // A container need not say on which ports it listens. A name must be there.
            let named = target.parse::<u64>().is_err();
            let says = found.iter().any(|p| !p.ports.is_empty());
            if (named || says) && !found.iter().any(|p| own(&p)) {
                let mut has: Vec<_> = found
                    .iter()
                    .flat_map(|p| &p.ports)
                    .map(|(name, number)| {
                        if named && !name.is_empty() {
                            name.clone()
                        } else {
                            number.to_string()
                        }
                    })
                    .collect();
                has.sort();
                has.dedup();
                service.fault = Some(Fault::Port {
                    wants: target,
                    has: has.join(", "),
                });
                return service;
            }
        }
        if !found.iter().any(|p| p.state == Health::Good) {
            service.fault = Some(Fault::NotReady);
        }
        service
    }
}

/// Where a door leads: `services` are those of the same namespace.
fn way(service: String, port: &str, services: &[&Value]) -> Way {
    let there = services
        .iter()
        .find(|s| text(s, "/metadata/name") == service);
    let fault = match there {
        None => Some(Fault::NoService {
            name: service.clone(),
        }),
        Some(s) => {
            let known = list(s, "/spec/ports")
                .iter()
                .any(|p| text(p, "/port") == port || text(p, "/name") == port);
            (!known && !port.is_empty()).then(|| Fault::NoPort {
                name: service.clone(),
                wants: port.to_owned(),
            })
        }
    };
    Way { service, fault }
}

fn doors(items: &[&Value], services: &[&Value]) -> Vec<Door> {
    let mut all = Vec::new();
    for it in items {
        let mut ways: Vec<Way> = Vec::new();
        let mut add = |service: String, port: &str| {
            if service.is_empty() {
                return;
            }
            let new = way(service, port, services);
            // Two paths may lead to one Service. What is wrong with either of them counts.
            match ways.iter_mut().find(|w| w.service == new.service) {
                Some(known) => known.fault = known.fault.take().or(new.fault),
                None => ways.push(new),
            }
        };
        let (kind, host) = if text(it, "/kind") == "Ingress" {
            let rules = list(it, "/spec/rules");
            let paths = rules.iter().flat_map(|r| list(r, "/http/paths"));
            let backs = paths.filter_map(|p| p.get("backend"));
            for back in backs.chain(it.pointer("/spec/defaultBackend")) {
                let port = text(back, "/service/port/number") + &text(back, "/service/port/name");
                add(text(back, "/service/name"), &port);
            }
            let host = rules.first().map(|r| text(r, "/host")).unwrap_or_default();
            ("Ingress", host)
        } else {
            for back in list(it, "/spec/rules")
                .iter()
                .flat_map(|r| list(r, "/backendRefs"))
            {
                // One that leads into another namespace is not followed.
                let far = text(back, "/namespace");
                if far.is_empty() || far == text(it, "/metadata/namespace") {
                    add(text(back, "/name"), &text(back, "/port"));
                }
            }
            ("HTTPRoute", text(it, "/spec/hostnames/0"))
        };
        all.push(Door {
            kind,
            name: text(it, "/metadata/name"),
            host,
            ways,
        });
    }
    all
}

/// Who a thing belongs to, as `Kind/name`.
fn owner(it: &Value) -> Option<String> {
    let own = list(it, "/metadata/ownerReferences").first()?;
    Some(format!("{}/{}", text(own, "/kind"), text(own, "/name")))
}

fn place(name: String, items: &[&Value]) -> Place {
    let kind = |k: &str| -> Vec<&Value> {
        let all = items.iter().filter(|i| text(i, "/kind") == k);
        all.copied().collect()
    };
    let key = |it: &Value| format!("{}/{}", text(it, "/kind"), text(it, "/metadata/name"));
    // A ReplicaSet belongs to a Deployment, and a Job may belong to a CronJob.
    let mut above = BTreeMap::new();
    for it in kind("ReplicaSet").into_iter().chain(kind("Job")) {
        if let Some(own) = owner(it) {
            above.insert(key(it), own);
        }
    }
    let mut groups: Vec<(String, Group)> = Vec::new();
    for it in items {
        let (what, mine) = (text(it, "/kind"), key(it));
        let want = match what.as_str() {
            "Deployment" | "StatefulSet" => count(it, "/spec/replicas", 1),
            "DaemonSet" => count(it, "/status/desiredNumberScheduled", 0),
            "ReplicaSet" if !above.contains_key(&mine) => count(it, "/spec/replicas", 1),
            "Job" if !above.contains_key(&mine) => count(it, "/spec/completions", 1),
            "CronJob" => 0,
            _ => continue,
        };
        let group = Group {
            kind: what,
            name: text(it, "/metadata/name"),
            want,
            pods: Vec::new(),
            guarded: false,
        };
        groups.push((mine, group));
    }
    for it in kind("Pod") {
        let pod = pod(it);
        let mut own = owner(it);
        while let Some(higher) = own.as_ref().and_then(|o| above.get(o)) {
            own = Some(higher.clone());
        }
        let there = own.and_then(|own| groups.iter_mut().find(|(key, _)| *key == own));
        if let Some((_, group)) = there {
            group.pods.push(pod);
        } else {
            let group = Group {
                kind: "Pod".into(),
                name: pod.name.clone(),
                want: 1,
                pods: vec![pod],
                guarded: false,
            };
            groups.push((String::new(), group));
        }
    }
    let mut groups: Vec<_> = groups.into_iter().map(|(_, g)| g).collect();
    for policy in kind("NetworkPolicy") {
        let whom = policy.pointer("/spec/podSelector").unwrap_or(&Value::Null);
        for group in &mut groups {
            group.guarded |= group.pods.iter().any(|p| selects(whom, &p.labels));
        }
    }
    for group in &mut groups {
        group.pods.sort_by(|a, b| a.name.cmp(&b.name));
    }
    let raw: Vec<_> = kind("Service")
        .into_iter()
        .filter(|s| name != "default" || text(s, "/metadata/name") != "kubernetes")
        .collect();
    let services: Vec<_> = raw.iter().map(|s| Service::of(s, &groups)).collect();
    let routes = [kind("Ingress"), kind("HTTPRoute")].concat();
    let doors = doors(&routes, &raw);
    // Beside each other what belongs together, so that lines seldom cross.
    // One that no selector finds stands across from the Service that means it, by its name.
    let turn = |i: usize| {
        let found = services.iter().position(|s| s.leads.contains(&i));
        let named = |s: &Service| s.leads.is_empty() && s.name == groups[i].name;
        found.or_else(|| services.iter().position(named))
    };
    let mut order: Vec<_> = (0..groups.len()).collect();
    order.sort_by_key(|i| turn(*i).unwrap_or(usize::MAX));
    let services = services.iter().cloned().map(|mut s| {
        for lead in &mut s.leads {
            *lead = order.iter().position(|i| i == lead).unwrap_or(0);
        }
        s
    });
    Place {
        doors,
        services: services.collect(),
        groups: order.iter().map(|i| groups[*i].clone()).collect(),
        name,
    }
}

impl Sight {
    /// Reads what `kubectl get … -o json` says.
    ///
    /// # Errors
    /// It is no JSON.
    pub fn read(json: &str) -> std::result::Result<Self, serde_json::Error> {
        let all: Value = serde_json::from_str(json)?;
        let mut by: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for it in list(&all, "/items") {
            by.entry(text(it, "/metadata/namespace"))
                .or_default()
                .push(it);
        }
        let places = by.into_iter().map(|(name, items)| place(name, &items));
        let empty = |p: &Place| p.doors.is_empty() && p.services.is_empty() && p.groups.is_empty();
        Ok(Self {
            places: places.filter(|p| !empty(p)).collect(),
        })
    }
}

impl<H: Host> Lab<H> {
    /// Looks at the cluster and changes nothing.
    ///
    /// # Errors
    /// The machine or Kubernetes does not answer.
    pub fn look(&self) -> Result<Sight> {
        // A lab without the Gateway API has no routes, and kubectl would show nothing at all.
        let ask = |kinds: &str| {
            format!(
                "kubectl get {kinds} -A --field-selector='{WHERE}' --request-timeout=4s -o json"
            )
        };
        let script = format!(
            "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\n{} 2>/dev/null || {}",
            ask(&format!("{KINDS},{ROUTES}")),
            ask(KINDS)
        );
        let out = self.exec(&script, Duration::from_secs(12))?;
        if out.code != 0 {
            return Err(Error::Failed(out.last_words()));
        }
        Sight::read(&out.stdout).map_err(|e| Error::Failed(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn a_pod(name: &str, labels: &Value, ready: bool) -> Value {
        json!({"kind": "Pod",
            "metadata": {"name": name, "namespace": "bazaar", "labels": labels,
                "ownerReferences": [{"kind": "ReplicaSet", "name": "counter-1"}]},
            "spec": {"nodeName": "controlplane",
                "containers": [{"ports": [{"name": "http", "containerPort": 8080}]}]},
            "status": {"phase": "Running", "containerStatuses": [{"ready": ready, "restartCount": 2}]}})
    }

    fn shop(selector: &Value, target: &Value, ready: bool) -> Place {
        let own = json!({"app": "counter", "tier": "web"});
        let all = json!({"items": [
            {"kind": "Deployment", "metadata": {"name": "counter", "namespace": "bazaar"}, "spec": {"replicas": 2}},
            {"kind": "ReplicaSet", "metadata": {"name": "counter-1", "namespace": "bazaar",
                "ownerReferences": [{"kind": "Deployment", "name": "counter"}]}},
            a_pod("counter-1-b", &own, ready), a_pod("counter-1-a", &own, ready),
            {"kind": "Service", "metadata": {"name": "counter", "namespace": "bazaar"},
                "spec": {"selector": selector, "ports": [{"port": 80, "targetPort": target}]}},
            {"kind": "Ingress", "metadata": {"name": "gate", "namespace": "bazaar"},
                "spec": {"rules": [{"host": "shop.local", "http": {"paths": [
                    {"backend": {"service": {"name": "counter", "port": {"number": 80}}}},
                    {"backend": {"service": {"name": "cart", "port": {"number": 80}}}}]}}]}},
            {"kind": "NetworkPolicy", "metadata": {"name": "p", "namespace": "bazaar"},
                "spec": {"podSelector": {"matchExpressions": [{"key": "app", "operator": "In", "values": ["counter"]}]}}},
            {"kind": "Service", "metadata": {"name": "kubernetes", "namespace": "default"}, "spec": {}}
        ]});
        let sight = Sight::read(&all.to_string()).unwrap();
        assert_eq!(
            sight.places.len(),
            1,
            "the Service of the cluster is no sight"
        );
        sight.places[0].clone()
    }

    #[test]
    fn pods_stand_with_their_deployment_and_doors_know_where_they_lead() {
        let all = shop(&json!({"app": "counter"}), &json!("http"), true);
        let group = &all.groups[0];
        assert_eq!(
            (group.kind.as_str(), group.ready(), group.want),
            ("Deployment", 2, 2)
        );
        assert_eq!(group.pods[0].name, "counter-1-a");
        assert_eq!(group.pods[0].restarts, 2);
        assert!(group.guarded);
        assert_eq!(all.services[0].leads, [0]);
        assert_eq!(all.services[0].fault, None);
        let ways = &all.doors[0].ways;
        assert_eq!(ways[0].fault, None);
        let name = "cart".to_owned();
        assert_eq!(ways[1].fault, Some(Fault::NoService { name }));
    }

    #[test]
    fn it_says_where_the_way_ends() {
        let wrong = json!({"app": "counter", "tier": "frontend"});
        let service = &shop(&wrong, &json!(80), true).services[0];
        let (wants, has) = ("tier=frontend".to_owned(), Some("tier=web".to_owned()));
        assert_eq!(service.fault, Some(Fault::Label { wants, has }));
        assert!(service.leads.is_empty());

        let right = json!({"app": "counter"});
        let service = &shop(&right, &json!(80), true).services[0];
        let (wants, has) = ("80".to_owned(), "8080".to_owned());
        assert_eq!(service.fault, Some(Fault::Port { wants, has }));

        let service = &shop(&right, &json!(8080), false).services[0];
        assert_eq!(service.fault, Some(Fault::NotReady));

        let service = &shop(&json!({"run": "x"}), &json!(80), true).services[0];
        let wants = "run=x".to_owned();
        assert_eq!(service.fault, Some(Fault::Label { wants, has: None }));
    }

    #[test]
    fn a_second_path_to_the_same_service_is_looked_at_too() {
        let path =
            |port: u64| json!({"backend": {"service": {"name": "cart", "port": {"number": port}}}});
        let all = json!({"items": [
            {"kind": "Service", "metadata": {"name": "cart", "namespace": "shop"},
                "spec": {"ports": [{"port": 80}]}},
            {"kind": "Ingress", "metadata": {"name": "gate", "namespace": "shop"},
                "spec": {"rules": [{"http": {"paths": [path(80), path(81)]}}]}}
        ]});
        let ways = &Sight::read(&all.to_string()).unwrap().places[0].doors[0].ways;
        assert_eq!(ways.len(), 1);
        let (name, wants) = ("cart".to_owned(), "81".to_owned());
        assert_eq!(ways[0].fault, Some(Fault::NoPort { name, wants }));
    }

    #[test]
    fn a_program_between_two_falls_is_not_merely_waiting() {
        let of = |code: u64, reason: &str| {
            let ended = json!({"terminated": {"exitCode": code, "reason": reason}});
            let status = json!({"phase": "Running", "containerStatuses": [{"ready": false, "state": ended}]});
            let pod = pod(&json!({"metadata": {"name": "p"}, "status": status}));
            (pod.state, pod.why)
        };
        assert_eq!(of(1, "Error"), (Health::Bad, "Error".into()));
        assert_eq!(of(0, "Completed").0, Health::Waiting);
    }

    #[test]
    fn a_pod_says_how_it_is() {
        let of = |status: Value| {
            let pod = pod(&json!({"metadata": {"name": "p"}, "status": status}));
            (pod.state, pod.why)
        };
        let waits = |why: &str| json!({"phase": "Pending", "containerStatuses": [{"state": {"waiting": {"reason": why}}}]});
        assert_eq!(of(waits("ContainerCreating")).0, Health::Waiting);
        assert_eq!(
            of(waits("ImagePullBackOff")),
            (Health::Bad, "ImagePullBackOff".into())
        );
        assert_eq!(of(json!({"phase": "Succeeded"})).0, Health::Done);
        let nowhere = json!({"phase": "Pending", "conditions":
            [{"type": "PodScheduled", "status": "False", "reason": "Unschedulable"}]});
        assert_eq!(of(nowhere), (Health::Bad, "Unschedulable".into()));
        let killed = json!({"phase": "Running", "containerStatuses": [{
            "state": {"waiting": {"reason": "CrashLoopBackOff"}},
            "lastState": {"terminated": {"reason": "OOMKilled"}}}]});
        assert_eq!(of(killed), (Health::Bad, "OOMKilled".into()));
    }
}
