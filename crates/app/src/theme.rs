//! Every colour, size and radius of the window, in one place.

use iced::font::Weight;
use iced::widget::{checkbox, container, scrollable, text_input, toggler};
use iced::{Color, Font, Shadow, Theme, Vector, border};
use kubatlas_content::Land;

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
    pub chart: Sheet,
    pub code: Code,
}

/// The colours of a printed sea chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub paper: Color,
    pub land: Color,
    pub shallow: Color,
    pub water: Color,
    pub deep: Color,
    /// The coast, the frame and the numbers of the depths.
    pub coast: Color,
    /// What is drawn into a chart by hand: the course, and where one is on it.
    pub course: Color,
}

pub const DARK: Colors = Colors {
    ground: hex(0x0f1c28),
    side: hex(0x0a1319),
    raised: hex(0x1d3140),
    hover: hex(0x162734),
    line: hex(0x263a49),
    mark: hex(0x6a7f8e),
    text: hex(0xeef3f6),
    soft: hex(0xb7c6d0),
    faint: hex(0xa6b8c4),
    shadow: veil(0x000000, 0.5),
    on_accent: hex(0xffffff),
    hue: hue(0x173850, 0x1f72a4, 0x47a4d8, 0x8ccdf2),
    accent: hex(0x8ccdf2),
    good: hex(0x8ed6a4),
    warn: hex(0xefc476),
    bad: hex(0xffa99c),
    signs: [
        hue(0x1c3527, 0x26794a, 0x4bb474, 0x8ed6a4),
        hue(0x2a2b28, 0x8a5c0c, 0xd9a03f, 0xefc476),
        hue(0x43262a, 0xb83e35, 0xe87366, 0xffa99c),
    ],
    chart: Sheet {
        paper: hex(0x0f1c28),
        land: hex(0x4b442f),
        shallow: hex(0x245a78),
        water: hex(0x1a4058),
        deep: hex(0x112d40),
        coast: hex(0xa9c0cd),
        course: hex(0xff6fae),
    },
    code: Code {
        back: hex(0x0a1319),
        plain: hex(0xe3eaec),
        command: hex(0x8ccdf2),
        word: hex(0xd0b0f5),
        flag: hex(0xefc476),
        text: hex(0x9edcac),
        value: hex(0xffa494),
        note: hex(0x98a6ad),
        sign: hex(0xa0adb4),
    },
};

pub const LIGHT: Colors = Colors {
    ground: hex(0xffffff),
    side: hex(0xeef2f5),
    raised: hex(0xe3eaef),
    hover: hex(0xf2f6f9),
    line: hex(0xd5dee4),
    mark: hex(0x7f909c),
    text: hex(0x10202c),
    soft: hex(0x3f515e),
    faint: hex(0x4b5c69),
    shadow: veil(0x17232a, 0.18),
    on_accent: hex(0xffffff),
    hue: hue(0xdaecf8, 0x0f5a8a, 0x1f83bd, 0x0d4f79),
    accent: hex(0x0d4f79),
    good: hex(0x1d6138),
    warn: hex(0x774a00),
    bad: hex(0x9f2a20),
    signs: [
        hue(0xdff0e4, 0x237245, 0x2f9058, 0x1d6138),
        hue(0xfdf2d6, 0x875600, 0xb87a10, 0x774a00),
        hue(0xf9e4e0, 0xb23a2e, 0xd4574a, 0x9f2a20),
    ],
    chart: Sheet {
        paper: hex(0xffffff),
        land: hex(0xf5e0a6),
        shallow: hex(0x9acdea),
        water: hex(0xc6e4f4),
        deep: hex(0xeaf6fc),
        coast: hex(0x2b4152),
        course: hex(0xc2126b),
    },
    code: Code {
        back: hex(0xf2f6f9),
        plain: hex(0x1c2930),
        command: hex(0x174f8e),
        word: hex(0x74309c),
        flag: hex(0x8f4a00),
        text: hex(0x17663d),
        value: hex(0xa82c3a),
        note: hex(0x596770),
        sign: hex(0x57656d),
    },
};

/// The inks of a chart for what it shows. The pages around it stay the same for every subject.
pub const fn sheet_of(land: Land, dark: bool) -> Sheet {
    match (land, dark) {
        (Land::Sea, true) => DARK.chart,
        (Land::Sea, false) => LIGHT.chart,
        (Land::Port, true) => Sheet {
            land: hex(0x2b3338),
            shallow: hex(0x3a7391),
            water: hex(0x17313e),
            deep: hex(0x132833),
            ..DARK.chart
        },
        (Land::Port, false) => Sheet {
            land: hex(0xe6e5de),
            shallow: hex(0x7db0c9),
            water: hex(0xc9dfe9),
            deep: hex(0xdcebf2),
            ..LIGHT.chart
        },
        (Land::Trail, true) => Sheet {
            land: hex(0x4a4030),
            shallow: hex(0x343723),
            water: hex(0x22331f),
            deep: hex(0x17261c),
            coast: hex(0xb4bba3),
            ..DARK.chart
        },
        (Land::Trail, false) => Sheet {
            land: hex(0xdcc39c),
            shallow: hex(0xe9dfbd),
            water: hex(0xd5e5c6),
            deep: hex(0xeaf2e2),
            coast: hex(0x4b4536),
            ..LIGHT.chart
        },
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
pub const HUGE: f32 = 36.0;

/// The corners of a button and of a card.
pub const RADIUS: f32 = 6.0;
pub const CARD: f32 = 8.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;

/// The ground of the terminal, dark on light pages too, and what is selected in it.
pub const TERMINAL: Color = hex(0x0d1820);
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

/// A part of the way from one theme to the other.
pub trait Toward: Copy {
    fn toward(self, to: Self, t: f32) -> Self;
}

impl Toward for Color {
    fn toward(self, to: Self, t: f32) -> Self {
        mix(self, to, t)
    }
}

impl Toward for [Hue; 3] {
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
toward!(Sheet: paper land shallow water deep coast course);
toward!(Colors: ground side raised hover line mark text soft faint shadow on_accent hue accent good warn bad signs chart code);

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

/// A card: only its edge.
pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        border: border::rounded(CARD).width(1).color(c.line),
        ..container::Style::default()
    }
}

/// The sheet the pages lie on.
pub fn sheet(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.ground.into()),
        border: border::rounded(CARD).width(1).color(c.line),
        shadow: Shadow {
            color: c.shadow.scale_alpha(0.35),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 6.0,
        },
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
        Look::Primary if near => (mix(c.hue.fill, Color::BLACK, 0.14), c.on_accent, none),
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
        for c in [DARK, LIGHT] {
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
            assert!(contrast(c.chart.course, c.chart.paper) >= 4.5);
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
