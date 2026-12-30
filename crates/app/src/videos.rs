//! Lessons to watch: what others explain well, in the language of the window first.

use iced::widget::{column, container, row, space, tooltip};
use iced::{Center, Color, Fill, Task, padding};
use kubatlas_content::{Exam, Language, Video};
use kubatlas_store::Lesson;

use crate::app::{App, Message};
use crate::date::month;
use crate::icon::{Icon, icon};
use crate::player::{Float, HEAD, RIM, film, screen};
use crate::smooth;
use crate::theme::{self, BODY, GAP, Look, NEAR, ROOM, TITLE};
use crate::view::{
    MARGIN, View, explained, loud, name_of, page, round, rule, section, small, strong, tag, text,
};
use crate::words;

impl App {
    pub fn videos_page(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let short = self.current_exam().map_or("", |e| e.label(self.language));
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

    /// Which version a course speaks of, and when it was last held against the sources.
    pub fn freshness(&self, exam: &Exam) -> String {
        let subject = self.subject().map_or("", |s| s.name.as_str());
        let mut said = String::new();
        if let Some(version) = &exam.version {
            // A course that is not called after its tool names it.
            said = if version.contains(' ') {
                format!("{version}, ")
            } else {
                format!("{subject} {version}, ")
            };
        }
        let mut parts = exam.checked.split('-').map(str::parse);
        if let (Some(Ok(year)), Some(Ok(at))) = (parts.next(), parts.next()) {
            let (year, at): (u32, u32) = (year, at);
            let checked = self.words().checked;
            let at = month(self.language, at);
            // English writes its months large within a sentence too.
            let at = match self.language {
                Language::English => at.to_owned(),
                _ => at.to_lowercase(),
            };
            said += &format!("{checked} {at} {year}");
        }
        said
    }

    fn video<'a>(&self, video: &'a Video) -> View<'a> {
        let c = self.colors();
        // Whoever watches wants to know how fresh it is.
        let when = match video.since {
            Some(since) => format!("{since}-{}", video.year),
            None => video.year.to_string(),
        };
        let checked = self.current_exam().map_or("", |e| e.checked.as_str());
        let checked = checked.split('-').next().and_then(|y| y.parse().ok());
        let fresh = checked.is_none_or(|y: u16| video.year + 1 >= y);
        let when = tag(if fresh { c.signs[0] } else { c.plain_hue() }, when);
        let long = if video.lessons > 0 {
            words::lessons(self.language, video.lessons as usize)
        } else {
            words::hours(self.language, video.minutes)
        };
        let names = column![strong(&video.title, BODY), small(&video.by, c.soft)].width(Fill);
        let kept = self.progress.lessons.get(&video.url);
        let (sign, ink) = match kept {
            Some(l) if l.done => (Icon::Right, c.signs[0].ink),
            _ => (Icon::Video, c.hue.bar),
        };
        let long = match kept {
            Some(l) if !l.done => format!("{} {}", self.words().film_from, clock(video, l)),
            _ => long,
        };
        let out = (!screen::THERE).then(|| icon(Icon::Link, c.faint, 15.0));
        let line = row![
            icon(sign, ink, 24.0),
            names,
            when,
            container(small(long, c.soft)).align_right(150),
            out,
            space(),
        ]
        .spacing(GAP)
        .align_y(Center);
        smooth::press(c, Look::Quiet, line)
            .padding(padding::vertical(GAP).left(ROOM - 2.0).right(0))
            .width(Fill)
            .on_press(Message::Film(Some(Box::new(video.clone()))))
            .into()
    }

    /// The card with the lesson that plays, or nothing.
    pub fn film(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let Some((video, large)) = &self.film else {
            return space().into();
        };
        let large = *large;
        let (which, name) = if large {
            (Icon::Narrow, w.film_small)
        } else {
            (Icon::Widen, w.film_large)
        };
        let tool = |which, name, message| {
            let button = round(c, Look::Quiet, which, Some(message));
            explained(c, button, name, tooltip::Position::Bottom)
        };
        let title = strong(&video.title, BODY)
            .wrapping(iced::widget::text::Wrapping::None)
            .width(Fill);
        let head = row![
            container(title).clip(true).width(Fill),
            tool(Icon::Link, w.film_outside, Message::FilmOutside),
            tool(which, name, Message::FilmLarge(!large)),
            tool(Icon::Close, w.close, Message::Film(None)),
        ]
        .spacing(2)
        .align_y(Center)
        .height(HEAD)
        .padding(padding::left(ROOM - 2.0).right(4));
        // Seen until the first picture is there, and while a card of ours lies above.
        let dark = container(icon(Icon::Video, Color::from_rgb8(0x8a, 0x8f, 0x94), 40.0))
            .center(Fill)
            .style(theme::plain(Color::BLACK));
        let dark = container(dark).padding(padding::all(RIM).top(0));
        let card = container(column![head, dark])
            .width(Fill)
            .height(Fill)
            .style(theme::afloat(c));
        Float {
            card: card.into(),
            large,
            free: !self.covered(),
            scale: self.scale(),
            away: Message::FilmLarge(false),
        }
        .into()
    }

    /// Writes down how far the lesson is.
    fn keep_place(&mut self) {
        let Some((video, _)) = &self.film else { return };
        let Some(now) = screen::reached() else { return };
        // The last words of a film say goodbye.
        let over = now.of > 0 && u64::from(now.second) * 100 >= u64::from(now.of) * 96;
        let done = over && now.lesson + 1 >= now.lessons;
        let (second, lesson) = match (over, done) {
            (_, true) => (0, 0),
            (true, false) => (0, now.lesson + 1),
            _ => (now.second, now.lesson),
        };
        let kept = Lesson {
            second,
            lesson,
            done,
        };
        self.progress.lessons.insert(video.url.clone(), kept);
        self.save();
    }

    pub fn end_film(&mut self) {
        self.keep_place();
        self.film = None;
        if !cfg!(test) {
            screen::close();
        }
    }

    pub fn update_film(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Film(None) => self.end_film(),
            Message::Film(Some(video)) => {
                let playing = self.film.as_ref().map(|(v, _)| v.url.clone());
                if playing.as_ref() == Some(&video.url) {
                    self.film = Some((*video, true));
                    return Task::none();
                }
                self.end_film();
                let kept = self.progress.lessons.get(&video.url);
                let (second, lesson) = kept.map_or((0, 0), |l| (l.second, l.lesson));
                let code = self.language.code();
                let foreign = video.language != code;
                let to = film(&video.url, code, foreign, second, lesson);
                let Some(to) = to.filter(|_| screen::THERE) else {
                    return self.update(Message::Link(video.url));
                };
                self.film = Some((*video, true));
                return iced::window::oldest()
                    .and_then(move |id| {
                        let to = to.clone();
                        iced::window::run(id, move |window| screen::open(window, &to))
                    })
                    .map(Message::Filmed);
            }
            Message::Filmed(Ok(())) if self.film.is_none() => screen::close(),
            // Without a view of the system there is still the browser.
            Message::Filmed(Err(_)) | Message::FilmOutside => {
                let url = self.film.as_ref().map(|(v, _)| v.url.clone());
                self.end_film();
                if let Some(url) = url {
                    return self.update(Message::Link(url));
                }
            }
            Message::FilmKeep => self.keep_place(),
            Message::FilmLarge(large) => {
                if let Some(film) = &mut self.film {
                    film.1 = large;
                }
            }
            _ => {}
        }
        Task::none()
    }
}

/// Where a lesson goes on: the time, and in a list the number of the lesson.
fn clock(video: &Video, at: &Lesson) -> String {
    let (h, m, s) = (at.second / 3600, at.second / 60 % 60, at.second % 60);
    let time = if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    };
    if video.lessons > 0 {
        format!("№ {}, {time}", at.lesson + 1)
    } else {
        time
    }
}
