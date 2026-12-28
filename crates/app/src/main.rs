//! Kubatlas: practice for the Kubernetes exams, in a window.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
// Without this Windows opens a console window beside the program.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod icon;
mod logo;
#[cfg(test)]
mod pictures;
mod settings;
mod shell;
mod smooth;
mod theme;
mod tips;
mod view;
mod words;

use app::App;
use iced::advanced::graphics::text::cosmic_text;

/// The font of everything but the terminal and code. English is set in the fonts of Ubuntu.
const FONT: iced::Font = iced::Font::with_name("Source Sans 3");
const UBUNTU: iced::Font = iced::Font::with_name("Ubuntu");
const UBUNTU_MONO: iced::Font = iced::Font::with_name("Ubuntu Mono");
const UBUNTU_FILES: [&[u8]; 3] = [
    include_bytes!("../assets/fonts/ubuntu/Ubuntu-Regular.ttf"),
    include_bytes!("../assets/fonts/ubuntu/Ubuntu-Medium.ttf"),
    include_bytes!("../assets/fonts/ubuntu/UbuntuMono-Regular.ttf"),
];
const FONT_FILE: &[u8] = include_bytes!("../assets/fonts/SourceSans3-Variable.ttf");

/// The icon of the window: 64 by 64 points, four bytes each.
const ICON: &[u8] = include_bytes!("../../../assets/icon-64.rgba");

/// Puts the font in the list of fonts, once for each weight in use.
///
/// The file holds every weight but says it is the thinnest one. Asked for a usual one, the search
/// would take another font whose weight fits exactly.
fn load_font() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let system = iced::advanced::graphics::text::font_system();
        // A poisoned lock still holds a list of fonts that can be used.
        let mut system = system.write().unwrap_or_else(|e| e.into_inner());
        system.load_font(FONT_FILE.into());
        for file in UBUNTU_FILES {
            system.load_font(file.into());
        }
        let fonts = system.raw().db_mut();
        // Ubuntu is here in two weights. Asked for a bold one, the search would take another font.
        let medium = |f: &&cosmic_text::fontdb::FaceInfo| {
            f.weight.0 == 500 && f.families.iter().any(|(name, _)| name == "Ubuntu")
        };
        let bold = fonts.faces().find(medium).cloned();
        if let Some(mut face) = bold {
            face.weight = cosmic_text::fontdb::Weight::BOLD;
            fonts.push_face_info(face);
        }
        let ours = |f: &&cosmic_text::fontdb::FaceInfo| {
            f.families.iter().any(|(name, _)| name == "Source Sans 3")
        };
        let face = fonts.faces().find(ours).cloned();
        if let Some(face) = face {
            for weight in [400, 600, 700] {
                let mut face = face.clone();
                face.weight = cosmic_text::fontdb::Weight(weight);
                fonts.push_face_info(face);
            }
        }
    });
}

fn main() -> iced::Result {
    // The search through the fonts of the system takes a quarter of a second. Meanwhile the window
    // opens; the first page waits for the fonts.
    std::thread::spawn(load_font);
    iced::application(App::boot, App::update, App::view)
        .title("Kubatlas")
        .theme(App::theme)
        .style(App::style)
        .subscription(App::subscription)
        .scale_factor(App::scale)
        .default_font(FONT)
        .antialiasing(true)
        .window(iced::window::Settings {
            size: iced::Size::new(1360.0, 860.0),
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
