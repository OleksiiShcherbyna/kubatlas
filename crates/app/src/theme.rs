//! Every colour, size and radius of the window, in one place.

use iced::widget::{container, rule, scrollable, text_input, toggler};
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

/// The colours of one theme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Behind everything.
    pub ground: Color,
    /// Behind the list at the left.
    pub side: Color,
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
    /// The one colour of everything that can be pressed.
    pub hue: Hue,
    pub accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same in all strengths: good, warn and bad.
    pub signs: [Hue; 3],
    /// One for each exam, in the order they are shown, as the countries on a map have theirs.
    pub exams: [Hue; 5],
}

const NIGHT: [Hue; 5] = [
    hue(0x1c312c, 0x55bfa3, 0x3fa389, 0x7fd6be),
    hue(0x1e2c42, 0x7fb0ee, 0x5b8fd6, 0x9cc3f5),
    hue(0x2b2742, 0xac97ea, 0x8b74d0, 0xc3b3f3),
    hue(0x362c1a, 0xe0ac4e, 0xc18f34, 0xecc47c),
    hue(0x3a222a, 0xee8ba4, 0xcc6480, 0xf5a9bc),
];

const DAY: [Hue; 5] = [
    hue(0xe2f0ec, 0x0c6a57, 0x128a71, 0x0a5546),
    hue(0xe4edf9, 0x2259a9, 0x3172cf, 0x1d4a8e),
    hue(0xece8f7, 0x5b409f, 0x7757c3, 0x4d3789),
    hue(0xf7edd9, 0x875505, 0xc7871a, 0x6b4504),
    hue(0xf9e6eb, 0xa3264a, 0xc83f65, 0x871d3b),
];

pub const DARK: Colors = Colors {
    ground: hex(0x16181b),
    side: hex(0x1c1f23),
    panel: hex(0x1c1f23),
    raised: hex(0x272b30),
    hover: hex(0x22262b),
    line: hex(0x2e3238),
    mark: hex(0x606872),
    text: hex(0xe9ebee),
    soft: hex(0xb7bdc5),
    faint: hex(0xa4abb4),
    shadow: veil(0x000000, 0.40),
    on_accent: hex(0x0c1613),
    hue: NIGHT[0],
    accent: NIGHT[0].ink,
    good: hex(0x93d08f),
    warn: hex(0xecc47c),
    bad: hex(0xf5a59f),
    signs: [
        hue(0x20301f, 0x79bd75, 0x5fa35b, 0x93d08f),
        NIGHT[3],
        hue(0x3b2422, 0xee8880, 0xd0655c, 0xf5a59f),
    ],
    exams: NIGHT,
};

pub const LIGHT: Colors = Colors {
    ground: hex(0xffffff),
    side: hex(0xf4f5f6),
    panel: hex(0xffffff),
    raised: hex(0xe9ecee),
    hover: hex(0xf1f3f4),
    line: hex(0xe0e3e6),
    mark: hex(0xa3abb3),
    text: hex(0x16191d),
    soft: hex(0x474e56),
    faint: hex(0x59616a),
    shadow: veil(0x10151c, 0.16),
    on_accent: hex(0xffffff),
    hue: DAY[0],
    accent: DAY[0].ink,
    good: hex(0x27601f),
    warn: hex(0x6b4504),
    bad: hex(0x99261c),
    signs: [
        hue(0xe6f2e3, 0x2f7026, 0x449a38, 0x27601f),
        DAY[3],
        hue(0xfbe7e5, 0xb32e23, 0xd44a3e, 0x99261c),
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
pub const TITLE: f32 = 28.0;
/// The number a whole page is about.
pub const HUGE: f32 = 60.0;

/// The corners of everything that has corners.
pub const RADIUS: f32 = 6.0;

/// Every distance is one of these.
pub const TIGHT: f32 = 4.0;
pub const NEAR: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const ROOM: f32 = 16.0;
pub const WIDE: f32 = 24.0;
pub const FAR: f32 = 32.0;

/// The ground of the terminal, dark on light pages too, and what is selected in it.
pub const TERMINAL: Color = hex(0x121416);
pub const SELECTED: Color = hex(0x2f4a55);

pub const fn colors(dark: bool) -> Colors {
    if dark { DARK } else { LIGHT }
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

/// A frame of one thin line.
pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.panel.into()),
        border: border::rounded(RADIUS + 2.0).width(1).color(c.line),
        ..container::Style::default()
    }
}

/// A card above everything else, the only thing with a shadow.
pub fn afloat(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        shadow: Shadow {
            color: c.shadow,
            offset: Vector::new(0.0, 6.0),
            blur_radius: 22.0,
        },
        ..card(c)(theme)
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
    move |_| container::Style {
        border: border::rounded(RADIUS + 2.0).width(1).color(c.line),
        ..container::Style::default()
    }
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
            border: border::rounded(RADIUS).width(1).color(edge),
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

/// All strengths of the colour that `tone` is the ink of.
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
        Look::Primary if near => (c.hue.ink, c.on_accent, none),
        Look::Primary => (c.hue.fill, c.on_accent, none),
        Look::Right => (good.wash, c.text, good.bar),
        Look::Wrong => (bad.wash, c.text, bad.bar),
        Look::Picked => (c.hue.wash, c.text, c.hue.bar),
        Look::Answer | Look::Plain if !on => (c.panel, c.faint, c.line),
        Look::Answer | Look::Plain if down => (c.raised, c.text, c.mark),
        Look::Answer | Look::Plain if over => (c.hover, c.text, c.mark),
        Look::Answer | Look::Plain => (c.panel, c.text, c.line),
        // The mark of the chosen one is drawn by what holds them all.
        Look::Chosen => (none, c.text, none),
        Look::Word if near => (none, c.text, none),
        Look::Word => (none, c.soft, none),
        Look::Danger if near => (bad.fill, c.on_accent, none),
        Look::Danger => (c.panel, bad.ink, bad.bar),
        Look::Link if over => (none, c.text, none),
        Look::Link => (none, c.accent, none),
        Look::Quiet if !on => (none, c.faint, none),
        Look::Quiet if near => (c.hover, c.text, none),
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
        for c in [DARK, LIGHT] {
            let words = [c.text, c.soft, c.faint, c.accent];
            let grounds = [c.ground, c.side, c.panel, c.raised, c.hover];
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
                assert!(contrast(c.on_accent, hue.ink) >= 4.5, "{hue:?}");
                assert!(contrast(hue.bar, c.panel) >= 2.9, "{hue:?}");
            }
        }
        assert!(contrast(DARK.text, TERMINAL) >= 9.0);
    }
}
