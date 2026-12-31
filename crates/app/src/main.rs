//! Kubatlas: practice for the Kubernetes exams, in a window.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
// Without this Windows opens a console window beside the program.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod bench;
mod board;
mod book;
mod code;
mod course;
mod daily;
mod date;
mod drill;
mod fonts;
mod history;
mod icon;
mod layers;
#[cfg(test)]
mod live;
mod logo;
#[cfg(target_os = "macos")]
mod mac;
mod map;
#[cfg(test)]
mod pictures;
mod pieces;
mod player;
mod practice;
mod rank;
mod review;
mod say;
mod scene;
mod settings;
mod shell;
mod sitting;
mod sketch;
mod smooth;
mod start;
mod theme;
mod videos;
mod view;
mod voyage;
mod welcome;
mod words;

use app::App;
use fonts::{MONO, SANS, load_font};

/// The icon of the window: 64 by 64 points, four bytes each.
const ICON: &[u8] = include_bytes!("../../../assets/icon-64.rgba");

fn main() -> std::process::ExitCode {
    if !start::begin() {
        return std::process::ExitCode::SUCCESS;
    }
    match window() {
        Ok(()) => {
            // Closed at once is no failure.
            start::stands();
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            start::give_up(&e.to_string());
            std::process::ExitCode::FAILURE
        }
    }
}

fn window() -> iced::Result {
    // The search through the fonts of the system takes a quarter of a second. Meanwhile the window
    // opens; the first page waits for the fonts.
    std::thread::spawn(load_font);
    iced::application(App::boot, App::update, App::view)
        .title("Kubatlas")
        .theme(App::theme)
        .style(App::style)
        .subscription(App::subscription)
        .scale_factor(App::scale)
        .default_font(SANS)
        .antialiasing(true)
        // The cluster may have to be turned off before.
        .exit_on_close_request(false)
        .window(iced::window::Settings {
            size: iced::Size::new(1400.0, 880.0),
            // macOS takes the icon from the bundle.
            icon: iced::window::icon::from_rgba(ICON.to_vec(), 64, 64).ok(),
            min_size: Some(iced::Size::new(960.0, 620.0)),
            // The buttons of the window lie on our own bar.
            #[cfg(target_os = "macos")]
            platform_specific: iced::window::settings::PlatformSpecific {
                title_hidden: true,
                titlebar_transparent: true,
                fullsize_content_view: true,
            },
            ..iced::window::Settings::default()
        })
        .run()
}
