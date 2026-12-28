//! Every colour, size and radius of the window, in one place.

use iced::widget::{button, container, rule, scrollable};
use iced::{Background, Border, Color, Theme, border};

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
    ground: hex(0x0e1620),
    panel: hex(0x131d29),
    raised: hex(0x1a2634),
    hover: hex(0x223142),
    line: hex(0x263648),
    text: hex(0xe8eef5),
    soft: hex(0xa9b8c9),
    faint: hex(0x8496aa),
    accent: hex(0x45c4b0),
    on_accent: hex(0x06201c),
    good: hex(0x55c48a),
    warn: hex(0xe5b04a),
    bad: hex(0xf27480),
};

/// The same chart by day.
pub const LIGHT: Colors = Colors {
    ground: hex(0xf4f6f8),
    panel: hex(0xffffff),
    raised: hex(0xebeff3),
    hover: hex(0xdfe6ec),
    line: hex(0xd3dce5),
    text: hex(0x17212c),
    soft: hex(0x44556a),
    faint: hex(0x5a6b7e),
    accent: hex(0x0b7567),
    on_accent: hex(0xffffff),
    good: hex(0x1a7448),
    warn: hex(0x855b00),
    bad: hex(0xc0344a),
};

/// Text sizes.
pub const SMALL: f32 = 13.0;
pub const BODY: f32 = 15.0;
pub const LARGE: f32 = 18.0;
pub const TITLE: f32 = 26.0;

/// The corners of everything that has corners.
pub const RADIUS: f32 = 8.0;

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
    /// The chosen one of several.
    Chosen,
    /// An answer that turned out right.
    Right,
    /// An answer that turned out wrong.
    Wrong,
}

pub fn pressable(c: Colors, look: Look) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let (back, text) = match look {
            Look::Primary if over => (with_alpha(c.accent, 0.88), c.on_accent),
            Look::Primary => (c.accent, c.on_accent),
            Look::Chosen => (with_alpha(c.accent, 0.16), c.accent),
            Look::Right => (with_alpha(c.good, 0.16), c.text),
            Look::Wrong => (with_alpha(c.bad, 0.16), c.text),
            Look::Plain => (if over { c.hover } else { c.raised }, c.text),
            Look::Quiet if over => (c.hover, c.text),
            Look::Quiet => (Color::TRANSPARENT, c.soft),
        };
        let off = matches!(status, button::Status::Disabled);
        button::Style {
            background: Some(Background::Color(if off && look == Look::Primary {
                c.raised
            } else {
                back
            })),
            text_color: if off { c.faint } else { text },
            border: border::rounded(RADIUS),
            ..button::Style::default()
        }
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
