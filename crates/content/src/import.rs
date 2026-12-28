//! Takes over the tasks of kube-forge and KubeKosh, both under the Apache License 2.0.
//!
//! What comes out is marked as imported: it can be practised, it says whose work it is, and it is
//! not drawn for an exam until it has been rewritten.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::{
    Check, Choice, Curriculum, Doc, Error, Level, Matcher, Param, Result, Rule, Source, Status,
    Task,
};

const CHANGES: &str = "Turned into the format of Kubatlas and sorted by the official curriculum.";

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| Error::io(path, e))
}

fn json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_str(&read(path)?).map_err(|e| Error::format(path, e))
}

/// Words of a title or id, and the line of the curriculum they belong to. The first that fits.
const TOPICS: &[(&str, &[(&str, &str)])] = &[
    (
        "cka",
        &[
            (
                "gateway",
                "services-networking/use-the-gateway-api-to-manage-ingress-traffic",
            ),
            (
                "traefik ingress haproxy",
                "services-networking/know-how-to-use-ingress-controllers-and-ingress-resources",
            ),
            (
                "networkpolicy network-policy deny",
                "services-networking/define-and-enforce-network-policies",
            ),
            ("dns", "services-networking/understand-and-use-coredns"),
            (
                "selector-mismatch targetport-mapping named-targetport endpoint",
                "troubleshooting/troubleshoot-services-and-networking",
            ),
            (
                "service-account serviceaccount rbac role secrets-service automount auth-cani",
                "cluster-architecture-installation-configuration/manage-role-based-access-control",
            ),
            (
                "etcd control-plane static-pods node-condition nodes-summary",
                "troubleshooting/troubleshoot-cluster-components",
            ),
            (
                "restart-summary logging extract-logs log-",
                "troubleshooting/manage-and-evaluate-container-output-streams",
            ),
            (
                "persistentvolumeclaim pvc persistentvolume pv-",
                "storage/manage-persistent-volumes-and-persistent-volume-claims",
            ),
            (
                "storageclass",
                "storage/implement-storage-classes-and-dynamic-volume-provisioning",
            ),
            (
                "emptydir hostpath projected",
                "storage/configure-volume-types-access-modes-and-reclaim-policies",
            ),
            (
                "customresource custom-resource",
                "cluster-architecture-installation-configuration/understand-crds-install-and-configure-operators",
            ),
            (
                "cluster-upgrade node-drain cordon api-version kubectl",
                "cluster-architecture-installation-configuration/manage-the-lifecycle-of-kubernetes-clusters",
            ),
            (
                "horizontalpod",
                "workloads-scheduling/configure-workload-autoscaling",
            ),
            (
                "configmap secret env-var env-vars",
                "workloads-scheduling/use-configmaps-and-secrets-to-configure-applications",
            ),
            (
                "quota priority toleration limit nodeselector affinity topology spread pending node- scheduling",
                "workloads-scheduling/configure-pod-admission-and-scheduling",
            ),
            (
                "rolling rollout rollback scale strategy deploy-nginx edit-deployment pull-policy",
                "workloads-scheduling/understand-application-deployments-and-how-to-perform-rolling-update-and-rollbacks",
            ),
            (
                "fix restore raise broken crash debug",
                "troubleshooting/troubleshoot-clusters-and-nodes",
            ),
            (
                "service nodeport",
                "services-networking/use-clusterip-nodeport-loadbalancer-service-types-and-endpoints",
            ),
            (
                "",
                "workloads-scheduling/understand-the-primitives-used-to-create-robust-self-healing-application-deployments",
            ),
        ],
    ),
    (
        "ckad",
        &[
            (
                "networkpolicy",
                "services-and-networking/demonstrate-basic-understanding-of-networkpolicies",
            ),
            (
                "gateway ingress",
                "services-and-networking/use-ingress-rules-to-expose-applications",
            ),
            (
                "probe",
                "application-observability-and-maintenance/implement-probes-and-health-checks",
            ),
            (
                "log",
                "application-observability-and-maintenance/utilize-container-logs",
            ),
            (
                "crash debug exec-",
                "application-observability-and-maintenance/debugging-in-kubernetes",
            ),
            (
                "init sidecar multi-container",
                "application-design-and-build/understand-multi-container-pod-design-patterns",
            ),
            (
                "emptydir pvc volume",
                "application-design-and-build/utilize-persistent-and-ephemeral-volumes",
            ),
            (
                "job",
                "application-design-and-build/choose-and-use-the-right-workload-resource",
            ),
            (
                "token serviceaccount",
                "application-environment-configuration-and-security/understand-serviceaccounts",
            ),
            (
                "rbac",
                "application-environment-configuration-and-security/understand-authentication-authorization-and-admission-control",
            ),
            (
                "security-context securitycontext",
                "application-environment-configuration-and-security/understand-application-security",
            ),
            (
                "resource",
                "application-environment-configuration-and-security/define-resource-requirements",
            ),
            (
                "secret",
                "application-environment-configuration-and-security/create-consume-secrets",
            ),
            (
                "configmap env-",
                "application-environment-configuration-and-security/understand-configmaps",
            ),
            (
                "service",
                "services-and-networking/provide-and-troubleshoot-access-to-applications-via-services",
            ),
            (
                "rollout rolling rollback scale",
                "application-deployment/understand-deployments-and-how-to-perform-rolling-updates",
            ),
            (
                "",
                "application-design-and-build/choose-and-use-the-right-workload-resource",
            ),
        ],
    ),
    (
        "cks",
        &[
            (
                "falco mining runtime-security shell-detection",
                "monitoring-logging-and-runtime-security/perform-behavioral-analytics-to-detect-malicious-activities",
            ),
            (
                "istio",
                "minimize-microservice-vulnerabilities/implement-pod-to-pod-encryption",
            ),
            (
                "audit-policy",
                "monitoring-logging-and-runtime-security/use-kubernetes-audit-logs-to-monitor-access",
            ),
            (
                "tls gateway",
                "cluster-setup/properly-set-up-ingress-objects-with-tls",
            ),
            (
                "metadata",
                "cluster-setup/protect-node-metadata-and-endpoints",
            ),
            (
                "networkpolicy network-policy egress scrape dns-only",
                "cluster-setup/use-network-security-policies-to-restrict-cluster-level-access",
            ),
            (
                "kubelet api-server",
                "cluster-hardening/restrict-access-to-kubernetes-api",
            ),
            (
                "token serviceaccount ci-sa support-sa reader-sa",
                "cluster-hardening/exercise-caution-in-using-service-accounts-e-g-disable-defaults-minimize-permissions-on-newly-created-ones",
            ),
            (
                "rbac role cluster-admin clusterrole",
                "cluster-hardening/use-role-based-access-controls-to-minimize-exposure",
            ),
            (
                "psa pod-security psp",
                "minimize-microservice-vulnerabilities/use-appropriate-pod-security-standards",
            ),
            (
                "seccomp apparmor sysctl capabilit net-bind",
                "system-hardening/appropriately-use-kernel-hardening-tools-such-as-apparmor-seccomp",
            ),
            ("host-", "system-hardening/minimize-host-os-footprint"),
            (
                "read-only readonly immutable",
                "monitoring-logging-and-runtime-security/ensure-immutability-of-containers-at-runtime",
            ),
            (
                "trivy",
                "supply-chain-security/perform-static-analysis-of-user-workloads-and-container-images",
            ),
            (
                "footprint dockerfile",
                "supply-chain-security/minimize-base-image-footprint",
            ),
            (
                "image latest registry",
                "supply-chain-security/secure-your-supply-chain",
            ),
            (
                "secret password encryption",
                "minimize-microservice-vulnerabilities/manage-kubernetes-secrets",
            ),
            (
                "sandbox runtime-class quota",
                "minimize-microservice-vulnerabilities/understand-and-implement-isolation-techniques",
            ),
            (
                "inventory readiness",
                "monitoring-logging-and-runtime-security/detect-threats-within-physical-infrastructure-apps-networks-data-users-and-workloads",
            ),
            (
                "",
                "minimize-microservice-vulnerabilities/use-appropriate-pod-security-standards",
            ),
        ],
    ),
    (
        "kcna",
        &[
            (
                "observab prometheus telemetry sli budget logging finops",
                "cloud-native-architecture/observability",
            ),
            (
                "helm kustomize declarative canary blue",
                "cloud-native-application-delivery/application-delivery",
            ),
            (
                "mesh factor immutable-infra serverless autoscaling sidecar horizontal-vs",
                "cloud-native-architecture/cloud-native-ecosystem-and-principles",
            ),
            (
                "cni proxy dns service-type gateway-api-vs",
                "container-orchestration/networking",
            ),
            ("csi", "container-orchestration/storage"),
            ("oci cri-", "kubernetes-fundamentals/containerization"),
            ("scheduler taint", "kubernetes-fundamentals/scheduling"),
            ("", "kubernetes-fundamentals/kubernetes-core-concepts"),
        ],
    ),
    (
        "kcsa",
        &[
            (
                "4cs",
                "overview-of-cloud-native-security/the-4cs-of-cloud-native-security",
            ),
            (
                "sbom sign cve slsa supply",
                "platform-security/supply-chain-security",
            ),
            (
                "distroless",
                "overview-of-cloud-native-security/artifact-repository-and-image-security",
            ),
            ("mtls mutual", "platform-security/service-mesh"),
            (
                "admission-controller noderestriction gatekeeper kyverno",
                "platform-security/admission-control",
            ),
            (
                "pod-security",
                "kubernetes-security-fundamentals/pod-security-admissions",
            ),
            (
                "audit requestresponse",
                "kubernetes-security-fundamentals/audit-logging",
            ),
            ("secrets", "kubernetes-security-fundamentals/secrets"),
            (
                "authentication least-privilege rbac token short-lived",
                "kubernetes-security-fundamentals/authentication",
            ),
            ("etcd", "kubernetes-cluster-component-security/etcd"),
            (
                "anonymous",
                "kubernetes-cluster-component-security/api-server",
            ),
            ("kubelet", "kubernetes-cluster-component-security/kubelet"),
            (
                "cis nist",
                "compliance-and-security-frameworks/compliance-frameworks",
            ),
            (
                "stride",
                "compliance-and-security-frameworks/threat-modeling-frameworks",
            ),
            (
                "remediation",
                "compliance-and-security-frameworks/automation-and-tooling",
            ),
            (
                "lateral ssrf",
                "kubernetes-threat-model/attacker-on-the-network",
            ),
            (
                "breakout socket hostpath",
                "kubernetes-threat-model/privilege-escalation",
            ),
            (
                "syscall incident",
                "kubernetes-threat-model/malicious-code-execution-and-compromised-applications-in-containers",
            ),
            ("", "overview-of-cloud-native-security/isolation-techniques"),
        ],
    ),
];

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

fn topic(exam: &str, title: &str) -> String {
    let title = slug(title);
    let rules = TOPICS
        .iter()
        .find(|(e, _)| *e == exam)
        .map_or(&[][..], |t| t.1);
    let found = rules
        .iter()
        .find(|(words, _)| words.is_empty() || words.split(' ').any(|w| title.contains(w)));
    format!("{exam}/{}", found.map_or("", |f| f.1))
}

fn write(task: &Task, dir: &Path) -> Result<()> {
    let path = dir.join(format!("{}.toml", task.id));
    let text = toml::to_string_pretty(task).map_err(|e| Error::format(&path, e))?;
    std::fs::write(&path, text).map_err(|e| Error::io(&path, e))
}

/// Splits a solution into its shell part and the words around it.
fn split_solution(text: &str) -> (String, String) {
    let (mut shell, mut words) = (Vec::new(), Vec::new());
    let mut inside = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            inside = !inside;
        } else if inside {
            shell.push(line);
        } else {
            words.push(line);
        }
    }
    (
        shell.join("\n").trim().to_owned(),
        words.join("\n").trim().to_owned(),
    )
}

// ---- kube-forge ----------------------------------------------------------------------------

#[derive(Deserialize)]
struct ForgeBank {
    questions: Vec<ForgeQuestion>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ForgeQuestion {
    id: String,
    title: String,
    #[serde(default)]
    difficulty: String,
    #[serde(default)]
    target_seconds: u32,
    #[serde(default)]
    params: BTreeMap<String, ForgeParam>,
    #[serde(default)]
    docs: Vec<Doc>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    correct: Vec<usize>,
}

#[derive(Deserialize)]
struct ForgeParam {
    #[serde(default)]
    choices: Vec<String>,
    #[serde(default)]
    min: u32,
    #[serde(default)]
    max: u32,
    #[serde(default)]
    prefix: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[derive(Default)]
struct ForgeCheck {
    desc: String,
    points: u32,
    kind: String,
    namespace: String,
    resource: String,
    jsonpath: String,
    equals: String,
    contains: String,
    absent: bool,
    min_lines: u32,
    verb: String,
    #[serde(rename = "as")]
    who: String,
    expected_allowed: Option<bool>,
    path: String,
    script: String,
    why: String,
}

/// Their `{{.name}}` is our `{{name}}`.
fn braces(text: &str) -> String {
    text.replace("{{.", "{{")
}

fn some(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

fn forge_check(c: ForgeCheck) -> std::result::Result<Vec<Check>, String> {
    let expect = if c.absent {
        Matcher {
            not: some(c.equals.clone()),
            lacks: some(c.contains.clone()).into_iter().collect(),
            ..Matcher::default()
        }
    } else {
        Matcher {
            equals: some(c.equals.clone()),
            contains: some(c.contains.clone()).into_iter().collect(),
            ..Matcher::default()
        }
    };
    let field = |resource: String, path: &str, expect: Matcher| Rule::Field {
        resource,
        namespace: c.namespace.clone(),
        path: path.into(),
        expect,
    };
    // Some name the object with its kind, some without.
    let named = |kind: &str| {
        let name = c.resource.rsplit('/').next().unwrap_or_default();
        format!("{kind}/{name}")
    };
    let is = |value: &str| Matcher {
        equals: Some(value.into()),
        ..Matcher::default()
    };
    let rule = match c.kind.as_str() {
        "k8s_exists" => Rule::Exists {
            resource: c.resource.clone(),
            namespace: c.namespace.clone(),
            absent: c.absent,
        },
        "k8s_jsonpath" if expect.is_empty() => field(
            c.resource.clone(),
            &c.jsonpath,
            Matcher {
                equals: Some(String::new()),
                ..Matcher::default()
            },
        ),
        "k8s_jsonpath" => field(c.resource.clone(), &c.jsonpath, expect),
        "k8s_replicas_ready" => Rule::Ready {
            resource: c.resource.clone(),
            namespace: c.namespace.clone(),
            replicas: c.equals.clone(),
        },
        "k8s_rbac" => Rule::Access {
            who: c.who.clone(),
            verb: c.verb.clone(),
            resource: c.resource.clone(),
            namespace: c.namespace.clone(),
            allowed: c.expected_allowed.unwrap_or(true),
        },
        "k8s_gateway_route" => field(
            named("httproute"),
            "{.spec.rules[*].backendRefs[*].name}",
            Matcher {
                contains: vec![c.equals.clone()],
                ..Matcher::default()
            },
        ),
        "k8s_psa_enforced" => field(
            format!("namespace/{}", c.namespace),
            r"{.metadata.labels.pod-security\.kubernetes\.io/enforce}",
            is(&c.equals),
        ),
        "k8s_netpol_exists" => field(
            named("networkpolicy"),
            "{.spec.policyTypes}",
            Matcher {
                contains: vec![c.contains.clone()],
                ..Matcher::default()
            },
        ),
        "k8s_service_endpoints" => Rule::Script {
            run: format!(
                "kubectl get endpointslices -n '{}' -l 'kubernetes.io/service-name={}' \
                 -o jsonpath='{{.items[*].endpoints[?(@.conditions.ready==true)].addresses[0]}}' \
                 | wc -w",
                c.namespace,
                c.resource.rsplit('/').next().unwrap_or_default()
            ),
            expect: Matcher {
                not: Some("0".into()),
                ..Matcher::default()
            },
        },
        "k8s_container_security" => field(
            c.resource.clone(),
            "{.spec.securityContext}{.spec.containers[*].securityContext}\
             {.spec.template.spec.securityContext}{.spec.template.spec.containers[*].securityContext}",
            Matcher {
                contains: security_words(&c.contains),
                ..Matcher::default()
            },
        ),
        "file_contains" => Rule::File {
            path: c.path.clone(),
            expect,
        },
        "script" => Rule::Script {
            run: format!(
                "{{ {}; }} >/dev/null 2>&1 && echo ok || echo failed",
                c.script
            ),
            expect: is("ok"),
        },
        other => return Err(format!("unknown kind of check {other}")),
    };
    let mut out = vec![Check {
        name: c.desc.clone(),
        points: c.points,
        why: c.why.clone(),
        rule,
    }];
    if c.min_lines > 0 {
        // An emptied file must not pass for a corrected one.
        out.push(Check {
            name: format!("{} is complete", c.path),
            points: 1,
            why: String::new(),
            rule: Rule::Script {
                run: format!(
                    "[ \"$(wc -l < '{}')\" -ge {} ] && echo ok || echo too short",
                    c.path, c.min_lines
                ),
                expect: is("ok"),
            },
        });
    }
    Ok(out)
}

/// What the security context must contain for a word of kube-forge.
fn security_words(word: &str) -> Vec<String> {
    word.split(',')
        .map(|w| match w.trim() {
            "runAsNonRoot" | "readOnlyRootFilesystem" => format!("\"{}\":true", w.trim()),
            "allowPrivilegeEscalation" => "\"allowPrivilegeEscalation\":false".into(),
            other => other.to_owned(),
        })
        .collect()
}

/// Reads the banks of a checkout of kube-forge and writes them as tasks into `out`.
///
/// # Errors
/// A file is missing or is not what it should be.
pub fn kube_forge(checkout: &Path, out: &Path) -> Result<usize> {
    let mut count = 0;
    for (bank, exam) in [
        ("cka-lite", "cka"),
        ("ckad-lite", "ckad"),
        ("cks-lab", "cks"),
        ("kcna-original", "kcna"),
        ("kcsa-original", "kcsa"),
    ] {
        let dir = checkout.join("banks").join(bank);
        let list: ForgeBank = json(&dir.join("exam.json"))?;
        for q in list.questions {
            let (open, closed) = (
                dir.join("runtime").join(&q.id),
                dir.join("private").join(&q.id),
            );
            let (solution, explanation) =
                split_solution(&braces(&read(&closed.join("solution.md"))?));
            let mut checks = Vec::new();
            if q.options.is_empty() {
                let path = closed.join("checks.json");
                let list: Vec<ForgeCheck> = serde_json::from_str(&braces(&read(&path)?))
                    .map_err(|e| Error::format(&path, e))?;
                for c in list {
                    checks.extend(forge_check(c).map_err(|e| Error::format(&path, e))?);
                }
            }
            let optional = |path: &Path| path.exists().then(|| read(path)).transpose();
            let hints = optional(&closed.join("hints.md"))?.unwrap_or_default();
            let task = Task {
                id: format!("kf-{exam}-{}", slug(&q.title)),
                topics: vec![topic(exam, &q.title)],
                title: q.title,
                level: match q.difficulty.as_str() {
                    "quick" => Level::Easy,
                    "deep" => Level::Hard,
                    _ => Level::Medium,
                },
                minutes: q.target_seconds.div_ceil(60).max(1),
                status: Status::Imported,
                needs: Vec::new(),
                question: braces(read(&open.join("question.md"))?.trim()),
                setup: braces(&optional(&open.join("setup.sh"))?.unwrap_or_default()),
                cleanup: String::new(),
                solution: if q.options.is_empty() {
                    solution
                } else {
                    String::new()
                },
                explanation,
                hints: braces(&hints)
                    .lines()
                    .map(|l| l.trim_start_matches("- ").trim().to_owned())
                    .filter(|l| !l.is_empty())
                    .collect(),
                choices: q
                    .options
                    .into_iter()
                    .enumerate()
                    .map(|(i, text)| Choice {
                        text,
                        correct: q.correct.contains(&i),
                    })
                    .collect(),
                params: q
                    .params
                    .into_iter()
                    .map(|(name, p)| {
                        let param = if !p.choices.is_empty() {
                            Param::Choice { choice: p.choices }
                        } else if p.max > 0 {
                            Param::Range {
                                min: p.min,
                                max: p.max,
                            }
                        } else {
                            Param::Prefix { prefix: p.prefix }
                        };
                        (name, param)
                    })
                    .collect(),
                checks,
                docs: q.docs,
                source: Some(Source {
                    project: "kube-forge".into(),
                    url: "https://github.com/WhoisMonesh/kube-forge".into(),
                    id: format!("{bank}/{}", q.id),
                    license: "Apache-2.0".into(),
                    changes: CHANGES.into(),
                }),
                translation: BTreeMap::new(),
            };
            write(&task, out)?;
            count += 1;
        }
    }
    Ok(count)
}

// ---- KubeKosh ------------------------------------------------------------------------------

#[derive(Deserialize)]
struct KoshBundle {
    id: String,
    scenario_ids: Vec<String>,
}

#[derive(Deserialize)]
struct KoshScenario {
    id: String,
    title: String,
    difficulty: String,
    description: String,
    #[serde(default)]
    weight: u32,
    #[serde(default)]
    hints: Vec<KoshHint>,
    #[serde(default)]
    setup_commands: Vec<KoshCommand>,
    #[serde(default)]
    teardown_commands: Vec<KoshCommand>,
    #[serde(default)]
    options: Vec<KoshOption>,
    #[serde(default)]
    correct_option: String,
    #[serde(default)]
    explanation: String,
    #[serde(default)]
    validation: KoshValidation,
}

#[derive(Deserialize)]
struct KoshHint {
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    command: String,
}

#[derive(Deserialize)]
struct KoshCommand {
    command: String,
}

#[derive(Deserialize)]
struct KoshOption {
    id: String,
    text: String,
}

#[derive(Deserialize, Default)]
struct KoshValidation {
    #[serde(default)]
    commands: Vec<KoshCheck>,
}

#[derive(Deserialize)]
struct KoshCheck {
    description: String,
    command: String,
    #[serde(default)]
    expected_output: String,
    #[serde(default, rename = "match")]
    how: String,
}

/// `kubectl get KIND NAME [-n NS] -o jsonpath='…'` becomes a check of a field.
fn kosh_field(command: &str) -> Option<(String, String, String)> {
    let command = command.trim().trim_end_matches("2>/dev/null").trim();
    let rest = command.strip_prefix("kubectl get ")?;
    let (head, tail) = rest.split_once("-o jsonpath='")?;
    let (path, after) = tail.split_once('\'')?;
    let words: Vec<&str> = head
        .split_whitespace()
        .chain(after.split_whitespace())
        .collect();
    let (kind, name, namespace) = match words[..] {
        [kind, name] if !name.starts_with('-') => (kind, name, ""),
        [kind, name, "-n", ns] => (kind, name, ns),
        _ => return None,
    };
    Some((
        format!("{kind}/{name}"),
        namespace.to_owned(),
        path.to_owned(),
    ))
}

fn kosh_check(c: KoshCheck) -> Check {
    let mut run = c.command.clone();
    let mut expect = Matcher::default();
    match c.how.as_str() {
        "contains" => expect.contains.push(c.expected_output),
        "not_contains" => expect.lacks.push(c.expected_output),
        "not_exact" => expect.not = Some(c.expected_output),
        "regex" => {
            let quoted = c.expected_output.replace('\'', r"'\''");
            run = format!("{{ {run}; }} | grep -Eq '{quoted}' && echo ok || echo no match");
            expect.equals = Some("ok".into());
        }
        _ => expect.equals = Some(c.expected_output),
    }
    let rule = match kosh_field(&run) {
        Some((resource, namespace, path)) => Rule::Field {
            resource,
            namespace,
            path,
            expect,
        },
        None => Rule::Script { run, expect },
    };
    Check {
        name: c.description,
        points: 1,
        why: String::new(),
        rule,
    }
}

fn lines(commands: Vec<KoshCommand>) -> String {
    commands
        .into_iter()
        // One that fails does not stop the others: that is how KubeKosh runs them.
        .map(|c| format!("{{ {}\n}} || true", c.command))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Reads the scenarios of a checkout of KubeKosh and writes them as tasks into `out`.
///
/// # Errors
/// A file is missing or is not what it should be.
pub fn kubekosh(checkout: &Path, out: &Path) -> Result<usize> {
    let bundles = checkout.join("scenarios/bundles");
    let mut exams: BTreeMap<String, Vec<(&str, &str)>> = BTreeMap::new();
    for entry in std::fs::read_dir(&bundles).map_err(|e| Error::io(&bundles, e))? {
        let path = entry.map_err(|e| Error::io(&bundles, e))?.path();
        let bundle: KoshBundle = json(&path)?;
        let (exam, needs) = match bundle.id.as_str() {
            "2-k8s-appdev" => ("ckad", ""),
            "4-k8s-security" => ("cks", ""),
            "5-istio" => ("cks", "istio"),
            "9-falco" => ("cks", "falco"),
            "6-traefik" => ("cka", "traefik"),
            "7-haproxy-ingress" => ("cka", "haproxy"),
            "8-gateway-api" => ("cka", "gateway-api"),
            _ => ("cka", ""),
        };
        for id in bundle.scenario_ids {
            exams.entry(id).or_default().push((exam, needs));
        }
    }
    let dir = checkout.join("scenarios/data");
    let mut count = 0;
    for (id, mut places) in exams {
        let s: KoshScenario = json(&dir.join(format!("{id}.json")))?;
        places.sort_unstable();
        places.dedup();
        let is_task = s.options.is_empty();
        let task = Task {
            topics: places.iter().map(|(exam, _)| topic(exam, &s.id)).collect(),
            id: format!("kk-{}", s.id),
            title: s.title,
            level: match s.difficulty.as_str() {
                "Easy" => Level::Easy,
                "Hard" => Level::Hard,
                _ => Level::Medium,
            },
            minutes: if is_task { s.weight.clamp(3, 12) } else { 2 },
            status: Status::Imported,
            needs: places
                .iter()
                .map(|(_, needs)| (*needs).to_owned())
                .filter(|n| !n.is_empty())
                .collect(),
            question: s.description.trim().to_owned(),
            setup: lines(s.setup_commands),
            cleanup: lines(s.teardown_commands),
            solution: String::new(),
            explanation: s.explanation,
            hints: s
                .hints
                .into_iter()
                .map(|h| {
                    let mut text = format!("**{}.** {}", h.title.trim_end_matches('.'), h.body);
                    if !h.command.is_empty() {
                        text.push_str(&format!("\n\n```bash\n{}\n```", h.command));
                    }
                    text
                })
                .collect(),
            choices: s
                .options
                .into_iter()
                .map(|o| Choice {
                    correct: o.id == s.correct_option,
                    text: o.text,
                })
                .collect(),
            params: BTreeMap::new(),
            checks: s.validation.commands.into_iter().map(kosh_check).collect(),
            docs: Vec::new(),
            source: Some(Source {
                project: "KubeKosh".into(),
                url: "https://github.com/zeborg/kubekosh".into(),
                id: s.id,
                license: "Apache-2.0".into(),
                changes: CHANGES.into(),
            }),
            translation: BTreeMap::new(),
        };
        write(&task, out)?;
        count += 1;
    }
    Ok(count)
}

/// Topics the importer can give that the curriculum does not have. For the tests.
#[must_use]
pub fn unknown_topics(curriculum: &Curriculum) -> Vec<String> {
    TOPICS
        .iter()
        .flat_map(|(exam, rules)| rules.iter().map(move |(_, t)| format!("{exam}/{t}")))
        .filter(|t| curriculum.find(t).is_none())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_is_in_the_curriculum() {
        assert_eq!(
            unknown_topics(&Curriculum::official()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_kubectl_command_becomes_a_field() {
        assert_eq!(
            kosh_field("kubectl get deploy web -n shop -o jsonpath='{.spec.replicas}'"),
            Some((
                "deploy/web".into(),
                "shop".into(),
                "{.spec.replicas}".into()
            ))
        );
        assert_eq!(
            kosh_field("kubectl get pod p -o jsonpath='{.a}' -n x 2>/dev/null"),
            Some(("pod/p".into(), "x".into(), "{.a}".into()))
        );
        assert_eq!(kosh_field("kubectl get pods -o jsonpath='{.a}'"), None);
        assert_eq!(
            kosh_field("kubectl get pod p -o jsonpath='{.a}' | wc -w"),
            None
        );
    }

    #[test]
    fn a_solution_is_taken_apart() {
        let (shell, words) = split_solution("```bash\nkubectl get po\n```\n\n**Why:** so");
        assert_eq!(
            (shell.as_str(), words.as_str()),
            ("kubectl get po", "**Why:** so")
        );
    }
}
