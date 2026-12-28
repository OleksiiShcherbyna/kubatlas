//! The pages as pictures, to look at by eye, for the README and for the icon.
//!
//! `PICTURES=/tmp/k cargo test -p kubatlas -- --ignored`

use std::path::Path;
use std::time::{Duration, Instant};

use iced::{Element, Fill, Size, Theme};
use kubatlas_content::{Language, Library, Seed};
use kubatlas_grader::{Outcome, Report, Said, Verdict};
use kubatlas_lab::Shell;

use crate::app::{App, LabState, Message, Page, Stage, Tab, Work};
use crate::shell::Terminal;

fn shoot<'a>(view: impl Into<Element<'a, Message>>, theme: &Theme, size: Size, path: &Path) {
    crate::load_font();
    // What pops up is already there.
    crate::smooth::keep_still(true);
    let settings = iced::Settings {
        default_font: crate::ONEST,
        ..iced::Settings::default()
    };
    let mut ui = iced_test::Simulator::with_size(settings, size, view);
    let shot = ui.snapshot(theme).expect("draw");
    assert!(shot.matches_image(path).expect("write"));
}

fn page(app: &mut App, name: &str) {
    // Everything has arrived.
    app.frame = Instant::now() + Duration::from_secs(5);
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    let path = Path::new(&out).join(name);
    shoot(
        app.view(),
        &crate::theme::theme(app.dark),
        Size::new(1400.0, 880.0),
        &path,
    );
}

/// The same page in the smallest window, a middling and a large one.
fn sizes(app: &mut App, name: &str) {
    app.frame = Instant::now() + Duration::from_secs(5);
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    for (width, height) in [(960.0, 620.0), (1080.0, 760.0), (1920.0, 1080.0)] {
        let path = Path::new(&out).join(name.replace(".png", &format!("-{width}.png")));
        shoot(
            app.view(),
            &crate::theme::theme(app.dark),
            Size::new(width, height),
            &path,
        );
    }
}

fn with_terminal(app: &mut App) {
    app.lab_state = LabState::Running;
    let script = r##"
p() { printf '\033[32mubuntu@controlplane\033[0m:\033[34m~\033[0m$ %s\n' "$1"; }
p 'k -n bazaar get pods --show-labels'
printf 'NAME                       READY   STATUS    RESTARTS   AGE   LABELS\n'
printf 'counter-6d8f7c9b54-4kqzt   1/1     Running   0          2m    app=counter,tier=web\n'
printf 'counter-6d8f7c9b54-xw9rp   1/1     Running   0          2m    app=counter,tier=web\n'
p 'k -n bazaar get endpointslices'
printf 'NAME            ADDRESSTYPE   PORTS     ENDPOINTS   AGE\n'
printf 'counter-7hk2d   IPv4          \033[33m<unset>\033[0m   \033[33m<unset>\033[0m     2m\n'
p 'k -n bazaar describe service counter | grep Selector'
printf 'Selector:          app=counter,tier=\033[31mfrontend\033[0m\n'
p 'k -n bazaar edit service counter'
printf 'service/counter edited\n'
printf '\033[32mubuntu@controlplane\033[0m:\033[34m~\033[0m$ '
sleep 30"##;
    let shell = Shell {
        program: "sh".into(),
        args: vec!["-c".into(), script.into()],
    };
    let mut terminal = Terminal::open(1, shell, 14).expect("a shell");
    drop(
        terminal.update(crate::shell::Message::Event(term_ui::Message::Resize {
            cols: 90,
            rows: 42,
        })),
    );
    std::thread::sleep(Duration::from_millis(400));
    drop(terminal.update(crate::shell::Message::Redraw(1)));
    app.terminal = Some(terminal);
}

/// One test for each language, so that they are drawn side by side.
#[test]
#[ignore = "writes files; run by hand"]
fn english() {
    pictures("en", Language::English, true);
}

#[test]
#[ignore = "writes files; run by hand"]
fn english_by_day() {
    pictures("day", Language::English, false);
}

#[test]
#[ignore = "writes files; run by hand"]
fn ukrainian() {
    pictures("uk", Language::Ukrainian, false);
}

#[test]
#[ignore = "writes files; run by hand"]
fn russian() {
    pictures("ru", Language::Russian, true);
}

fn pictures(code: &str, language: Language, dark: bool) {
    let library = Library::built_in().expect("tasks");
    let seed = Seed("atlas".into());
    let storefront = library
        .get("cka-quiet-storefront")
        .expect("the task")
        .clone();
    let mut app = App::with(library);
    {
        let name = |what: &str| format!("{code}-{what}.png");
        app.language = language;
        app.dark = dark;
        app.exam = "cka".into();
        app.progress.checked("cka-friday-release", 100, 1);
        app.progress.checked("cka-crowded-team", 60, 1);
        app.page = Page::Practice;
        app.lab_state = LabState::Running;
        page(&mut app, &name("practice"));
        sizes(&mut app, &name("practice"));

        with_terminal(&mut app);
        app.work = Some(Work::new(&storefront, &seed, language));
        app.page = Page::Task;
        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Working;
        work.began = Some(100);
        app.now = 243;
        page(&mut app, &name("task"));
        sizes(&mut app, &name("task"));

        let work = app.work.as_mut().expect("just opened");
        let verdicts = [
            Verdict::Passed,
            Verdict::Failed {
                wanted: Said::Answer("Welcome to the shop".into()),
                found: Said::Raw("curl: (7) Failed to connect to 10.43.71.8 port 8000".into()),
                why: String::new(),
            },
            Verdict::Passed,
        ];
        work.report = Some(Report {
            outcomes: work
                .task
                .checks
                .iter()
                .zip(verdicts)
                .map(|(check, verdict)| Outcome {
                    name: check.name.clone(),
                    points: check.points,
                    verdict,
                })
                .collect(),
        });
        work.tab = Tab::Result;
        page(&mut app, &name("result"));
        sizes(&mut app, &name("result"));

        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Checking;
        page(&mut app, &name("looking"));
        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Working;
        work.before.clone_from(&work.report);
        page(&mut app, &name("untouched"));
        let work = app.work.as_mut().expect("just opened");
        work.report = None;
        work.tab = Tab::Solution;
        work.solution_shown = true;
        page(&mut app, &name("solution"));
        sizes(&mut app, &name("solution"));
        app.lab_card = true;
        page(&mut app, &name("cluster"));
        app.lab_card = false;
        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Fresh;
        work.began = None;
        work.tab = Tab::Hints;
        work.hints = 2;
        app.lab_state = LabState::Absent;
        page(&mut app, &name("hints"));

        app.lab_state = LabState::Busy(kubatlas_lab::Step::Kubernetes);
        page(&mut app, &name("making"));
        sizes(&mut app, &name("making"));
        app.lab_state = LabState::Absent;

        app.page = Page::Practice;
        for (exam, part) in [
            ("cks", None),
            ("kcna", None),
            ("kcsa", Some("kubernetes-threat-model")),
        ] {
            app.exam = exam.into();
            app.part = part.map(String::from);
            page(&mut app, &name(exam));
        }
        app.part = None;
        drop(app.update(Message::ExamFor("cks".into())));
        app.page = Page::ExamIntro;
        page(&mut app, &name("exam"));
        sizes(&mut app, &name("exam"));
        app.exam = "cka".into();
        app.lab_state = LabState::Running;
        drop(app.update(Message::Begin));
        drop(app.update(Message::ExamReady(Ok(()))));
        page(&mut app, &name("sitting"));
        sizes(&mut app, &name("sitting"));
        drop(app.update(Message::Finish(true)));
        page(&mut app, &name("asking"));
        drop(app.update(Message::Grade));
        let sitting = app.sitting.as_ref().expect("begun");
        let reports = sitting.works.iter().enumerate().map(|(i, w)| {
            Some(Report {
                outcomes: w
                    .task
                    .checks
                    .iter()
                    .map(|check| Outcome {
                        name: check.name.clone(),
                        points: check.points,
                        verdict: if i == 2 && check.points == 3 {
                            Verdict::Unknown("x".into())
                        } else {
                            Verdict::Passed
                        },
                    })
                    .collect(),
            })
        });
        let reports = reports.collect();
        drop(app.update(Message::Graded(Ok(reports))));
        page(&mut app, &name("score"));
        sizes(&mut app, &name("score"));
        app.page = Page::Progress;
        page(&mut app, &name("progress"));
        app.exam = "ckad".into();
        app.page = Page::Settings;
        page(&mut app, &name("settings"));
        sizes(&mut app, &name("settings"));

        app.exam = "kcna".into();
        drop(app.update(Message::Open("kcna-memory-of-the-cluster".into())));
        drop(app.update(Message::Pick(0)));
        drop(app.update(Message::Answer));
        page(&mut app, &name("question"));
        sizes(&mut app, &name("question"));
    }
}

#[test]
#[ignore = "writes a file; run by hand"]
fn icon() {
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    let logo = iced::widget::canvas(crate::logo::Logo { tile: true })
        .width(Fill)
        .height(Fill);
    let clear = Theme::custom(
        "Clear",
        iced::theme::Palette {
            background: iced::Color::TRANSPARENT,
            ..iced::theme::Palette::DARK
        },
    );
    shoot(
        logo,
        &clear,
        Size::new(512.0, 512.0),
        &Path::new(&out).join("icon.png"),
    );
}

/// How long the pages take: `cargo test --release -p kubatlas speed -- --ignored --nocapture`
#[test]
#[ignore = "measures; run by hand"]
fn speed() {
    let mut t = Instant::now();
    let mut lap = |what: &str| {
        println!("{what:<28}{:>9.2?}", t.elapsed());
        t = Instant::now();
    };
    drop(iced::advanced::graphics::text::font_system().read());
    lap("fonts of the system");
    crate::load_font();
    lap("our fonts");
    let mut app = App::with(Library::built_in().expect("tasks"));
    lap("tasks");
    crate::smooth::keep_still(true);
    use iced::advanced::renderer::Headless;
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    let made = iced::Renderer::new(crate::ONEST, 16.0.into(), None);
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let size = Size::new(1400.0, 880.0);
    let mut pages = |app: &mut App, name: &str| {
        app.frame = Instant::now() + Duration::from_secs(5);
        let mut cache = Cache::default();
        let mut laps = Vec::new();
        for _ in 0..12 {
            let start = Instant::now();
            let view = app.view();
            let viewed = start.elapsed();
            let ui = UserInterface::build(view, size, cache, &mut renderer);
            laps.push((viewed, start.elapsed()));
            cache = ui.into_cache();
        }
        let again = laps[1..].iter().map(|l| l.1).min().unwrap_or_default();
        println!("{name:<12} first {:>9.2?}  again {again:>9.2?}", laps[0].1);
    };
    for (name, page) in [
        ("practice", Page::Practice),
        ("exam", Page::ExamIntro),
        ("settings", Page::Settings),
    ] {
        drop(app.update(Message::Go(page)));
        pages(&mut app, name);
    }
    drop(app.update(Message::Exam("kcna".into())));
    pages(&mut app, "kcna list");
    drop(app.update(Message::Open("cka-quiet-storefront".into())));
    pages(&mut app, "task");
}

fn found(app: &App, title: &str) -> bool {
    let size = Size::new(1400.0, 6000.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
    ui.find(title).is_ok()
}

fn click(app: &App, title: &str) -> Message {
    let size = Size::new(1400.0, 6000.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
    ui.click(title).unwrap_or_else(|_| panic!("{title}"));
    ui.into_messages().next().expect("a message")
}

fn fresh() -> App {
    crate::load_font();
    crate::smooth::keep_still(false);
    let mut app = App::with(Library::built_in().expect("tasks"));
    app.frame = Instant::now() + Duration::from_secs(5);
    app
}

/// A topic is shown alone, a level is chosen, and a search looks through the titles.
#[test]
fn topics_levels_and_the_search_narrow_the_list() {
    let mut app = fresh();
    let (audit, shop) = (
        "An auditor comes to visit",
        "The storefront nobody can reach",
    );
    assert!(found(&app, audit) && found(&app, shop));
    let topic = click(&app, "30%");
    drop(app.update(topic.clone()));
    assert!(!found(&app, audit) && found(&app, shop));
    drop(app.update(topic));
    assert!(found(&app, audit), "pressed once more, all are back");
    let easy = click(&app, "Easy");
    drop(app.update(easy));
    assert!(!found(&app, audit), "this one is not easy");
    let all = click(&app, "All");
    drop(app.update(all));
    drop(app.update(Message::Find(" AUDITOR comes".into())));
    assert!(found(&app, audit) && !found(&app, shop));
    drop(app.update(Message::Exam("ckad".into())));
    assert!(
        app.find.is_empty(),
        "another exam begins with the whole list"
    );
}

/// Start works however far the cluster is, and says what comes first.
#[test]
fn one_button_starts_a_task_in_every_state() {
    let mut app = fresh();
    drop(app.update(Message::Open("cka-quiet-storefront".into())));
    for state in [
        LabState::Missing,
        LabState::Absent,
        LabState::Stopped,
        LabState::Running,
    ] {
        app.lab_state = state;
        assert!(matches!(click(&app, "Start"), Message::Start), "{state:?}");
    }
}
