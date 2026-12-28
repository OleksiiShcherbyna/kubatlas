//! Every colour, size and radius of the window, in one place.

use iced::widget::{container, rule, scrollable, toggler};
use std::cell::Cell;

use iced::font::Weight;
use iced::{Color, Font, Shadow, Theme, Vector, border};
use kubatlas_content::Language;

const fn hex(v: u32) -> Color {
    Color::from_rgb(
        ((v >> 16) & 0xff) as f32 / 255.0,
        ((v >> 8) & 0xff) as f32 / 255.0,
        (v & 0xff) as f32 / 255.0,
    )
}

const fn veil(v: u32, a: f32) -> Color {
    Color { a, ..hex(v) }
}

/// One pastel in its four strengths.
#[derive(Debug, Clone, Copy)]
pub struct Hue {
    /// The ground of a card or of what is chosen.
    pub wash: Color,
    /// A button.
    pub fill: Color,
    /// A bar or a ring, which nobody has to read.
    pub bar: Color,
    /// Words and icons.
    pub ink: Color,
}

const fn hue(wash: u32, fill: u32, bar: u32, ink: u32) -> Hue {
    Hue {
        wash: hex(wash),
        fill: hex(fill),
        bar: hex(bar),
        ink: hex(ink),
    }
}

/// The colours of one theme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Behind everything.
    pub ground: Color,
    /// Of a card.
    pub panel: Color,
    /// A hollow in it: a track, a quiet button.
    pub raised: Color,
    pub hover: Color,
    pub line: Color,
    /// A mark that is there and says nothing yet.
    pub mark: Color,
    pub text: Color,
    pub soft: Color,
    pub faint: Color,
    /// Under a card.
    pub shadow: Color,
    /// Under the chosen one of several.
    pub thumb: Color,
    /// The words on a pastel button.
    pub on_accent: Color,
    /// Of the exam that is chosen: it sets the tone of the whole window.
    pub hue: Hue,
    pub accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same as whole pastels: good, warn and bad.
    pub signs: [Hue; 3],
    /// Mint, sky, lilac, apricot and rose: one for each exam, in the order they are shown.
    pub exams: [Hue; 5],
}

const NIGHT: [Hue; 5] = [
    hue(0x263d40, 0x9adccb, 0x86cfbd, 0xa6e3d3),
    hue(0x283a51, 0xa6ccf2, 0x90bbe6, 0xb2d4f7),
    hue(0x35314f, 0xc6b9f1, 0xb0a1e4, 0xd0c5f7),
    hue(0x423a2e, 0xf0d197, 0xe2bd78, 0xf4d9a6),
    hue(0x442f3b, 0xf2b6c8, 0xe39db3, 0xf6c2d1),
];

const DAY: [Hue; 5] = [
    hue(0xdff4ee, 0xa9e0d2, 0x6cc4b0, 0x1c6052),
    hue(0xe1eefc, 0xb1d4f6, 0x78b0e4, 0x255684),
    hue(0xebe6fb, 0xcdc2f3, 0xa594e2, 0x55438d),
    hue(0xfdf1da, 0xf6d59a, 0xe6b45a, 0x724c0d),
    hue(0xfce6ec, 0xf6bfcf, 0xe593ab, 0x8c3454),
];

pub const DARK: Colors = Colors {
    ground: hex(0x1d212d),
    panel: hex(0x252a39),
    raised: hex(0x2e3446),
    hover: hex(0x353c50),
    line: hex(0x353c4f),
    mark: hex(0x59637b),
    text: hex(0xe9ecf5),
    soft: hex(0xbbc2d3),
    faint: hex(0xa9b1c5),
    shadow: veil(0x0a0c14, 0.28),
    thumb: hex(0x3b4359),
    on_accent: hex(0x1f2a36),
    hue: NIGHT[0],
    accent: NIGHT[0].ink,
    good: hex(0xa5dfb9),
    warn: hex(0xf4d9a6),
    bad: hex(0xf6b9bf),
    signs: [
        hue(0x273d36, 0x9bd8b1, 0x8bcca3, 0xa5dfb9),
        NIGHT[3],
        hue(0x452f37, 0xf2b0b7, 0xe5979f, 0xf6b9bf),
    ],
    exams: NIGHT,
};

pub const LIGHT: Colors = Colors {
    ground: hex(0xf2f5f9),
    panel: hex(0xffffff),
    raised: hex(0xedf1f6),
    hover: hex(0xe5ebf3),
    line: hex(0xe1e7ef),
    mark: hex(0xb9c4d2),
    text: hex(0x28313f),
    soft: hex(0x4d596b),
    faint: hex(0x586476),
    shadow: veil(0x3a4a66, 0.10),
    thumb: hex(0xffffff),
    on_accent: hex(0x1f2a36),
    hue: DAY[0],
    accent: DAY[0].ink,
    good: hex(0x21613f),
    warn: hex(0x724c0d),
    bad: hex(0x953042),
    signs: [
        hue(0xe0f4e7, 0xabe0be, 0x74c492, 0x21613f),
        DAY[3],
        hue(0xfce4e7, 0xf5bac1, 0xe58b97, 0x953042),
    ],
    exams: DAY,
};

/// The fonts of one language.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub text: Font,
    pub strong: Font,
    pub code: Font,
}

impl Face {
    pub fn of(language: Language) -> Self {
        let weight = |font, weight| Font { weight, ..font };
        match language {
            Language::English => Self {
                text: crate::UBUNTU,
                strong: weight(crate::UBUNTU, Weight::Medium),
                code: crate::UBUNTU_MONO,
            },
            Language::Ukrainian | Language::Russian => Self {
                text: crate::FONT,
                strong: weight(crate::FONT, Weight::Semibold),
                code: Font::MONOSPACE,
            },
        }
    }
}

thread_local! {
    static FACE: Cell<Face> = Cell::new(Face::of(Language::English));
}

/// The fonts of the page that is being put together.
pub fn face() -> Face {
    FACE.get()
}

/// Sets them: the first thing a page does. Pages are put together on one thread, one at a time.
pub fn set_face(language: Language) {
    FACE.set(Face::of(language));
}

/// Text sizes.
pub const SMALL: f32 = 13.0;
pub const BODY: f32 = 15.0;
pub const LARGE: f32 = 18.0;
pub const TITLE: f32 = 26.0;

/// The corners of everything that has corners.
pub const RADIUS: f32 = 11.0;
/// Of whole cards.
pub const ROUND: f32 = 18.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;
pub const FAR: f32 = 32.0;

/// The bar of the window, dark on light pages too, like the terminal.
pub const BAR: Color = hex(0x171a25);
/// The ground of the terminal, and what is selected in it.
pub const TERMINAL: Color = hex(0x1a1e2a);
pub const SELECTED: Color = hex(0x3a4662);

/// The colours of a theme in the tone of one exam.
pub fn colors(dark: bool, exam: usize) -> Colors {
    let all = if dark { DARK } else { LIGHT };
    let hue = all.exams.get(exam).copied().unwrap_or(all.hue);
    Colors {
        hue,
        accent: hue.ink,
        ..all
    }
}

/// The colours of what lies on the bar of the window.
pub fn bar_colors(exam: usize) -> Colors {
    Colors {
        ground: BAR,
        raised: hex(0x232838),
        hover: hex(0x2c3246),
        ..colors(true, exam)
    }
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn theme(dark: bool) -> Theme {
    let c = colors(dark, 0);
    Theme::custom(
        if dark { "Night" } else { "Day" },
        iced::theme::Palette {
            background: c.ground,
            text: c.text,
            primary: c.accent,
            success: c.good,
            warning: c.warn,
            danger: c.bad,
        },
    )
}

/// One plain colour.
pub fn plain(back: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        ..container::Style::default()
    }
}

/// How the shadow under something falls that lies `rise` high.
pub fn shadow(c: Colors, rise: f32) -> Shadow {
    Shadow {
        color: with_alpha(c.shadow, c.shadow.a * rise.min(1.0)),
        offset: Vector::new(0.0, 1.0 + 2.0 * rise),
        blur_radius: 4.0 + 8.0 * rise,
    }
}

pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    sheet(c.panel, c)
}

/// A card with a ground of its own.
pub fn sheet(back: Color, c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(ROUND),
        shadow: shadow(c, 1.0),
        ..container::Style::default()
    }
}

/// A card above everything else.
pub fn afloat(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.panel.into()),
        border: border::rounded(RADIUS).width(1).color(c.line),
        shadow: shadow(c, 2.5),
        ..container::Style::default()
    }
}

/// A pastel field without a shadow.
pub fn field(back: Color, round: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(round),
        ..container::Style::default()
    }
}

/// The common ground of several of which one is chosen.
pub fn track(c: Colors) -> impl Fn(&Theme) -> container::Style {
    field(c.raised, RADIUS + 3.0)
}

pub fn toggle(c: Colors) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    move |theme, status| {
        let on = match status {
            toggler::Status::Active { is_toggled }
            | toggler::Status::Hovered { is_toggled }
            | toggler::Status::Disabled { is_toggled } => is_toggled,
        };
        toggler::Style {
            background: (if on { c.hue.bar } else { c.mark }).into(),
            foreground: Color::WHITE.into(),
            ..toggler::default(theme, status)
        }
    }
}

/// The whole pastel that `tone` is the ink of.
pub fn hue_of(c: Colors, tone: Color) -> Hue {
    let mut all = c.signs.into_iter().chain(c.exams);
    all.find(|h| h.ink == tone).unwrap_or(Hue {
        wash: c.raised,
        fill: c.raised,
        bar: tone,
        ink: tone,
    })
}

/// The colour of a bar that speaks in `tone`.
pub fn bar(c: Colors, tone: Color) -> Color {
    hue_of(c, tone).bar
}

/// A box with a wash of `tone`: a result, a warning.
pub fn tinted(c: Colors, tone: Color) -> impl Fn(&Theme) -> container::Style {
    field(hue_of(c, tone).wash, RADIUS)
}

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The one thing to do next.
    Primary,
    /// Anything else.
    Plain,
    /// Nothing but its text until the pointer is on it.
    Quiet,
    /// The chosen one of several, in a [`crate::smooth::choice`].
    Chosen,
    /// What cannot be undone.
    Danger,
    /// Only words, in the colour of the accent.
    Link,
    /// An answer to a question.
    Answer,
    /// An answer that was picked.
    Picked,
    /// An answer that turned out right.
    Right,
    /// An answer that turned out wrong.
    Wrong,
}

/// The colours of a button at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub back: Color,
    pub text: Color,
    pub edge: Color,
    /// How high it lies: 0 is flat, 1 at rest, more under the pointer.
    pub rise: f32,
}

pub fn paint(c: Colors, look: Look, on: bool, over: bool, down: bool) -> Paint {
    let none = Color::TRANSPARENT;
    let [good, _, bad] = c.signs;
    let height = match (down, over) {
        (true, _) => 0.4,
        (_, true) => 1.9,
        _ => 1.0,
    };
    let (back, text, edge, rise) = match look {
        Look::Primary | Look::Plain if !on => (c.raised, c.faint, none, 0.0),
        Look::Primary => (c.hue.fill, c.on_accent, none, height),
        Look::Right => (good.wash, c.text, good.bar, 0.0),
        Look::Wrong => (bad.wash, c.text, bad.bar, 0.0),
        Look::Picked => (c.hue.wash, c.text, c.hue.bar, height),
        Look::Answer if !on => (c.panel, c.soft, none, 0.0),
        Look::Answer if over || down => (c.panel, c.text, c.hue.bar, height),
        Look::Answer => (c.panel, c.text, none, height),
        Look::Plain if over || down => (c.hue.wash, c.accent, none, 0.0),
        Look::Plain => (c.raised, c.text, none, 0.0),
        // The mark behind the chosen one is drawn by what holds them all.
        Look::Chosen => (none, c.accent, none, 0.0),
        Look::Danger if over => (bad.fill, c.on_accent, none, 0.0),
        Look::Danger => (bad.wash, bad.ink, none, 0.0),
        Look::Link if over => (none, c.text, none, 0.0),
        Look::Link => (none, c.accent, none, 0.0),
        Look::Quiet if !on => (none, c.faint, none, 0.0),
        Look::Quiet if over || down => (c.hover, c.text, none, 0.0),
        Look::Quiet => (none, c.soft, none, 0.0),
    };
    Paint {
        back,
        text,
        edge,
        rise,
    }
}

pub fn line(c: Colors) -> impl Fn(&Theme) -> rule::Style {
    move |_| rule::Style {
        color: c.line,
        radius: border::radius(0),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

/// A scrollbar that is seen but does not ask for attention.
pub fn scroll(c: Colors) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut style = scrollable::default(theme, status);
        for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
            rail.background = None;
            rail.scroller.background = c.line.into();
            rail.scroller.border = border::rounded(3);
        }
        style
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let part = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(c.r) + 0.7152 * part(c.g) + 0.0722 * part(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_text_can_be_read() {
        for exam in 0..5 {
            for c in [colors(true, exam), colors(false, exam), bar_colors(exam)] {
                let words = [c.text, c.soft, c.faint, c.accent];
                let grounds = [c.ground, c.panel, c.raised, c.thumb, c.hue.wash];
                let pastels = c.signs.into_iter().chain(c.exams);
                for back in grounds.into_iter().chain(pastels.clone().map(|h| h.wash)) {
                    let inks = pastels.clone().map(|h| h.ink);
                    for text in words.into_iter().chain(inks) {
                        let got = contrast(text, back);
                        assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                    }
                }
                for hue in pastels {
                    assert!(contrast(c.on_accent, hue.fill) >= 7.0);
                }
                assert!(contrast(c.text, c.hover) >= 7.0);
            }
        }
        assert!(contrast(DARK.text, TERMINAL) >= 9.0);
    }
}
