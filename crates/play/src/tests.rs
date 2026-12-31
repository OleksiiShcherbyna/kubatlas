//! What a visitor of the page can do, without a browser.

use iced::{Settings, Size};
use iced_test::Simulator;
use kubatlas_content::Language;

use crate::app::{App, Message};
use crate::book::Event;

fn shown(app: &App, size: Size) -> Simulator<'_, Message> {
    crate::fonts::load_font();
    crate::smooth::keep_still(true);
    let settings = Settings {
        default_font: crate::fonts::SANS,
        ..Settings::default()
    };
    Simulator::with_size(settings, size, app.view())
}

#[test]
fn every_lesson_here_has_something_to_play_with() {
    let mut app = App::with(Language::English, "");
    for which in 0..app.lessons.len() {
        app.show_lesson(which);
        let id = app.lessons[which].id.clone();
        let open = app.lesson.as_ref().expect("a lesson");
        assert!(open.board().is_some(), "{id}");
    }
    assert!(app.lessons.len() > 50);
}

#[test]
fn the_address_names_the_lesson_and_the_next_one_follows() {
    let mut app = App::with(Language::Russian, "docker-networks");
    let which = app.lesson.as_ref().map(|o| o.which).unwrap();
    assert_eq!(app.lessons[which].id, "docker-networks");
    let _ = app.update(Message::Lesson(Event::Read));
    assert_eq!(app.lesson.as_ref().map(|o| o.which), Some(which + 1));
    // After the last one it begins again.
    app.show_lesson(app.lessons.len() - 1);
    let _ = app.update(Message::Lesson(Event::Read));
    assert_eq!(app.lesson.as_ref().map(|o| o.which), Some(0));
}

#[test]
fn an_address_is_read_as_it_is_written() {
    use crate::page::{read, written};
    let there = written(Language::Ukrainian, "git-branches");
    assert_eq!(read(&there), (Some(Language::Ukrainian), "git-branches"));
    assert_eq!(read("#git-branches"), (None, "git-branches"));
    assert_eq!(read("#ru"), (Some(Language::Russian), ""));
    assert_eq!(read(""), (None, ""));
    // A name nobody knows opens the first lesson.
    let app = App::with(Language::English, "<script>");
    assert_eq!(app.lesson.as_ref().map(|o| o.which), Some(0));
}

#[test]
fn a_lesson_goes_on_where_it_was_left() {
    let mut app = App::with(Language::English, "");
    for which in 0..app.lessons.len() {
        let lesson = app.lessons[which].clone();
        let steps = &lesson.tree.as_ref().unwrap().steps;
        for (nth, step) in steps.iter().enumerate() {
            app.kept.steps.insert(lesson.id.clone(), nth);
            app.lesson = None;
            app.show_lesson(which);
            for line in &step.way {
                let event = crate::board::Event::Do(line.clone());
                let _ = app.update(Message::Lesson(Event::Board(event)));
                // A cluster comes to rest by itself.
                for _ in 0..if lesson.tree.as_ref().unwrap().hive {
                    60
                } else {
                    0
                } {
                    let event = crate::board::Event::Tick;
                    let _ = app.update(Message::Lesson(Event::Board(event)));
                }
            }
            let board = app.lesson.as_ref().and_then(|o| o.board()).unwrap();
            assert_eq!(board.step(), nth + 1, "{} step {nth}", lesson.id);
        }
        // The last step was done, so it is remembered as a whole and not as a place to go on.
        assert!(app.kept.done.contains(&lesson.id), "{}", lesson.id);
        assert!(!app.kept.steps.contains_key(&lesson.id), "{}", lesson.id);
    }
    // The next visit knows all of it, and the address still comes first.
    let note = app.kept.written();
    let kept = crate::kept::Kept::read(&note);
    assert_eq!(kept, app.kept);
    let last = app.lessons.last().unwrap().id.clone();
    let open = |asked: &str| {
        let app = App::again(Language::English, asked, kept.clone());
        app.lessons[app.lesson.as_ref().unwrap().which].id.clone()
    };
    assert_eq!(open(""), last);
    assert_eq!(open("git-branches"), "git-branches");
}

#[test]
fn a_breakage_is_counted_and_told_without_its_secret() {
    let mut app = App::with(Language::Russian, "daily");
    let id = app.lessons[app.lesson.as_ref().unwrap().which].id.clone();
    assert_eq!(app.address(), format!("#ru/{id}"));
    let tree = app.lessons[app.today().unwrap()].tree.clone().unwrap();
    let send = |app: &mut App, event| {
        let _ = app.update(Message::Lesson(Event::Board(event)));
    };
    use crate::board::Event as Hand;
    send(&mut app, Hand::Show);
    send(&mut app, Hand::Do("ls".into()));
    for line in &tree.steps[0].way {
        send(&mut app, Hand::Do(line.clone()));
        for _ in 0..60 {
            send(&mut app, Hand::Tick);
        }
    }
    let told = app.result().unwrap();
    assert!(told.contains("✅") && told.contains("0:0") && told.contains("с подсказкой"));
    assert!(told.ends_with(&format!("#ru/{id}")), "{told}");
    assert!(!told.contains(&tree.steps[0].way[0]) && !told.contains(&tree.task));
    // What is played afterwards does not change the result.
    send(&mut app, Hand::Do("ls".into()));
    assert_eq!(app.result().unwrap(), told);
    send(&mut app, Hand::Share);
    assert!(app.lesson.as_ref().unwrap().board().unwrap().copied);
    // One that is long gone is that of today.
    let app = App::with(Language::English, "daily-0");
    assert_eq!(app.address(), format!("#en/{id}"));
}

#[test]
fn a_broken_note_is_read_as_far_as_it_goes() {
    let kept = crate::kept::Kept::read("dark maybe\ndone git-branches\nstep x\nstep a -1\n\n???");
    assert_eq!(kept.dark, None);
    assert!(kept.done.contains("git-branches") && kept.steps.is_empty());
    // A step that no longer exists.
    let kept = crate::kept::Kept::read("last git-branches\nstep git-branches 99");
    let app = App::again(Language::English, "", kept);
    assert!(app.lesson.unwrap().board().is_some());
}

#[test]
#[ignore = "writes a picture; run by hand"]
fn a_picture() {
    let var = |name| std::env::var(name).unwrap_or_default();
    let tongue = var("TONGUE");
    let tongue = Language::ALL.into_iter().find(|l| l.code() == tongue);
    let mut app = App::with(tongue.unwrap_or(Language::English), &var("LESSON"));
    app.dark = !var("DARK").is_empty();
    // Lines typed before the picture is taken; `tick` lets the cluster live for one beat.
    for line in var("DO")
        .split(';')
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        let what = match line {
            "tick" => crate::board::Event::Tick,
            _ => crate::board::Event::Do(line.to_owned()),
        };
        let _ = app.update(Message::Lesson(Event::Board(what)));
    }
    let side = |name, or| var(name).parse().unwrap_or(or);
    let size = Size::new(side("WIDE", 1387.0), side("TALL", 820.0));
    let mut ui = shown(&app, size);
    let picture = ui.snapshot(&app.theme()).unwrap();
    picture.matches_image(var("PICTURE")).unwrap();
}

/// Films a board while commands are done: `FILM` is the file for ffmpeg, `DO` the commands with
/// the second each comes at (`1.2 git commit;3 git switch main`), `LONG` the seconds in all.
#[test]
#[ignore = "writes a film; run by hand"]
fn a_film() {
    use iced::advanced::renderer::Headless as _;
    use iced::advanced::{clipboard, mouse, renderer::Style};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    use std::io::Write as _;
    use std::time::{Duration, Instant};

    let var = |name| std::env::var(name).unwrap_or_default();
    let number = |name, or: f32| var(name).parse().unwrap_or(or);
    let tongue = var("TONGUE");
    let tongue = Language::ALL.into_iter().find(|l| l.code() == tongue);
    let mut app = App::with(tongue.unwrap_or(Language::English), &var("LESSON"));
    app.dark = !var("DARK").is_empty();
    let size = Size::new(number("WIDE", 1600.0), number("TALL", 640.0));
    let scale = number("SCALE", 1.0);
    let (across, down) = ((size.width * scale) as u32, (size.height * scale) as u32);
    let done = var("DO");
    let mut todo: Vec<(f32, &str)> = done
        .split(';')
        .filter_map(|one| one.trim().split_once(' '))
        .map(|(at, line)| (at.parse().unwrap(), line))
        .collect();

    crate::fonts::load_font();
    crate::smooth::keep_still(false);
    let mut renderer = iced_test::futures::futures::executor::block_on(iced::Renderer::new(
        crate::fonts::SANS,
        16.into(),
        None,
    ))
    .unwrap();
    let mut film = std::process::Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
        ])
        .args(["-s", &format!("{across}x{down}"), "-r", "30", "-i", "-"])
        .args(["-an", "-c:v", "libx264", "-preset", "slow", "-crf", "23"])
        .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv"])
        .args(["-colorspace", "bt709", "-color_primaries", "bt709"])
        .args(["-color_trc", "iec61966-2-1", "-pix_fmt", "yuv420p"])
        .args(["-movflags", "+faststart"])
        .arg(var("FILM"))
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let mut cache = Cache::default();
    for nth in 0..(number("LONG", 10.0) * 30.0) as u32 {
        let time = nth as f32 / 30.0;
        while todo.first().is_some_and(|(at, _)| *at <= time) {
            let (_, line) = todo.remove(0);
            let what = crate::board::Event::Do(line.to_owned());
            let _ = app.update(Message::Lesson(Event::Board(what)));
        }
        let theme = app.theme();
        let board = app.lesson.as_ref().and_then(|o| o.board()).unwrap();
        // With WORDS the page to read is filmed, not the board.
        let seen = if var("WORDS").is_empty() {
            app.stage(board, size)
        } else {
            app.lesson_page(app.lesson.as_ref().unwrap())
        };
        let mut ui = UserInterface::build(seen, size, cache, &mut renderer);
        let now = start + Duration::from_secs_f32(time);
        let tick = iced::Event::Window(iced::window::Event::RedrawRequested(now));
        let mut sent = Vec::new();
        let _ = ui.update(
            &[tick],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut sent,
        );
        let style = Style {
            text_color: iced::Color::BLACK,
        };
        ui.draw(&mut renderer, &theme, &style, mouse::Cursor::Unavailable);
        cache = ui.into_cache();
        // What lives by itself asks for its next step.
        for message in sent {
            let _ = app.update(message);
        }
        let look = iced::theme::Base::base(&theme).background_color;
        let picture = renderer.screenshot(Size::new(across, down), scale, look);
        film.stdin.as_mut().unwrap().write_all(&picture).unwrap();
    }
    drop(film.stdin.take());
    assert!(film.wait().unwrap().success());
}
