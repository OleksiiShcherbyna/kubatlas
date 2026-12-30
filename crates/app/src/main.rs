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
mod date;
mod drill;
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
mod player;
mod practice;
mod rank;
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
use iced::advanced::graphics::text::cosmic_text;

/// The font of the window, and the one of code and of the terminal.
const SANS: iced::Font = iced::Font::with_name("Source Sans 3");
const MONO: iced::Font = iced::Font {
    family: iced::font::Family::Name("JetBrains Mono"),
    ..iced::Font::MONOSPACE
};
const FONT_FILES: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/SourceSans3-Variable.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Variable.ttf"),
];

/// The icon of the window: 64 by 64 points, four bytes each.
const ICON: &[u8] = include_bytes!("../../../assets/icon-64.rgba");

/// Puts the fonts in the list of fonts, once for each weight in use.
///
/// A file holds every weight but says it is only one of them. Asked for another one, the search
/// would take another font whose weight fits exactly.
fn load_font() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let system = iced::advanced::graphics::text::font_system();
        // A poisoned lock still holds a list of fonts that can be used.
        let mut system = system.write().unwrap_or_else(|e| e.into_inner());
        for file in FONT_FILES {
            system.load_font(file.into());
        }
        let fonts = system.raw().db_mut();
        for name in ["Source Sans 3", "JetBrains Mono"] {
            // The last one of this name is ours: the computer may have one too.
            let ours = |f: &&cosmic_text::fontdb::FaceInfo| {
                f.families.iter().any(|(family, _)| family == name)
            };
            let Some(face) = fonts.faces().filter(ours).last().cloned() else {
                continue;
            };
            for weight in [400, 600, 700] {
                let mut face = face.clone();
                face.weight = cosmic_text::fontdb::Weight(weight);
                fonts.push_face_info(face);
            }
        }
    });
}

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
