//! The pieces all pages are made of: words, buttons, signs, texts to read. They know nothing of the
//! rest of the program, so the lessons in the browser (`crates/play`) are made of the same ones.

use iced::widget::canvas::Text;
use iced::widget::{
    canvas, column, container, markdown, responsive, row, scrollable, space, stack,
    text as fragment, tooltip,
};
use iced::{Center, Color, Element, Fill, Point, Size, border, padding};
use kubatlas_content::{Language, Level};

use crate::app::Message;
use crate::icon::{Icon, icon};
use crate::smooth::{self, Mark, Ring, choice};
use crate::theme::{self, BODY, Colors, GAP, Hue, LARGE, Look, NEAR, ROOM, SMALL};

/// How far the words of a page are from its edges.
pub const MARGIN: f32 = 36.0;
pub type View<'a> = Element<'a, Message>;

pub fn text<'a>(words: impl fragment::IntoFragment<'a>) -> iced::widget::Text<'a> {
    iced::widget::text(words).font(theme::TEXT)
}

pub fn strong<'a>(words: impl fragment::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(theme::STRONG)
}

/// For titles and large numbers.
pub fn loud<'a>(words: impl fragment::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(words).size(size).font(theme::LOUD)
}

pub fn small<'a>(words: impl fragment::IntoFragment<'a>, color: Color) -> iced::widget::Text<'a> {
    text(words).size(SMALL).color(color)
}

/// How wide these words are in one line.
fn width_of(words: &str, size: f32) -> f32 {
    width_in(words, size, theme::TEXT)
}

/// The same for any font.
pub fn width_in(words: &str, size: f32, font: iced::Font) -> f32 {
    use iced::advanced::text::Paragraph as _;
    <iced::Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(iced::advanced::Text {
        content: words,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: fragment::LineHeight::default(),
        font,
        align_x: iced::advanced::text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: fragment::Shaping::Advanced,
        wrapping: fragment::Wrapping::None,
    })
    .min_bounds()
    .width
}

/// One line of small words. What does not fit is left out after a whole word.
pub fn one_line<'a>(words: String, color: Color) -> View<'a> {
    let line = responsive(move |room| {
        let mut shown = words.clone();
        while width_of(&shown, SMALL) > room.width {
            let kept = shown.trim_end_matches('…').trim_end();
            let Some((kept, _)) = kept.rsplit_once(' ') else {
                break;
            };
            shown = format!("{}…", kept.trim_end_matches([',', ':']));
        }
        small(shown, color)
            .wrapping(fragment::Wrapping::None)
            .into()
    });
    container(line).height(SMALL * 1.3).clip(true).into()
}

pub fn press<'a>(
    c: Colors,
    look: Look,
    words: impl fragment::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    smooth::press(c, look, strong(words, BODY))
        .on_press(message)
        .into()
}

/// A button with a drawing before its words.
pub fn press_with<'a>(
    c: Colors,
    look: Look,
    which: Icon,
    words: impl fragment::IntoFragment<'a>,
    message: Option<Message>,
) -> View<'a> {
    let ink = theme::paint(c, look, message.is_some(), false, false).text;
    // The main thing to do needs no drawing to be seen.
    let sign = (look != Look::Primary).then(|| icon(which, ink, 16.0));
    let inside = row![]
        .push(sign)
        .push(strong(words, BODY))
        .spacing(NEAR)
        .align_y(Center);
    smooth::press(c, look, inside).on_press(message).into()
}

/// A round button with only a drawing.
pub fn round<'a>(c: Colors, look: Look, which: Icon, message: Option<Message>) -> View<'a> {
    let ink = theme::paint(c, look, message.is_some(), false, false).text;
    smooth::press(c, look, icon(which, ink, 18.0))
        .padding(10)
        .on_press(message)
        .into()
}

/// Where a way ends.
pub fn icon_of_break<'a>(c: Colors) -> View<'a> {
    icon(Icon::Wrong, c.signs[2].ink, 18.0)
}

/// A link: only its words, in the colour of the accent.
pub fn link<'a>(c: Colors, words: &'a str, message: Message) -> View<'a> {
    let line = row![text(words).size(BODY), icon(Icon::Link, c.accent, 14.0)];
    smooth::press(c, Look::Link, line.spacing(6).align_y(Center))
        .padding([4, 0])
        .on_press(message)
        .into()
}

/// A thin line across.
pub fn rule<'a>(c: Colors) -> View<'a> {
    let line = container(space()).width(Fill).height(1);
    line.style(theme::plain(c.line)).into()
}

/// Several views of the same thing: the chosen one is underlined.
pub fn tabs<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let mut line = row![].spacing(20);
    for (i, (name, message)) in names.into_iter().enumerate() {
        let here = chosen == Some(i);
        let look = if here { Look::Chosen } else { Look::Word };
        let words = strong(name, theme::LABEL).wrapping(fragment::Wrapping::None);
        line = line.push(
            smooth::press(c, look, words)
                .padding([9, 0])
                .on_press(message),
        );
    }
    choice(c, chosen, Mark::Line, line).into()
}

/// Several values of which one is chosen, in a hollow.
pub fn segments<'a>(
    c: Colors,
    chosen: Option<usize>,
    names: impl IntoIterator<Item = (&'a str, Message)>,
) -> View<'a> {
    let mut line = row![];
    for (i, (name, message)) in names.into_iter().enumerate() {
        let words = text(name)
            .size(theme::LABEL)
            .wrapping(fragment::Wrapping::None);
        let (look, words) = if chosen == Some(i) {
            (Look::Chosen, words.font(theme::STRONG))
        } else {
            (Look::Word, words)
        };
        line = line.push(
            smooth::press(c, look, words)
                .padding([5, 12])
                .radius(theme::RADIUS - 1.0)
                .on_press(message),
        );
    }
    container(choice(c, chosen, Mark::Pill, line))
        .padding(2)
        .style(theme::track(c))
        .into()
}

/// Something with words that come up beside it.
pub fn explained<'a>(
    c: Colors,
    what: impl Into<View<'a>>,
    words: impl fragment::IntoFragment<'a>,
    side: tooltip::Position,
) -> View<'a> {
    let words = container(small(words, c.text))
        .padding([8, 13])
        .max_width(320)
        .style(theme::afloat(c));
    tooltip(what, words, side).gap(NEAR).into()
}

/// A few words on a wash of colour.
pub fn tag<'a>(hue: Hue, words: impl fragment::IntoFragment<'a>) -> View<'a> {
    let words = small(words, hue.ink)
        .font(theme::STRONG)
        .wrapping(fragment::Wrapping::None);
    container(words)
        .padding([2, 7])
        .style(theme::field(hue.wash, 4.0))
        .into()
}

/// How hard a task is: one, two or three steps, and the word for it.
pub fn effort<'a>(c: Colors, level: Level, name: &'a str) -> View<'a> {
    let steps = match level {
        Level::Easy => 1,
        Level::Medium => 2,
        Level::Hard => 3,
    };
    let mut line = row![].spacing(2).align_y(iced::Bottom).height(11);
    let tone = c.signs[steps as usize - 1].bar;
    for i in 0..3 {
        let tone = if i < steps { tone } else { c.line };
        let step = container(space()).width(3).height(5 + 3 * i);
        line = line.push(step.style(theme::plain(tone)));
    }
    let words = small(name, c.soft).wrapping(fragment::Wrapping::None);
    row![line, words].spacing(7).align_y(Center).into()
}

pub fn dot<'a>(color: Color, size: f32) -> View<'a> {
    container(space())
        .width(size)
        .height(size)
        .style(theme::field(color, size / 2.0))
        .into()
}

/// A number in a small field.
pub fn disc<'a>(back: Color, size: f32, content: impl Into<View<'a>>) -> View<'a> {
    container(content)
        .center(size)
        .style(theme::field(back, 4.0))
        .into()
}

/// The sign of a topic: its number on the colour of its line.
pub fn bullet<'a>(c: Colors, nth: usize, size: f32) -> View<'a> {
    let number = text((nth + 1).to_string())
        .size(size * 0.62)
        .line_height(1.0)
        .font(theme::LOUD)
        .color(c.on_line);
    container(number)
        .center(size)
        .style(theme::field(c.area(nth), size / 2.0))
        .into()
}

/// A ring with something in it.
pub fn ring<'a>(
    share: Option<f32>,
    [back, tone]: [Color; 2],
    size: f32,
    thick: f32,
    inside: impl Into<View<'a>>,
) -> View<'a> {
    let ring = canvas(Ring {
        share,
        back,
        tone,
        thick,
    });
    stack![
        ring.width(size).height(size),
        container(inside).center(size)
    ]
    .into()
}

/// A bar for work without a known end.
pub fn working<'a>(c: Colors) -> View<'a> {
    smooth::running(c.raised, c.hue.bar, 6.0).into()
}

pub fn narrow() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(8).scroller_width(6))
}

pub fn scrolling<'a>(c: Colors, content: impl Into<View<'a>>) -> View<'a> {
    scrollable(
        container(content)
            .padding(padding::right(ROOM).bottom(ROOM))
            .width(Fill),
    )
    .direction(narrow())
    .style(theme::scroll(c))
    .height(Fill)
    .into()
}

/// The same as a whole page, in the middle and no wider than is good to read.
pub fn page<'a>(c: Colors, width: f32, content: impl Into<View<'a>>) -> View<'a> {
    let column = container(content).width(Fill).max_width(width);
    let middle = container(column)
        .padding(padding::horizontal(MARGIN).top(MARGIN).bottom(MARGIN))
        .center_x(Fill);
    scrollable(middle)
        .direction(narrow())
        .style(theme::scroll(c))
        .height(Fill)
        .width(Fill)
        .into()
}

/// A part of a page: its name, a line, and what belongs to it.
pub fn section<'a>(c: Colors, name: &'a str, content: impl Into<View<'a>>) -> View<'a> {
    column![strong(name, LARGE), rule(c), content.into()]
        .spacing(GAP)
        .width(Fill)
        .into()
}

/// A line of code with its colours. What does not fit goes on in the next line.
pub fn code_line<'a>(c: Colors, line: &[(crate::code::Kind, String)]) -> View<'a> {
    let spans = line.iter().map(|(kind, words)| {
        // A line may end between words, but not within `-l` or a path. The sign that says so is
        // not seen, and what is copied does not have it.
        let words = words.replace('-', "-\u{2060}").replace('/', "/\u{2060}");
        iced::widget::span::<(), iced::Font>(words)
            .color(kind.color(c))
            .font(theme::CODE)
    });
    let spans: Vec<_> = spans.collect();
    iced::widget::rich_text(spans)
        .size(14.0)
        .line_height(1.6)
        .font(theme::CODE)
        .wrapping(fragment::Wrapping::WordOrGlyph)
        .width(Fill)
        .into()
}

/// A text to read.
pub fn prose<'a>(c: Colors, items: &'a [markdown::Item]) -> View<'a> {
    let style = markdown::Style {
        font: theme::TEXT,
        inline_code_font: theme::TERM,
        code_block_font: theme::CODE,
        // Only the letters and their colours: a field behind them makes a text restless.
        inline_code_highlight: markdown::Highlight {
            background: Color::TRANSPARENT.into(),
            border: border::rounded(0),
        },
        inline_code_padding: padding::all(0),
        inline_code_color: c.accent,
        link_color: c.accent,
    };
    let mut settings = markdown::Settings::with_text_size(BODY + 1.0, style);
    settings.code_size = 14.5.into();
    settings.spacing = GAP.into();
    markdown::view_with(items, settings, &Prose(c))
}

/// How a text is drawn: a command that stands in a sentence shows its parts, and one that stands
/// alone has a field and the colours of a solution.
struct Prose(Colors);

impl<'a> markdown::Viewer<'a, Message> for Prose {
    fn on_link_click(url: markdown::Uri) -> Message {
        Message::Link(url)
    }

    fn paragraph(&self, settings: markdown::Settings, text: &markdown::Text) -> View<'a> {
        let mut spans = Vec::new();
        for span in text.spans(settings.style).iter() {
            let code = span.font == Some(theme::TERM);
            if !code || !span.text.trim().contains(' ') {
                let span = span.clone();
                spans.push(if code {
                    span.size(theme::TERM_SIZE)
                } else {
                    span
                });
                continue;
            }
            // Signs that stand alone, as in `0 2 * * *`, would run together.
            let gap = if crate::code::sparse(&span.text) {
                theme::TERM
            } else {
                theme::STRONG
            };
            for (kind, words) in crate::code::inline(&span.text) {
                // The gap between two letters of code is wide. That of the text holds a command
                // together.
                for part in words.split_inclusive(' ') {
                    let word = part.trim_end_matches(' ');
                    if !word.is_empty() {
                        let word = iced::widget::span(word.to_owned())
                            .font(theme::TERM)
                            .size(theme::TERM_SIZE);
                        spans.push(word.color(kind.color(self.0)));
                    }
                    if word.len() < part.len() {
                        spans.push(iced::widget::span(" ").font(gap));
                    }
                }
            }
        }
        iced::widget::rich_text(spans)
            .size(settings.text_size)
            .line_height(1.5)
            .on_link_click(Message::Link)
            .into()
    }

    fn code_block(
        &self,
        _: markdown::Settings,
        _: Option<&'a str>,
        code: &'a str,
        _: &'a [markdown::Text],
    ) -> View<'a> {
        let lines = crate::code::block(code);
        let lines = column(lines.iter().map(|l| code_line(self.0, l)));
        container(lines)
            .padding([NEAR, GAP])
            .width(Fill)
            .style(theme::field(self.0.code.back, theme::RADIUS))
            .into()
    }
}

pub fn said(content: String, position: Point, size: f32, bold: bool, color: Color) -> Text {
    Text {
        content,
        position,
        color,
        size: size.into(),
        font: if bold { theme::STRONG } else { theme::TEXT },
        align_y: iced::alignment::Vertical::Center,
        ..Text::default()
    }
}

pub fn pick(language: Language, all: [&str; 3]) -> &str {
    let [en, uk, ru] = all;
    match language {
        Language::English => en,
        Language::Ukrainian => uk,
        Language::Russian => ru,
    }
}

/// Text in which code and the signs beside it are told apart. A word of Latin letters and signs
/// alone is drawn in one font, so without this the full stop after code would look like code. The
/// character between them is not seen and does not let the line break.
pub fn apart(text: &str) -> String {
    const JOIN: char = '\u{2060}';
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            let mut parts = line.split('`').enumerate().peekable();
            while let Some((i, part)) = parts.next() {
                // Every second part is code.
                let words = i % 2 == 0;
                if words && i > 0 && part.starts_with(|c: char| c.is_ascii_punctuation()) {
                    out.push(JOIN);
                }
                if words {
                    out.push_str(part);
                } else {
                    // A line may end between the words of a command, but not within `-n`.
                    let mut part = part.replace('-', &format!("-{JOIN}"));
                    // Nor within a path, unless it is as long as a line.
                    if part.chars().count() < 40 {
                        part = part.replace('/', &format!("/{JOIN}"));
                    }
                    out.push_str(&part);
                }
                if parts.peek().is_some() {
                    if words && part.ends_with(|c: char| c.is_ascii_punctuation()) {
                        out.push(JOIN);
                    }
                    out.push('`');
                }
            }
            continue;
        }
        out.push_str(line);
    }
    out
}
