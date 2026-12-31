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
#[ignore = "writes a picture; run by hand"]
fn a_picture() {
    let var = |name| std::env::var(name).unwrap_or_default();
    let mut app = App::with(Language::Russian, &var("LESSON"));
    app.dark = !var("DARK").is_empty();
    let side = |name, or| var(name).parse().unwrap_or(or);
    let size = Size::new(side("WIDE", 1387.0), side("TALL", 820.0));
    let mut ui = shown(&app, size);
    let picture = ui.snapshot(&app.theme()).unwrap();
    picture.matches_image(var("PICTURE")).unwrap();
}
