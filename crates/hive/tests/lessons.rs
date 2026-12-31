//! The steps in the small cluster can be done, and nothing is praised too early.
#![allow(clippy::expect_used)]

use kubatlas_content::Lesson;
use kubatlas_content::lesson::Tree;
use kubatlas_hive::{Cluster, Note};

fn levels() -> Vec<(String, Tree)> {
    let lessons = Lesson::built_in().into_iter();
    let lessons = lessons.filter_map(|l| Some((l.id, l.tree?)));
    let tasks = Tree::of_tasks().into_iter().map(|t| (t.task.clone(), t));
    lessons.chain(tasks).filter(|(_, t)| t.hive).collect()
}

fn lines(all: &[String]) -> impl Iterator<Item = &str> {
    all.iter().map(String::as_str)
}

#[test]
fn every_step_can_be_done() {
    let mut wrong = Vec::new();
    for (id, tree) in levels() {
        let mut it = Cluster::begin(lines(&tree.start)).unwrap_or_else(|e| panic!("{id}: {e}"));
        for (nth, step) in tree.steps.iter().enumerate() {
            it.meanwhile(lines(&step.meanwhile))
                .unwrap_or_else(|e| panic!("{id}: {e}"));
            let before = it.clone();
            let mut said = kubatlas_hive::Said::default();
            for line in &step.way {
                said = it.run(line);
                it.settle();
                let known = !matches!(said.note, Some(Note::Unknown(_) | Note::Missing(_)));
                if !known {
                    let pods: Vec<_> = it.pods.iter().map(|p| &p.name).collect();
                    wrong.push(format!("{id} {nth}: {line}: {:?} {pods:?}", said.lines));
                }
            }
            let looks = it.like(&before);
            if looks && said.lines.is_empty() {
                wrong.push(format!("{id} {nth}: nothing happens and nothing is said"));
            }
            // Whoever has done nothing is not done.
            if before.like(&it) && before.says_like(&it) {
                wrong.push(format!("{id} {nth}: done before it is begun"));
            }
            // Where a command fails, the words have to be about that.
            if !said.ok && looks {
                println!("{id} {nth}: {:?}", said.lines);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What is offered to be pressed is known, wherever it is pressed.
#[test]
fn everything_offered_is_known() {
    let mut wrong = Vec::new();
    for (id, tree) in levels() {
        let mut it = Cluster::begin(lines(&tree.start)).expect("a machine");
        for step in &tree.steps {
            let _ = it.meanwhile(lines(&step.meanwhile));
            let mut goal = it.clone();
            for line in &step.way {
                goal.run(line);
                goal.settle();
            }
            let spots = it.spots();
            let mut all: Vec<String> = spots.iter().flat_map(|s| it.offers(s, &goal)).collect();
            all.extend(it.at_hand(&goal));
            for (a, b) in spots.iter().flat_map(|a| spots.iter().map(move |b| (a, b))) {
                all.extend(it.carried(a, b));
            }
            for line in all {
                let said = it.clone().run(&line);
                if matches!(said.note, Some(Note::Unknown(_))) {
                    wrong.push(format!("{id}: {line}: {:?}", said.lines));
                }
            }
            it = goal;
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
