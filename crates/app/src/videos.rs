//! Lessons to watch: what others explain well, in the language of the window first.

use iced::widget::{column, container, row, space};
use iced::{Center, Fill, padding};
use kubatlas_content::{Language, Video};

use crate::app::{App, Message};
use crate::icon::{Icon, icon};
use crate::smooth;
use crate::theme::{BODY, GAP, Look, NEAR, ROOM, TITLE};
use crate::view::{MARGIN, View, loud, name_of, page, rule, section, small, strong, text};
use crate::words;

impl App {
    pub fn videos_page(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let short = self.current_exam().map_or("", |e| e.short.as_str());
        let head = column![
            loud(format!("{}: {short}", w.videos), TITLE),
            text(w.videos_why).size(BODY).color(c.soft),
        ]
        .spacing(NEAR);
        let mut content = column![head].spacing(MARGIN);
        let own = std::iter::once(self.language);
        let others = Language::ALL.into_iter().filter(|l| *l != self.language);
        for language in own.chain(others) {
            let all: Vec<&Video> = self.curriculum.videos_of(&self.exam, language).collect();
            if all.is_empty() {
                continue;
            }
            let mut list = column![];
            for (i, video) in all.into_iter().enumerate() {
                list = list
                    .push((i > 0).then(|| container(rule(c)).padding(padding::left(50))))
                    .push(self.video(video));
            }
            content = content.push(section(c, name_of(language), list));
        }
        page(c, 820.0, content)
    }

    fn video<'a>(&self, video: &'a Video) -> View<'a> {
        let c = self.colors();
        let by = match video.year {
            Some(year) => format!("{}, {year}", video.by),
            None => video.by.clone(),
        };
        let long = if video.lessons > 0 {
            words::lessons(self.language, video.lessons as usize)
        } else {
            words::hours(self.language, video.minutes)
        };
        let names = column![strong(&video.title, BODY), small(by, c.soft)].width(Fill);
        let line = row![
            icon(Icon::Video, c.hue.bar, 24.0),
            names,
            small(long, c.soft),
            icon(Icon::Link, c.faint, 15.0),
            space(),
        ]
        .spacing(GAP)
        .align_y(Center);
        smooth::press(c, Look::Quiet, line)
            .padding(padding::vertical(GAP).left(ROOM - 2.0).right(0))
            .width(Fill)
            .on_press(Message::Link(video.url.clone()))
            .into()
    }
}
