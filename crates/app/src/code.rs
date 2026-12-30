//! Commands with colours: a small reader for the shell and for the YAML and JSON inside it.

use iced::Color;
use kubatlas_content::is_note;

use crate::theme::Colors;

/// What a piece of code is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// The program that is run.
    Command,
    /// What it is told to do first: `get`, `create`.
    Word,
    /// `--namespace`, `-n`.
    Flag,
    Text,
    Note,
    /// `$node`.
    Value,
    /// The name of a field in YAML.
    Key,
    Number,
    /// `|`, `&&`, brackets.
    Sign,
}

impl Kind {
    pub fn color(self, c: Colors) -> Color {
        let k = c.code;
        match self {
            Self::Plain => k.plain,
            Self::Command | Self::Key => k.command,
            Self::Word => k.word,
            Self::Flag => k.flag,
            Self::Text => k.text,
            Self::Note => k.note,
            Self::Value | Self::Number => k.value,
            Self::Sign => k.sign,
        }
    }
}

/// One step of a solution: what it is for, and its commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub note: String,
    pub code: String,
    pub lines: Vec<Vec<(Kind, String)>>,
}

/// Where the reader is at the end of a line.
#[derive(Debug, Clone, Default)]
struct Inside {
    /// In quotes of this kind.
    quote: Option<char>,
    /// The text goes into a file of Go.
    go: bool,
    /// In a text that ends with a line of just this word.
    until: Option<String>,
    /// The last line ended with a backslash, so this one goes on with the same command.
    goes_on: bool,
}

/// What somebody typed, in one piece and coloured like a solution. Nothing if there is nothing.
pub fn whole(typed: &str) -> Vec<Step> {
    let steps = steps(typed);
    if steps.is_empty() {
        return steps;
    }
    vec![Step {
        note: String::new(),
        code: typed.to_owned(),
        lines: steps.into_iter().flat_map(|s| s.lines).collect(),
    }]
}

/// Takes a solution apart at its empty lines, but not within a text or quotes.
pub fn steps(solution: &str) -> Vec<Step> {
    let mut all = Vec::new();
    let mut inside = Inside::default();
    let (mut raw, mut lines) = (Vec::new(), Vec::new());
    let mut close = |raw: &mut Vec<&str>, lines: &mut Vec<Vec<(Kind, String)>>| {
        // What is said before the first command is about all of them.
        let notes = raw.iter().take_while(|l| is_note(l)).count();
        let note = raw[..notes]
            .iter()
            .map(|l| l.trim_start_matches(['#', ' ']))
            .collect::<Vec<_>>()
            .join(" ");
        if !raw.is_empty() {
            all.push(Step {
                note,
                code: raw[notes..].join("\n"),
                lines: lines.split_off(notes),
            });
        }
        raw.clear();
        lines.clear();
    };
    for line in solution.trim().lines() {
        let free = inside.quote.is_none() && inside.until.is_none() && !inside.goes_on;
        if free && line.trim().is_empty() {
            close(&mut raw, &mut lines);
            continue;
        }
        raw.push(line);
        // How wide a tab is nobody agrees on, so it is shown as four spaces. Copied it stays a tab.
        lines.extend(fold(read(&line.replace('\t', "    "), &mut inside)));
    }
    close(&mut raw, &mut lines);
    all
}

/// The lines of a block of code within a text.
pub fn block(code: &str) -> Vec<Vec<(Kind, String)>> {
    let mut inside = Inside::default();
    let lines = code.trim_end().lines();
    lines.flat_map(|l| fold(read(l, &mut inside))).collect()
}

/// The lines of a file, read as its name says.
pub fn file(name: &str, code: &str) -> Vec<Vec<(Kind, String)>> {
    let read = |line: &str| {
        let mut out = Vec::new();
        let line = line.replace('\t', "    ");
        match name.rsplit_once('.') {
            Some((_, "go")) => go(&line, &mut out),
            Some((_, "yaml")) => yaml(&line, &mut out),
            _ => shell(&line, &mut Inside::default(), &mut out),
        }
        out
    };
    code.trim().lines().map(read).collect()
}

/// What is a command when it stands in a sentence. Everything else with a space in it is a line of
/// Go or YAML, or only what a program says.
const KNOWN: [&str; 79] = [
    "ADD",
    "ARG",
    "CMD",
    "COPY",
    "ENTRYPOINT",
    "ENV",
    "EXPOSE",
    "FROM",
    "LABEL",
    "RUN",
    "USER",
    "WORKDIR",
    "apparmor_parser",
    "apt",
    "base64",
    "bom",
    "cargo",
    "cat",
    "chmod",
    "cilium",
    "cilium-dbg",
    "cosign",
    "cp",
    "crictl",
    "curl",
    "docker",
    "echo",
    "etcdctl",
    "etcdutl",
    "export",
    "falco",
    "go",
    "gofmt",
    "grep",
    "grype",
    "haproxy",
    "head",
    "helm",
    "httpd",
    "hubble",
    "ip",
    "journalctl",
    "jq",
    "k",
    "k3s",
    "kube-bench",
    "kubeadm",
    "kubectl",
    "kubectl-convert",
    "kubelet",
    "ls",
    "lsmod",
    "lsof",
    "mkdir",
    "nano",
    "netstat",
    "npm",
    "nslookup",
    "openssl",
    "ping",
    "podman",
    "sha256sum",
    "sha512sum",
    "sh",
    "sleep",
    "sort",
    "ss",
    "ssh",
    "sshd",
    "sudo",
    "swapon",
    "sysctl",
    "systemctl",
    "tail",
    "tar",
    "trivy",
    "until",
    "usermod",
    "wget",
];

/// Code within a sentence, told apart. What is no command stays whole and in one colour.
pub fn inline(code: &str) -> Vec<(Kind, String)> {
    let mut out = Vec::new();
    let first = code.split_whitespace().next().unwrap_or_default();
    let sets = first.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')
    });
    let loops = first == "for" && code.contains(" in ");
    let flag = first.starts_with('-')
        && first.trim_matches('-').len() == first.trim_start_matches('-').len();
    let orders = code.contains(" -") && first.bytes().all(|b| b.is_ascii_lowercase());
    // `restartPolicy: Always` is no command.
    if first.ends_with(':') || code.starts_with("- ") {
        yaml(code, &mut out);
    } else if KNOWN.contains(&first)
        || sets
        || loops
        || flag
        || orders
        || first.starts_with(['/', '.']) && !first.starts_with(".verb")
    {
        shell(code, &mut Inside::default(), &mut out);
    } else if GO.contains(&first) || code.contains(":=") || code.contains("<-") {
        go(code, &mut out);
    } else {
        out.push((Kind::Command, code.to_owned()));
    }
    out
}

/// Two words of one letter each stand side by side, as in the times of a CronJob.
pub fn sparse(code: &str) -> bool {
    let words: Vec<&str> = code.split_whitespace().collect();
    words.windows(2).any(|two| two.iter().all(|w| w.len() == 1))
}

/// As many letters as a line of a solution has at most, if there is a flag to end it before.
const WIDE: usize = 58;

/// Goes on in the next line before a flag when a line is long, as one would write it by hand.
/// Only what is shown changes: what is copied stays one line.
fn fold(line: Vec<(Kind, String)>) -> Vec<Vec<(Kind, String)>> {
    let long = |part: &[(Kind, String)]| part.iter().map(|(_, t)| t.chars().count()).sum::<usize>();
    if long(&line) <= WIDE {
        return vec![line];
    }
    let mut lines = Vec::new();
    let mut now: Vec<(Kind, String)> = Vec::new();
    let starts = |i: usize| line[i].0 == Kind::Flag && line[i].1.starts_with("--");
    for i in 0..line.len() {
        let next = (i + 1..line.len())
            .find(|n| starts(*n))
            .unwrap_or(line.len());
        let words = now.iter().any(|(_, t)| !t.trim().is_empty());
        let free = now.last().is_some_and(|(_, t)| t.ends_with(' '));
        if starts(i) && words && free && long(&now) + long(&line[i..next]) > WIDE {
            now.push((Kind::Sign, "\\".into()));
            lines.push(std::mem::replace(
                &mut now,
                vec![(Kind::Plain, "    ".into())],
            ));
        }
        now.push(line[i].clone());
    }
    lines.push(now);
    lines
}

fn push(out: &mut Vec<(Kind, String)>, kind: Kind, text: &str) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some((last, words)) if *last == kind => words.push_str(text),
        _ => out.push((kind, text.to_owned())),
    }
}

fn read(line: &str, inside: &mut Inside) -> Vec<(Kind, String)> {
    let mut out = Vec::new();
    if let Some(end) = &inside.until {
        if line.trim() == end {
            push(&mut out, Kind::Sign, line);
            inside.until = None;
        } else if inside.go {
            go(line, &mut out);
        } else {
            yaml(line, &mut out);
        }
        return out;
    }
    shell(line, inside, &mut out);
    out
}

/// A line of YAML, or of JSON, which is nearly the same.
fn yaml(line: &str, out: &mut Vec<(Kind, String)>) {
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let end = match first {
            '#' if out.last().is_none_or(|(_, t)| t.ends_with(' ')) => {
                push(out, Kind::Note, rest);
                return;
            }
            '"' | '\'' => {
                let close = rest[1..].find(first).map_or(rest.len(), |i| i + 2);
                let key = rest[close..].starts_with(':');
                let kind = if key { Kind::Key } else { Kind::Text };
                push(out, kind, &rest[..close]);
                rest = &rest[close..];
                continue;
            }
            _ if first.is_whitespace() || "{}[],:|>".contains(first) => {
                let kind = if first.is_whitespace() {
                    Kind::Plain
                } else {
                    Kind::Sign
                };
                push(out, kind, &rest[..first.len_utf8()]);
                rest = &rest[first.len_utf8()..];
                continue;
            }
            _ => word_end(rest),
        };
        let word = &rest[..end];
        let after = &rest[end..];
        let kind = if after.starts_with(": ") || after == ":" {
            Kind::Key
        } else if word == "-" {
            Kind::Sign
        } else if word.parse::<f64>().is_ok() || ["true", "false", "null"].contains(&word) {
            Kind::Number
        } else {
            Kind::Text
        };
        push(out, kind, word);
        rest = after;
    }
}

/// Where a plain word of YAML ends: a colon belongs to it unless a space comes after.
fn word_end(rest: &str) -> usize {
    let mut chars = rest.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let colon = c == ':' && chars.peek().is_none_or(|(_, next)| next.is_whitespace());
        if i > 0 && (c.is_whitespace() || "{}[],".contains(c) || colon) {
            return i;
        }
    }
    rest.len()
}

const PROGRAMS_WITH_WORDS: [&str; 9] = [
    "kubectl",
    "k",
    "helm",
    "kubeadm",
    "etcdctl",
    "etcdutl",
    "systemctl",
    "crictl",
    "k3s",
];

fn shell(line: &str, inside: &mut Inside, out: &mut Vec<(Kind, String)>) {
    // Whether the next word is a program, or what a program is told to do.
    let (mut program, mut order) = (!inside.goes_on, false);
    // The word after `-n` belongs to it: `kubectl -n shop get pods`.
    let mut belongs = false;
    let mut rest = line;
    let mut until = None;
    while !rest.is_empty() {
        if let Some(quote) = inside.quote {
            let end = close_of(rest, quote);
            push(out, Kind::Text, &rest[..end.unwrap_or(rest.len())]);
            let Some(end) = end else {
                inside.goes_on = false;
                return;
            };
            inside.quote = None;
            rest = &rest[end..];
            continue;
        }
        let first = rest.chars().next().unwrap_or(' ');
        let size = first.len_utf8();
        if first.is_whitespace() {
            push(out, Kind::Plain, &rest[..size]);
            rest = &rest[size..];
        } else if first == '#' && out.last().is_none_or(|(_, t)| t.ends_with(' ')) {
            push(out, Kind::Note, rest);
            break;
        } else if first == '"' || first == '\'' {
            push(out, Kind::Text, &rest[..size]);
            inside.quote = Some(first);
            rest = &rest[size..];
        } else if first == '$' {
            let end = value_end(rest);
            push(out, Kind::Value, &rest[..end]);
            // What stands in `$( )` is a command again.
            program = end == 2 && rest.starts_with("$(");
            rest = &rest[end..];
        } else if let Some(end) = heredoc(rest) {
            let word = rest[..end].trim_start_matches(['<', '-', ' ']);
            until = Some(word.trim_matches(['\'', '"']).to_owned());
            push(out, Kind::Sign, &rest[..end]);
            rest = &rest[end..];
        } else if "|&;(){}<>".contains(first) {
            push(out, Kind::Sign, &rest[..size]);
            program = !"<>})".contains(first);
            rest = &rest[size..];
        } else if first == '\\' && rest.len() == 1 {
            push(out, Kind::Sign, rest);
            break;
        } else {
            let end = rest
                .char_indices()
                .find(|(i, c)| *i > 0 && (c.is_whitespace() || "\"'$|&;(){}<>".contains(*c)))
                .map_or(rest.len(), |(i, _)| i);
            let word = &rest[..end];
            let kind = if word.starts_with('-') {
                Kind::Flag
            } else if program && word.contains('=') {
                // A variable is set; the program comes after it, if any.
                Kind::Value
            } else if program {
                order = PROGRAMS_WITH_WORDS.contains(&word);
                program = false;
                Kind::Command
            } else if belongs {
                Kind::Plain
            } else if order {
                order = false;
                Kind::Word
            } else if word.parse::<f64>().is_ok() {
                Kind::Number
            } else {
                Kind::Plain
            };
            belongs = ["-n", "--namespace", "--context", "--kubeconfig"].contains(&word);
            match word.split_once('=').filter(|_| kind == Kind::Flag) {
                Some((flag, value)) => {
                    push(out, Kind::Flag, flag);
                    push(out, Kind::Sign, "=");
                    push(out, Kind::Plain, value);
                }
                None => push(out, kind, word),
            }
            rest = &rest[end..];
        }
    }
    inside.goes_on = line.ends_with('\\');
    inside.go = until.is_some() && line.contains(".go");
    inside.until = until;
}

/// The words Go keeps for itself.
const GO: [&str; 25] = [
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
];

fn go(line: &str, out: &mut Vec<(Kind, String)>) {
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let name = |c: char| c.is_alphanumeric() || c == '_';
        let (kind, end) = if rest.starts_with("//") {
            (Kind::Note, rest.len())
        } else if "\"'`".contains(first) {
            let quote = if first == '\'' { '"' } else { first };
            // Within single quotes a backslash counts as it does within double ones.
            let text = rest[1..].replace('\'', "\"");
            let end = close_of(if quote == first { &rest[1..] } else { &text }, quote);
            (Kind::Text, end.map_or(rest.len(), |e| e + 1))
        } else if first.is_ascii_digit() {
            let end = rest.find(|c: char| !name(c) && c != '.');
            (Kind::Number, end.unwrap_or(rest.len()))
        } else if name(first) {
            let end = rest.find(|c| !name(c)).unwrap_or(rest.len());
            let kind = if GO.contains(&&rest[..end]) {
                Kind::Word
            } else if rest[end..].starts_with('(') {
                Kind::Command
            } else {
                Kind::Plain
            };
            (kind, end)
        } else {
            (Kind::Plain, first.len_utf8())
        };
        push(out, kind, &rest[..end]);
        rest = &rest[end..];
    }
}

/// Where these quotes end, just behind the closing one.
fn close_of(text: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quote == '"' => escaped = true,
            c if c == quote => return Some(i + c.len_utf8()),
            _ => {}
        }
    }
    None
}

fn value_end(rest: &str) -> usize {
    let after = &rest[1..];
    match after.chars().next() {
        Some('(') => 2,
        Some('{') => after.find('}').map_or(rest.len(), |i| i + 2),
        _ => {
            let end = after.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            (end.unwrap_or(after.len()) + 1).max(1)
        }
    }
}

/// `<<'YAML'` at the start of this.
fn heredoc(rest: &str) -> Option<usize> {
    let word = rest.strip_prefix("<<")?.trim_start_matches(['-', ' ']);
    let before = rest.len() - word.len();
    let len = word
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '\'' && c != '"')
        .unwrap_or(word.len());
    (len > 0).then_some(before + len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str) -> Vec<(Kind, String)> {
        read(line, &mut Inside::default())
    }

    #[test]
    fn a_command_is_told_apart() {
        let got = kinds("kubectl -n shop get pods --sort-by=.x | grep \"a b\" > $out # why");
        let of = |kind| -> Vec<&str> {
            let ours = got.iter().filter(|(k, _)| *k == kind);
            ours.map(|(_, text)| text.trim()).collect()
        };
        assert_eq!(of(Kind::Command), ["kubectl", "grep"]);
        assert_eq!(of(Kind::Word), ["get"]);
        assert_eq!(of(Kind::Flag), ["-n", "--sort-by"]);
        assert_eq!(of(Kind::Text), ["\"a b\""]);
        assert_eq!(of(Kind::Value), ["$out"]);
        assert_eq!(of(Kind::Note), ["# why"]);
    }

    #[test]
    fn yaml_in_a_command_is_read_as_yaml() {
        let all = steps(
            "# Make it.\nkubectl apply -f - <<'YAML'\nkind: Pod\n\nspec: {port: 80}\nYAML\n\nkubectl get pods",
        );
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(all[0].note, "Make it.");
        assert!(all[0].code.starts_with("kubectl apply") && all[0].code.ends_with("YAML"));
        assert_eq!(all[0].lines[1][0], (Kind::Key, "kind".into()));
        assert!(all[0].lines[3].contains(&(Kind::Number, "80".into())));
        assert_eq!(all[1].lines[0][0], (Kind::Command, "kubectl".into()));
    }

    #[test]
    fn go_in_a_command_is_read_as_go() {
        let all = steps("cat > main.go <<'F'\nfunc f() { // x\n\tr := '\\'' + g(\"é\", 12)\nF");
        let line = |n: usize| -> Vec<(Kind, &str)> {
            let line: &Vec<_> = &all[0].lines[n];
            line.iter().map(|(k, t)| (*k, t.as_str())).collect()
        };
        assert_eq!(line(1)[0], (Kind::Word, "func"));
        assert_eq!(line(1).last(), Some(&(Kind::Note, "// x")));
        assert!(line(2).contains(&(Kind::Text, "'\\''")));
        assert!(line(2).contains(&(Kind::Command, "g")));
        assert!(line(2).contains(&(Kind::Text, "\"é\"")));
        assert!(line(2).contains(&(Kind::Number, "12")));
        assert_eq!(line(3), [(Kind::Sign, "F")]);
    }

    #[test]
    fn a_long_line_goes_on_before_a_flag() {
        let code = "kubectl create clusterrolebinding site-tour --clusterrole=site-tour --serviceaccount=a:b";
        let all = steps(code);
        let lines = all[0].lines.iter();
        let lines: Vec<String> = lines
            .map(|line| line.iter().map(|(_, t)| t.as_str()).collect())
            .collect();
        let wanted = [
            "kubectl create clusterrolebinding site-tour \\",
            "    --clusterrole=site-tour --serviceaccount=a:b",
        ];
        assert_eq!(lines, wanted);
        assert_eq!(all[0].code, code, "what is copied stays one line");
    }

    /// Whatever a solution looks like: nothing is lost and nothing is added.
    #[test]
    fn every_solution_comes_out_as_it_went_in() {
        for task in kubatlas_content::Library::built_in().unwrap().tasks {
            for step in steps(&task.solution) {
                let again: Vec<String> = step
                    .lines
                    .iter()
                    .map(|line| line.iter().map(|(_, text)| text.as_str()).collect())
                    .collect();
                // A long line may go on in the next one.
                let whole = |code: &str| {
                    let lines = code.split("\\\n");
                    lines.map(str::trim_start).collect::<String>()
                };
                let again = whole(&again.join("\n"));
                let code = step.code.replace('\t', "    ");
                assert_eq!(again, whole(&code), "{}", task.id);
            }
        }
    }

    #[test]
    fn the_times_of_a_cron_job_keep_their_gaps() {
        assert!(sparse("0 2 * * *") && sparse("*/5 * * * *"));
        assert!(!sparse("kubectl get pods -A") && !sparse("a: 1") && !sparse("exit 1"));
    }

    #[test]
    fn what_a_program_says_is_no_command() {
        for said in [
            "Hello, Ada!",
            "permission denied",
            "0/3 nodes are available",
            "box of tea 24",
        ] {
            assert_eq!(inline(said), [(Kind::Command, said.to_owned())]);
        }
        assert!(inline("go run . Ada").len() > 1);
        assert!(inline("rollout undo --to-revision=2").len() > 1);
        assert!(inline("GOOS=linux go build .").len() > 1);
        assert_eq!(inline("func main() {")[0], (Kind::Word, "func".into()));
        assert_eq!(inline("replicas: 3")[0], (Kind::Key, "replicas".into()));
    }
}
