//! The two fonts everything is written in.

use iced::advanced::graphics::text::cosmic_text;

/// The font of the window, and the one of code and of the terminal.
pub const SANS: iced::Font = iced::Font::with_name("Source Sans 3");
pub const MONO: iced::Font = iced::Font {
    family: iced::font::Family::Name("JetBrains Mono"),
    ..iced::Font::MONOSPACE
};
const FONT_FILES: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/SourceSans3-Variable.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Variable.ttf"),
];

/// Puts the fonts in the list of fonts, once for each weight in use.
///
/// A file holds every weight but says it is only one of them. Asked for another one, the search
/// would take another font whose weight fits exactly.
pub fn load_font() {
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
