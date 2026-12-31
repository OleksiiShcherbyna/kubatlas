//! The pages as pictures, to look at by eye, for the README and for the icon.
//!
//! `PICTURES=/tmp/k cargo test -p kubatlas -- --ignored`

use std::path::Path;
use std::time::{Duration, Instant};

use iced::{Element, Fill, Size, Theme};
use kubatlas_content::{Language, Library, Seed};
use kubatlas_grader::{Outcome, Report, Said, Verdict};
use kubatlas_lab::Shell;
use kubatlas_store::Closing;

use crate::app::{App, LabState, Message, Page, Stage, Tab, Work};
use crate::drill::Event;
use crate::shell::Terminal;

/// What draws in the tests: `ICED_TEST_BACKEND`, as `iced_test` takes it, or whatever there is.
static BACKEND: std::sync::LazyLock<Option<String>> =
    std::sync::LazyLock::new(|| std::env::var("ICED_TEST_BACKEND").ok());

fn shoot<'a>(view: impl Into<Element<'a, Message>>, theme: &Theme, size: Size, path: &Path) {
    crate::load_font();
    // What pops up is already there.
    crate::smooth::keep_still(true);
    let settings = iced::Settings {
        default_font: crate::SANS,
        ..iced::Settings::default()
    };
    let mut ui = iced_test::Simulator::with_size(settings, size, view);
    let shot = ui.snapshot(theme).expect("draw");
    let same = shot.matches_image(path).expect("write");
    assert!(same, "drawn twice, and not alike: {}", path.display());
}

/// `ONLY=street,practice` draws nothing but these.
fn wanted(name: &str) -> bool {
    std::env::var("ONLY").map_or(true, |only| {
        let page = name.split('-').skip(1).collect::<Vec<_>>().join("-");
        only.split(',').any(|one| page == format!("{one}.png"))
    })
}

fn page(app: &mut App, name: &str) {
    if !wanted(name) {
        return;
    }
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
    if std::env::var("ONLY").is_ok() {
        return;
    }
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

/// What the map sees: the shop of the task, broken or repaired, or a whole street of shops.
fn sight(tier: &str, port: &str, street: bool) -> kubatlas_lab::Sight {
    let pod = |ns: &str, own: &str, i: usize, tier: &str, status: &str| {
        format!(
            r#"{{"kind":"Pod","metadata":{{"name":"{own}-6d8f7c9b54-{i}","namespace":"{ns}","labels":{{"app":"{own}","tier":"{tier}"}},"ownerReferences":[{{"kind":"StatefulSet","name":"{own}"}}]}},"spec":{{"nodeName":"controlplane","containers":[{{"ports":[{{"name":"http","containerPort":8080}}]}}]}},"status":{status}}}"#
        )
    };
    let up = r#"{"phase":"Running","containerStatuses":[{"ready":true}]}"#;
    let set = |ns: &str, own: &str, n: usize| {
        format!(
            r#"{{"kind":"StatefulSet","metadata":{{"name":"{own}","namespace":"{ns}"}},"spec":{{"replicas":{n}}}}}"#
        )
    };
    let service = |ns: &str, name: &str, tier: &str| {
        format!(
            r#"{{"kind":"Service","metadata":{{"name":"{name}","namespace":"{ns}"}},"spec":{{"selector":{{"app":"{name}","tier":"{tier}"}},"ports":[{{"port":8000,"targetPort":{port}}}]}}}}"#
        )
    };
    let mut all = vec![
        set("bazaar", "counter", 2),
        pod("bazaar", "counter", 1, "web", up),
        pod("bazaar", "counter", 2, "web", up),
        service("bazaar", "counter", tier),
    ];
    if street {
        let back = |name: &str| {
            format!(r#"{{"backend":{{"service":{{"name":"{name}","port":{{"number":8000}}}}}}}}"#)
        };
        all.push(format!(
            r#"{{"kind":"Ingress","metadata":{{"name":"front-door","namespace":"bazaar"}},"spec":{{"rules":[{{"host":"shop.local","http":{{"paths":[{},{}]}}}}]}}}}"#,
            back("counter"),
            back("cart")
        ));
        all.push(service("bazaar", "cart", "web"));
        all.push(set("bazaar", "cart", 7));
        all.extend((0..5).map(|i| pod("bazaar", "cart", i, "web", up)));
        let wait = r#"{"phase":"Pending","containerStatuses":[{"state":{"waiting":{"reason":"ContainerCreating"}}}]}"#;
        let bad = r#"{"phase":"Pending","containerStatuses":[{"state":{"waiting":{"reason":"ImagePullBackOff"}}}]}"#;
        all.push(pod("bazaar", "cart", 5, "web", wait));
        all.push(set("bazaar", "mail", 1));
        all.push(pod("bazaar", "mail", 0, "web", bad));
        all.push(r#"{"kind":"NetworkPolicy","metadata":{"name":"quiet","namespace":"bazaar"},"spec":{"podSelector":{"matchLabels":{"app":"mail"}}}}"#.into());
    }
    let json = format!(r#"{{"items":[{}]}}"#, all.join(",")).replace("StatefulSet", "Deployment");
    // A pod belongs to its Deployment by way of a ReplicaSet; here that step is left out.
    kubatlas_lab::Sight::read(&json).expect("a sight")
}

fn with_terminal(app: &mut App) {
    terminal_with(
        app,
        r##"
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
sleep 30"##,
    );
}

/// As an exam opens it: nothing has been typed.
fn with_a_fresh_terminal(app: &mut App) {
    let script = r"printf '\033[32mcandidate@base\033[0m:\033[34m~\033[0m$ '; sleep 30";
    terminal_with(app, script);
}

fn terminal_with(app: &mut App, script: &str) {
    app.lab_state = LabState::Running;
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

/// One lesson from top to bottom, with its answers: `LESSON=docker-dockerfile PICTURES=folder`.
#[test]
#[ignore = "writes files; run by hand"]
fn one_lesson() {
    let Ok(id) = std::env::var("LESSON") else {
        return;
    };
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    crate::smooth::keep_still(true);
    let mut app = App::with(Library::built_in().expect("tasks"));
    let english = std::env::var_os("ENGLISH").is_some();
    app.language = if english {
        Language::English
    } else if std::env::var_os("RUSSIAN").is_some() {
        Language::Russian
    } else {
        Language::Ukrainian
    };
    app.dark = std::env::var_os("LIGHT").is_none();
    app.page = Page::Book;
    // A task on a tree has the look of a lesson, `EXAM=1` shows the final test with it, `EXAM=0`
    // what is seen before it.
    let task = app.trials.contains_key(&id);
    let at = app.lessons.iter().position(|l| {
        l.id == id
            || task
                && l.id
                    == (if id.starts_with("git-") {
                        "git-tidy"
                    } else {
                        "linux-files"
                    })
    });
    let at = at.expect(&id);
    app.exam = app.lessons[at].exam.clone();
    if std::env::var("EXAM").is_ok_and(|e| e == "0") {
        drop(app.update(Message::Go(Page::ExamIntro)));
    } else if std::env::var_os("EXAM").is_some() {
        drop(app.update(Message::Begin));
        drop(app.update(Message::ExamReady(Ok(()))));
        drop(app.update(Message::Clock));
    } else if task {
        drop(app.update(Message::Open(id.clone())));
    } else {
        drop(app.update(Message::Lesson(crate::book::Event::Open(at))));
    }
    // `TREE=5` types the first five commands that lead through the living tree.
    let tree = |event| Message::Lesson(crate::book::Event::Board(event));
    let steps = std::env::var("TREE").map_or(0, |n| n.parse().expect("a number"));
    for _ in 0..steps {
        drop(app.update(tree(crate::board::Event::Next)));
        drop(app.update(tree(crate::board::Event::Show)));
        drop(app.update(tree(crate::board::Event::Enter)));
    }
    // `PICK=main` opens the card of a branch, `PICK=C3` that of a commit, `PICK=shop.conf` a file.
    if let Ok(name) = std::env::var("PICK") {
        use crate::board::Who;
        use kubatlas_ice::Spot;
        use kubatlas_tree::Target;
        let what = match name.strip_prefix('C').and_then(|n| n.parse::<usize>().ok()) {
            Some(nth) => Target::Commit(nth - 1),
            None if name == "HEAD" => Target::Head,
            None if name.contains(".conf") => Target::Paper { place: 0, name },
            None => Target::Branch(name),
        };
        let mut what = Who::Git(what);
        // `SPOT=folder` or `file`, `unit`, `process`, `me` says what the name is in the small Linux.
        if let Ok(kind) = std::env::var("SPOT") {
            let name = std::env::var("PICK").expect("a name");
            what = Who::Ice(match kind.as_str() {
                "folder" => Spot::Folder(name),
                "file" => Spot::File(name),
                "unit" => Spot::Unit(name),
                "process" => Spot::Process(name.parse().expect("a number")),
                _ => Spot::Me,
            });
        }
        drop(app.update(tree(crate::board::Event::Pick(Some(what)))));
    }
    let parts = app.lessons[at].parts.len();
    for answer in 0..app.lessons[at].tries.len() {
        drop(app.update(Message::Lesson(crate::book::Event::Answer(parts + answer))));
    }
    app.frame = Instant::now() + Duration::from_secs(5);
    shoot(
        app.view(),
        &crate::theme::theme(app.dark),
        Size::new(
            std::env::var("WIDE").map_or(1100.0, |t| t.parse().expect("points")),
            std::env::var("TALL").map_or(4000.0, |t| t.parse().expect("points")),
        ),
        &Path::new(&out).join(format!("{id}.png")),
    );
}

/// What a hand sees on a tree: `OVER=x,y;x,y` rests the pointer there one after the other, `DRAG=x,y,x,y`
/// carries something, and nobody lets go. `LESSON`, `TREE`, `LIGHT` as above, `PAGE=tasks` or `lab`
/// shows the picture of the course instead. Each time a frame on the way and one at rest.
#[test]
#[ignore = "writes files; run by hand"]
fn frames_of_a_hand() {
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::{Event, Point, mouse, window};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    crate::load_font();
    crate::smooth::keep_still(false);
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let mut app = fresh();
    app.dark = std::env::var_os("LIGHT").is_none();
    app.exam = "git".into();
    if let Ok(id) = std::env::var("LESSON") {
        let tree = |event| Message::Lesson(crate::book::Event::Board(event));
        let at = app.lessons.iter().position(|l| l.id == id);
        if let Some(at) = at {
            app.exam = app.lessons[at].exam.clone();
        }
        drop(app.update(at.map_or(Message::Open(id), |at| {
            Message::Lesson(crate::book::Event::Open(at))
        })));
        let steps = std::env::var("TREE").map_or(0, |n| n.parse().expect("a number"));
        for _ in 0..steps {
            for event in [
                crate::board::Event::Next,
                crate::board::Event::Show,
                crate::board::Event::Enter,
            ] {
                drop(app.update(tree(event)));
            }
        }
    }
    let numbers = |name: &str| -> Vec<Vec<f32>> {
        let all = std::env::var(name).unwrap_or_default();
        let one = |part: &str| {
            part.split(',')
                .map(|n| n.parse().expect("a number"))
                .collect()
        };
        all.split(';').filter(|p| !p.is_empty()).map(one).collect()
    };
    let move_to = |x: f32, y: f32| {
        let position = Point::new(x, y);
        (
            Event::Mouse(mouse::Event::CursorMoved { position }),
            position,
        )
    };
    let mut acts: Vec<(String, Vec<(Event, Point)>)> = Vec::new();
    for (nth, at) in numbers("OVER").iter().enumerate() {
        acts.push((format!("over{nth}"), vec![move_to(at[0], at[1])]));
    }
    for (nth, at) in numbers("DRAG").iter().enumerate() {
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let from = Point::new(at[0], at[1]);
        let all = vec![move_to(at[0], at[1]), (press, from), move_to(at[2], at[3])];
        acts.push((format!("drag{nth}"), all));
    }
    // Everything has arrived.
    app.frame = Instant::now() + Duration::from_secs(5);
    let size = Size::new(1400.0, 880.0);
    let mut cache = Cache::default();
    let mut now = Instant::now();
    let mut pointer = mouse::Cursor::Unavailable;
    let mut step = |app: &App, ms: u64, events: &[(Event, Point)], shot: Option<String>| {
        now += Duration::from_millis(ms);
        let kept = std::mem::take(&mut cache);
        let mut ui = UserInterface::build(app.view(), size, kept, &mut renderer);
        let frame = Event::Window(window::Event::RedrawRequested(now));
        let mut none = Vec::new();
        for (event, at) in events {
            pointer = mouse::Cursor::Available(*at);
            let event = [event.clone()];
            let _ = ui.update(
                &event,
                pointer,
                &mut renderer,
                &mut clipboard::Null,
                &mut none,
            );
        }
        let _ = ui.update(
            &[frame],
            pointer,
            &mut renderer,
            &mut clipboard::Null,
            &mut none,
        );
        let text_color = app.colors().text;
        let style = iced::advanced::renderer::Style { text_color };
        ui.draw(
            &mut renderer,
            &crate::theme::theme(app.dark),
            &style,
            pointer,
        );
        cache = ui.into_cache();
        if let Some(name) = shot {
            let picture = renderer.screenshot(iced::Size::new(1400, 880), 1.0, app.colors().ground);
            std::fs::write(format!("{out}/{name}.rgba"), &picture).expect("write");
        }
    };
    for _ in 0..4 {
        step(&app, 1000, &[], None);
    }
    // `TIME=1` says what a frame costs, without the graphics card: words, places and shapes.
    if std::env::var_os("TIME").is_some() {
        for moving in [false, true] {
            let mut costs = Vec::new();
            for nth in 0..120 {
                // Every third of a second a command, so that something always moves.
                if moving && nth % 20 == 0 {
                    for event in [
                        crate::board::Event::Next,
                        crate::board::Event::Show,
                        crate::board::Event::Enter,
                    ] {
                        drop(app.update(Message::Lesson(crate::book::Event::Board(event))));
                    }
                }
                let began = Instant::now();
                step(&app, 16, &[], None);
                costs.push(began.elapsed());
            }
            costs.sort_unstable();
            let (middle, most) = (costs[60], costs[119]);
            println!("moving {moving}: a frame {middle:?}, the slowest {most:?}");
        }
    }
    for (name, events) in &acts {
        step(&app, 16, events, None);
        step(&app, 60, &[], Some(format!("{name}-way")));
        step(&app, 500, &[], None);
        step(&app, 16, &[], Some(format!("{name}-rest")));
    }
}

/// One test for each language, so that they are drawn side by side.
#[test]
#[ignore = "writes files; run by hand"]
fn english() {
    pictures("en", Language::English, true);
}

/// For the page of all programs: `ONLY`, in every language, by day and by night.
#[test]
#[ignore = "writes files; run by hand"]
fn for_the_site() {
    for language in Language::ALL {
        pictures(&format!("{}0", language.code()), language, false);
        pictures(&format!("{}1", language.code()), language, true);
    }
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
        app.sight = Some(sight("frontend", "8080", true));
        page(&mut app, &name("street"));
        app.sight = Some(sight("frontend", "8080", false));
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
        app.sight = Some(sight("web", "80", false));
        page(&mut app, &name("result"));
        sizes(&mut app, &name("result"));
        let object = |kind: &str, of: &str| kubatlas_lab::Name {
            namespace: "bazaar".into(),
            kind: kind.into(),
            name: of.into(),
        };
        let line = |path: &str, was: &str, is: &str| [path, was, is].map(String::from);
        let work = app.work.as_mut().expect("open");
        let kept = work.report.take();
        work.report = kept.clone().map(|mut r| {
            r.outcomes.truncate(1);
            r
        });
        work.changes = vec![
            kubatlas_lab::Change {
                object: object("ConfigMap", "notes"),
                what: kubatlas_lab::What::Made,
            },
            kubatlas_lab::Change {
                object: object("Service", "counter"),
                what: kubatlas_lab::What::Changed(vec![
                    line("spec.ports[0].targetPort", "80", "8080"),
                    line("spec.selector.tier", "frontend", "web"),
                ]),
            },
        ];
        app.sight = Some(sight("web", "8080", false));
        page(&mut app, &name("changes"));
        let work = app.work.as_mut().expect("open");
        work.changes.clear();
        work.report = kept;

        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Checking;
        page(&mut app, &name("looking"));
        app.sight = Some(sight("web", "8080", false));
        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Working;
        work.before.clone_from(&work.report);
        page(&mut app, &name("untouched"));
        let work = app.work.as_mut().expect("just opened");
        // Solved: what it has brought.
        for outcome in &mut work.report.as_mut().expect("just set").outcomes {
            outcome.verdict = Verdict::Passed;
        }
        let how = crate::voyage::How {
            clean: true,
            swift: true,
        };
        let done = |id: &str| (id.to_owned(), 100, how);
        let kept = app.progress.clone();
        let (now, day) = (app.now, 24 * 60 * 60);
        for d in 0..2 {
            app.take_down(&[done("cka-crowded-team")], d * day);
        }
        app.take_down(&[done(&storefront.id)], 2 * day);
        app.cheer = false;
        page(&mut app, &name("solved"));
        app.progress = kept;
        app.now = now;
        app.gain = crate::voyage::Gain::default();
        let work = app.work.as_mut().expect("just opened");
        work.report = None;
        work.tab = Tab::Solution;
        work.solution_shown = true;
        page(&mut app, &name("solution"));
        sizes(&mut app, &name("solution"));
        let typed = "k -n bazaar get pods --show-labels\nk -n bazaar get endpointslices\nk -n bazaar describe service counter | grep Selector\nk -n bazaar edit service counter\nk -n bazaar get endpointslices";
        let hours = [100, 120, 135, 160, 384];
        let lines = typed.lines().zip(hours);
        let lines: Vec<_> = lines
            .map(|(line, at)| kubatlas_lab::Typed {
                line: line.to_owned(),
                at: Some(at),
                times: 1,
            })
            .collect();
        let work = app.work.as_mut().expect("just opened");
        work.typed = crate::code::whole(typed);
        work.review = crate::review::review(&lines);
        page(&mut app, &name("own-way"));
        app.work.as_mut().expect("just opened").typed.clear();
        app.lab_card = true;
        page(&mut app, &name("cluster"));
        app.lab_card = false;
        app.languages = true;
        page(&mut app, &name("languages"));
        app.languages = false;
        let work = app.work.as_mut().expect("just opened");
        work.stage = Stage::Fresh;
        work.began = None;
        work.tab = Tab::Hints;
        work.hints = 2;
        page(&mut app, &name("fresh"));
        app.lab_state = LabState::Absent;
        page(&mut app, &name("hints"));

        app.lab_state = LabState::Busy(kubatlas_lab::Step::Kubernetes);
        page(&mut app, &name("making"));
        sizes(&mut app, &name("making"));
        app.lab_state = LabState::Absent;

        app.page = Page::Practice;
        for (exam, part) in [
            ("cks", None),
            ("ckad", None),
            ("ckne", None),
            ("kcna", None),
            ("docker", None),
            ("oncall", None),
            ("review", None),
            ("linux", None),
            ("cicd", None),
            ("terraform", None),
            ("observability", None),
            ("ai", None),
            ("git", None),
            ("helm", None),
            ("postgres", None),
            ("tools", None),
            ("go", None),
            ("kcsa", Some("kubernetes-threat-model")),
        ] {
            app.exam = exam.into();
            app.part = part.map(String::from);
            page(&mut app, &name(exam));
            sizes(&mut app, &name(exam));
        }
        app.part = None;
        drop(app.update(Message::ExamFor("cks".into())));
        app.page = Page::ExamIntro;
        page(&mut app, &name("exam"));
        drop(app.update(Message::ExamFor("docker".into())));
        page(&mut app, &name("exam-docker"));
        app.page = Page::Progress;
        page(&mut app, &name("progress-docker"));
        drop(app.update(Message::Exam("go".into())));
        app.page = Page::Progress;
        page(&mut app, &name("progress-go"));
        drop(app.update(Message::Open("go-one-cook-is-not-enough".into())));
        page(&mut app, &name("task-go"));
        app.work.as_mut().expect("open").solution_shown = true;
        drop(app.update(Message::Tab(Tab::Solution)));
        page(&mut app, &name("solution-go"));
        drop(app.update(Message::Tab(Tab::Task)));
        drop(app.update(Message::Exam("docker".into())));
        app.page = Page::Videos;
        page(&mut app, &name("videos"));
        sizes(&mut app, &name("videos"));
        let lesson = app.curriculum.videos_of("docker", app.language).next();
        let lesson = lesson.expect("a lesson").clone();
        app.film = Some((lesson.clone(), true));
        page(&mut app, &name("film"));
        sizes(&mut app, &name("film"));
        app.film = Some((lesson, false));
        page(&mut app, &name("film-small"));
        sizes(&mut app, &name("film-small"));
        app.film = None;
        app.page = Page::ExamIntro;
        drop(app.update(Message::ExamFor("cks".into())));
        sizes(&mut app, &name("exam"));
        app.exam = "cka".into();
        app.lab_state = LabState::Running;
        drop(app.update(Message::Begin));
        drop(app.update(Message::ExamReady(Ok(()))));
        page(&mut app, &name("ready"));
        drop(app.update(Message::Clock));
        with_a_fresh_terminal(&mut app);
        page(&mut app, &name("sitting"));
        sizes(&mut app, &name("sitting"));
        let sitting = app.sitting.as_ref().expect("begun");
        let near = sitting.clock.started + sitting.clock.seconds - 30 * 60;
        let now = std::mem::replace(&mut app.now, near);
        page(&mut app, &name("called"));
        app.now = now;
        drop(app.update(Message::Books));
        page(&mut app, &name("books"));
        drop(app.update(Message::Books));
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
        app.cheer = false;
        page(&mut app, &name("score"));
        if let Some(work) = app.sitting.as_mut().and_then(|s| s.works.first_mut()) {
            (work.spent, work.unfolded) = (250, true);
        }
        page(&mut app, &name("again"));
        sizes(&mut app, &name("score"));
        // Someone who has been at it for two weeks.
        let ids: Vec<String> = app.library.tasks.iter().map(|t| t.id.clone()).collect();
        for (nth, id) in ids.iter().enumerate().filter(|(i, _)| i % 5 < 2) {
            let how = crate::voyage::How {
                clean: nth % 3 == 0,
                swift: nth % 4 == 0,
            };
            let day = app.now.saturating_sub((nth as u64 % 4) * 24 * 60 * 60);
            app.take_down(&[(id.clone(), 100, how)], day);
        }
        app.page = Page::Progress;
        app.cheer = true;
        page(&mut app, &name("cheer"));
        app.cheer = false;
        for (nth, percent) in [38, 52, 49, 71, 80].into_iter().enumerate() {
            let mut record = app.progress.exams[0].clone();
            record.percent = percent;
            record.passed = percent >= 66;
            record.finished += 86_400 * nth as u64;
            let ids = ["storage", "troubleshooting", "services-networking"];
            for (id, spent) in ids.into_iter().zip([300, 2400, 900]) {
                record.times.insert(id.into(), [spent, 1200]);
            }
            app.progress.exams.push(record);
        }
        page(&mut app, &name("progress"));
        sizes(&mut app, &name("progress"));
        let out = std::env::var("PICTURES").expect("PICTURES says where to");
        shoot(
            app.view(),
            &crate::theme::theme(app.dark),
            Size::new(1400.0, 2100.0),
            &Path::new(&out).join(name("progress-whole")),
        );
        app.exam = "ckad".into();
        app.page = Page::Settings;
        page(&mut app, &name("settings"));
        sizes(&mut app, &name("settings"));
        app.settings_tab = 2;
        let own = kubatlas_content::own::parse(kubatlas_content::own::SAMPLE, &app.curriculum)
            .expect("the sample");
        app.offered = Some(Box::new(own));
        let out = std::env::var("PICTURES").expect("PICTURES says where to");
        shoot(
            app.view(),
            &crate::theme::theme(app.dark),
            Size::new(1400.0, 1500.0),
            &Path::new(&out).join(name("settings-own")),
        );
        app.offered = None;
        app.settings_tab = 1;
        app.memory = Some(4);
        app.care = crate::app::Care::Done(
            kubatlas_lab::Part::ALL
                .into_iter()
                .zip([1, 0, 0, 0, 0, 0, 2])
                .map(|(part, how)| {
                    use kubatlas_lab::Condition::{Bad, Good, Mended};
                    (part, [Good, Mended, Bad][how])
                })
                .collect(),
        );
        page(&mut app, &name("settings-lab"));
        drop(app.update(Message::Close));
        page(&mut app, &name("closing"));
        drop(app.update(Message::CloseWith(Closing::Stop)));
        page(&mut app, &name("leaving"));
        app.leave = crate::app::Leave::No;
        app.lab_state = LabState::Running;
        app.settings_tab = 2;
        page(&mut app, &name("settings-program"));
        app.progress.settings.folder = "/Users/olena/Dropbox/Kubatlas".into();
        page(&mut app, &name("settings-shared"));
        app.progress.settings.folder.clear();

        app.page = Page::Practice;
        app.exam = "cka".into();
        let today = app.now / (24 * 60 * 60);
        app.progress.settings.days.insert("cka".into(), today + 21);
        page(&mut app, &name("underway"));
        sizes(&mut app, &name("underway"));
        app.calendar = Some(app.first_month());
        page(&mut app, &name("calendar"));
        app.calendar = None;
        drop(app.set_out(crate::course::Leg::Weak));
        app.work = None;
        app.page = Page::Practice;
        page(&mut app, &name("training"));
        drop(app.update(Message::Step(1)));
        drop(app.update(Message::Step(1)));
        page(&mut app, &name("marked"));
        app.course = None;
        app.filter = crate::app::Filter::All;
        for at in 0..App::PAGES {
            app.welcome = Some(at);
            page(&mut app, &name(&format!("welcome-{at}")));
            sizes(&mut app, &name(&format!("welcome-{at}")));
        }
        let exam = std::mem::replace(&mut app.exam, "go".into());
        page(&mut app, &name("welcome-go"));
        app.exam = exam;
        app.progress.settings.path = true;
        page(&mut app, &name("welcome-path"));
        app.welcome = None;
        let exam = std::mem::replace(&mut app.exam, "kcna".into());
        app.page = Page::Practice;
        page(&mut app, &name("path"));
        sizes(&mut app, &name("path"));
        app.progress.settings.path = false;
        app.exam = exam;
        drop(app.open_alarm());
        page(&mut app, &name("alarm"));
        app.lesson = None;
        app.page = Page::Drill;
        for id in ["scale", "pods-everywhere", "rollout-undo", "taint"] {
            app.progress.drills.insert(id.into(), 1);
        }
        for id in [
            "scale",
            "pods-everywhere",
            "taint",
            "show-labels",
            "logs-previous",
        ] {
            app.progress.drills.insert(id.into(), 2);
        }
        app.run = None;
        drop(app.update(Message::Go(Page::Drill)));
        page(&mut app, &name("drill"));
        sizes(&mut app, &name("drill"));
        drop(app.update(Message::Drill(Event::Book(true))));
        page(&mut app, &name("drill-book"));
        drop(app.update(Message::Drill(Event::Book(false))));
        drop(app.update(Message::Exam("docker".into())));
        drop(app.update(Message::Go(Page::Drill)));
        page(&mut app, &name("drill-docker"));
        for course in ["linux", "git", "helm"] {
            drop(app.update(Message::Exam(course.into())));
            drop(app.update(Message::Go(Page::Drill)));
            page(&mut app, &name(&format!("drill-{course}")));
        }
        drop(app.update(Message::Exam("docker".into())));
        drop(app.update(Message::Go(Page::Book)));
        let which = |id| app.lessons.iter().position(|l| l.id == id).unwrap();
        let (recipe, compose) = (which("docker-dockerfile"), which("docker-compose-file"));
        drop(app.update(Message::Lesson(crate::book::Event::Open(recipe))));
        page(&mut app, &name("lesson-recipe"));
        for id in [
            "docker-what-it-is",
            "docker-project",
            "go-pointers",
            "go-time",
        ] {
            let at = app.lessons.iter().position(|l| l.id == id).expect(id);
            drop(app.update(Message::Lesson(crate::book::Event::Open(at))));
            page(&mut app, &name(id));
        }
        drop(app.update(Message::Lesson(crate::book::Event::Open(compose))));
        page(&mut app, &name("lesson-compose"));
        drop(app.update(Message::Exam("go".into())));
        page(&mut app, &name("go-tasks"));
        for id in ["go-first-program", "go-variables", "go-if-and-for"] {
            app.progress.read.insert(id.into());
        }
        drop(app.update(Message::Go(Page::Book)));
        page(&mut app, &name("lessons"));
        sizes(&mut app, &name("lessons"));
        drop(app.update(Message::Open("go-hello-from-an-empty-folder".into())));
        page(&mut app, &name("go-task"));
        drop(app.update(Message::Tab(Tab::Lesson)));
        page(&mut app, &name("go-lesson"));
        sizes(&mut app, &name("go-lesson"));
        app.progress.read.clear();
        drop(app.update(Message::Exam("cka".into())));
        drop(app.update(Message::Go(Page::Book)));
        page(&mut app, &name("fault-first"));
        let at = app.lessons.iter().position(|l| l.id == "kube-memory");
        drop(app.update(Message::Lesson(crate::book::Event::Open(at.unwrap()))));
        page(&mut app, &name("fault"));
        drop(app.update(Message::Go(Page::Drill)));
        drop(app.update(Message::Drill(Event::Start)));
        drop(app.update(Message::Drill(Event::Type("k get po".into()))));
        page(&mut app, &name("drill-run"));
        drop(app.update(Message::Drill(Event::Enter)));
        page(&mut app, &name("drill-wrong"));
        sizes(&mut app, &name("drill-wrong"));
        app.run = None;
        app.page = Page::Practice;
        with_a_language(&mut app);
        page(&mut app, &name("subjects"));
        app.exam = "rust-basics".into();
        page(&mut app, &name("language"));
        drop(app.update(Message::Courses));
        page(&mut app, &name("courses"));
        sizes(&mut app, &name("courses"));
        drop(app.update(Message::Courses));
        app.curriculum = kubatlas_content::Curriculum::official();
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
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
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

pub fn found(app: &App, title: &str) -> bool {
    let size = Size::new(1400.0, 6000.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
    ui.find(title).is_ok()
}

pub fn click(app: &App, title: &str) -> Message {
    let size = Size::new(1400.0, 6000.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
    ui.click(title).unwrap_or_else(|_| panic!("{title}"));
    ui.into_messages().next().expect("a message")
}

pub fn fresh() -> App {
    crate::load_font();
    crate::smooth::keep_still(false);
    let mut app = App::with(Library::built_in().expect("tasks"));
    app.frame = Instant::now() + Duration::from_secs(5);
    app
}

/// What went wrong is offered once more, one after the other, and then the list is as before.
#[test]
fn what_went_wrong_is_offered_again() {
    let mut app = fresh();
    assert!(!found(&app, "Repeat"), "nothing went wrong yet");
    let now = app.now;
    app.progress.checked("cka-crowded-team", 60, now - 20);
    app.progress.checked("cka-quiet-storefront", 0, now - 90);
    app.progress
        .checked("kcna-memory-of-the-cluster", 0, now - 90);
    assert!(found(&app, "Time to repeat: 2"), "only those of this exam");
    let show = click(&app, "Show");
    drop(app.update(show));
    assert!(!found(&app, "An auditor comes to visit"));
    assert!(found(&app, "All tasks"));
    let repeat = click(&app, "Repeat");
    drop(app.update(repeat));
    let id = |app: &App| app.work.as_ref().map(|w| w.task.id.clone());
    assert_eq!(id(&app).as_deref(), Some("cka-quiet-storefront"));
    assert_eq!(app.ahead().map(|t| t.id.as_str()), Some("cka-crowded-team"));
    app.progress.checked("cka-crowded-team", 100, now);
    app.progress.checked("cka-quiet-storefront", 100, now);
    app.page = Page::Practice;
    assert!(found(&app, "Time to repeat: 0"));
    let all = click(&app, "All tasks");
    drop(app.update(all));
    assert!(!found(&app, "Repeat") && found(&app, "An auditor comes to visit"));
}

/// A topic is shown alone, a level is chosen, and a search looks through the titles.
#[test]
fn topics_levels_and_the_search_narrow_the_list() {
    let mut app = fresh();
    let (audit, shop) = ("A newcomer at the gate", "The storefront nobody can reach");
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
    drop(app.update(Message::Find(" NEWCOMER at".into())));
    assert!(found(&app, audit) && !found(&app, shop));
    drop(app.update(Message::Exam("ckad".into())));
    assert!(
        app.find.is_empty(),
        "another exam begins with the whole list"
    );
}

/// Something else to learn, only for the tests.
pub fn with_a_language(app: &mut App) {
    use kubatlas_content::{Place, Subject};
    app.curriculum.subjects.push(Subject {
        id: "rust".into(),
        name: "Rust".into(),
        lab: Place::Nothing,
        translation: Default::default(),
        about: Default::default(),
    });
    let mut exam = app.curriculum.exam("kcna").expect("an exam").clone();
    exam.id = "rust-basics".into();
    exam.subject = "rust".into();
    exam.short = "Basics".into();
    exam.name = "The first steps in Rust".into();
    exam.version = Some("1.95".into());
    app.curriculum.exams.push(exam);
}

/// A second subject brings its own exams, and what belongs to the first one is not shown with it.
#[test]
fn another_subject_has_its_own_exams() {
    let mut app = fresh();
    drop(app.update(Message::Courses));
    assert!(!found(&app, "Basics"));
    with_a_language(&mut app);
    assert!(found(&app, "The first steps in Rust") && found(&app, "Cluster"));
    let go = click(&app, "Basics");
    drop(app.update(go));
    assert_eq!(app.exam, "rust-basics");
    assert!(!found(&app, "Cluster"), "it needs none");
    drop(app.update(Message::Go(Page::ExamIntro)));
    drop(app.update(Message::Courses));
    let back = click(&app, "CKS");
    drop(app.update(back));
    assert_eq!((app.page, app.exam.as_str()), (Page::ExamIntro, "cks"));
    assert!(found(&app, "Cluster"));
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

/// A command typed before the task is prepared would find nothing in the cluster. So there is no
/// terminal until then, and nothing that types into it.
#[test]
fn there_is_no_terminal_before_the_task_is_prepared() {
    let mut app = fresh();
    app.lab_state = LabState::Running;
    with_terminal(&mut app);
    drop(app.update(Message::Open("cka-quiet-storefront".into())));
    app.work.as_mut().expect("just opened").solution_shown = true;
    drop(app.update(Message::Tab(Tab::Solution)));
    let types = |app: &App| {
        let size = Size::new(1400.0, 1500.0);
        let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
        for y in (8..1500).step_by(14) {
            for x in (240..860).step_by(14) {
                ui.point_at(iced::Point::new(x as f32, y as f32));
                let _ = ui.simulate(iced_test::simulator::click());
            }
        }
        ui.into_messages().any(|m| matches!(m, Message::Type(_)))
    };
    assert!(found(&app, "The task is not set up yet"));
    assert!(!types(&app));
    drop(app.update(Message::Prepared("cka-quiet-storefront".into(), Ok(()))));
    drop(app.update(Message::Tab(Tab::Solution)));
    assert!(!found(&app, "The task is not set up yet"));
    assert!(types(&app));
}

/// When everything has arrived, no page asks for another frame: an open window costs nothing.
#[test]
fn a_page_at_rest_draws_nothing() {
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::{Event, mouse, window};
    use iced_test::runtime::user_interface::{Cache, State, UserInterface};
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let mut app = fresh();
    app.lab_state = LabState::Running;
    app.progress.checked("cka-friday-release", 100, 1);
    let mut restless = Vec::new();
    let tree = app.lessons.iter().position(|l| l.tree.is_some());
    let tree = tree.expect("a lesson with a tree");
    for (name, message) in [
        ("tree", Message::Lesson(crate::book::Event::Open(tree))),
        ("tasks", Message::Go(Page::Practice)),
        ("exam", Message::Go(Page::ExamIntro)),
        ("progress", Message::Go(Page::Progress)),
        ("videos", Message::Go(Page::Videos)),
        ("settings", Message::Go(Page::Settings)),
        (
            "question",
            Message::Open("kcna-memory-of-the-cluster".into()),
        ),
        ("task", Message::Open("cka-quiet-storefront".into())),
        ("cluster", Message::LabCard),
    ] {
        drop(app.update(message));
        app.frame = Instant::now() + Duration::from_secs(5);
        let start = Instant::now();
        let mut cache = Cache::default();
        let mut waits = false;
        // The picture in a lesson plays its rounds first.
        let whole = if name == "tree" { 25_000 } else { 3000 };
        for ms in (0..whole).step_by(50) {
            let size = Size::new(1400.0, 880.0);
            let mut ui = UserInterface::build(app.view(), size, cache, &mut renderer);
            let at = start + Duration::from_millis(ms);
            let (state, _) = ui.update(
                &[Event::Window(window::Event::RedrawRequested(at))],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            waits = matches!(
                state,
                State::Updated {
                    redraw_request: window::RedrawRequest::Wait,
                    ..
                }
            );
            cache = ui.into_cache();
        }
        if !waits {
            restless.push(name);
        }
    }
    assert!(restless.is_empty(), "{restless:?}");
}

/// A piece of the picture opens its task. The number of a topic shows its topic alone, and pressed
/// once more all of them.
#[test]
fn the_map_can_be_pressed() {
    let press = |app: &App| {
        let size = Size::new(1400.0, 880.0);
        let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
        for y in (54..296).step_by(6) {
            for x in (366..1390).step_by(8) {
                ui.point_at(iced::Point::new(x as f32, y as f32));
                let _ = ui.simulate(iced_test::simulator::click());
            }
        }
        let all: Vec<_> = ui.into_messages().collect();
        let open = |m: &Message| matches!(m, Message::Open(_));
        assert!(all.iter().filter(|m| open(m)).count() > 20, "pieces open");
        let parts = all.into_iter().filter_map(|m| match m {
            Message::Part(part) => Some(part),
            _ => None,
        });
        parts.collect::<std::collections::BTreeSet<_>>()
    };
    let mut app = fresh();
    let exam = app.current_exam().expect("an exam");
    let all: Vec<String> = exam.domains.iter().map(|d| d.id.clone()).collect();
    let seen = press(&app);
    assert_eq!(seen.len(), all.len(), "{seen:?}");
    drop(app.update(Message::Part(Some(all[1].clone()))));
    let seen = press(&app);
    assert!(seen.contains(&None) && !seen.contains(&Some(all[1].clone())));
}

/// Draws what moves, one frame after another, as the window does. `PICTURES` says where to.
#[test]
#[ignore = "writes pictures"]
fn frames_of_what_moves() {
    let board = |line: &str| {
        let event = crate::board::Event::Do(line.into());
        Message::Lesson(crate::book::Event::Board(event))
    };
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::{Event, mouse, window};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    crate::load_font();
    let out = std::env::var("PICTURES").expect("PICTURES says where to");
    let size = Size::new(1400.0, 880.0);
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let ready = Message::Prepared("cka-quiet-storefront".into(), Ok(()));
    let shop = Message::Open("cka-quiet-storefront".into());
    let lessons = kubatlas_content::Lesson::built_in();
    let service = lessons.iter().position(|l| l.id == "kube-service");
    let service = service.expect("a lesson with a picture");
    let tidy = lessons.iter().position(|l| l.id == "git-tidy");
    let tidy = tidy.expect("a lesson with a tree");
    let tree = |event| Message::Lesson(crate::book::Event::Board(event));
    let typed = |line: &str| tree(crate::board::Event::Type(line.into()));
    for (name, before, change, at) in [
        (
            "list",
            vec![Message::Go(Page::Settings)],
            Message::Go(Page::Practice),
            None,
        ),
        (
            "harbour",
            vec![],
            Message::Part(None),
            Some(iced::Point::new(1088.0, 106.0)),
        ),
        ("night", vec![], Message::Theme(false), None),
        ("card", vec![], Message::LabCard, None),
        ("numbers", vec![], Message::Go(Page::Progress), None),
        (
            "sketch",
            vec![Message::Go(Page::Book)],
            Message::Lesson(crate::book::Event::Open(service)),
            None,
        ),
        (
            "tree",
            vec![
                Message::Go(Page::Book),
                Message::Lesson(crate::book::Event::Open(tidy)),
                typed("git rebase main"),
            ],
            tree(crate::board::Event::Enter),
            None,
        ),
        // Two commits are copied, the bird flies after them, and leaves come down.
        (
            "garden",
            vec![
                Message::Go(Page::Book),
                Message::Lesson(crate::book::Event::Open(tidy)),
                board("git commit --amend -m 'A cart for the shop'"),
                Message::Lesson(crate::book::Event::Board(crate::board::Event::Next)),
            ],
            board("git rebase main"),
            None,
        ),
        (
            "steps",
            vec![shop, ready, Message::Peek],
            Message::Tab(Tab::Solution),
            None,
        ),
    ] {
        crate::smooth::keep_still(false);
        let mut app = fresh();
        app.lab_state = LabState::Running;
        for id in ["cka-friday-release", "cka-auditor-on-a-visit"] {
            app.progress.checked(id, 100, 1);
        }
        for message in before {
            drop(app.update(message));
        }
        let cursor = at.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
        let mut cache = Cache::default();
        let mut draw = |app: &App, now: Instant, shot: Option<u64>| {
            let kept = std::mem::take(&mut cache);
            let mut ui = UserInterface::build(app.view(), size, kept, &mut renderer);
            let moved = cursor
                .position()
                .map(|position| Event::Mouse(mouse::Event::CursorMoved { position }));
            let frame = Event::Window(window::Event::RedrawRequested(now));
            let events: Vec<Event> = moved.into_iter().chain([frame]).collect();
            let _ = ui.update(
                &events,
                cursor,
                &mut renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            let text_color = app.colors().text;
            let style = iced::advanced::renderer::Style { text_color };
            ui.draw(
                &mut renderer,
                &crate::theme::theme(app.dark),
                &style,
                cursor,
            );
            cache = ui.into_cache();
            if let Some(ms) = shot {
                let picture =
                    renderer.screenshot(iced::Size::new(1400, 880), 1.0, app.colors().ground);
                std::fs::write(format!("{out}/move-{name}-{ms:04}.rgba"), &picture).expect("write");
            }
        };
        // It lies in the past: what changes sets the clock to now.
        let start = Instant::now()
            .checked_sub(Duration::from_secs(4))
            .expect("a clock");
        app.frame = start;
        draw(&app, start, None);
        app.frame = start + Duration::from_secs(3);
        draw(&app, app.frame, None);
        drop(app.update(change));
        // The application sets its own clock when something changes.
        let since = app.frame;
        for ms in [0, 80, 160, 260, 420, 560, 1200, 2600, 3000, 5000] {
            let now = since + Duration::from_millis(ms);
            app.frame = now;
            draw(&app, now, Some(ms));
        }
    }
}

/// The little film at the top of the README, frame by frame: a Service that leads nowhere, how it
/// is repaired, and the check. `FILM=folder`; the frames are named after the milliseconds.
#[test]
#[ignore = "writes many files; run by hand"]
fn the_film() {
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::{Event, mouse, window};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    const PROMPT: &str = "\x1b[32mubuntu@controlplane\x1b[0m:\x1b[34m~\x1b[0m$ ";
    const BETWEEN: u64 = 80;
    enum Do {
        Type(&'static str),
        Print(&'static str),
        Say(Message),
        See(&'static str),
        Pass,
    }
    let Ok(out) = std::env::var("FILM") else {
        return;
    };
    crate::load_font();
    crate::smooth::keep_still(false);
    let id = || "cka-quiet-storefront".to_owned();
    let mut play = Vec::new();
    let mut at = 1200;
    let mut then = |wait: u64, what: Do| {
        play.push((at, what));
        at += wait;
    };
    let mut typed = |line: &'static str| {
        for (i, _) in line.char_indices() {
            then(45, Do::Type(&line[i..=i]));
        }
        then(250, Do::Type(""));
    };
    typed("k -n bazaar describe service counter | grep Selector");
    then(
        1700,
        Do::Print("\r\nSelector:          app=counter,tier=\x1b[31mfrontend\x1b[0m\r\n"),
    );
    let mut typed = |line: &'static str| {
        for (i, _) in line.char_indices() {
            then(45, Do::Type(&line[i..=i]));
        }
        then(250, Do::Type(""));
    };
    typed("k -n bazaar edit service counter");
    then(600, Do::Print("\r\nservice/counter edited\r\n"));
    then(1700, Do::See("web"));
    then(900, Do::Say(Message::Check));
    then(3600, Do::Pass);
    let end = at;

    let size = Size::new(1400.0, 880.0);
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let mut app = fresh();
    app.dark = false;
    app.lab_state = LabState::Running;
    let storefront = app.library.get("cka-quiet-storefront").expect("it").clone();
    drop(app.update(Message::Open(id())));
    // With the names that the terminal and the map show.
    app.work = Some(Work::new(&storefront, &Seed("atlas".into()), app.language));
    drop(app.update(Message::Start));
    drop(app.update(Message::Prepared(id(), Ok(()))));
    terminal_with(&mut app, "stty raw -echo; cat");
    app.sight = Some(sight("frontend", "8080", false));
    let write = |app: &mut App, text: &str| {
        let terminal = app.terminal.as_mut().expect("a terminal");
        let input = term_ui::Message::Input(text.as_bytes().to_vec());
        drop(terminal.update(crate::shell::Message::Event(input)));
        std::thread::sleep(Duration::from_millis(25));
        drop(terminal.update(crate::shell::Message::Redraw(1)));
    };
    write(&mut app, PROMPT);
    let mut cache = Cache::default();
    let cursor = mouse::Cursor::Unavailable;
    // What changes sets the clock to now, so the film is as slow as the real thing.
    let start = Instant::now() + Duration::from_millis(700);
    let mut play = play.into_iter().peekable();
    for ms in (0..end).step_by(BETWEEN as usize) {
        while let Some((_, what)) = play.next_if(|(at, _)| *at <= ms) {
            match what {
                Do::Type(text) => write(&mut app, text),
                Do::Print(text) => write(&mut app, &format!("{text}{PROMPT}")),
                Do::Say(message) => drop(app.update(message)),
                Do::See(tier) => {
                    drop(app.update(Message::Seen(Ok(sight(tier, "8080", false)))));
                }
                Do::Pass => {
                    let checks = &app.work.as_ref().expect("open").task.checks;
                    let outcomes = checks.iter().map(|check| Outcome {
                        name: check.name.clone(),
                        points: check.points,
                        verdict: Verdict::Passed,
                    });
                    let report = Report {
                        outcomes: outcomes.collect(),
                    };
                    drop(app.update(Message::Checked(id(), Ok(report))));
                    app.cheer = false;
                }
            }
        }
        let now = start + Duration::from_millis(ms);
        while Instant::now() < now {
            std::thread::sleep(Duration::from_millis(5));
        }
        if ms % 1000 < BETWEEN {
            drop(app.update(Message::Tick));
        }
        app.frame = Instant::now();
        let kept = std::mem::take(&mut cache);
        let mut ui = UserInterface::build(app.view(), size, kept, &mut renderer);
        let frame = Event::Window(window::Event::RedrawRequested(app.frame));
        let _ = ui.update(
            &[frame],
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        let text_color = app.colors().text;
        let style = iced::advanced::renderer::Style { text_color };
        let theme = crate::theme::theme(app.dark);
        ui.draw(&mut renderer, &theme, &style, cursor);
        cache = ui.into_cache();
        let picture = renderer.screenshot(iced::Size::new(1400, 880), 1.0, app.colors().ground);
        std::fs::write(format!("{out}/{ms:05}.rgba"), &picture).expect("write");
    }
}

/// Every state of the window with something to press in it.
fn states() -> Vec<(&'static str, LabState, Vec<Message>)> {
    let on = LabState::Running;
    let shop = || Message::Open("cka-quiet-storefront".into());
    let ready = || Message::Prepared("cka-quiet-storefront".into(), Ok(()));
    let tab = |tab| vec![shop(), Message::Start, ready(), Message::Tab(tab)];
    let mut peeked = tab(Tab::Solution);
    peeked.push(Message::Peek);
    let question = || Message::Open("kcna-memory-of-the-cluster".into());
    let exam = || vec![Message::Begin, Message::ExamReady(Ok(())), Message::Clock];
    let mut asking = exam();
    asking.push(Message::Finish(true));
    let go = |page| vec![Message::Go(page)];
    let settings = |tab| vec![Message::Go(Page::Settings), Message::SettingsTab(tab)];
    let mut wide = tab(Tab::Task);
    wide.push(Message::Widen);
    vec![
        ("wide", on, wide),
        ("calendar", on, vec![Message::Calendar(true)]),
        ("welcome", on, vec![Message::Welcome(Some(0))]),
        ("welcome from", on, vec![Message::Welcome(Some(1))]),
        ("welcome exam", on, vec![Message::Welcome(Some(2))]),
        ("drill", on, go(Page::Drill)),
        (
            "lessons",
            on,
            vec![Message::Exam("go".into()), Message::Go(Page::Book)],
        ),
        (
            "go task",
            on,
            vec![
                Message::Exam("go".into()),
                Message::Open("go-hello-from-an-empty-folder".into()),
            ],
        ),
        (
            "drilling",
            on,
            vec![Message::Go(Page::Drill), Message::Drill(Event::Start)],
        ),
        (
            "training",
            on,
            vec![
                Message::SetOut(crate::course::Leg::Weak),
                Message::Go(Page::Practice),
            ],
        ),
        ("tasks", on, vec![]),
        ("courses", on, vec![Message::Courses]),
        (
            "exam courses",
            on,
            vec![Message::Go(Page::ExamIntro), Message::Courses],
        ),
        ("card", on, vec![Message::LabCard]),
        ("card off", LabState::Stopped, vec![Message::LabCard]),
        ("card none", LabState::Absent, vec![Message::LabCard]),
        ("card missing", LabState::Missing, vec![Message::LabCard]),
        ("languages", on, vec![Message::Languages]),
        ("fresh", on, vec![shop()]),
        ("off", LabState::Stopped, vec![shop()]),
        ("none", LabState::Absent, vec![shop()]),
        ("missing", LabState::Missing, vec![shop()]),
        (
            "installing",
            LabState::Missing,
            vec![shop(), Message::Start],
        ),
        ("working", on, tab(Tab::Task)),
        ("hints", on, tab(Tab::Hints)),
        ("closed solution", on, tab(Tab::Solution)),
        ("solution", on, peeked),
        ("question", on, vec![question()]),
        ("picked", on, vec![question(), Message::Pick(0)]),
        (
            "answered",
            on,
            vec![question(), Message::Pick(0), Message::Answer],
        ),
        (
            "wrong",
            on,
            vec![question(), Message::Pick(1), Message::Answer],
        ),
        (
            "repeat",
            on,
            vec![
                Message::Exam("kcna".into()),
                question(),
                Message::Pick(0),
                Message::Answer,
                Message::Retry,
                Message::Pick(1),
                Message::Answer,
                Message::Go(Page::Practice),
            ],
        ),
        ("exam", on, go(Page::ExamIntro)),
        ("exam off", LabState::Stopped, go(Page::ExamIntro)),
        (
            "ready",
            on,
            vec![Message::Begin, Message::ExamReady(Ok(()))],
        ),
        ("sitting", on, exam()),
        ("asking", on, asking),
        ("books", on, {
            let mut books = exam();
            books.push(Message::Books);
            books
        }),
        ("progress", on, go(Page::Progress)),
        ("videos", on, go(Page::Videos)),
        ("settings", on, go(Page::Settings)),
        ("lab", on, settings(1)),
        ("program", on, settings(2)),
        (
            "sure",
            on,
            vec![
                Message::Go(Page::Settings),
                Message::SettingsTab(1),
                Message::Ask(Some(crate::app::Sure::DeleteLab)),
            ],
        ),
        ("trouble", on, vec![Message::Trouble("no".into())]),
        ("closing", on, vec![Message::Close]),
        (
            "leaving",
            on,
            vec![Message::Close, Message::CloseWith(Closing::Stop)],
        ),
    ]
}

/// Presses everything that can be pressed, wherever it lies, in every state of the window.
/// Whatever is pressed, the window can be drawn afterwards, and each kind of button is there.
#[test]
fn every_button_can_be_pressed() {
    use std::collections::{BTreeMap, BTreeSet};
    crate::load_font();
    let library = Library::built_in().expect("tasks");
    let size = Size::new(1400.0, 1500.0);
    let make = |lab: LabState, messages: &[Message]| {
        let mut app = App::with(library.clone());
        app.language = Language::Russian;
        app.lab_state = lab;
        for message in messages {
            drop(app.update(message.clone()));
        }
        app.frame = Instant::now() + Duration::from_secs(5);
        app
    };
    let press_all = |(state, lab, before): &(&str, LabState, Vec<Message>)| {
        // Several of a kind are the same button many times over: a few of them are enough.
        let mut found: BTreeMap<String, BTreeMap<String, Message>> = BTreeMap::new();
        let app = make(*lab, before);
        let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view());
        for y in (8..1500).step_by(20) {
            for x in (8..1400).step_by(28) {
                ui.point_at(iced::Point::new(x as f32, y as f32));
                let _ = ui.simulate(iced_test::simulator::click());
            }
        }
        // The line beside the terminal is thin.
        for x in (8..1400).step_by(5) {
            ui.point_at(iced::Point::new(x as f32, 700.0));
            let _ = ui.simulate(iced_test::simulator::click());
        }
        for message in ui.into_messages() {
            let name = format!("{message:?}");
            let kind = name.split(['(', ' ']).next().unwrap_or(&name).to_owned();
            if !["Drag", "Zoom", "Terminal"].contains(&kind.as_str()) {
                found.entry(kind).or_default().insert(name, message);
            }
        }
        for message in found.values().flat_map(|all| all.values().take(4)) {
            let mut app = make(*lab, before);
            drop(app.update(message.clone()));
            let settings = iced::Settings::default();
            drop(iced_test::Simulator::with_size(settings, size, app.view()));
        }
        let names = found.into_keys().map(|kind| format!("{state}: {kind}"));
        names.collect::<Vec<_>>()
    };
    let states = states();
    let seen: BTreeSet<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = states
            .chunks(states.len().div_ceil(4))
            .map(|part| scope.spawn(|| part.iter().flat_map(&press_all).collect::<Vec<_>>()))
            .collect();
        let done = workers.into_iter().map(|w| w.join().expect("no panic"));
        done.flatten().collect()
    });
    for wanted in [
        "tasks: Go",
        "tasks: Courses",
        "courses: Exam",
        "courses: Courses",
        "tasks: Part",
        "tasks: Filter",
        "tasks: Open",
        "tasks: Random",
        "tasks: Theme",
        "tasks: LabCard",
        "tasks: Languages",
        "languages: Language",
        "languages: Languages",
        "card: LabStop",
        "card off: LabUp",
        "card none: LabUp",
        "card missing: LabInstall",
        "fresh: Start",
        "off: Start",
        "none: Start",
        "missing: Start",
        "none: LabUp",
        "off: LabUp",
        "missing: LabInstall",
        "installing: LabLook",
        "working: Check",
        "working: Start",
        "working: Tab",
        "hints: Hint",
        "closed solution: Peek",
        "solution: Copy",
        "question: Pick",
        "picked: Answer",
        "answered: Next",
        "exam: Begin",
        "exam: Harder",
        "exam courses: ExamFor",
        "exam off: Begin",
        "ready: Clock",
        "ready: CallOff",
        "sitting: Turn",
        "sitting: Books",
        "sitting: Copy",
        "books: Link",
        "sitting: Flag",
        "sitting: Finish",
        "asking: Grade",
        "asking: Finish",
        "progress: Exam",
        "settings: Language",
        "settings: Theme",
        "settings: Scale",
        "settings: TerminalSize",
        "settings: Calm",
        "program: Quiet",
        "settings: SettingsTab",
        "lab: Ask",
        "lab: LabStop",
        "working: Grab",
        "wide: Widen",
        "wide: Map",
        "tasks: SetOut",
        "tasks: Calendar",
        "calendar: ExamDay",
        "calendar: Month",
        "calendar: Calendar",
        "welcome: Welcome",
        "welcome: Language",
        "welcome from: Path",
        "welcome exam: ExamFor",
        "welcome exam: Calendar",
        "drill: Drill",
        "lessons: Lesson",
        "lessons: Copy",
        "go task: Lesson",
        "go task: Tab",
        "drilling: Drill",
        "training: Filter",
        "sure: Do",
        "sure: Ask",
        "trouble: Dismiss",
        "closing: Leave",
        "closing: CloseWith",
        "leaving: Close",
        "lab: Closing",
        "program: CarryIn",
    ] {
        assert!(seen.contains(wanted), "{wanted} is missing: {seen:#?}");
    }
}

/// Whatever glides, grows or fades has to arrive: some seconds later every page looks as it does
/// for those who want no motion. The pictures are all taken without motion, so nobody would see
/// that a part of a page never comes.
#[test]
fn all_motion_ends_where_it_should() {
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::{Event, mouse, window};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    let size = Size::new(1400.0, 880.0);
    // What goes round and round never arrives.
    let turning = ["installing", "leaving"];
    let all = states();
    let part = |mine: usize| {
        let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
        let made = iced_test::futures::futures::executor::block_on(made);
        let mut renderer = made.expect("renderer");
        let mut wrong = Vec::new();
        for (nth, (name, lab, messages)) in states().into_iter().enumerate() {
            if nth % 4 != mine || turning.contains(&name) {
                continue;
            }
            let mut app = fresh();
            app.lab_state = lab;
            for message in messages {
                drop(app.update(message));
            }
            if name == "working" {
                // The map stands above a terminal.
                with_a_fresh_terminal(&mut app);
                app.sight = Some(sight("frontend", "8080", true));
                assert!(app.mapped());
            }
            let mut last = |still: bool| {
                crate::smooth::keep_still(still);
                let mut cache = Cache::default();
                let start = Instant::now();
                for step in 0..=30_u64 {
                    let now = start + Duration::from_millis(step * 130);
                    app.frame = now;
                    let mut ui = UserInterface::build(app.view(), size, cache, &mut renderer);
                    let frame = Event::Window(window::Event::RedrawRequested(now));
                    let _ = ui.update(
                        &[frame],
                        mouse::Cursor::Unavailable,
                        &mut renderer,
                        &mut clipboard::Null,
                        &mut Vec::new(),
                    );
                    let text_color = app.colors().text;
                    let style = iced::advanced::renderer::Style { text_color };
                    let theme = crate::theme::theme(app.dark);
                    let nowhere = mouse::Cursor::Unavailable;
                    if step == 30 {
                        ui.draw(&mut renderer, &theme, &style, nowhere);
                    }
                    cache = ui.into_cache();
                }
                renderer.screenshot(iced::Size::new(1400, 880), 1.0, app.colors().ground)
            };
            let (moved, stood) = (last(false), last(true));
            let far = |(a, b): (&u8, &u8)| a.abs_diff(*b) > 24;
            let differ = moved.iter().zip(&stood).filter(|x| far(*x)).count();
            if differ > 60 {
                wrong.push(format!("{name}: {differ}"));
                if let Ok(out) = std::env::var("FRAMES") {
                    std::fs::write(format!("{out}/{name}-moved.rgba"), &moved).expect("write");
                    std::fs::write(format!("{out}/{name}-stood.rgba"), &stood).expect("write");
                }
            }
        }
        wrong
    };
    assert!(all.iter().any(|(name, ..)| turning.contains(name)));
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..4).map(|i| scope.spawn(move || part(i))).collect();
        let done = parts.into_iter().map(|p| p.join().expect("a part"));
        done.flatten().collect()
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Changes one thing for another and looks at every frame between: none of them may be darker or
/// brighter than both the first and the last one. That would be seen as a flash.
#[test]
fn nothing_flashes_when_something_changes() {
    use iced::advanced::renderer::Headless;
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    let size = Size::new(1400.0, 880.0);
    let made = iced::Renderer::new(crate::SANS, 16.0.into(), BACKEND.as_deref());
    let mut renderer = iced_test::futures::futures::executor::block_on(made).expect("renderer");
    let shop = || Message::Open("cka-quiet-storefront".into());
    for dark in [true, false] {
        for (name, before, change) in [
            (
                "exam",
                Message::Go(Page::Practice),
                Message::Exam("kcna".into()),
            ),
            ("filter", Message::Go(Page::Practice), Message::Part(None)),
            (
                "cover",
                Message::Go(Page::ExamIntro),
                Message::ExamFor("cks".into()),
            ),
            ("tab", shop(), Message::Tab(Tab::Hints)),
            (
                "page",
                Message::Go(Page::Practice),
                Message::Go(Page::Settings),
            ),
        ] {
            let mut app = fresh();
            app.dark = dark;
            app.lab_state = LabState::Running;
            drop(app.update(before));
            let theme = crate::theme::theme(dark);
            let mut shot = |app: &App, step: usize| -> f32 {
                let mut ui =
                    UserInterface::build(app.view(), size, Cache::default(), &mut renderer);
                let style = iced::advanced::renderer::Style {
                    text_color: app.colors().text,
                };
                ui.draw(
                    &mut renderer,
                    &theme,
                    &style,
                    iced::mouse::Cursor::Unavailable,
                );
                let pixels = iced::Size::new(1400, 880);
                let picture = renderer.screenshot(pixels, 1.0, app.colors().ground);
                if let Ok(out) = std::env::var("FRAMES") {
                    let day = if dark { "night" } else { "day" };
                    let path = format!("{out}/{name}-{day}-{step:02}.rgba");
                    std::fs::write(path, &picture).expect("write");
                }
                let sum: u64 = picture.iter().map(|b| u64::from(*b)).sum();
                sum as f32 / picture.len() as f32
            };
            let settle = |app: &mut App| app.frame = Instant::now() + Duration::from_secs(5);
            settle(&mut app);
            let first = shot(&app, 0);
            drop(app.update(change));
            let start = app.frame;
            let mut between = Vec::new();
            for step in 0..8_u64 {
                app.frame = start + Duration::from_millis(step * 40);
                between.push(shot(&app, step as usize + 1));
            }
            settle(&mut app);
            let last = shot(&app, 9);
            let (low, high) = (first.min(last) - 3.0, first.max(last) + 3.0);
            assert!(
                between.iter().all(|b| (low..=high).contains(b)),
                "{name}: {first} {between:?} {last}"
            );
        }
    }
}
