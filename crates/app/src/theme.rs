//! Every colour, size and radius of the window, in one place.

use iced::widget::{container, rule, scrollable, toggler};
use std::cell::Cell;

use iced::font::Weight;
use iced::{Background, Border, Color, Font, Theme, border};
use kubatlas_content::Language;

const fn hex(v: u32) -> Color {
    Color::from_rgb(
        ((v >> 16) & 0xff) as f32 / 255.0,
        ((v >> 8) & 0xff) as f32 / 255.0,
        (v & 0xff) as f32 / 255.0,
    )
}

/// The colours of one theme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub ground: Color,
    pub panel: Color,
    pub raised: Color,
    pub hover: Color,
    pub line: Color,
    pub text: Color,
    pub soft: Color,
    pub faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
}

/// A night sea chart.
pub const DARK: Colors = Colors {
    ground: hex(0x141b24),
    panel: hex(0x1a232e),
    raised: hex(0x222d3a),
    hover: hex(0x293646),
    line: hex(0x2d3a49),
    text: hex(0xe3e9f0),
    soft: hex(0xaab7c5),
    faint: hex(0x8a99aa),
    accent: hex(0x6cc5b5),
    on_accent: hex(0x0c2621),
    good: hex(0x7cc99b),
    warn: hex(0xe0b870),
    bad: hex(0xee8e92),
};

/// The same chart by day.
pub const LIGHT: Colors = Colors {
    ground: hex(0xf5f6f4),
    panel: hex(0xfefefd),
    raised: hex(0xecefed),
    hover: hex(0xe3e9e6),
    line: hex(0xdbe1de),
    text: hex(0x26323c),
    soft: hex(0x4c5b68),
    faint: hex(0x5d6b78),
    accent: hex(0x1f7568),
    on_accent: hex(0xffffff),
    good: hex(0x2b7149),
    warn: hex(0x7d5a16),
    bad: hex(0xb23f4c),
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
pub const RADIUS: f32 = 10.0;
/// Of whole cards.
pub const ROUND: f32 = 14.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;
pub const FAR: f32 = 32.0;

pub fn colors(dark: bool) -> Colors {
    if dark { DARK } else { LIGHT }
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn theme(dark: bool) -> Theme {
    let c = colors(dark);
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

pub fn panel(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c.panel)),
        ..container::Style::default()
    }
}

pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c.panel)),
        border: Border {
            color: c.line,
            width: 1.0,
            radius: border::radius(RADIUS),
        },
        ..container::Style::default()
    }
}

/// The common ground of several of which one is chosen.
pub fn track(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c.raised)),
        border: border::rounded(RADIUS + 3.0),
        ..container::Style::default()
    }
}

pub fn toggle(c: Colors) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    move |theme, status| {
        let on = match status {
            toggler::Status::Active { is_toggled }
            | toggler::Status::Hovered { is_toggled }
            | toggler::Status::Disabled { is_toggled } => is_toggled,
        };
        toggler::Style {
            background: (if on { c.accent } else { c.line }).into(),
            foreground: (if on { c.on_accent } else { c.soft }).into(),
            ..toggler::default(theme, status)
        }
    }
}

/// A box with a tint of `tone`: a result, a warning.
pub fn tinted(tone: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(with_alpha(tone, 0.12))),
        border: border::rounded(RADIUS),
        ..container::Style::default()
    }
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
    /// A card one can choose; the frame around the chosen one is drawn by what holds them all.
    Card,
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
}

/// Behind the chosen one of several.
pub fn chosen(c: Colors) -> Color {
    with_alpha(c.accent, 0.15)
}

pub fn paint(c: Colors, look: Look, on: bool, over: bool, down: bool) -> Paint {
    let none = Color::TRANSPARENT;
    let blend = |a: Color, b: Color, t: f32| {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Color::from_rgb(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
    };
    let (back, text, edge) = match look {
        Look::Primary if !on => (c.raised, c.faint, none),
        Look::Primary if down => (blend(c.accent, c.ground, 0.22), c.on_accent, none),
        Look::Primary if over => (blend(c.accent, c.ground, 0.10), c.on_accent, none),
        Look::Primary => (c.accent, c.on_accent, none),
        Look::Right => (with_alpha(c.good, 0.13), c.text, with_alpha(c.good, 0.55)),
        Look::Wrong => (with_alpha(c.bad, 0.13), c.text, with_alpha(c.bad, 0.55)),
        Look::Picked => (chosen(c), c.text, with_alpha(c.accent, 0.70)),
        Look::Plain if !on => (c.raised, c.faint, none),
        Look::Answer if !on => (c.panel, c.soft, c.line),
        Look::Plain | Look::Answer if down => (c.line, c.text, with_alpha(c.accent, 0.35)),
        Look::Plain | Look::Answer if over => (c.hover, c.text, with_alpha(c.accent, 0.35)),
        Look::Plain => (c.raised, c.text, none),
        Look::Answer => (c.panel, c.text, c.line),
        // The mark behind the chosen one is drawn by what holds them all.
        Look::Chosen => (none, c.accent, none),
        Look::Card if over || down => (c.hover, c.text, with_alpha(c.accent, 0.35)),
        Look::Card => (c.panel, c.text, c.line),
        Look::Danger if over => (with_alpha(c.bad, 0.28), c.text, with_alpha(c.bad, 0.7)),
        Look::Danger => (with_alpha(c.bad, 0.15), c.bad, with_alpha(c.bad, 0.5)),
        Look::Link if over => (none, c.text, none),
        Look::Link => (none, c.accent, none),
        Look::Quiet if !on => (none, c.faint, none),
        Look::Quiet if down => (c.line, c.text, none),
        Look::Quiet if over => (c.hover, c.text, none),
        Look::Quiet => (none, c.soft, none),
    };
    Paint { back, text, edge }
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
            rail.scroller.background = Background::Color(c.hover);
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
        for c in [DARK, LIGHT] {
            for back in [c.ground, c.panel, c.raised] {
                for text in [c.text, c.soft, c.faint, c.accent, c.good, c.warn, c.bad] {
                    let got = contrast(text, back);
                    assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                }
            }
            assert!(contrast(c.on_accent, c.accent) >= 4.5);
        }
    }
}
