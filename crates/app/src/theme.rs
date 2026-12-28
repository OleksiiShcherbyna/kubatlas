//! Every colour, size and radius of the window, in one place.

use iced::font::Weight;
use iced::widget::{container, scrollable, text_input, toggler};
use iced::{Color, Font, Shadow, Theme, Vector, border};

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

/// One colour in its four strengths.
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

/// The colours of code.
#[derive(Debug, Clone, Copy)]
pub struct Code {
    pub back: Color,
    pub plain: Color,
    pub command: Color,
    pub word: Color,
    pub flag: Color,
    pub text: Color,
    pub value: Color,
    pub note: Color,
    pub sign: Color,
}

/// The colours of one theme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Behind everything.
    pub ground: Color,
    /// The soft hills at the lower edge of the window.
    pub waves: [Color; 2],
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
    /// The words on a filled button.
    pub on_accent: Color,
    /// A quiet button on a cover.
    pub glass: Color,
    /// The one colour of everything that can be pressed.
    pub hue: Hue,
    pub accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same in all strengths: good, warn and bad.
    pub signs: [Hue; 3],
    /// One for each exam, in the order they are shown.
    pub exams: [Hue; 5],
    /// Their covers, from corner to corner.
    pub covers: [[Color; 2]; 5],
    pub code: Code,
}

const NIGHT: [Hue; 5] = [
    hue(0x1b3a2b, 0x24803f, 0x47bd68, 0x8ce5a5),
    hue(0x14393d, 0x0d7f7c, 0x35b5ad, 0x74dcd3),
    hue(0x222f5a, 0x4169e8, 0x6d8eff, 0xa9bcff),
    hue(0x33295a, 0x7852d6, 0x9d80ee, 0xc6b4ff),
    hue(0x3b2e22, 0xa9590b, 0xe0913c, 0xf6be82),
];

const DAY: [Hue; 5] = [
    hue(0xe2f4e4, 0x25793a, 0x35994c, 0x1b6030),
    hue(0xdcf2f0, 0x0a6d6c, 0x12938e, 0x075a59),
    hue(0xe4eaff, 0x2f55d4, 0x4a72f2, 0x2746b4),
    hue(0xeee8fd, 0x6240bd, 0x8461e0, 0x5232a3),
    hue(0xfbecdb, 0x9a4f08, 0xc96f15, 0x7f4006),
];

pub const DARK: Colors = Colors {
    ground: hex(0x0f1518),
    waves: [hex(0x14251f), hex(0x142230)],
    panel: hex(0x182125),
    raised: hex(0x263237),
    hover: hex(0x1f2a2e),
    line: hex(0x2d3a40),
    mark: hex(0x6b7c84),
    text: hex(0xf0f5f3),
    soft: hex(0xbccac9),
    faint: hex(0xa6b6b6),
    shadow: veil(0x000000, 0.45),
    on_accent: hex(0xffffff),
    glass: veil(0xffffff, 0.12),
    hue: NIGHT[0],
    accent: NIGHT[0].ink,
    good: hex(0x8ce5a5),
    warn: hex(0xffcf70),
    bad: hex(0xffaca2),
    signs: [
        NIGHT[0],
        hue(0x3d3424, 0x946108, 0xf0b23c, 0xffcf70),
        hue(0x452734, 0xc9403a, 0xf5776b, 0xffaca2),
    ],
    exams: NIGHT,
    covers: [
        [hex(0x1d3f68), hex(0x1f5c3c)],
        [hex(0x0f4a55), hex(0x1b5d48)],
        [hex(0x2b3a80), hex(0x1c5074)],
        [hex(0x40307c), hex(0x5c3265)],
        [hex(0x583a16), hex(0x634a1e)],
    ],
    code: Code {
        back: hex(0x10181b),
        plain: hex(0xe3ecea),
        command: hex(0x8fc0ff),
        word: hex(0xd3a8ff),
        flag: hex(0xffc777),
        text: hex(0x9ee6a8),
        value: hex(0xff9f8f),
        note: hex(0x97a8a9),
        sign: hex(0x9eb0b1),
    },
};

pub const LIGHT: Colors = Colors {
    ground: hex(0xf3f4fa),
    waves: [hex(0xe0f1e3), hex(0xe2eafb)],
    panel: hex(0xffffff),
    raised: hex(0xebedf4),
    hover: hex(0xf4f6fa),
    line: hex(0xe2e5ee),
    mark: hex(0x8f98ab),
    text: hex(0x14202b),
    soft: hex(0x434e5e),
    faint: hex(0x535e6e),
    shadow: veil(0x2b3a5e, 0.15),
    on_accent: hex(0xffffff),
    glass: veil(0xffffff, 0.72),
    hue: DAY[0],
    accent: DAY[0].ink,
    good: hex(0x1b6030),
    warn: hex(0x7a4b00),
    bad: hex(0xa3251f),
    signs: [
        DAY[0],
        hue(0xfdf0d3, 0x8a5700, 0xc97f00, 0x7a4b00),
        hue(0xfde8e5, 0xbd332b, 0xe2564c, 0xa3251f),
    ],
    exams: DAY,
    covers: [
        [hex(0xb0cffc), hex(0xcbf0c6)],
        [hex(0xa9e4e6), hex(0xcff2d6)],
        [hex(0xbccaff), hex(0xc9e8ff)],
        [hex(0xd5c9ff), hex(0xf5d8f3)],
        [hex(0xffdcae), hex(0xffedcb)],
    ],
    code: Code {
        back: hex(0xf4f6fb),
        plain: hex(0x1b2733),
        command: hex(0x2146c7),
        word: hex(0x7a2fb5),
        flag: hex(0x9a4a00),
        text: hex(0x0d6b45),
        value: hex(0xb3283f),
        note: hex(0x5a6575),
        sign: hex(0x586374),
    },
};

pub const TEXT: Font = crate::ONEST;
pub const STRONG: Font = Font {
    weight: Weight::Semibold,
    ..crate::ONEST
};
/// For the few words that are as large as a picture.
pub const LOUD: Font = Font {
    weight: Weight::Bold,
    ..crate::ONEST
};
pub const CODE: Font = crate::MONO;

/// Text sizes.
pub const SMALL: f32 = 13.0;
pub const BODY: f32 = 15.0;
pub const LARGE: f32 = 18.0;
pub const TITLE: f32 = 28.0;

/// The corners of a field, a button and a card. Small things are round altogether.
pub const RADIUS: f32 = 12.0;
pub const CARD: f32 = 20.0;
pub const ROUND: f32 = 99.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;

/// The ground of the terminal, dark on light pages too, and what is selected in it.
pub const TERMINAL: Color = hex(0x10191c);
pub const SELECTED: Color = hex(0x2c4a53);

pub const fn colors(dark: bool) -> Colors {
    if dark { DARK } else { LIGHT }
}

pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let part = |a: f32, b: f32| a + (b - a) * t;
    Color {
        r: part(from.r, to.r),
        g: part(from.g, to.g),
        b: part(from.b, to.b),
        a: part(from.a, to.a),
    }
}

pub fn with_alpha(c: Color, a: f32) -> Color {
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

/// One plain colour.
pub fn plain(back: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        ..container::Style::default()
    }
}

/// A card: it lies on the ground, with a shadow by day and by being lighter at night.
pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.panel.into()),
        border: border::rounded(CARD),
        shadow: Shadow {
            color: c.shadow.scale_alpha(0.45),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 12.0,
        },
        ..container::Style::default()
    }
}

/// A card above everything else.
pub fn afloat(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.panel.into()),
        border: border::rounded(RADIUS + 2.0).width(1).color(c.line),
        shadow: Shadow {
            color: c.shadow,
            offset: Vector::new(0.0, 10.0),
            blur_radius: 32.0,
        },
        ..container::Style::default()
    }
}

/// The cover of an exam: its two colours from corner to corner.
pub fn cover([from, to]: [Color; 2]) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let slope = iced::gradient::Linear::new(iced::Degrees(115.0))
            .add_stop(0.0, from)
            .add_stop(1.0, to);
        container::Style {
            background: Some(slope.into()),
            border: border::rounded(CARD),
            ..container::Style::default()
        }
    }
}

/// A field of one colour.
pub fn field(back: Color, round: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(round),
        ..container::Style::default()
    }
}

/// The common ground of several of which one is chosen.
pub fn track(c: Colors) -> impl Fn(&Theme) -> container::Style {
    field(c.raised, ROUND)
}

/// A field to write in.
pub fn entry(c: Colors) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let edge = match status {
            text_input::Status::Focused { .. } => c.hue.bar,
            text_input::Status::Hovered => c.mark,
            _ => c.line,
        };
        text_input::Style {
            background: c.panel.into(),
            border: border::rounded(ROUND).width(1).color(edge),
            icon: c.faint,
            placeholder: c.faint,
            value: c.text,
            selection: c.hue.wash,
        }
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
            background: (if on { c.hue.bar } else { c.mark }).into(),
            foreground: Color::WHITE.into(),
            ..toggler::default(theme, status)
        }
    }
}

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The one thing to do next.
    Primary,
    /// Anything else.
    Plain,
    /// Something else to do on a cover.
    Glass,
    /// Nothing but its text until the pointer is on it.
    Quiet,
    /// The chosen one of several, in a [`crate::smooth::choice`].
    Chosen,
    /// The same on a pill in the colour of the accent.
    Lit,
    /// Only words: one of several that are not chosen.
    Word,
    /// The line of a list to go on with.
    Next,
    /// What cannot be undone.
    Danger,
    /// Only words, in the colour of the accent.
    Link,
    /// A card that can be pressed.
    Card,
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
    /// How far it is above what lies under it, from 0 to 1.
    pub lift: f32,
}

pub fn paint(c: Colors, look: Look, on: bool, over: bool, down: bool) -> Paint {
    let none = Color::TRANSPARENT;
    let [good, _, bad] = c.signs;
    let near = over || down;
    let lift = match (look, on && over && !down) {
        (Look::Primary | Look::Card, true) => 1.0,
        (Look::Answer | Look::Danger, true) => 0.5,
        _ => 0.0,
    };
    let (back, text, edge) = match look {
        Look::Primary if !on => (c.raised, c.faint, none),
        Look::Primary if near => (mix(c.hue.fill, Color::BLACK, 0.14), c.on_accent, none),
        Look::Primary => (c.hue.fill, c.on_accent, none),
        Look::Glass if near => (with_alpha(c.glass, c.glass.a * 1.35), c.text, none),
        Look::Glass => (c.glass, c.text, none),
        Look::Right => (good.wash, c.text, good.bar),
        Look::Wrong => (bad.wash, c.text, bad.bar),
        Look::Picked => (c.exams[2].wash, c.text, c.exams[2].bar),
        Look::Card => (c.panel, c.text, none),
        Look::Answer if !on => (c.panel, c.faint, c.line),
        Look::Answer if near => (c.hover, c.text, c.hue.bar),
        Look::Answer => (c.panel, c.text, c.line),
        Look::Plain if !on => (c.raised, c.faint, none),
        Look::Plain if near => (c.line, c.text, none),
        Look::Plain => (c.raised, c.text, none),
        // The mark of the chosen one is drawn by what holds them all.
        Look::Chosen => (none, c.text, none),
        Look::Lit => (none, c.on_accent, none),
        Look::Word if near => (none, c.text, none),
        Look::Word => (none, c.soft, none),
        Look::Danger if !on => (c.raised, c.faint, none),
        Look::Danger if near => (bad.fill, c.on_accent, none),
        Look::Danger => (bad.wash, bad.ink, none),
        Look::Link if over => (none, c.text, none),
        Look::Link => (none, c.accent, none),
        Look::Next if near => (c.raised, c.text, none),
        Look::Next => (c.hue.wash, c.text, none),
        Look::Quiet if !on => (none, c.faint, none),
        Look::Quiet if near => (c.hover, c.text, none),
        Look::Quiet => (none, c.soft, none),
    };
    Paint {
        back,
        text,
        edge,
        lift,
    }
}

/// A scrollbar that is seen but does not ask for attention.
pub fn scroll(c: Colors) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut style = scrollable::default(theme, status);
        for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
            rail.background = None;
            rail.scroller.background = c.mark.scale_alpha(0.5).into();
            rail.scroller.border = border::rounded(4);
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
            let words = [c.text, c.soft, c.faint, c.accent];
            let [low, high] = c.waves;
            let grounds = [c.ground, c.panel, c.raised, c.hover, low, high];
            let all = c.signs.into_iter().chain(c.exams);
            for back in grounds.into_iter().chain(all.clone().map(|h| h.wash)) {
                let inks = all.clone().map(|h| h.ink);
                for text in words.into_iter().chain(inks) {
                    let got = contrast(text, back);
                    assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                }
            }
            for hue in all {
                assert!(contrast(c.on_accent, hue.fill) >= 4.5, "{hue:?}");
                assert!(contrast(hue.bar, c.panel) >= 2.9, "{hue:?}");
            }
        }
        for c in [DARK, LIGHT] {
            for (colors, hue) in c.covers.into_iter().zip(c.exams) {
                for back in colors {
                    for text in [c.text, c.soft, hue.ink] {
                        let got = contrast(text, back);
                        assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                    }
                }
            }
        }
        assert!(contrast(DARK.text, TERMINAL) >= 9.0);
        for k in [DARK.code, LIGHT.code] {
            for ink in [
                k.plain, k.command, k.word, k.flag, k.text, k.value, k.note, k.sign,
            ] {
                assert!(contrast(ink, k.back) >= 4.5, "{ink:?}");
            }
        }
    }
}
