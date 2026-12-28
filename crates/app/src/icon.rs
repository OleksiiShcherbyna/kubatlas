//! Small line drawings beside the words. They are from Lucide (ISC licence, see
//! `assets/icons/LICENSE`).

use iced::Color;
use iced::widget::svg;

use crate::view::View;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Practice,
    Exam,
    Progress,
    Settings,
    Back,
    Forward,
    Right,
    Wrong,
    Untouched,
    Begun,
    Random,
    Hint,
    Task,
    Solution,
    Result,
    Link,
    Next,
    Flag,
    Again,
    Lab,
    Start,
    Check,
    Power,
}

impl Icon {
    fn file(self) -> &'static [u8] {
        match self {
            Self::Practice => include_bytes!("../assets/icons/dumbbell.svg"),
            Self::Exam => include_bytes!("../assets/icons/timer.svg"),
            Self::Progress => include_bytes!("../assets/icons/chart-column.svg"),
            Self::Settings => include_bytes!("../assets/icons/settings.svg"),
            Self::Back => include_bytes!("../assets/icons/chevron-left.svg"),
            Self::Forward => include_bytes!("../assets/icons/chevron-right.svg"),
            Self::Right => include_bytes!("../assets/icons/circle-check.svg"),
            Self::Wrong => include_bytes!("../assets/icons/circle-x.svg"),
            Self::Untouched => include_bytes!("../assets/icons/circle.svg"),
            Self::Begun => include_bytes!("../assets/icons/circle-dot.svg"),
            Self::Random => include_bytes!("../assets/icons/shuffle.svg"),
            Self::Hint => include_bytes!("../assets/icons/lightbulb.svg"),
            Self::Task => include_bytes!("../assets/icons/file-text.svg"),
            Self::Solution => include_bytes!("../assets/icons/book-open.svg"),
            Self::Result => include_bytes!("../assets/icons/list-checks.svg"),
            Self::Link => include_bytes!("../assets/icons/external-link.svg"),
            Self::Next => include_bytes!("../assets/icons/arrow-right.svg"),
            Self::Flag => include_bytes!("../assets/icons/flag.svg"),
            Self::Again => include_bytes!("../assets/icons/rotate-ccw.svg"),
            Self::Lab => include_bytes!("../assets/icons/server.svg"),
            Self::Start => include_bytes!("../assets/icons/play.svg"),
            Self::Check => include_bytes!("../assets/icons/check.svg"),
            Self::Power => include_bytes!("../assets/icons/power.svg"),
        }
    }
}

/// One of them, as high as it is wide.
pub fn icon<'a>(which: Icon, color: Color, size: f32) -> View<'a> {
    svg(svg::Handle::from_memory(which.file()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}
