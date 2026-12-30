//! Commands of Git, Helm and the usual programs of Linux.
//!
//! What is not listed here stands alone: `--oneline`, `-h`. Listed are the flags that take a value,
//! and the short ones that have a long name.

use super::{Line, split, tools::named};

/// Long flags that are followed by a value.
const VALUED: [&str; 32] = [
    "author",
    "create",
    "directory",
    "file",
    "grep",
    "groups",
    "group",
    "lines",
    "max",
    "max-count",
    "max-depth",
    "message",
    "mode",
    "modify",
    "namespace",
    "output",
    "priority",
    "repo",
    "request",
    "revision",
    "set",
    "set-string",
    "shell",
    "show-only",
    "since",
    "sort",
    "source",
    "timeout",
    "unit",
    "until",
    "user",
    "values",
];

/// The programs read here.
const PROGRAMS: [&str; 40] = [
    "chgrp",
    "chmod",
    "chown",
    "crontab",
    "curl",
    "df",
    "dig",
    "du",
    "find",
    "findmnt",
    "free",
    "getent",
    "getfacl",
    "git",
    "grep",
    "head",
    "helm",
    "id",
    "ip",
    "journalctl",
    "kill",
    "ln",
    "ls",
    "lsblk",
    "lsof",
    "mkdir",
    "mount",
    "namei",
    "passwd",
    "pgrep",
    "ps",
    "setfacl",
    "ss",
    "stat",
    "systemctl",
    "tail",
    "tar",
    "umount",
    "useradd",
    "usermod",
];

/// Whether a line is one for this reader.
pub fn knows(program: &str) -> bool {
    PROGRAMS.contains(&program) || program == "sudo"
}

type Meaning = (char, &'static str);

/// What the short flags of a program mean.
fn meanings(program: &str, verb: &str) -> &'static [Meaning] {
    match (program, verb) {
        ("git", "commit") => &[('a', "all"), ('m', "message")],
        ("git", "add") => &[('A', "all"), ('p', "patch"), ('u', "update")],
        ("git", "log") => &[('n', "max-count"), ('p', "patch")],
        ("git", "switch") => &[('c', "create"), ('d', "detach")],
        ("git", "restore") => &[('S', "staged"), ('s', "source"), ('p', "patch")],
        ("git", "branch") => &[
            ('a', "all"),
            ('d', "delete"),
            ('m', "move"),
            ('r', "remotes"),
            ('v', "verbose"),
        ],
        ("git", "push") => &[('d', "delete"), ('f', "force"), ('u', "set-upstream")],
        ("git", "fetch") => &[('a', "append"), ('p', "prune"), ('t', "tags")],
        ("git", "rebase") => &[('i', "interactive")],
        ("git", "stash") => &[('m', "message"), ('u', "include-untracked")],
        ("git", "tag") => &[('a', "annotate"), ('d', "delete"), ('m', "message")],
        ("git", "clean") => &[('f', "force"), ('n', "dry-run")],
        ("git", "status") => &[('s', "short"), ('b', "branch")],
        ("git", "remote") => &[('v', "verbose")],
        ("git", _) => &[],
        ("helm", "get") => &[('a', "all"), ('n', "namespace"), ('o', "output")],
        ("helm", _) => &[
            ('A', "all-namespaces"),
            ('f', "values"),
            ('i', "install"),
            ('n', "namespace"),
            ('o', "output"),
            ('s', "show-only"),
        ],
        ("journalctl", _) => &[
            ('b', "boot"),
            ('f', "follow"),
            ('k', "dmesg"),
            ('n', "lines"),
            ('p', "priority"),
            ('u', "unit"),
        ],
        ("df", _) => &[('h', "human-readable"), ('i', "inodes")],
        ("du", _) => &[
            ('d', "max-depth"),
            ('h', "human-readable"),
            ('s', "summarize"),
            ('x', "one-file-system"),
        ],
        ("free", _) => &[('h', "human")],
        ("ss", _) => &[
            ('l', "listening"),
            ('n', "numeric"),
            ('p', "processes"),
            ('t', "tcp"),
            ('u', "udp"),
        ],
        ("tar", _) => &[
            ('C', "directory"),
            ('c', "create-archive"),
            ('f', "file"),
            ('t', "list"),
            ('v', "verbose"),
            ('x', "extract"),
            ('z', "gzip"),
        ],
        ("head" | "tail", _) => &[('f', "follow"), ('n', "lines")],
        ("grep", _) => &[
            ('c', "count"),
            ('i', "ignore-case"),
            ('n', "line-number"),
            ('r', "recursive"),
            ('v', "invert-match"),
        ],
        ("chmod" | "chown" | "chgrp", _) => &[('R', "recursive")],
        ("ln", _) => &[('s', "symbolic")],
        ("mkdir", _) => &[('m', "mode"), ('p', "parents")],
        ("setfacl", _) => &[('m', "modify"), ('R', "recursive")],
        ("lsblk", _) => &[('f', "fs")],
        ("namei", _) => &[('l', "long")],
        ("useradd", _) => &[('G', "groups"), ('m', "create-home"), ('s', "shell")],
        ("usermod", _) => &[('a', "append"), ('G', "groups"), ('s', "shell")],
        ("curl", _) => &[
            ('I', "head"),
            ('X', "request"),
            ('o', "output"),
            ('s', "silent"),
        ],
        _ => &[],
    }
}

/// Another name of the same flag.
fn usual<'a>(program: &str, verb: &str, name: &'a str) -> &'a str {
    match (program, verb, name) {
        ("git", "diff", "cached") => "staged",
        // `tar --create` takes no value, `git switch --create` does.
        ("tar", _, "create") => "create-archive",
        ("tar", _, "get") => "extract",
        ("helm", _, "atomic") => "rollback-on-failure",
        _ => name,
    }
}

/// Another name of the same word.
fn word<'a>(program: &str, at: usize, word: &'a str) -> &'a str {
    match (program, at, word) {
        ("git", _, "HEAD^" | "HEAD~" | "@~" | "@^" | "@~1") => "HEAD~1",
        ("git", _, "@") => "HEAD",
        ("helm", 1, "ls") => "list",
        ("helm", 1, "dep" | "dependencies") => "dependency",
        ("helm", 1, "hist") => "history",
        ("helm", 1, "un" | "del" | "delete") => "uninstall",
        ("helm", 2, "up") => "update",
        ("ip", 1, "a" | "address") => "addr",
        ("ip", 1, "r" | "ro") => "route",
        ("systemctl", _, _) => word.strip_suffix(".service").unwrap_or(word),
        _ => word,
    }
}

/// Reads such a command. A `sudo` in front changes nothing: whether it is needed depends on who types.
pub fn read(line: &str) -> Line {
    let mut out = super::tools::empty("--");
    let mut all = split(line);
    if all.len() > 1 && all[0] == "sudo" && !all[1].starts_with('-') {
        all.remove(0);
    }
    let program = all.first().cloned().unwrap_or_default();
    // The old way without a dash: `tar xzf`.
    if program == "tar"
        && let Some(first) = all.get_mut(1).filter(|w| !w.starts_with('-'))
    {
        first.insert(0, '-');
    }
    let mut all = all.into_iter();
    while let Some(typed) = all.next() {
        let verb = out.words.get(1).cloned().unwrap_or_default();
        // What `find` looks for is a sentence: its order counts, and it has one dash.
        if program == "find" {
            out.words.push(typed);
            continue;
        }
        if typed == "--" {
            out.after = all.collect();
            break;
        }
        if let Some(flag) = typed.strip_prefix("--") {
            let (name, value) = match flag.split_once('=') {
                Some((name, value)) => (usual(&program, &verb, name), value.to_owned()),
                None => {
                    let name = usual(&program, &verb, flag);
                    let valued = takes(&program, &verb, name);
                    let value = if valued {
                        all.next()
                    } else {
                        Some("true".into())
                    };
                    (name, value.unwrap_or_default())
                }
            };
            named(&mut out, name, &value);
            continue;
        }
        let Some(flags) = typed.strip_prefix('-').filter(|f| !f.is_empty()) else {
            let at = out.words.len();
            out.words.push(word(&program, at, &typed).to_owned());
            continue;
        };
        // `tail -20`, `git log -3`
        if flags.chars().all(|c| c.is_ascii_digit()) && program != "kill" {
            let name = if program == "git" {
                "max-count"
            } else {
                "lines"
            };
            named(&mut out, name, flags);
            continue;
        }
        let known = meanings(&program, &verb);
        let mut signs = flags.chars();
        while let Some(sign) = signs.next() {
            let mut buffer = [0; 4];
            let own: &str = sign.encode_utf8(&mut buffer);
            let found = known.iter().find(|(s, _)| *s == sign);
            let name = found.map_or(own, |(_, name)| name);
            if !takes(&program, &verb, name) {
                named(&mut out, name, "true");
                continue;
            }
            let rest = signs.as_str();
            let value = if rest.is_empty() {
                all.next().unwrap_or_default()
            } else {
                rest.to_owned()
            };
            named(&mut out, name, &value);
            break;
        }
    }
    out
}

/// Whether a flag is followed by a value.
fn takes(program: &str, verb: &str, name: &str) -> bool {
    match (program, verb, name) {
        // `git log -S word`, `git blame -L 10,20`, `lsof -p 812`, `ps -p 812`
        ("git", "log", "S") | ("git", "blame", "L") | ("lsof" | "ps", _, "p") => true,
        ("kill", _, "s") | ("curl", _, "w" | "H") => true,
        ("ps", _, "o") | ("pgrep", _, "u") => true,
        _ => VALUED.contains(&name),
    }
}

/// The question whether Git knows a command with all its flags. It answers with its help, and
/// complains first when there is something it does not know.
pub fn ask_git(line: &str) -> String {
    // What follows a lone `--` is a file, also when it is called `-h`.
    let asked = match line.split_once(" -- ") {
        Some((own, files)) => format!("{own} -h -- {files}"),
        None => format!("{line} -h"),
    };
    format!(
        "cd \"$(mktemp -d)\" && git init -q -b main . && \
         git -c user.name=a -c user.email=a@b commit -q --allow-empty -m a && git branch fix && \
         said=$({asked} 2>&1 </dev/null); \
         case \"$said\" in error*|fatal*|*'is not a git command'*) echo \"$said\" >&2; exit 1;; esac"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        read(a).beside(&read(b)).is_empty()
    }

    #[test]
    fn what_does_the_same_counts_the_same() {
        for (a, b) in [
            ("git commit -am 'a b'", "git commit --all --message=\"a b\""),
            ("git log --oneline -3", "git log -n 3 --oneline"),
            ("git diff --staged", "git diff --cached"),
            ("git switch -c new", "git switch --create new"),
            ("git reset --soft HEAD~1", "git reset --soft HEAD^"),
            (
                "git push -u origin fix",
                "git push --set-upstream origin fix",
            ),
            ("helm ls -A", "helm list --all-namespaces"),
            (
                "helm upgrade -i shop ./shop -f a.yaml -n web",
                "helm upgrade --install --namespace web --values=a.yaml shop ./shop",
            ),
            ("ss -ltnp", "sudo ss -p -nlt"),
            ("tar -czf a.tgz dir", "tar czf a.tgz dir"),
            ("tar -xzf a.tgz -C /srv", "tar xf a.tgz -z --directory=/srv"),
            ("tail -n 20 f", "tail -20 f"),
            ("journalctl -u nginx -n 50", "journalctl --unit=nginx -n50"),
            (
                "systemctl restart nginx",
                "sudo systemctl restart nginx.service",
            ),
            ("ip addr", "ip a"),
            ("df -h", "df --human-readable"),
        ] {
            assert!(same(a, b), "{a} | {b}: {:?} {:?}", read(a), read(b));
        }
    }

    #[test]
    fn what_does_something_else_does_not_count() {
        for (a, b) in [
            ("git reset --soft HEAD~1", "git reset --hard HEAD~1"),
            ("git branch -d old", "git branch -D old"),
            ("git push --force-with-lease", "git push --force"),
            ("git restore --staged a", "git restore a"),
            ("helm install shop ./shop", "helm install ./shop shop"),
            ("df -h", "df -i"),
            ("kill 812", "kill -9 812"),
            ("find /var -type f -size +100M", "find /var -size +100M"),
            ("tar -czf a.tgz dir", "tar -xzf a.tgz dir"),
        ] {
            assert!(!same(a, b), "{a} | {b}");
        }
    }

    #[test]
    fn unfinished_lines_are_no_trouble() {
        for line in [
            "git",
            "git -",
            "git commit -m",
            "sudo",
            "sudo -",
            "tar",
            "tar é",
            "ls -é",
            "helm --",
        ] {
            let _ = read(line);
        }
    }
}
