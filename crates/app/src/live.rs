//! A whole practice exam, sat through the window in a real cluster. Only for a machine that is
//! thrown away afterwards and carries the mark of a lab: the checks on GitHub.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use kubatlas_lab::{Host, Lab, Local, State};

use crate::app::{App, LIVE, LabState, Message, Page, Phase, Ready};
use crate::pictures::{click, fresh};

/// Presses what carries this name.
fn press(app: &mut App, name: &str) {
    let message = click(app, name);
    drop(app.update(message));
}

/// Lets the threads of the window go on until it is as wanted.
fn until(
    app: &mut App,
    told: &mpsc::Receiver<Message>,
    what: &str,
    minutes: u64,
    done: impl Fn(&App) -> bool,
) {
    let start = Instant::now();
    while !done(app) {
        assert!(
            start.elapsed() < Duration::from_secs(minutes * 60),
            "{what}"
        );
        if let Ok(message) = told.recv_timeout(Duration::from_secs(1)) {
            drop(app.update(message));
            // Whatever comes in, the window can be drawn.
            let _ = crate::pictures::found(app, "Kubatlas");
        }
    }
    println!("window: {what} after {} s", start.elapsed().as_secs());
}

#[test]
#[ignore = "only on a machine that is thrown away"]
fn a_whole_exam() {
    assert_eq!(Local.state().ok(), Some(State::Running), "not a lab");
    let (tell, mut heard) = tokio::sync::mpsc::channel(64);
    *LIVE.lock().unwrap() = Some(tell);
    let (pass, told) = mpsc::channel();
    std::thread::spawn(move || {
        while let Some(message) = heard.blocking_recv() {
            if pass.send(message).is_err() {
                break;
            }
        }
    });
    let lab = Lab::new(Local);
    let mut app = fresh();
    app.lab_state = LabState::Running;

    press(&mut app, "Practice exam");
    assert_eq!(app.page, Page::ExamIntro);
    press(&mut app, "Begin");
    until(&mut app, &told, "the first task", 10, |app| {
        app.sitting.as_ref().unwrap().phase == Phase::Ready
    });
    press(&mut app, "Start the clock");
    assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Running);
    let sitting = app.sitting.as_ref().unwrap();
    assert_eq!(sitting.works[sitting.at].ready, Ready::Yes);
    let count = sitting.works.len();
    until(&mut app, &told, "all tasks", 30, |app| {
        let sitting = app.sitting.as_ref().unwrap();
        sitting.works.iter().all(|w| w.ready != Ready::Not)
    });
    let works = app.sitting.as_ref().unwrap().works.iter();
    let broken = works.filter(|w| w.ready == Ready::Failed);
    let broken: Vec<_> = broken.map(|w| w.task.id.clone()).collect();
    assert!(broken.is_empty(), "not prepared: {broken:?}");

    // Every fourth task is left alone.
    let left = |i: usize| i % 4 == 3;
    for i in 0..count {
        drop(app.update(Message::Turn(i)));
        let task = app.sitting.as_ref().unwrap().works[i].task.clone();
        if left(i) {
            continue;
        }
        let script = format!(
            "export KUBECONFIG=/etc/rancher/k3s/k3s.yaml\nset -e\n{}",
            task.solution
        );
        let out = lab.exec(&script, Duration::from_secs(240));
        let out = out.unwrap_or_else(|e| panic!("{}: {e}", task.id));
        assert_eq!(out.code, 0, "{}: {}", task.id, out.last_words());
    }
    println!("window: solved");
    // What was changed needs a moment to be running everywhere.
    std::thread::sleep(Duration::from_secs(45));

    press(&mut app, "Finish");
    assert_eq!(app.sitting.as_ref().unwrap().phase, Phase::Asking);
    drop(app.update(Message::Grade));
    until(&mut app, &told, "the result", 10, |app| {
        matches!(app.sitting.as_ref().unwrap().phase, Phase::Done(_))
    });
    let sitting = app.sitting.as_ref().unwrap();
    let mut wrong = Vec::new();
    for (i, work) in sitting.works.iter().enumerate() {
        let (id, points) = (&work.task.id, work.points());
        let tried = app.progress.tasks.contains_key(id);
        println!("window: {id} {} of {}", points.earned, points.total);
        if tried {
            wrong.push(format!("{id}: an exam counts as practice"));
        }
        if left(i) && points.earned > 0 {
            wrong.push(format!("{id}: untouched, and yet it counts"));
        }
        if !left(i) && points.earned < points.total {
            wrong.push(format!(
                "{id}: solved, {} of {}",
                points.earned, points.total
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(app.progress.exams.len(), 1);
    println!("window: {}%", app.progress.exams[0].percent);
}
