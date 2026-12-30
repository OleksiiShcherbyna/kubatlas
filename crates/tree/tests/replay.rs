//! Conflicts on the way, the list of a rebase, work put aside. Each case is played with the real
//! Git too, if there is one, and the files and messages have to be the same.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use kubatlas_tree::{Act, Head, Oops, Repo, Told, Way};

const SHOP: [&str; 9] = [
    "files",
    "echo 'price: 10' > shop.conf",
    "git add .",
    "git commit -m one",
    "git switch -c sale",
    "echo 'price: 8' > shop.conf",
    "git commit -am sale",
    "git switch main",
    "echo 'price: 12' > shop.conf",
];

fn shop(more: &[&str]) -> Repo {
    let lines = SHOP.iter().chain(&["git commit -am dearer"]).chain(more);
    Repo::begin(lines.copied()).unwrap()
}

/// The messages from the first to the last, and the files in the folder.
fn seen(repo: &Repo) -> (Vec<String>, BTreeMap<String, String>) {
    let (mut all, mut at) = (Vec::new(), Some(repo.at()));
    while let Some(commit) = at.and_then(|at| repo.commits.get(at)) {
        all.push(commit.message.clone());
        at = commit.parents.first().copied();
    }
    let files = repo.files.as_ref().map(|f| f.folder.clone());
    (all, files.unwrap_or_default())
}

/// The same lines in a real repository. `C3` has to be written as a real word there.
fn real(place: &Path, lines: &[&str]) -> (Vec<String>, BTreeMap<String, String>) {
    std::fs::create_dir_all(place).unwrap();
    let run = |line: &str| {
        let out = Command::new("sh")
            .args(["-c", line])
            .current_dir(place)
            .env("GIT_AUTHOR_NAME", "x")
            .env("GIT_AUTHOR_EMAIL", "x@example.org")
            .env("GIT_COMMITTER_NAME", "x")
            .env("GIT_COMMITTER_EMAIL", "x@example.org")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_EDITOR", "true")
            // On Windows Git would change the ends of the lines.
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "core.autocrlf")
            .env("GIT_CONFIG_VALUE_0", "false")
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run("git init -q -b main");
    for line in lines {
        run(line);
    }
    let log = run("git log --first-parent --format=%s");
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(place).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            files.insert(name, std::fs::read_to_string(&path).unwrap());
        }
    }
    (log.lines().map(str::to_owned).collect(), files)
}

#[test]
fn it_ends_as_the_real_git_does() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let start = SHOP.iter().skip(1).chain(&["git commit -am dearer"]);
    let start: Vec<&str> = start.copied().collect();
    let cases: [&[&str]; 9] = [
        &[
            "git switch sale",
            "git rebase main",
            "echo 'price: 9' > shop.conf",
            "git add shop.conf",
            "git rebase --continue",
        ],
        &["git switch sale", "git rebase main", "git rebase --abort"],
        &["git switch sale", "git rebase main", "git rebase --skip"],
        &[
            "git cherry-pick sale",
            "git checkout --theirs shop.conf",
            "git add shop.conf",
            "git cherry-pick --continue",
        ],
        &["git cherry-pick sale", "git cherry-pick --abort"],
        &[
            "echo 'price: 13' > shop.conf",
            "git stash",
            "echo open > hours",
            "git add hours",
            "git commit -m hours",
            "git stash pop",
        ],
        &[
            "echo 'price: 13' > shop.conf",
            "echo x > new",
            "git stash -u",
        ],
        &["echo x > new", "git switch sale", "git switch main"],
        &[
            "git switch -c other HEAD~1",
            "echo 1 > a",
            "git add a",
            "git commit -m a",
            "echo 2 > b",
            "git add b",
            "git commit -m b",
            "git switch main",
            "git merge --squash other",
            "git commit -m both",
        ],
    ];
    let home = std::env::temp_dir().join(format!("kubatlas-tree-{}", std::process::id()));
    for (nth, case) in cases.iter().enumerate() {
        let mut repo = shop(&[]);
        for line in *case {
            repo.run(line).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        }
        let lines: Vec<&str> = start.iter().chain(*case).copied().collect();
        let place = home.join(nth.to_string());
        assert_eq!(seen(&repo), real(&place, &lines), "{case:?}");
        std::fs::remove_dir_all(&place).unwrap();
    }
    let _ = std::fs::remove_dir(&home);
}

#[test]
fn a_rebase_stops_and_goes_on() {
    let mut repo = shop(&["git switch sale"]);
    let was = repo.at();
    let said = repo.run("git rebase main").unwrap();
    assert_eq!(said.told, [Told::Clashed("shop.conf".into())]);
    assert!(matches!(
        repo.clash.as_ref().unwrap().way,
        Way::Rebase(Act::Pick, _)
    ));
    assert_eq!(repo.branches["sale"], was, "the branch waits until the end");
    assert!(matches!(repo.head, Head::Commit(_)));
    let early = repo.run("git rebase --continue");
    assert_eq!(early, Err(Oops::Unsettled("shop.conf".into())));
    assert_eq!(repo.run("git merge --abort"), Err(Oops::MidMerge));
    assert_eq!(repo.run("git stash"), Err(Oops::MidMerge));
    for line in [
        "git checkout --theirs shop.conf",
        "git add .",
        "git rebase --continue",
    ] {
        repo.run(line).unwrap();
    }
    assert_eq!(repo.head, Head::Branch("sale".into()));
    assert_eq!(
        repo.files.as_ref().unwrap().folder["shop.conf"],
        "price: 8\n"
    );
}

#[test]
fn a_list_joins_drops_and_turns_round() {
    let start = [
        "git commit -m a",
        "git commit -m b",
        "git commit -m c",
        "git commit -m d",
    ];
    let mut repo = Repo::begin(start).unwrap();
    assert_eq!(repo.run("git rebase -i C1").unwrap().told, [Told::Listed]);
    assert_eq!(repo.run("git commit"), Err(Oops::Editing));
    repo.run("squash C2").unwrap();
    assert_eq!(repo.run(":wq"), Err(Oops::NothingAbove));
    for line in ["pick C2", "fixup C3", "drop C4", "up C5", ":wq"] {
        repo.run(line).unwrap();
    }
    // The list is now: a, b melted into it, d, and c is gone.
    let (log, _) = seen(&repo);
    assert_eq!(log, ["d", "a", "first commit"]);

    let mut repo = Repo::begin(start).unwrap();
    for line in ["git rebase -i C1", "squash C3", "squash C4", ":wq"] {
        repo.run(line).unwrap();
    }
    assert_eq!(seen(&repo).0, ["d", "a + b + c", "first commit"]);
    // No half made commit is left lying about.
    assert_eq!(repo.here.len(), 5 + 2);
    let left = repo.run("git rebase -i HEAD~1").unwrap();
    assert_eq!(left.told, [Told::Listed]);
    let before = repo.at();
    repo.run(":wq").unwrap();
    assert_eq!(repo.at(), before, "nothing was changed, nothing is new");
}

#[test]
fn work_is_put_aside_and_comes_back() {
    let mut repo = shop(&[]);
    assert_eq!(repo.run("git stash"), Err(Oops::NothingToStash));
    assert_eq!(repo.run("git stash pop"), Err(Oops::NoStash));
    repo.run("echo 'price: 13' > shop.conf").unwrap();
    // The other branch has the file otherwise, so Git does not let you go.
    assert_eq!(
        repo.run("git switch sale"),
        Err(Oops::InTheWay("shop.conf".into()))
    );
    assert_eq!(repo.run("git stash").unwrap().told, [Told::Stashed(1)]);
    repo.run("git switch sale").unwrap();
    let said = repo.run("git stash pop").unwrap();
    assert_eq!(said.told, [Told::Clashed("shop.conf".into())]);
    assert_eq!(repo.stash.len(), 1, "it is kept");
    repo.run("git checkout --theirs shop.conf").unwrap();
    repo.run("git add .").unwrap();
    assert_eq!(repo.clash, None);
    repo.run("git stash drop").unwrap();
    assert!(repo.stash.is_empty());
}

#[test]
fn blame_names_the_commit_of_each_line() {
    let mut repo = shop(&["echo 'open: 8' >> shop.conf", "git commit -am hours"]);
    let said = repo.run("git blame shop.conf").unwrap();
    assert_eq!(
        said.lines,
        ["C3 (dearer) 1) price: 12", "C4 (hours) 2) open: 8"]
    );
}
