//! Every colour, size and radius of the window, in one place.

use iced::widget::{container, rule, scrollable, toggler};
use std::cell::Cell;

use iced::font::Weight;
use iced::gradient::{Gradient, Linear};
use iced::{Background, Border, Color, Degrees, Font, Theme, border};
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

/// The colours of one theme. What lies on the scene lets it through: `panel`, `raised`, `hover`
/// and `line` are veils, and text is read against them on every part of the scene.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// From the left above to the right below: the slope behind the whole window.
    pub scene: [Color; 4],
    /// The glows in the other two corners: right above, left below.
    pub glows: [Color; 2],
    /// One plain colour for what must cover everything under it.
    pub ground: Color,
    pub panel: Color,
    pub raised: Color,
    pub hover: Color,
    pub line: Color,
    /// A mark that is there and says nothing yet. Icons know no veils, so it is a plain colour.
    pub mark: Color,
    pub text: Color,
    pub soft: Color,
    pub faint: Color,
    pub accent: Color,
    /// Of the button that says what to do next.
    pub button: Color,
    pub on_accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same for bars, which nobody has to read: accent, good, warn and bad.
    pub bars: [Color; 4],
    /// One for each exam, in the order they are shown.
    pub exams: [Color; 5],
}

/// Dusk: from the sea over the blue hour to the last red.
pub const DARK: Colors = Colors {
    scene: [hex(0x0e3840), hex(0x142646), hex(0x26204b), hex(0x442542)],
    glows: [veil(0x24407f, 0.42), veil(0x0f5254, 0.40)],
    ground: hex(0x151c2c),
    panel: veil(0x0f1624, 0.66),
    raised: veil(0xcfe0ff, 0.08),
    hover: veil(0xcfe0ff, 0.13),
    line: veil(0xcfe0ff, 0.14),
    mark: hex(0x48586f),
    text: hex(0xeaf0f8),
    soft: hex(0xbdc9da),
    faint: hex(0xacb9cd),
    accent: hex(0x86e4d3),
    button: hex(0x74d6c4),
    on_accent: hex(0x08251f),
    good: hex(0x86d8a6),
    warn: hex(0xefc67e),
    bad: hex(0xf9a3a8),
    bars: [hex(0x6fd3c1), hex(0x86d8a6), hex(0xefc67e), hex(0xf9a3a8)],
    exams: [
        hex(0x74d6c4),
        hex(0x8fbcff),
        hex(0xc3aaff),
        hex(0xf2c888),
        hex(0xf9a8c4),
    ],
};

/// Morning: mint, sky, lavender and rose.
pub const LIGHT: Colors = Colors {
    scene: [hex(0xcdf0e8), hex(0xd3e8fc), hex(0xe0defa), hex(0xf8dde9)],
    glows: [veil(0xbcdafc, 0.60), veil(0xb4ecdf, 0.60)],
    ground: hex(0xf6f9fd),
    panel: veil(0xffffff, 0.78),
    raised: veil(0x1d4a6b, 0.07),
    hover: veil(0x1d4a6b, 0.12),
    line: veil(0x1d4a6b, 0.14),
    mark: hex(0xaebfd0),
    text: hex(0x1d2a38),
    soft: hex(0x3f4f60),
    faint: hex(0x4a5a6c),
    accent: hex(0x0b594f),
    button: hex(0x127a6c),
    on_accent: hex(0xffffff),
    good: hex(0x1b613a),
    warn: hex(0x6d4a08),
    bad: hex(0xa32a3a),
    bars: [hex(0x1c9c8a), hex(0x34a56b), hex(0xe0992c), hex(0xdc5d72)],
    exams: [
        hex(0x0b594f),
        hex(0x1f55a8),
        hex(0x6240ab),
        hex(0x744a06),
        hex(0xa02a62),
    ],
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

/// The ground of the terminal, and what is selected in it.
pub const TERMINAL: Color = hex(0x101726);
pub const SELECTED: Color = hex(0x33456a);

pub fn colors(dark: bool) -> Colors {
    if dark { DARK } else { LIGHT }
}

/// What lies behind the whole window, as layers from the lowest up.
pub fn scene(c: Colors, alpha: f32) -> [Gradient; 2] {
    let faded = |color: Color| Color {
        a: color.a * alpha,
        ..color
    };
    let slope = c
        .scene
        .into_iter()
        .zip([0.0, 0.35, 0.68, 1.0])
        .fold(Linear::new(Degrees(120.0)), |slope, (color, at)| {
            slope.add_stop(at, faded(color))
        });
    let [above, below] = c.glows;
    let glows = Linear::new(Degrees(40.0))
        .add_stop(0.0, faded(below))
        .add_stop(0.45, with_alpha(below, 0.0))
        .add_stop(0.55, with_alpha(above, 0.0))
        .add_stop(1.0, faded(above));
    [slope.into(), glows.into()]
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

/// A card on the scene that holds half of the window.
pub fn sheet(back: Color, c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(back)),
        border: Border {
            color: c.line,
            width: 1.0,
            radius: border::radius(ROUND),
        },
        ..container::Style::default()
    }
}

/// A card above everything else: nothing shows through it.
pub fn afloat(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        background: Some(Background::Color(c.ground)),
        ..card(c)(theme)
    }
}

/// Behind the terminal, which is dark on light pages too.
pub fn terminal(dark: bool) -> Color {
    with_alpha(TERMINAL, if dark { 0.80 } else { 1.0 })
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

/// The colour of a bar that speaks in `tone`.
pub fn bar(c: Colors, tone: Color) -> Color {
    let tones = [c.accent, c.good, c.warn, c.bad];
    let place = tones.iter().position(|t| *t == tone);
    place.map_or(tone, |i| c.bars[i])
}

/// A panel with a share of `tone` in it.
fn tint(c: Colors, tone: Color, share: f32) -> Color {
    let tone = bar(c, tone);
    let mix = |a: f32, b: f32| a + (b - a) * share;
    Color {
        r: mix(c.panel.r, tone.r),
        g: mix(c.panel.g, tone.g),
        b: mix(c.panel.b, tone.b),
        a: mix(c.panel.a, 1.0),
    }
}

/// A box with a tint of `tone`: a result, a warning.
pub fn tinted(c: Colors, tone: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(tint(c, tone, 0.13))),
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
    with_alpha(c.bars[0], 0.13)
}

pub fn paint(c: Colors, look: Look, on: bool, over: bool, down: bool) -> Paint {
    let none = Color::TRANSPARENT;
    let blend = |a: Color, b: Color, t: f32| {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Color::from_rgb(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
    };
    let (back, text, edge) = match look {
        Look::Primary if !on => (c.raised, c.faint, none),
        Look::Primary if down => (blend(c.button, c.text, 0.22), c.on_accent, none),
        Look::Primary if over => (blend(c.button, c.text, 0.10), c.on_accent, none),
        Look::Primary => (c.button, c.on_accent, none),
        Look::Right => (tint(c, c.good, 0.14), c.text, with_alpha(c.good, 0.55)),
        Look::Wrong => (tint(c, c.bad, 0.14), c.text, with_alpha(c.bad, 0.55)),
        Look::Picked => (tint(c, c.accent, 0.16), c.text, with_alpha(c.accent, 0.70)),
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

    /// What is seen where `top` lies on `under`.
    fn over(top: Color, under: Color) -> Color {
        let mix = |a: f32, b: f32| b + (a - b) * top.a;
        Color::from_rgb(
            mix(top.r, under.r),
            mix(top.g, under.g),
            mix(top.b, under.b),
        )
    }

    #[test]
    fn every_text_can_be_read() {
        for (dark, c) in [(true, DARK), (false, LIGHT)] {
            // Every part of the scene, with either glow on it or none.
            let mut scene = c.scene.to_vec();
            for glow in c.glows {
                scene.extend(c.scene.map(|at| over(glow, at)));
            }
            for at in scene {
                let panel = over(c.panel, at);
                let tints = [c.accent, c.good, c.warn, c.bad].map(|t| over(tint(c, t, 0.14), at));
                let plain = [at, over(c.raised, at), panel, over(c.raised, panel)];
                for under in plain {
                    let got = contrast(c.accent, over(chosen(c), under));
                    assert!(got >= 4.5, "chosen on {under:?}: {got}");
                }
                for back in plain.into_iter().chain(tints) {
                    let words = [c.text, c.soft, c.faint, c.accent, c.good, c.warn, c.bad];
                    for text in words.into_iter().chain(c.exams) {
                        let got = contrast(text, back);
                        assert!(got >= 4.5, "{text:?} on {back:?}: {got}");
                    }
                }
                let back = over(terminal(dark), at);
                assert!(contrast(DARK.text, back) >= 9.0, "terminal: {back:?}");
            }
            for back in [c.accent, c.button] {
                assert!(contrast(c.on_accent, back) >= 4.5);
            }
        }
    }
}
