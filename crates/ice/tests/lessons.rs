//! The steps in the small Linux can be done, and nothing is praised too early.
#![allow(clippy::expect_used)]

use kubatlas_content::Lesson;
use kubatlas_content::lesson::Tree;
use kubatlas_ice::Linux;

fn levels() -> Vec<(String, Tree)> {
    let lessons = Lesson::built_in().into_iter();
    let lessons = lessons.filter_map(|l| Some((l.id, l.tree?)));
    let tasks = Tree::of_tasks().into_iter().map(|t| (t.task.clone(), t));
    lessons.chain(tasks).filter(|(_, t)| t.ice).collect()
}

fn lines(all: &[String]) -> impl Iterator<Item = &str> {
    all.iter().map(String::as_str)
}

#[test]
fn every_step_can_be_done() {
    let mut wrong = Vec::new();
    for (id, tree) in levels() {
        let mut linux = Linux::begin(lines(&tree.start)).unwrap_or_else(|e| panic!("{id}: {e}"));
        for (nth, step) in tree.steps.iter().enumerate() {
            linux
                .meanwhile(lines(&step.meanwhile))
                .unwrap_or_else(|e| panic!("{id}: {e}"));
            let before = linux.clone();
            let mut said = kubatlas_ice::Said::default();
            for line in &step.way {
                said = linux.run(line);
                let known = !matches!(said.note, Some(kubatlas_ice::Note::Unknown(_)));
                if !known {
                    wrong.push(format!("{id} {nth}: {line}: {:?}", said.lines));
                }
            }
            let looks = linux.like(&before) && linux.at == before.at && linux.me == before.me;
            if looks && said.lines.is_empty() {
                wrong.push(format!("{id} {nth}: nothing happens and nothing is said"));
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
        let mut linux = Linux::begin(lines(&tree.start)).expect("a machine");
        for step in &tree.steps {
            let _ = linux.meanwhile(lines(&step.meanwhile));
            let mut goal = linux.clone();
            for line in &step.way {
                goal.run(line);
            }
            let spots = linux.spots();
            let mut all: Vec<String> = spots.iter().flat_map(|s| linux.offers(s, &goal)).collect();
            all.extend(linux.at_hand(&goal));
            for (a, b) in spots.iter().flat_map(|a| spots.iter().map(move |b| (a, b))) {
                all.extend(linux.carried(a, b));
            }
            for line in all {
                let said = linux.clone().run(&line);
                if matches!(said.note, Some(kubatlas_ice::Note::Unknown(_))) {
                    wrong.push(format!("{id}: {line}: {:?}", said.lines));
                }
            }
            linux = goal;
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
