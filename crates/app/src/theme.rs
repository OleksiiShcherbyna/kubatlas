//! Every colour, size and radius of the window, in one place.

use iced::font::Weight;
use iced::widget::{checkbox, container, scrollable, text_input, toggler};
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
#[derive(Debug, Clone, Copy, PartialEq)]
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
#[derive(Debug, Clone, Copy, PartialEq)]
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    /// Behind everything.
    pub ground: Color,
    /// Of the pages at the left.
    pub side: Color,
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
    /// The one colour of everything that can be pressed.
    pub hue: Hue,
    pub accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same in all strengths: good, warn and bad.
    pub signs: [Hue; 3],
    /// The lines of the map: each topic has the colour of its line everywhere.
    pub lines: [Color; 7],
    /// The number on such a colour.
    pub on_line: Color,
    pub code: Code,
}

/// Quiet pastel tones on a warm slate: nothing shouts, and what is to be read is light.
pub const DARK: Colors = Colors {
    ground: hex(0x23262b),
    side: hex(0x2a2d33),
    raised: hex(0x353941),
    hover: hex(0x2f333a),
    line: hex(0x40454e),
    mark: hex(0x8d949e),
    text: hex(0xf0eee9),
    soft: hex(0xcbcac6),
    faint: hex(0xb7b8b7),
    shadow: veil(0x101216, 0.5),
    on_accent: hex(0x22303e),
    hue: hue(0x344456, 0xa9c8e4, 0x8fb4d6, 0xb4d1ea),
    accent: hex(0xb4d1ea),
    good: hex(0xa9d8b8),
    warn: hex(0xecd09a),
    bad: hex(0xf2b8ae),
    signs: [
        hue(0x33463d, 0xa3d2b2, 0x86bf9a, 0xa9d8b8),
        hue(0x4a4334, 0xe8c98d, 0xd8b36c, 0xecd09a),
        hue(0x503c3c, 0xefb0a6, 0xdf9489, 0xf2b8ae),
    ],
    lines: [
        hex(0x8fb7dd),
        hex(0xeaa883),
        hex(0x8dc9a4),
        hex(0xe3a4c3),
        hex(0xe3c47c),
        hex(0xb9a8e0),
        hex(0x86c8cd),
    ],
    on_line: hex(0x23262b),
    code: Code {
        back: hex(0x1d2024),
        plain: hex(0xe6e4df),
        command: hex(0xa9c8e4),
        word: hex(0xccbdea),
        flag: hex(0xe8c98d),
        text: hex(0xa9d8b8),
        value: hex(0xf0b4a4),
        note: hex(0xa0a5ab),
        sign: hex(0xaeb1b4),
    },
};

/// The same tones by day, on paper that is a little warm.
pub const LIGHT: Colors = Colors {
    ground: hex(0xfcfaf6),
    side: hex(0xf5f1ea),
    raised: hex(0xebe6dc),
    hover: hex(0xf4f0e8),
    line: hex(0xe0dacf),
    mark: hex(0x8f8c84),
    text: hex(0x2c3036),
    soft: hex(0x4b5057),
    faint: hex(0x575b60),
    shadow: veil(0x4a4436, 0.2),
    on_accent: hex(0x21344a),
    hue: hue(0xe1ebf4, 0xb7d1e8, 0x6c95be, 0x2f5a85),
    accent: hex(0x2f5a85),
    good: hex(0x2f6347),
    warn: hex(0x745019),
    bad: hex(0x984338),
    signs: [
        hue(0xe0efe4, 0xb5dcc2, 0x5e9e7b, 0x2f6347),
        hue(0xf8ecd2, 0xf0d6a0, 0xb8893c, 0x745019),
        hue(0xf8e4df, 0xf1c3ba, 0xcb7a6d, 0x984338),
    ],
    lines: [
        hex(0x6b94bc),
        hex(0xc87d54),
        hex(0x5d9c7a),
        hex(0xc278a0),
        hex(0xb38939),
        hex(0x9280c4),
        hex(0x4e9ba2),
    ],
    on_line: hex(0x23262b),
    code: Code {
        back: hex(0xf5f1ea),
        plain: hex(0x2c3036),
        command: hex(0x2f5a85),
        word: hex(0x67508f),
        flag: hex(0x7d5018),
        text: hex(0x2f6347),
        value: hex(0x984338),
        note: hex(0x5f6266),
        sign: hex(0x5c6065),
    },
};

/// The sign over all pages: a tone deeper than the page, so that it stays a sign.
const SIGN_DARK: Colors = Colors {
    ground: hex(0x1d2024),
    side: hex(0x1d2024),
    raised: hex(0x353941),
    hover: hex(0x2b2f35),
    // What is open here is grey: the colours belong to the lines.
    hue: hue(0x353941, 0xa9c8e4, 0x8d949e, 0xb4d1ea),
    ..DARK
};

const SIGN_LIGHT: Colors = Colors {
    ground: hex(0xefeae0),
    side: hex(0xefeae0),
    raised: hex(0xdfd8ca),
    hover: hex(0xe8e2d6),
    line: hex(0xd8d1c3),
    soft: hex(0x43484f),
    faint: hex(0x474b50),
    hue: hue(0xdfd8ca, 0xb7d1e8, 0x857f73, 0x2a5077),
    accent: hex(0x2a5077),
    signs: [
        hue(0xd9ead9, 0xb5dcc2, 0x4f8f6c, 0x29583e),
        hue(0xf4e5c4, 0xf0d6a0, 0xa67a30, 0x654413),
        hue(0xf5dbd4, 0xf1c3ba, 0xbf6b5e, 0x863a30),
    ],
    ..LIGHT
};

impl Colors {
    /// The colours of the sign over a page of these, also halfway between day and night.
    pub fn sign(&self) -> Self {
        SIGN_DARK.toward(SIGN_LIGHT, self.day())
    }

    /// For a tag that only says something.
    pub fn plain_hue(&self) -> Hue {
        Hue {
            wash: self.raised,
            fill: self.raised,
            bar: self.mark,
            ink: self.soft,
        }
    }

    /// How much it is day, from 0 to 1.
    fn day(&self) -> f32 {
        let way = LIGHT.ground.r - DARK.ground.r;
        ((self.ground.r - DARK.ground.r) / way).clamp(0.0, 1.0)
    }

    /// The colour of a topic for whole areas: by day a line has to be strong, an area does not.
    pub fn area(&self, nth: usize) -> Color {
        mix(self.track(nth), self.ground, 0.42 * self.day())
    }

    /// The colour of a topic, by its place in the exam.
    pub fn track(&self, nth: usize) -> Color {
        self.lines[nth % self.lines.len()]
    }
}

pub const TEXT: Font = crate::SANS;
pub const STRONG: Font = Font {
    weight: Weight::Semibold,
    ..crate::SANS
};
/// For the few words that are as large as a picture.
pub const LOUD: Font = Font {
    weight: Weight::Bold,
    ..crate::SANS
};
pub const CODE: Font = crate::MONO;
/// Code within a sentence, a little stronger than the words around it.
pub const TERM: Font = Font {
    weight: Weight::Medium,
    ..crate::MONO
};

/// The letters of code are taller than those around them, so within a sentence they are smaller.
pub const TERM_SIZE: f32 = 15.0;

/// Text sizes.
pub const SMALL: f32 = 14.5;
pub const LABEL: f32 = 15.5;
pub const BODY: f32 = 16.5;
pub const LARGE: f32 = 19.0;
pub const HEAD: f32 = 23.0;
pub const TITLE: f32 = 29.0;
pub const HUGE: f32 = 40.0;

/// The corners of a button and of a card.
pub const RADIUS: f32 = 4.0;
pub const CARD: f32 = 6.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;

/// The ground of the terminal, dark on light pages too, and what is selected in it.
pub const TERMINAL: Color = hex(0x25292f);
pub const SELECTED: Color = hex(0x40566e);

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

/// A part of the way from one theme to the other.
pub trait Toward: Copy {
    fn toward(self, to: Self, t: f32) -> Self;
}

impl Toward for Color {
    fn toward(self, to: Self, t: f32) -> Self {
        mix(self, to, t)
    }
}

impl<T: Toward, const N: usize> Toward for [T; N] {
    fn toward(self, to: Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i].toward(to[i], t))
    }
}

macro_rules! toward {
    ($of:ident: $($part:ident)*) => {
        impl Toward for $of {
            fn toward(self, to: Self, t: f32) -> Self {
                Self { $($part: self.$part.toward(to.$part, t)),* }
            }
        }
    };
}

toward!(Hue: wash fill bar ink);
toward!(Code: back plain command word flag text value note sign);
toward!(Colors: ground side raised hover line mark text soft faint shadow on_accent hue accent good warn bad signs lines on_line code);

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

/// A card: only its edge.
pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        border: border::rounded(CARD).width(1).color(c.line),
        ..container::Style::default()
    }
}

/// The terminal, and what stands in its place.
pub fn inlay(c: Colors, back: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(CARD).width(1).color(c.line),
        ..container::Style::default()
    }
}

/// A card above everything else.
pub fn afloat(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.ground.into()),
        border: border::rounded(CARD).width(1).color(c.line),
        shadow: Shadow {
            color: c.shadow,
            offset: Vector::new(0.0, 10.0),
            blur_radius: 32.0,
        },
        ..container::Style::default()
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
    field(c.raised, RADIUS)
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
            background: c.ground.into(),
            border: border::rounded(RADIUS).width(1).color(edge),
            icon: c.faint,
            placeholder: c.faint,
            value: c.text,
            selection: c.hue.wash,
        }
    }
}

/// A line in the terminal: only the letters.
pub fn bare(_: &Theme, _: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: border::rounded(0),
        icon: DARK.faint,
        placeholder: DARK.faint,
        value: DARK.text,
        selection: SELECTED,
    }
}

/// Only an edge, around what the keys are at.
pub fn outline(edge: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        border: border::rounded(RADIUS).width(2).color(edge),
        ..container::Style::default()
    }
}

/// A field with an edge.
pub fn framed(back: Color, edge: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(back.into()),
        border: border::rounded(RADIUS).width(1).color(edge),
        ..container::Style::default()
    }
}

/// A box to tick.
pub fn tick(c: Colors) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_, status| {
        let (on, over) = match status {
            checkbox::Status::Active { is_checked } | checkbox::Status::Disabled { is_checked } => {
                (is_checked, false)
            }
            checkbox::Status::Hovered { is_checked } => (is_checked, true),
        };
        let edge = if on || over { c.hue.bar } else { c.mark };
        checkbox::Style {
            background: (if on { c.hue.fill } else { c.ground }).into(),
            icon_color: c.on_accent,
            border: border::rounded(4).width(1).color(edge),
            text_color: Some(c.text),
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
    /// Nothing but its text until the pointer is on it.
    Quiet,
    /// The line of a list where it goes on.
    Here,
    /// The chosen one of several, in a [`crate::smooth::choice`].
    Chosen,
    /// Only words: one of several that are not chosen.
    Word,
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

pub fn paint(c: Colors, look: Look, on: bool, over: bool, down: bool) -> Paint {
    let none = Color::TRANSPARENT;
    let [good, _, bad] = c.signs;
    let near = over || down;
    let (back, text, edge) = match look {
        Look::Primary if !on => (c.raised, c.faint, none),
        Look::Primary if near => (mix(c.hue.fill, c.ground, 0.2), c.on_accent, none),
        Look::Primary => (c.hue.fill, c.on_accent, none),
        Look::Right => (good.wash, c.text, good.bar),
        Look::Wrong => (bad.wash, c.text, bad.bar),
        Look::Picked => (c.hue.wash, c.text, c.hue.bar),
        Look::Answer if !on => (c.ground, c.faint, c.line),
        Look::Answer if near => (c.hover, c.text, c.hue.bar),
        Look::Answer => (c.ground, c.text, c.line),
        Look::Plain if !on => (c.raised, c.faint, none),
        Look::Plain if near => (c.raised, c.text, c.mark),
        Look::Plain => (c.ground, c.text, c.line),
        // The mark of the chosen one is drawn by what holds them all.
        Look::Chosen => (none, c.text, none),
        Look::Word if near => (none, c.text, none),
        Look::Word => (none, c.soft, none),
        Look::Danger if !on => (c.raised, c.faint, none),
        Look::Danger if near => (bad.fill, c.on_accent, none),
        Look::Danger => (bad.wash, bad.ink, none),
        Look::Link if over => (none, c.text, none),
        Look::Link => (none, c.accent, none),
        Look::Here if near => (c.raised, c.text, none),
        Look::Here => (mix(c.hover, c.raised, 0.5), c.text, none),
        Look::Quiet if !on => (none, c.faint, none),
        Look::Quiet if near => (c.hover, c.text, none),
        Look::Quiet => (none, c.soft, none),
    };
    Paint { back, text, edge }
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
        for c in [DARK, LIGHT, SIGN_DARK, SIGN_LIGHT] {
            let words = [c.text, c.soft, c.faint, c.accent];
            let grounds = [c.ground, c.side, c.raised, c.hover];
            let all = c.signs.into_iter().chain([c.hue]);
            for back in grounds.into_iter().chain(all.clone().map(|h| h.wash)) {
                let inks = all.clone().map(|h| h.ink);
                for text in words.into_iter().chain(inks) {
                    let got = contrast(text, back);
                    assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                }
            }
            for hue in all {
                assert!(contrast(c.on_accent, hue.fill) >= 4.5, "{hue:?}");
                assert!(contrast(hue.bar, c.ground) >= 2.9, "{hue:?}");
            }
        }
        for c in [DARK, LIGHT] {
            for line in c.lines {
                assert!(contrast(line, c.ground) >= 3.0, "{line:?}");
                // Large and bold, on a sign.
                assert!(contrast(c.on_line, line) >= 3.0, "{line:?}");
            }
            for nth in 0..c.lines.len() {
                assert!(contrast(c.on_line, c.area(nth)) >= 4.5, "{nth}");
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
