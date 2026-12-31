//! The trees of the lessons can be done, and every step asks for something new.

#![allow(clippy::expect_used)]

use kubatlas_content::Lesson;
use kubatlas_content::lesson::Tree;
use kubatlas_tree::{Oops, Repo, Target};

/// Those of the lessons, and those that stand for a task.
fn trees() -> Vec<(String, Tree)> {
    let lessons = Lesson::built_in().into_iter();
    let lessons =
        lessons.filter_map(|l| Some((l.id, l.tree.filter(|t| !t.ice && !t.dock && !t.hive)?)));
    let tasks = Tree::of_tasks()
        .into_iter()
        .filter(|t| !t.ice && !t.dock && !t.hive)
        .map(|t| (t.task.clone(), t));
    lessons.chain(tasks).collect()
}

#[test]
fn every_step_of_every_tree_can_be_done() {
    let mut count = 0;
    for (id, tree) in &trees() {
        count += 1;
        let start = tree.start.iter().map(String::as_str);
        let mut repo = Repo::begin(start).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        for step in &tree.steps {
            repo.meanwhile(step.meanwhile.iter().map(String::as_str))
                .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let before = repo.clone();
            for (nth, line) in step.way.iter().enumerate() {
                // Nothing is done too early, so nobody is praised half way.
                let test = line == "./test.sh" || line.starts_with("git blame");
                repo.run(line)
                    .unwrap_or_else(|e: Oops| panic!("{id}: {line}: {e:?}"));
                let done = nth + 1 == step.way.len();
                assert!(
                    done || test || !repo.like(&goal(&before, &step.way)),
                    "{id}: {line}"
                );
            }
            assert!(!repo.like(&before), "{id}: {:?} changes nothing", step.way);
        }
    }
    assert_eq!(count, 15 + 30);
}

fn goal(before: &Repo, way: &[String]) -> Repo {
    let mut repo = before.clone();
    for line in way {
        repo.run(line).unwrap_or_else(|e| panic!("{line}: {e:?}"));
    }
    repo
}

/// Nobody has to type: for each command there is something to press that does the same.
#[test]
fn every_step_can_be_done_by_hand() {
    let mut missing = Vec::new();
    for (id, tree) in &trees() {
        let mut repo = Repo::begin(tree.start.iter().map(String::as_str)).expect("a beginning");
        for step in &tree.steps {
            repo.meanwhile(step.meanwhile.iter().map(String::as_str))
                .expect("work of others");
            let goal = goal(&repo, &step.way);
            for line in &step.way {
                let mut next = repo.clone();
                next.run(line).expect("a step");
                let targets = repo.targets();
                let offers = targets.iter().flat_map(|t| repo.offers(t, &goal));
                let same = |offer: &String| {
                    let mut other = repo.clone();
                    offer == line || (other.run(offer).is_ok() && other.like(&next))
                };
                if !offers.chain(repo.at_hand(&goal)).any(|o| same(&o)) {
                    missing.push(format!("{id}: {line}"));
                }
                repo = next;
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// What the board offers is never something the small Git does not know.
#[test]
fn nothing_is_offered_that_does_not_exist() {
    for (id, tree) in &trees() {
        let mut repo = Repo::begin(tree.start.iter().map(String::as_str)).expect("a beginning");
        for step in &tree.steps {
            let _ = repo.meanwhile(step.meanwhile.iter().map(String::as_str));
            let goal = goal(&repo, &step.way);
            for line in &step.way {
                let targets = repo.targets();
                let mut lines = repo.at_hand(&goal);
                lines.extend(targets.iter().flat_map(|t| repo.offers(t, &goal)));
                for (a, b) in targets
                    .iter()
                    .flat_map(|a| targets.iter().map(move |b| (a, b)))
                {
                    lines.extend(repo.carried(a, b));
                }
                for offer in lines {
                    let said = repo.clone().run(&offer);
                    let strange = matches!(
                        said,
                        Err(Oops::Unknown(_) | Oops::NoSuch(_) | Oops::Needs(_) | Oops::Exists(_))
                    );
                    assert!(!strange, "{}: {offer}: {said:?}", id);
                }
                repo.run(line).expect("a step");
            }
        }
    }
}

#[test]
fn what_is_carried_becomes_a_command() {
    let lines = [
        "git switch -c fix",
        "git commit",
        "git switch main",
        "git commit",
    ];
    let repo = Repo::begin(lines).expect("a beginning");
    let branch = |name: &str| Target::Branch(name.into());
    let say = |a: Target, b: Target| repo.carried(&a, &b);
    assert_eq!(
        say(branch("fix"), branch("main")).as_deref(),
        Some("git merge fix")
    );
    assert_eq!(
        say(branch("main"), branch("fix")).as_deref(),
        Some("git rebase fix")
    );
    assert_eq!(
        say(Target::Head, branch("fix")).as_deref(),
        Some("git switch fix")
    );
    assert_eq!(
        say(Target::Commit(1), Target::Head).as_deref(),
        Some("git cherry-pick C2")
    );
    assert_eq!(
        say(branch("main"), Target::Commit(0)).as_deref(),
        Some("git reset --hard C1")
    );
    assert_eq!(say(branch("main"), Target::Head), None);
}
