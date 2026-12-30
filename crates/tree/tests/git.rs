//! The small Git against what the real one does.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use kubatlas_tree::{Head, Oops, Plan, Repo, Told};

fn after(lines: &[&str]) -> Repo {
    Repo::begin(lines.iter().copied()).unwrap_or_else(|e| panic!("{lines:?}: {e:?}"))
}

#[test]
fn a_branch_that_only_went_on_is_moved_forward() {
    let mut repo = after(&[
        "git switch -c fix",
        "git commit",
        "git commit",
        "git switch main",
    ]);
    let said = repo.run("git merge fix").unwrap();
    assert_eq!(
        said.told,
        [Told::Forward {
            branch: "main".into(),
            by: 2
        }]
    );
    assert_eq!(repo.branches["main"], repo.branches["fix"]);
    assert_eq!(repo.commits.len(), 3);
    assert_eq!(repo.run("git merge fix").unwrap().told, [Told::UpToDate]);
}

#[test]
fn two_sides_make_a_merge() {
    let fork = [
        "git switch -c fix",
        "git commit",
        "git switch main",
        "git commit",
    ];
    let mut repo = after(&fork);
    repo.run("git merge fix").unwrap();
    assert_eq!(repo.commits[repo.at()].parents, [2, 1]);
    assert_eq!(repo.find("HEAD^2"), Some(1));
    assert_eq!(repo.find("HEAD~2"), Some(0));
    repo.run("git branch -d fix").unwrap();
    let mut other = after(&fork);
    let no = other.run("git branch -d fix");
    assert_eq!(no, Err(Oops::NotMerged("fix".into())));
    other.run("git branch -D fix").unwrap();
    assert!(!other.alive().contains(&1), "nothing leads to it any more");
}

#[test]
fn a_rebase_copies_and_the_old_ones_stay_in_the_diary() {
    let mut repo = after(&[
        "git switch -c fix",
        "git commit",
        "git commit",
        "git switch main",
        "git commit",
        "git switch fix",
    ]);
    let said = repo.run("git rebase main").unwrap();
    assert_eq!(said.told, [Told::Copied { count: 2, onto: 3 }]);
    assert_eq!(repo.name(repo.at()), "C3'");
    assert_eq!(repo.find("HEAD@{1}"), Some(2));
    assert!(!repo.alive().contains(&2));
    let plan = Plan::of(&repo);
    assert!(plan.node(2).is_some_and(|n| n.lost));
    assert_eq!(
        repo.run("git log --oneline main..fix").unwrap().lines.len(),
        2
    );
}

#[test]
fn what_was_thrown_away_comes_back() {
    let mut repo = after(&["git commit", "git commit"]);
    let before = repo.clone();
    repo.run("git reset --hard HEAD~2").unwrap();
    assert_eq!(repo.at(), 0);
    repo.run("git reset --hard HEAD@{1}").unwrap();
    assert!(repo.like(&before));
}

#[test]
fn a_mistake_changes_nothing() {
    let mut repo = after(&["git commit"]);
    let before = repo.clone();
    for line in [
        "git merge nobody",
        "git switch C1",
        "git push",
        "git branch main",
        "git branch -d main",
        "git frobnicate",
        "git commit --frob",
        "kubectl get pods",
        "git reset HEAD~9",
        "git bisect good",
        "git",
        "git merge",
        "git show HEAD@{99}",
        "git reset HEAD@{99}",
        "git log '",
        "git commit -m",
    ] {
        let said = repo.run(line);
        if !matches!(line, "git log '" | "git commit -m") {
            assert!(said.is_err(), "{line}");
            assert_eq!(repo, before, "{line}");
        }
    }
    assert_eq!(repo.run("   ").unwrap().told, []);
}

#[test]
fn the_server_refuses_what_would_lose_work() {
    let mut repo = after(&["git clone", "others main 1", "git commit"]);
    assert_eq!(repo.run("git push"), Err(Oops::Rejected));
    assert_eq!(repo.run("git push --force-with-lease"), Err(Oops::Stale));
    let mut merged = repo.clone();
    merged.run("git pull").unwrap();
    assert_eq!(merged.commits[merged.at()].parents.len(), 2);
    repo.run("git pull --rebase").unwrap();
    assert_eq!(repo.run("git push").unwrap().told, [Told::Pushed(1)]);
    assert_eq!(repo.server.as_ref().unwrap()["main"], repo.at());
    assert_eq!(repo.remotes["main"], repo.at());
}

#[test]
fn nobody_sees_the_work_of_others_before_a_fetch() {
    let mut repo = after(&["git clone", "others main 2"]);
    assert_eq!(Plan::of(&repo).nodes.len(), 1);
    assert_eq!(Plan::server(&repo).unwrap().nodes.len(), 3);
    assert_eq!(repo.run("git fetch").unwrap().told, [Told::Fetched(2)]);
    assert_eq!((repo.at(), Plan::of(&repo).nodes.len()), (0, 3));
}

#[test]
fn a_file_goes_through_three_places() {
    let mut repo = after(&["files"]);
    assert_eq!(repo.run("git commit -m x"), Err(Oops::NothingStaged));
    repo.run("echo 'price: 10' > shop.conf").unwrap();
    assert_eq!(
        repo.run("git status --short").unwrap().lines[1],
        "?? shop.conf"
    );
    repo.run("git add shop.conf").unwrap();
    repo.run("git commit -m 'The shop'").unwrap();
    assert_eq!((repo.commits.len(), repo.commits[0].parents.len()), (1, 0));
    repo.run("echo 'price: 20'>shop.conf").unwrap();
    assert_eq!(repo.run("cat shop.conf").unwrap().lines, ["price: 20"]);
    assert_eq!(
        repo.run("git diff").unwrap().lines[1..],
        ["-price: 10", "+price: 20"]
    );
    repo.run("git add .").unwrap();
    repo.run("echo hours >> shop.conf").unwrap();
    assert_eq!(
        repo.run("cat shop.conf").unwrap().lines,
        ["price: 20", "hours"]
    );
    assert_eq!(repo.run("git status").unwrap().lines[1], "MM shop.conf");
    repo.run("git restore --staged shop.conf").unwrap();
    repo.run("git restore shop.conf").unwrap();
    assert_eq!(repo.run("cat shop.conf").unwrap().lines, ["price: 10"]);
    repo.run("echo secret > app.log").unwrap();
    repo.run("echo '*.log' > .gitignore").unwrap();
    repo.run("git add .").unwrap();
    assert!(!repo.files.as_ref().unwrap().index.contains_key("app.log"));
}

#[test]
fn the_search_finds_the_broken_one() {
    let mut six = vec!["git commit"; 6];
    six.push("broken C5");
    let mut repo = after(&six);
    repo.run("git bisect start HEAD C1").unwrap();
    let mut steps = 0;
    while repo.search.as_ref().is_some_and(|s| s.found.is_none()) {
        let failed = repo.run("./test.sh").unwrap().lines == ["FAILED"];
        let line = if failed {
            "git bisect bad"
        } else {
            "git bisect good"
        };
        repo.run(line).unwrap();
        steps += 1;
        assert!(steps < 5);
    }
    assert_eq!(repo.search.as_ref().unwrap().found, repo.find("C5"));
    repo.run("git bisect reset").unwrap();
    assert_eq!(repo.head, Head::Branch("main".into()));
    repo.run("git bisect start HEAD C1").unwrap();
    let said = repo.run("git bisect run ./test.sh").unwrap();
    assert_eq!(said.told, [Told::Found(4)]);
}

#[test]
fn another_way_to_the_same_tree_counts() {
    let a = after(&["git branch fix", "git switch fix", "git commit"]);
    let b = after(&["git switch -c fix", "git commit -m 'something else'"]);
    assert!(a.like(&b));
    assert!(!a.like(&after(&["git commit", "git switch -c fix"])));
    // The order in which two sides were made does not count.
    let c = after(&[
        "git switch -c fix",
        "git commit",
        "git switch main",
        "git commit",
    ]);
    let d = after(&[
        "git branch fix",
        "git commit",
        "git switch fix",
        "git commit",
        "git switch main",
    ]);
    assert!(c.like(&d));
}

#[test]
fn nothing_stands_on_anything_else() {
    let mut repo = after(&["git clone", "others main 1"]);
    for line in [
        "git commit",
        "git switch -c a",
        "git commit",
        "git commit",
        "git switch main",
        "git commit",
        "git merge a",
        "git switch a",
        "git commit",
        "git rebase main",
        "git switch main",
        "git reset --hard HEAD~3",
        "git commit",
        "git commit --amend",
        "git pull",
        "git revert HEAD~1",
        "git cherry-pick a",
        "git switch --detach HEAD~2",
        "git commit",
        "git commit",
        "git switch -",
        "git switch main",
        "git push",
    ] {
        repo.run(line).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        for plan in [Plan::of(&repo), Plan::server(&repo).unwrap()] {
            let mut cells: Vec<_> = plan.nodes.iter().map(|n| (n.column, n.lane)).collect();
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), plan.nodes.len(), "{line}");
            for node in &plan.nodes {
                for parent in &node.parents {
                    let parent = plan.node(*parent).expect("a parent is always shown");
                    assert!(parent.column < node.column, "{line}");
                }
            }
        }
        // The branch everybody looks for first stays at the top.
        let main = Plan::of(&repo).node(repo.branches["main"]).unwrap().lane;
        assert!(main <= 1, "{line}: {main}");
    }
}
