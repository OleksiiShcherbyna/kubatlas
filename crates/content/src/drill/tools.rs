//! Commands of Docker and Go, read the way these programs read them.

use std::collections::BTreeMap;

use super::{Line, split};

/// Flags of Docker that stand alone.
const ALONE: [&str; 25] = [
    "all",
    "attach-stdin",
    "build",
    "detach",
    "follow",
    "force",
    "force-recreate",
    "init",
    "interactive",
    "latest",
    "no-cache",
    "no-stream",
    "no-trunc",
    "privileged",
    "publish-all",
    "quiet",
    "read-only",
    "remove-orphans",
    "rm",
    "services",
    "size",
    "timestamps",
    "tty",
    "volumes",
    "wait",
];

/// Flags of Go that stand alone.
const ALONE_GO: [&str; 14] = [
    "a", "benchmem", "c", "cover", "d", "json", "l", "m", "race", "short", "trimpath", "u", "v",
    "w",
];

/// What the short flags of a command mean, the short one before the long one.
fn meanings(verb: &str) -> &'static [(char, &'static str)] {
    match verb {
        "run" | "create" | "exec" | "compose run" | "compose exec" => &[
            ('d', "detach"),
            ('e', "env"),
            ('h', "hostname"),
            ('i', "interactive"),
            ('l', "label"),
            ('m', "memory"),
            ('P', "publish-all"),
            ('p', "publish"),
            ('t', "tty"),
            ('u', "user"),
            ('v', "volume"),
            ('w', "workdir"),
        ],
        "build" => &[('f', "file"), ('q', "quiet"), ('t', "tag")],
        "ps" | "images" | "volume ls" | "network ls" | "compose ps" => &[
            ('a', "all"),
            ('f', "filter"),
            ('l', "latest"),
            ('n', "last"),
            ('q', "quiet"),
            ('s', "size"),
        ],
        "logs" | "compose logs" => &[('f', "follow"), ('n', "tail"), ('t', "timestamps")],
        "rm" => &[('f', "force"), ('v', "volumes")],
        "inspect" | "volume inspect" | "network inspect" => &[('f', "format"), ('s', "size")],
        "stop" | "restart" => &[('t', "timeout"), ('s', "signal")],
        "kill" => &[('s', "signal")],
        "save" => &[('o', "output")],
        "load" => &[('i', "input"), ('q', "quiet")],
        "update" => &[('m', "memory")],
        "network create" | "volume create" => &[('d', "driver")],
        "compose" => &[('f', "file"), ('p', "project-name")],
        "compose up" => &[('d', "detach")],
        "compose down" => &[('t', "timeout"), ('v', "volumes")],
        _ => &[('a', "all"), ('f', "force"), ('q', "quiet")],
    }
}

/// The short way to say it: `docker container ls` is `docker ps`.
fn shorter(first: &str, second: &str) -> Option<&'static str> {
    Some(match (first, second) {
        ("container", "ls" | "ps" | "list") => "ps",
        ("image", "ls" | "list") => "images",
        ("image", "rm" | "remove") => "rmi",
        ("container", "rm" | "remove") => "rm",
        ("container", "run") => "run",
        ("container", "exec") => "exec",
        ("container", "logs") => "logs",
        ("container", "stop") => "stop",
        ("container", "start") => "start",
        ("container", "restart") => "restart",
        ("container", "kill") => "kill",
        ("container", "stats") => "stats",
        ("container", "cp") => "cp",
        ("container", "update") => "update",
        ("container", "top") => "top",
        ("container" | "image", "inspect") => "inspect",
        ("image", "build") => "build",
        ("image", "history") => "history",
        ("image", "pull") => "pull",
        ("image", "push") => "push",
        ("image", "tag") => "tag",
        ("image", "save") => "save",
        ("image", "load") => "load",
        _ => return None,
    })
}

/// How many words of its own a command has before its arguments.
fn verb(words: &[String]) -> String {
    let two = [
        "compose", "volume", "network", "system", "builder", "buildx",
    ];
    let mut own = words.iter().skip(1).map(String::as_str);
    match (own.next(), own.next()) {
        (Some(first), Some(second)) if two.contains(&first) => format!("{first} {second}"),
        (Some(first), _) => first.to_owned(),
        _ => String::new(),
    }
}

/// The program that is asked for takes over from here: `docker run nginx` has its image.
fn hands_over(verb: &str, words: usize) -> bool {
    match verb {
        "run" | "create" | "exec" => words > 2,
        "compose run" | "compose exec" => words > 3,
        _ => false,
    }
}

pub(super) fn named(line: &mut Line, name: &str, value: &str) {
    let name = if name == "net" { "network" } else { name };
    // What is meant when nothing is said.
    let value = match name {
        "publish" => value.strip_suffix("/tcp").unwrap_or(value),
        _ => value,
    };
    line.flags
        .entry(name.into())
        .or_default()
        .insert(value.into());
}

pub(super) fn empty(dashes: &'static str) -> Line {
    Line {
        words: Vec::new(),
        flags: BTreeMap::new(),
        after: Vec::new(),
        dashes,
    }
}

/// Reads a command of Docker. Also says before which word a question for help belongs.
pub fn docker(line: &str) -> (Line, Option<usize>) {
    let mut out = empty("--");
    let all = split(line);
    let mut at = 0;
    while at < all.len() {
        let word = &all[at];
        at += 1;
        let now = verb(&out.words);
        if let Some(flag) = word.strip_prefix("--") {
            let (name, value) = match flag.split_once('=') {
                Some((name, value)) => (name, value.to_owned()),
                None if ALONE.contains(&flag) => (flag, "true".into()),
                None => {
                    at += 1;
                    (flag, all.get(at - 1).cloned().unwrap_or_default())
                }
            };
            named(&mut out, name, &value);
        } else if let Some(flags) = word.strip_prefix('-').filter(|f| !f.is_empty()) {
            let mut signs = flags.chars();
            while let Some(sign) = signs.next() {
                let Some((_, name)) = meanings(&now).iter().find(|(s, _)| *s == sign) else {
                    out.words.push(word.clone());
                    break;
                };
                if ALONE.contains(name) {
                    named(&mut out, name, "true");
                    continue;
                }
                let rest = signs.as_str();
                let value = if rest.is_empty() {
                    at += 1;
                    all.get(at - 1).cloned().unwrap_or_default()
                } else {
                    rest.strip_prefix('=').unwrap_or(rest).to_owned()
                };
                named(&mut out, name, &value);
                break;
            }
        } else {
            if word == "docker-compose" && out.words.is_empty() {
                out.words.extend(["docker".into(), "compose".into()]);
                continue;
            }
            // Nothing said about the tag means the latest.
            out.words
                .push(word.strip_suffix(":latest").unwrap_or(word).to_owned());
            if let [_, first, second] = out.words.as_slice()
                && let Some(short) = shorter(first, second)
            {
                out.words.truncate(1);
                out.words.push(short.into());
            }
            if hands_over(&verb(&out.words), out.words.len()) {
                out.after = all[at..].to_vec();
                return (out, Some(at - 1));
            }
        }
    }
    (out, None)
}

/// Reads a command of Go, or of `gofmt`. One dash or two is the same to them.
pub fn go(line: &str) -> Line {
    let mut out = empty("-");
    let mut all = split(line).into_iter();
    while let Some(word) = all.next() {
        // `GOOS=linux go build`
        if out.words.is_empty()
            && let Some((name, value)) = word.split_once('=')
        {
            named(&mut out, name, value);
            continue;
        }
        let flag = word.strip_prefix("--").or_else(|| word.strip_prefix('-'));
        if let Some(flag) = flag.filter(|f| !f.is_empty()) {
            let (name, value) = match flag.split_once('=') {
                Some((name, value)) => (name.to_owned(), value.to_owned()),
                None if ALONE_GO.contains(&flag) => (flag.to_owned(), "true".into()),
                None => (flag.to_owned(), all.next().unwrap_or_default()),
            };
            named(&mut out, &name, &value);
            continue;
        }
        out.words.push(word);
        // What follows the package is for the program.
        if out.words.len() == 3 && out.words[1] == "run" {
            out.after = all.collect();
            break;
        }
    }
    out
}

/// The question whether Docker knows a command with all its flags. It changes nothing.
pub fn ask_docker(line: &str) -> String {
    let (_, at) = docker(line);
    let mut all = split(line);
    // `docker tag` has no flags of its own, and takes one at the end for a third image.
    let tag = all.iter().take(3).position(|w| w == "tag");
    let at = tag.map(|t| t + 1).or(at).unwrap_or(all.len());
    all.insert(at, "--help".into());
    let quoted = |word: String| format!("'{}'", word.replace('\'', r"'\''"));
    all.into_iter().map(quoted).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        Line::read(a).beside(&Line::read(b)).is_empty()
    }

    #[test]
    fn docker_takes_many_ways_of_saying_it() {
        for (a, b) in [
            ("docker ps -a", "docker container ls --all"),
            ("docker images", "docker image ls"),
            (
                "docker run -d --name web -p 8080:80 nginx",
                "docker run -p=8080:80/tcp -d --name=web nginx:latest",
            ),
            (
                "docker run -it --rm busybox sh",
                "docker run --rm -t -i busybox sh",
            ),
            ("docker rm -fv web", "docker container rm -v -f web"),
            ("docker compose up -d", "docker-compose up --detach"),
            ("docker logs -f --tail 20 web", "docker logs -fn20 web"),
            (
                "docker compose -f a.yaml down -v",
                "docker compose --file a.yaml down --volumes",
            ),
        ] {
            assert!(
                same(a, b),
                "{a} | {b}: {:?} {:?}",
                Line::read(a),
                Line::read(b)
            );
        }
        for (a, b) in [
            ("docker run -p 8080:80 nginx", "docker run -p 80:8080 nginx"),
            ("docker run -d nginx", "docker run nginx -d"),
            ("docker ps", "docker ps -a"),
            ("docker stop web", "docker kill web"),
            ("docker tag a:1 b:1", "docker tag b:1 a:1"),
        ] {
            assert!(!same(a, b), "{a} | {b}");
        }
    }

    #[test]
    fn go_takes_one_dash_or_two() {
        for (a, b) in [
            ("go test -race ./...", "go test --race ./..."),
            ("go test -run TestA -v .", "go test -v -run=TestA ."),
            (
                "GOOS=linux GOARCH=arm64 go build -o app .",
                "GOARCH=arm64 GOOS=linux go build -o=app .",
            ),
        ] {
            assert!(
                same(a, b),
                "{a} | {b}: {:?} {:?}",
                Line::read(a),
                Line::read(b)
            );
        }
        assert!(!same("go run . -v", "go run -v ."));
        assert!(!same("GOOS=linux go build .", "go build ."));
        let slips = Line::read("GOOS=linux go vet -json .").beside(&Line::read("go vet ."));
        let names: Vec<_> = slips.iter().map(|s| format!("{s:?}")).collect();
        assert_eq!(names, ["Missing(\"GOOS=linux\")", "Missing(\"-json\")"]);
    }

    #[test]
    fn help_is_asked_of_docker_and_not_of_the_container() {
        assert_eq!(
            ask_docker("docker run -d nginx sh -c 'a b'"),
            "'docker' 'run' '-d' '--help' 'nginx' 'sh' '-c' 'a b'"
        );
        assert_eq!(ask_docker("docker ps -a"), "'docker' 'ps' '-a' '--help'");
        assert_eq!(
            ask_docker("docker tag a b"),
            "'docker' 'tag' '--help' 'a' 'b'"
        );
    }

    #[test]
    fn unfinished_lines_are_no_trouble() {
        for line in [
            "docker",
            "docker -",
            "docker run -p",
            "docker compose -f",
            "go",
            "go -",
            "go test -run",
            "A=b",
            "gofmt -",
        ] {
            let _ = Line::read(line);
        }
    }
}
