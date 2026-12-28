//! Checks as shell scripts, and the answers taken apart again.

use kubatlas_content::{Check, Rule};

use crate::Answer;

/// Puts a word in single quotes for the shell.
#[must_use]
pub fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

fn within(namespace: &str) -> String {
    if namespace.is_empty() {
        String::new()
    } else {
        format!(" -n {}", quote(namespace))
    }
}

fn command(rule: &Rule) -> String {
    match rule {
        Rule::Exists {
            resource,
            namespace,
            ..
        } => format!(
            "kubectl get {}{} -o name",
            quote(resource),
            within(namespace)
        ),
        Rule::Field {
            resource,
            namespace,
            path,
            ..
        } => format!(
            "kubectl get {}{} -o jsonpath={}",
            quote(resource),
            within(namespace),
            quote(path)
        ),
        Rule::Ready {
            resource,
            namespace,
            ..
        } => {
            // A daemon set counts in fields of its own.
            let fields = if resource.starts_with("daemonset") || resource.starts_with("ds/") {
                "{.status.desiredNumberScheduled},{.status.updatedNumberScheduled},{.status.numberReady}"
            } else {
                "{.spec.replicas},{.status.updatedReplicas},{.status.readyReplicas}"
            };
            format!(
                "kubectl get {}{} -o jsonpath='{{.metadata.generation}},{{.status.observedGeneration}},{fields}'",
                quote(resource),
                within(namespace),
            )
        }
        Rule::Access {
            who,
            verb,
            resource,
            namespace,
            ..
        } => {
            let place = if namespace.is_empty() {
                " --all-namespaces".to_owned()
            } else {
                within(namespace)
            };
            format!(
                "kubectl auth can-i {} {}{place} --as={}",
                quote(verb),
                quote(resource),
                quote(who)
            )
        }
        Rule::Http {
            service,
            namespace,
            port,
            path,
            ..
        } => format!(
            "ip=$(kubectl get service {}{} -o jsonpath='{{.spec.clusterIP}}') && \
             curl -fsS --max-time 5 \"http://$ip:\"{}{}",
            quote(service),
            within(namespace),
            quote(port),
            quote(path)
        ),
        Rule::Traffic {
            from,
            namespace,
            host,
            port,
            ..
        } => format!(
            "kubectl exec {}{} -- sh -c 'nc -z -w 3 \"$1\" \"$2\" >/dev/null 2>&1 && echo open || echo closed' - {} {}",
            quote(from),
            within(namespace),
            quote(host),
            quote(port)
        ),
        Rule::File { path, .. } => format!("cat {}", quote(path)),
        Rule::Script { run, .. } => brisk(run),
    }
}

/// The number at the start, and what comes after it.
fn number(text: &str) -> Option<(u32, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// A check does not wait long by itself: whoever pressed the button wants to see something. What
/// is not ready yet is looked at again, and in between the window shows how far it is.
fn brisk(run: &str) -> String {
    const LIMIT: u32 = 3;
    let mut out = String::with_capacity(run.len());
    for line in run.split_inclusive('\n') {
        let word = if line.contains("--timeout=") {
            "--timeout="
        } else if line.contains("sleep 1") {
            "$(seq "
        } else {
            out.push_str(line);
            continue;
        };
        let mut parts = line.split(word);
        out.push_str(parts.next().unwrap_or_default());
        for part in parts {
            out.push_str(word);
            match number(part) {
                Some((n, rest)) => {
                    out.push_str(&n.min(LIMIT).to_string());
                    out.push_str(rest);
                }
                None => out.push_str(part),
            }
        }
    }
    out
}

/// One script for all checks. They run side by side; each writes to files of its own, and hex
/// keeps their answers apart whatever is in them.
pub(crate) fn join(checks: &[Check]) -> String {
    let mut out = String::from(
        "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\n\
         d=$(mktemp -d)\n\
         trap 'rm -rf \"$d\"' EXIT\n",
    );
    for (i, check) in checks.iter().enumerate() {
        out.push_str(&format!(
            "( timeout 60 bash -c {} >$d/{i}.out 2>$d/{i}.err </dev/null; echo $? >$d/{i}.code ) &\n",
            quote(&command(&check.rule))
        ));
        // Not more than a small machine can take.
        if i % 6 == 5 {
            out.push_str("wait\n");
        }
    }
    out.push_str(&format!(
        "wait\nfor i in $(seq 0 {}); do\n  \
         echo \"$(cat $d/$i.code) $(head -c 20000 $d/$i.out | od -An -v -tx1 | tr -d ' \\n'). $(head -c 4000 $d/$i.err | od -An -v -tx1 | tr -d ' \\n').\"\n\
         done\n",
        checks.len().saturating_sub(1)
    ));
    out
}

fn unhex(text: &str) -> Option<String> {
    let bytes: Option<Vec<u8>> = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect();
    Some(String::from_utf8_lossy(&bytes?).trim().to_owned())
}

/// Takes the answers apart; `None` for one that did not come.
pub(crate) fn split(text: &str, count: usize) -> Vec<Option<Answer>> {
    let mut lines = text.lines();
    (0..count)
        .map(|_| {
            let mut parts = lines.next()?.split(' ');
            let code = parts.next()?.parse().ok()?;
            let out = unhex(parts.next()?.strip_suffix('.')?)?;
            let err = unhex(parts.next()?.strip_suffix('.')?)?;
            Some(Answer { code, out, err })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_cannot_be_broken_out_of() {
        assert_eq!(quote("a'b"), r"'a'\''b'");
    }

    #[test]
    fn no_check_waits_long() {
        assert_eq!(
            brisk(
                "a --timeout=40s; b\nseq 50\nfor i in $(seq 15); do sleep 1; done\nc --timeout=2s"
            ),
            "a --timeout=3s; b\nseq 50\nfor i in $(seq 3); do sleep 1; done\nc --timeout=2s"
        );
    }

    #[test]
    fn answers_that_did_not_come_are_missing() {
        let got = split("0 6869. .\ngarbage", 3);
        assert_eq!(got[0].as_ref().unwrap().out, "hi");
        assert_eq!(got[1..], [None, None]);
    }

    /// Runs the joined script with a real shell; no cluster is needed for these.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_scripts_come_back_in_order() {
        let script = |run: &str| Check {
            name: String::new(),
            points: 1,
            why: String::new(),
            rule: Rule::Script {
                run: run.into(),
                expect: kubatlas_content::Matcher::default(),
            },
        };
        let checks: Vec<Check> = [
            "sleep 0.2; echo \"it's first\"",
            "echo two lines; echo 'and quotes \"'; exit 3",
            "echo oops >&2",
        ]
        .into_iter()
        .map(script)
        .collect();
        let out = std::process::Command::new("bash")
            .args(["-c", &join(&checks)])
            .output()
            .unwrap();
        let got = split(&String::from_utf8_lossy(&out.stdout), 3);
        let got: Vec<Answer> = got.into_iter().map(Option::unwrap).collect();
        assert_eq!(got[0].out, "it's first");
        assert_eq!(
            (got[1].code, got[1].out.as_str()),
            (3, "two lines\nand quotes \"")
        );
        assert_eq!(got[2].err, "oops");
    }
}
