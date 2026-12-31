//! The living lessons in a browser: the apple tree of Git, the ice of Linux, the harbor of Docker,
//! the apiary of Kubernetes.
//!
//! The board, its drawings and the pieces of the page are the very files of the program
//! (`crates/app/src`). Here is only what stands around them: which lesson is open, and the bar.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod app;
// It also stands in practices and exams, which are not here.
#[allow(dead_code)]
#[path = "../../app/src/board/mod.rs"]
mod board;
mod book;
mod kept;
mod page;
#[cfg(test)]
mod tests;

/// Files of the program of which only a part is needed here.
macro_rules! shared {
    ($($name:ident: $file:literal;)*) => { $(
        #[allow(dead_code)]
        #[path = $file]
        mod $name;
    )* };
}
shared! {
    code: "../../app/src/code.rs";
    daily: "../../app/src/daily.rs";
    fonts: "../../app/src/fonts.rs";
    icon: "../../app/src/icon.rs";
    layers: "../../app/src/layers.rs";
    logo: "../../app/src/logo.rs";
    say: "../../app/src/say.rs";
    scene: "../../app/src/scene.rs";
    sketch: "../../app/src/sketch.rs";
    smooth: "../../app/src/smooth.rs";
    theme: "../../app/src/theme.rs";
    view: "../../app/src/pieces.rs";
}

use app::App;
use fonts::{MONO, SANS, load_font};

/// In a page the canvas takes the place of the words that say it is coming.
fn window() -> iced::window::Settings {
    iced::window::Settings {
        size: iced::Size::new(1387.0, 820.0),
        #[cfg(target_arch = "wasm32")]
        platform_specific: iced::window::settings::PlatformSpecific {
            target: Some("play".to_owned()),
        },
        ..iced::window::Settings::default()
    }
}

fn main() -> iced::Result {
    load_font();
    iced::application(App::boot, App::update, App::view)
        .title(App::title_of_window)
        .theme(App::theme)
        .style(App::style)
        .default_font(SANS)
        .antialiasing(true)
        .window(window())
        .run()
}
