//! What a learner has changed: the objects of the cluster before the work and after it, held
//! against each other. What Kubernetes writes down by itself is left out.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Map, Value};

use crate::{Error, Host, Lab, Result};

const THEIRS: &str = "metadata.namespace!=kube-system,metadata.namespace!=kube-public,\
                      metadata.namespace!=kube-node-lease";
const KINDS: &str = "pods,services,configmaps,secrets,serviceaccounts,persistentvolumeclaims,\
                     resourcequotas,limitranges,deployments.apps,statefulsets.apps,\
                     daemonsets.apps,jobs.batch,cronjobs.batch,ingresses.networking.k8s.io,\
                     networkpolicies.networking.k8s.io,horizontalpodautoscalers.autoscaling,\
                     poddisruptionbudgets.policy,roles.rbac.authorization.k8s.io,\
                     rolebindings.rbac.authorization.k8s.io";
const WIDE: &str = "nodes,namespaces,persistentvolumes,storageclasses.storage.k8s.io,\
                    priorityclasses.scheduling.k8s.io,clusterroles.rbac.authorization.k8s.io,\
                    clusterrolebindings.rbac.authorization.k8s.io";
const SYSTEM: &str = "configmaps,deployments.apps,daemonsets.apps";

/// More would hide what matters.
const LINES: usize = 12;
const LONG: usize = 160;

/// The objects of the cluster at one moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shot(BTreeMap<Name, Value>);

/// Which object it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name {
    /// Empty where it belongs to the whole cluster.
    pub namespace: String,
    /// `Deployment`.
    pub kind: String,
    /// `web`.
    pub name: String,
}

/// What became of an object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// It is new.
    Made,
    /// It is gone.
    Gone,
    /// These fields are different: where, what it was, what it is. Empty: there was nothing.
    Changed(Vec<[String; 3]>),
}

/// One object that is not as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Which one.
    pub object: Name,
    /// What became of it.
    pub what: What,
}

fn word<'a>(it: &'a Value, path: &str) -> &'a str {
    it.pointer(path).and_then(Value::as_str).unwrap_or("")
}

/// Whether Kubernetes made this one by itself.
fn by_itself(it: &Value, kind: &str, name: &str) -> bool {
    let owned = it.pointer("/metadata/ownerReferences").is_some();
    owned
        || name.starts_with("system:")
        || matches!(
            (kind, name),
            ("ConfigMap", "kube-root-ca.crt")
                | ("ServiceAccount", "default")
                | ("Service", "kubernetes")
        )
}

/// Takes away what changes without anybody having done something.
fn cleaned(mut it: Value) -> Value {
    let kind = word(&it, "/kind").to_owned();
    let Some(all) = it.as_object_mut() else {
        return it;
    };
    for key in ["status", "kind", "apiVersion"] {
        all.remove(key);
    }
    if let Some(meta) = all.get_mut("metadata").and_then(Value::as_object_mut) {
        if let Some(notes) = meta.get_mut("annotations").and_then(Value::as_object_mut) {
            notes.retain(|key, _| {
                let ours = !key.contains("kubernetes.io/") && !key.contains("k3s.");
                ours || key.contains("ingressclass") || key.contains("storageclass")
            });
        }
        meta.retain(|key, value| {
            let kept = matches!(key.as_str(), "labels" | "annotations" | "finalizers");
            let empty = value.as_object().is_some_and(Map::is_empty);
            kept && !empty && !(kind != "Node" && key == "finalizers")
        });
    }
    if let Some(spec) = all.get_mut("spec").and_then(Value::as_object_mut) {
        match kind.as_str() {
            // The rest of a node and of a pod is written by the cluster.
            "Node" => spec.retain(|key, _| matches!(key.as_str(), "taints" | "unschedulable")),
            "Pod" => spec.retain(|key, _| !matches!(key.as_str(), "nodeName" | "tolerations")),
            "PersistentVolume" => {
                spec.remove("claimRef");
            }
            _ => {}
        }
    }
    if kind == "Secret" {
        // Only that it is another one, never what it says.
        for part in ["data", "stringData"] {
            for value in all
                .get_mut(part)
                .and_then(Value::as_object_mut)
                .into_iter()
                .flat_map(|m| m.values_mut())
            {
                *value = Value::String(veiled(value.as_str().unwrap_or("")));
            }
        }
    }
    it
}

/// A short sign that differs when the value does.
fn veiled(value: &str) -> String {
    use sha2::{Digest, Sha256};
    let sum = Sha256::digest(value.as_bytes());
    let sign: String = sum.iter().take(3).map(|b| format!("{b:02x}")).collect();
    format!("*** {sign}")
}

fn told(value: &Value) -> String {
    let all = match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if all.chars().count() <= LONG {
        return all;
    }
    all.chars().take(LONG).chain(['…']).collect()
}

/// The names of the things in a list, if all of them have one.
fn names(list: &[Value]) -> Option<BTreeMap<&str, &Value>> {
    let named: Option<BTreeMap<_, _>> = list
        .iter()
        .map(|v| Some((v.get("name")?.as_str()?, v)))
        .collect();
    named.filter(|n| n.len() == list.len())
}

fn compare(path: &str, was: Option<&Value>, is: Option<&Value>, out: &mut Vec<[String; 3]>) {
    if was == is {
        return;
    }
    let below = |key: &str| {
        // A name with a dot in it would look like a path.
        match (path, key.contains('.')) {
            ("", _) => key.to_owned(),
            (_, true) => format!("{path}[{key}]"),
            _ => format!("{path}.{key}"),
        }
    };
    match (was, is) {
        (Some(Value::Object(a)), Some(Value::Object(b))) => {
            let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                compare(&below(key), a.get(key), b.get(key), out);
            }
        }
        (Some(Value::Array(a)), Some(Value::Array(b))) => {
            if let (Some(a), Some(b)) = (names(a), names(b)) {
                let mut keys: Vec<&&str> = a.keys().chain(b.keys()).collect();
                keys.sort();
                keys.dedup();
                for key in keys {
                    let path = format!("{path}[{key}]");
                    compare(&path, a.get(*key).copied(), b.get(*key).copied(), out);
                }
            } else if a.len() == b.len() {
                for (i, (a, b)) in a.iter().zip(b).enumerate() {
                    compare(&format!("{path}[{i}]"), Some(a), Some(b), out);
                }
            } else {
                let say = |v: Option<&Value>| v.map(told).unwrap_or_default();
                out.push([path.into(), say(was), say(is)]);
            }
        }
        _ => {
            let say = |v: Option<&Value>| v.map(told).unwrap_or_default();
            out.push([path.into(), say(was), say(is)]);
        }
    }
}

impl Shot {
    /// Reads what `kubectl get … -o json` says, one answer after another.
    ///
    /// # Errors
    /// It is no JSON.
    pub fn read(json: &str) -> std::result::Result<Self, serde_json::Error> {
        let mut all = BTreeMap::new();
        for answer in serde_json::Deserializer::from_str(json).into_iter::<Value>() {
            let mut answer = answer?;
            let items = answer.get_mut("items").and_then(Value::as_array_mut);
            for it in items.map(std::mem::take).unwrap_or_default() {
                let name = Name {
                    namespace: word(&it, "/metadata/namespace").into(),
                    kind: word(&it, "/kind").into(),
                    name: word(&it, "/metadata/name").into(),
                };
                if !by_itself(&it, &name.kind, &name.name) {
                    all.insert(name, cleaned(it));
                }
            }
        }
        Ok(Self(all))
    }

    /// What is different in a later one.
    #[must_use]
    pub fn until(&self, later: &Self) -> Vec<Change> {
        let mut out = Vec::new();
        for (name, was) in &self.0 {
            let what = match later.0.get(name) {
                None => What::Gone,
                Some(is) if is == was => continue,
                Some(is) => {
                    let mut lines = Vec::new();
                    compare("", Some(was), Some(is), &mut lines);
                    lines.truncate(LINES);
                    What::Changed(lines)
                }
            };
            out.push(Change {
                object: name.clone(),
                what,
            });
        }
        let new = later.0.keys().filter(|name| !self.0.contains_key(name));
        out.extend(new.map(|name| Change {
            object: name.clone(),
            what: What::Made,
        }));
        out.sort_by(|a, b| a.object.cmp(&b.object));
        out
    }
}

impl<H: Host> Lab<H> {
    /// Writes down what there is, to hold it against a later moment. Changes nothing.
    ///
    /// # Errors
    /// The machine or Kubernetes does not answer.
    pub fn shot(&self) -> Result<Shot> {
        let script = format!(
            "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\nset -e\n\
             ask() {{ kubectl get \"$@\" --request-timeout=8s -o json; }}\n\
             ask {KINDS} -A --field-selector='{THEIRS}'\nask {WIDE}\nask {SYSTEM} -n kube-system\n"
        );
        let out = self.exec(&script, Duration::from_secs(30))?;
        if out.code != 0 {
            return Err(Error::Failed(out.last_words()));
        }
        Shot::read(&out.stdout).map_err(|e| Error::Failed(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn shot(items: &Value) -> Shot {
        Shot::read(&json!({ "items": items }).to_string()).unwrap()
    }

    fn shop(image: &str, generation: u32) -> Value {
        json!({"kind": "Deployment", "apiVersion": "apps/v1",
            "metadata": {"name": "till", "namespace": "shop", "generation": generation,
                "resourceVersion": generation.to_string(),
                "annotations": {"deployment.kubernetes.io/revision": generation.to_string()}},
            "spec": {"replicas": 2, "template": {"spec": {"containers": [
                {"name": "log", "image": "busybox"}, {"name": "till", "image": image}]}}},
            "status": {"readyReplicas": generation}})
    }

    #[test]
    fn only_what_somebody_did_is_told() {
        let before = shot(&json!([shop("busybox:1.73", 1)]));
        assert_eq!(before.until(&shot(&json!([shop("busybox:1.73", 7)]))), []);
        let after = before.until(&shot(&json!([shop("busybox:1.37", 2)])));
        let path = "spec.template.spec.containers[till].image";
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].object.name, "till");
        let line = [path, "busybox:1.73", "busybox:1.37"].map(String::from);
        assert_eq!(after[0].what, What::Changed(vec![line]));
    }

    #[test]
    fn what_came_and_what_went_is_told() {
        let made = json!({"kind": "Role", "metadata": {"name": "reader", "namespace": "shop"}});
        let pod = json!({"kind": "Pod", "metadata": {"name": "till-1", "namespace": "shop",
            "ownerReferences": [{"kind": "ReplicaSet"}]}});
        let (one, two) = (shot(&json!([shop("a", 1), pod])), shot(&json!([made])));
        let what: Vec<_> = one
            .until(&two)
            .into_iter()
            .map(|c| (c.object.kind, c.what))
            .collect();
        let wanted = [("Deployment", What::Gone), ("Role", What::Made)];
        assert_eq!(what, wanted.map(|(k, w)| (k.to_owned(), w)));
    }

    #[test]
    fn a_secret_is_never_shown() {
        let secret = |value: &str| {
            shot(
                &json!([{"kind": "Secret", "metadata": {"name": "s", "namespace": "shop"},
                "data": {"code": value}}]),
            )
        };
        let changes = secret("MTIzNA==").until(&secret("ODA3MQ=="));
        let said = format!("{changes:?}");
        assert!(said.contains("data.code") && said.contains("***"), "{said}");
        assert!(
            !said.contains("MTIzNA") && !said.contains("ODA3MQ"),
            "{said}"
        );
    }

    #[test]
    fn several_answers_are_read_one_after_another() {
        let one = json!({"items": [shop("a", 1)]}).to_string();
        let node = json!({"items": [{"kind": "Node", "metadata": {"name": "n"},
            "spec": {"podCIDR": "10.42.0.0/24", "unschedulable": true}}]});
        let both = Shot::read(&format!("{one}\n{node}\n")).unwrap();
        assert_eq!(both.0.len(), 2);
        assert!(!format!("{both:?}").contains("10.42"));
    }
}
