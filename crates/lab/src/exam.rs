//! The terminal of a practice exam. As at the real one it opens on a machine called `base`, where
//! there are no tools for the cluster. Each task names a host, and one gets to it with `ssh`.
//! Here all hosts are the one machine of the lab: what is practised is the way there and back.

/// Where the two files with the settings of the shells are.
const FOLDER: &str = "/usr/local/lib/kubatlas";

/// Read by the shell that opens first.
const BASE: &str = r#"[ -f ~/.bashrc ] && . ~/.bashrc
unalias -a
for tool in kubectl k helm kubeadm crictl etcdctl kustomize trivy falco cilium istioctl; do
  eval "$tool() { echo \"$tool: command not found on base. Connect to the host of the task first.\" >&2; return 127; }"
done
unset tool
ssh() {
  local host=
  for host; do :; done
  host=${host#*@}
  case "$host" in
    '') echo 'usage: ssh <host>' >&2; return 255 ;;
    [a-z]*-[0-9][0-9]) KUBATLAS_HOST=$host bash --rcfile FOLDER/host -i; echo "Connection to $host closed." ;;
    *) echo "ssh: Could not resolve hostname $host: Name or service not known" >&2; return 255 ;;
  esac
}
cd ~
PS1='\[\e[32m\]candidate@base\[\e[0m\]:\[\e[34m\]\w\[\e[0m\]\$ '
"#;

/// Read by the shell on the host of a task.
const HOST: &str = r#"[ -f ~/.bashrc ] && . ~/.bashrc
[ -f /etc/profile.d/kubatlas.sh ] && . /etc/profile.d/kubatlas.sh
ssh() { echo 'Nested ssh is not supported. Go back to base with exit first.' >&2; return 255; }
cd ~
PS1='\[\e[32m\]candidate@'$KUBATLAS_HOST'\[\e[0m\]:\[\e[34m\]\w\[\e[0m\]\$ '
"#;

/// The script that writes both files.
pub(crate) fn dress() -> String {
    let base = BASE.replace("FOLDER", FOLDER);
    format!(
        "mkdir -p {FOLDER}\ncat > {FOLDER}/base <<'KUBATLAS_END'\n{base}KUBATLAS_END\n\
         cat > {FOLDER}/host <<'KUBATLAS_END'\n{HOST}KUBATLAS_END\nchmod 644 {FOLDER}/base {FOLDER}/host\n"
    )
}

/// What opens the first shell.
pub(crate) fn command() -> [String; 4] {
    ["bash", "--rcfile", &format!("{FOLDER}/base"), "-i"].map(str::to_owned)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    /// Goes to a host and back again, as at the exam, and looks at what each step says.
    #[test]
    fn the_way_to_a_host_and_back() {
        let folder = std::env::temp_dir().join(format!("kubatlas-exam-{}", std::process::id()));
        let place = folder.to_str().unwrap();
        let script = dress().replace(FOLDER, place);
        assert!(
            Command::new("bash")
                .args(["-c", &script])
                .status()
                .unwrap()
                .success()
        );
        let mut shell = Command::new("bash")
            .args(["--rcfile", &format!("{place}/base"), "-i"])
            .env("HOME", &folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let typed = "k get pods; echo first $?\nssh nowhere; echo second $?\nssh cka-07\n\
                     echo here $KUBATLAS_HOST\nssh cka-08; echo third $?\nexit\nexit\n";
        shell
            .stdin
            .take()
            .unwrap()
            .write_all(typed.as_bytes())
            .unwrap();
        let out = shell.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        let errors = String::from_utf8_lossy(&out.stderr).into_owned();
        let steps = [
            "first 127",
            "second 255",
            "here cka-07",
            "third 255",
            "Connection to cka-07 closed.",
        ];
        let mut rest = said.as_str();
        for step in steps {
            let at = rest
                .find(step)
                .unwrap_or_else(|| panic!("{step}: {said}\n{errors}"));
            rest = &rest[at..];
        }
        for word in [
            "k: command not found on base",
            "Could not resolve hostname nowhere",
            "Nested ssh",
        ] {
            assert!(errors.contains(word), "{word}: {errors}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
