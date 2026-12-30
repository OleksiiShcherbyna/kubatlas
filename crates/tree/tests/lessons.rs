//! The trees of the lessons can be done, and every step asks for something new.

use kubatlas_content::Lesson;
use kubatlas_tree::{Oops, Repo};

#[test]
fn every_step_of_every_tree_can_be_done() {
    let mut count = 0;
    for lesson in Lesson::built_in() {
        let (id, Some(tree)) = (&lesson.id, &lesson.tree) else {
            continue;
        };
        count += 1;
        let start = tree.start.iter().map(String::as_str);
        let mut repo = Repo::begin(start).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        for step in &tree.steps {
            repo.meanwhile(step.meanwhile.iter().map(String::as_str))
                .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let before = repo.clone();
            for (nth, line) in step.way.iter().enumerate() {
                // Nothing is done too early, so nobody is praised half way.
                let test = line == "./test.sh";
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
    assert!(count >= 10);
}

fn goal(before: &Repo, way: &[String]) -> Repo {
    let mut repo = before.clone();
    for line in way {
        repo.run(line).unwrap_or_else(|e| panic!("{line}: {e:?}"));
    }
    repo
}
