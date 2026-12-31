//! The frame of the window and the pieces all pages are made of.

use iced::widget::{
    canvas, center, column, container, markdown, mouse_area, opaque, responsive, row, scrollable,
    space, stack, text as fragment, tooltip,
};
use iced::{Center, Color, Fill, Shrink, Size, padding};
use kubatlas_content::{Domain, Exam, Language, Place, Task as Exercise};
use kubatlas_store::Closing;

pub use crate::pieces::*;

use crate::app::{App, LabState, Leave, Message, Page, Phase, Stage, Work};
use crate::code::Step;
use crate::icon::{Icon, icon};
use crate::layers::layers;
use crate::logo::Logo;
use crate::scene::{Picks, Scene, Stop, Track};
use crate::smooth::{self, Mark, arrive, choice, rise};
use crate::theme::{
    self, BODY, CARD, Colors, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, Toward, WIDE,
};

/// The sign at the top: where one is, where one can go, and what the window is moved by. The
/// buttons of the window lie on it.
///
/// On macOS as high as the bar of the system, whose buttons stand in the middle of it.
pub const TOP: f32 = if cfg!(target_os = "macos") {
    52.0
} else {
    44.0
};
/// What those buttons take at the left.
const BUTTONS: f32 = if cfg!(target_os = "macos") {
    92.0
} else {
    14.0
};
/// What the window can be moved by.
pub fn grip<'a>(what: impl Into<View<'a>>) -> View<'a> {
    mouse_area(what)
        .on_press(Message::Drag)
        .on_double_click(Message::Zoom)
        .into()
}

/// The exam a task counts for first.
pub fn exam_of(task: &Exercise) -> &str {
    let topic = task.topics.first().map_or("", String::as_str);
    topic.split('/').next().unwrap_or(topic)
}

/// A sentence in which code stands between backticks.
pub fn note<'a>(c: Colors, words: &str) -> View<'a> {
    let part = |(i, part): (usize, &str)| {
        let part = iced::widget::span::<(), iced::Font>(part.to_owned());
        if i % 2 == 1 {
            part.font(theme::TERM)
                .size(theme::TERM_SIZE)
                .color(c.accent)
        } else {
            part
        }
    };
    let spans: Vec<_> = words.split('`').enumerate().map(part).collect();
    iced::widget::rich_text(spans)
        .size(BODY)
        .font(theme::TEXT)
        .width(Fill)
        .into()
}

/// What the sign over the pages shows.
struct Fit {
    /// The name of the program beside its logo.
    name: bool,
    /// The points and the word for the cluster beside their signs.
    full: bool,
    /// How far the names of the pages are apart. Nothing: signs instead of names.
    words: Option<f32>,
}

impl App {
    pub fn colors(&self) -> Colors {
        let (now, before) = (theme::colors(self.dark), theme::colors(!self.dark));
        let t = self.turning();
        if t < 1.0 { before.toward(now, t) } else { now }
    }

    /// From 0 to 1 while a page is coming.
    pub fn arrived(&self) -> f32 {
        if self.within {
            return 1.0;
        }
        self.arrival.interpolate(0.0, 1.0, self.frame)
    }

    /// The part of a page that changes while the rest stays. `ground` is what lies behind it.
    pub fn soft<'a>(&self, ground: Color, part: impl Into<View<'a>>) -> View<'a> {
        let t = if self.within {
            self.arrival.interpolate(0.0, 1.0, self.frame)
        } else {
            1.0
        };
        arrive(t, self.way, ground, part).into()
    }

    /// Where a task belongs: the topic with its number. If it counts for the exam that is chosen,
    /// then there.
    pub fn track_of(&self, task: &Exercise) -> Option<(usize, &Domain)> {
        let ours = |t: &&String| t.split('/').next() == Some(self.exam.as_str());
        let topic = task.topics.iter().find(ours).or(task.topics.first())?;
        let (exam, domain, _) = self.curriculum.find(topic)?;
        let nth = exam.domains.iter().position(|d| d.id == domain.id)?;
        Some((nth, domain))
    }

    /// The picture of an exam with all its tasks. A press on a piece opens the task, a press on the
    /// head of a line shows the topic alone.
    pub fn scene<'a>(&self, exam: &Exam) -> View<'a> {
        let c = self.colors();
        let next = self.ahead().map(|t| t.id.as_str());
        let mut here = None;
        let mut tracks = Vec::new();
        let mut picks = Picks {
            tracks: Vec::new(),
            stops: Vec::new(),
        };
        for (i, domain) in exam.domains.iter().enumerate() {
            let tasks = self.tasks_of(exam, domain);
            if here.is_none() {
                let nth = tasks.iter().position(|t| Some(t.id.as_str()) == next);
                here = nth.map(|nth| (i, nth));
            }
            let stop = |t: &&Exercise| Stop {
                name: self.title(t).into(),
                done: self.progress.solved(&t.id),
            };
            tracks.push(Track {
                name: domain.title(self.language).into(),
                color: c.track(i),
                area: c.area(i),
                stops: tasks.iter().map(stop).collect(),
            });
            let open = tasks.iter().map(|t| Message::Open(t.id.clone()));
            picks.stops.push(open.collect());
            let alone = self.part.as_ref() == Some(&domain.id);
            picks
                .tracks
                .push(Message::Part((!alone).then(|| domain.id.clone())));
        }
        let chosen = |d: &Domain| self.part.as_ref() == Some(&d.id);
        layers(
            Scene {
                name: exam.id.clone(),
                tracks,
                picks: Some(picks),
                chosen: exam.domains.iter().position(chosen),
                next: here,
                ground: c.ground,
                ink: c.text,
                on_line: c.on_line,
            },
            Fill,
        )
        .into()
    }

    /// The same before the way: an exam knows nothing of what was practised. Each topic has as
    /// many pieces as it has tasks in the exam.
    pub fn outline<'a>(&self, exam: &Exam) -> View<'a> {
        let c = self.colors();
        let tracks = exam.domains.iter().enumerate().map(|(i, domain)| {
            let name = domain.title(self.language);
            let count = (exam.length as f32 * domain.weight as f32 / 100.0).round() as usize;
            let stop = Stop {
                name: name.into(),
                done: false,
            };
            Track {
                name: name.into(),
                color: c.track(i),
                area: c.area(i),
                stops: vec![stop; count.max(1)],
            }
        });
        layers(
            Scene::<Message> {
                name: exam.id.clone(),
                tracks: tracks.collect(),
                picks: None,
                chosen: None,
                next: None,
                ground: c.ground,
                ink: c.text,
                on_line: c.on_line,
            },
            Fill,
        )
        .into()
    }

    pub fn view(&self) -> View<'_> {
        crate::load_font();
        // What has room depends on how large the window is.
        responsive(move |size| self.window(size)).into()
    }

    fn window(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let inside = Size::new(size.width, size.height - TOP);
        let page = match self.page {
            Page::Book => self.book_page(inside),
            Page::Practice => self.practice(inside),
            Page::Task => self.bench(inside),
            Page::ExamIntro => self.exam_intro(inside),
            Page::Exam => self.sitting(inside),
            Page::Drill => self.drill_page(),
            Page::Videos => self.videos_page(),
            Page::Progress => self.history(),
            Page::Settings => self.settings(),
        };
        // During an exam there is nowhere else to go.
        let sign = if self.sitting_now() {
            self.bar()
        } else {
            self.sign(size.width)
        };
        let mut window = column![sign];
        if let Some(notice) = &self.notice {
            let bad = c.signs[2];
            let line = row![
                icon(Icon::Wrong, bad.ink, 20.0),
                text(notice).size(BODY).width(Fill),
                press(c, Look::Danger, w.close, Some(Message::Dismiss)),
            ]
            .spacing(GAP)
            .align_y(Center);
            let line = container(line)
                .padding(padding::all(NEAR).left(ROOM))
                .style(theme::field(bad.wash, CARD));
            window = window.push(container(line).padding(padding::horizontal(MARGIN).top(GAP)));
        }
        let page = arrive(self.arrived(), self.way, c.ground, page);
        let window = window.push(container(page).height(Fill).clip(true));
        if let Some(at) = self.welcome {
            let page = container(self.welcome(at, size)).style(theme::plain(c.ground));
            let above = self.calendar.map(|month| self.calendar_card(month));
            let above = self.leave_question().or(above);
            return stack![page, veil(above.is_some())].push(above).into();
        }
        let window = container(window)
            .width(Fill)
            .height(Fill)
            .style(theme::plain(c.ground));
        let asking = matches!(self.sitting.as_ref().map(|s| &s.phase), Some(Phase::Asking));
        let above = if self.leave != Leave::No {
            self.leave_question()
        } else if asking && self.page == Page::Exam {
            Some(self.finish_question())
        } else if self.cheer && !self.sitting_now() {
            Some(self.cheer_card())
        } else if let Some(month) = self.calendar {
            Some(self.calendar_card(month))
        } else if self.lab_card {
            Some(self.lab_card())
        } else if self.languages {
            Some(self.language_list())
        } else if self.books && self.sitting_now() {
            Some(self.book_list())
        } else if self.courses {
            Some(self.course_list(size))
        } else {
            None
        };
        // Small cards open under their button and leave the window as it is.
        let small = self.leave == Leave::No
            && !(self.cheer && !self.sitting_now())
            && self.calendar.is_none()
            && !(asking && self.page == Page::Exam);
        // Always a stack: the window under a card stays the same, and nothing in it comes anew.
        let (deep, film) = (self.film.as_ref().is_some_and(|f| f.1), self.film());
        stack![window, veil(deep), film, veil(above.is_some() && !small)]
            .push(above)
            .into()
    }

    /// Whether the cluster is to be turned off with the window, or that it is just going.
    fn leave_question(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let always = match self.leave {
            Leave::No => return None,
            Leave::Asking(always) => always,
            Leave::Stopping => {
                let content = column![
                    strong(w.leaving, theme::HEAD),
                    text(w.leaving_why).size(BODY).color(c.soft),
                    crate::smooth::running(c.raised, c.hue.bar, 4.0),
                    press(c, Look::Plain, w.leave_now, Some(Message::Close)),
                ];
                return Some(
                    self.dialog(content.spacing(20).width(400), Message::Leave(self.leave)),
                );
            }
        };
        let words = column![text(w.leave_why).size(BODY).color(c.soft)]
            .push(
                self.sitting_now()
                    .then(|| text(w.leave_exam).size(BODY).color(c.signs[1].ink)),
            )
            .spacing(TIGHT);
        let tick = iced::widget::checkbox(always)
            .label(w.leave_always)
            .size(18)
            .text_size(BODY)
            .font(theme::TEXT)
            .style(theme::tick(c))
            .on_toggle(|on| Message::Leave(Leave::Asking(on)));
        let with = |closing| Some(Message::CloseWith(closing));
        let answers = row![
            press(c, Look::Primary, w.leave_stop, with(Closing::Stop)),
            press(c, Look::Plain, w.leave_keep, with(Closing::Keep)),
            space().width(Fill),
            press(c, Look::Quiet, w.cancel, Some(Message::Leave(Leave::No))),
        ]
        .spacing(NEAR);
        let content = column![strong(w.leave, theme::HEAD), words, tick, answers];
        Some(self.dialog(content.spacing(20).width(520), Message::Leave(Leave::No)))
    }

    /// What there is room for in the sign. The names differ from language to language and from
    /// course to course, so they are measured, and the buttons at the right are always there.
    fn fit(&self, wide: f32, course: &str, pages: &[(Icon, &str, Page)]) -> Fit {
        let of = |words: &str, size| width_in(words, size, theme::STRONG);
        let words: f32 = pages.iter().map(|p| of(p.1, theme::LABEL) + 2.0).sum();
        let gaps = pages.len().saturating_sub(1).max(1) as f32;
        let free = |name: bool, full: bool| {
            let mut taken = BUTTONS + 26.0 + 4.0 * ROOM + NEAR + words;
            taken += of(course, theme::LABEL) + 41.0;
            // The rank, the language, the light and the settings.
            taken += 40.0 + 3.0 * 38.0 + 3.0 * 2.0;
            if self.needs_cluster() {
                taken += 36.0;
            }
            if name {
                taken += NEAR + width_in("Kubatlas", theme::LARGE, theme::LOUD);
            }
            if full {
                taken += NEAR + of(&format!("{} {}", self.miles(), crate::words::POINTS), SMALL);
                if self.needs_cluster() {
                    taken += TIGHT + of(self.words().lab, SMALL);
                }
            }
            (wide - taken) / gaps
        };
        for (name, full) in [(true, true), (false, true), (false, false)] {
            let gap = free(name, full);
            // The names leave only when there is no other way, what is beside them earlier.
            if gap >= if full { 24.0 } else { 11.0 } {
                let words = Some(gap.min(22.0).floor());
                return Fit { name, full, words };
            }
        }
        Fit {
            name: false,
            full: false,
            words: None,
        }
    }

    /// The sign over the pages: what is learned, the pages, and at the right how it stands.
    fn sign(&self, wide: f32) -> View<'_> {
        let (c, w) = (self.colors().sign(), self.words());
        let course = self.current_exam().map_or("", |e| e.label(self.language));
        let mut pages = Vec::new();
        let taught = self.lessons_here().next().is_some();
        if taught {
            pages.push((Icon::Book, w.lessons, Page::Book));
        }
        let tasks = if taught { Icon::List } else { Icon::Book };
        pages.push((tasks, w.practice, Page::Practice));
        pages.push((Icon::Exam, self.exam_word(), Page::ExamIntro));
        if self.drills().next().is_some() {
            pages.push((Icon::Terminal, w.drill, Page::Drill));
        }
        pages.push((Icon::Video, w.videos, Page::Videos));
        pages.push((Icon::Progress, w.progress, Page::Progress));
        let Fit {
            name,
            full,
            words: gap,
        } = self.fit(wide, course, &pages);
        let slim = gap.is_none();
        let logo = canvas(Logo { tile: false }).width(26).height(26);
        let name = name.then(|| loud("Kubatlas", theme::LARGE).color(c.text));
        let home = row![logo].push(name).spacing(NEAR).align_y(Center);

        let look = if self.courses {
            Look::Picked
        } else {
            Look::Plain
        };
        let course = row![
            strong(course, theme::LABEL)
                .color(c.text)
                .wrapping(fragment::Wrapping::None),
            icon(Icon::Down, c.soft, 15.0)
        ]
        .spacing(6)
        .align_y(Center);
        let course = smooth::press(c, look, course)
            .padding([5, 10])
            .on_press(Message::Courses);
        let course = explained(self.colors(), course, w.courses, tooltip::Position::Bottom);

        let shown = match self.page {
            Page::Task => Page::Practice,
            Page::Exam => Page::ExamIntro,
            page => page,
        };
        let here = pages.iter().position(|(_, _, page)| *page == shown);
        let mut list = row![].spacing(gap.unwrap_or(TIGHT));
        for (i, (which, name, page)) in pages.into_iter().enumerate() {
            let look = if Some(i) == here {
                Look::Chosen
            } else {
                Look::Word
            };
            let go = Message::Go(page);
            list = list.push(if slim {
                let ink = theme::paint(c, look, true, false, false).text;
                let button = smooth::press(c, look, icon(which, ink, 18.0))
                    .padding([13, 9])
                    .on_press(go);
                explained(self.colors(), button, name, tooltip::Position::Bottom)
            } else {
                let words = strong(name, theme::LABEL)
                    .line_height(fragment::LineHeight::Absolute(20.0.into()))
                    .wrapping(fragment::Wrapping::None);
                smooth::press(c, look, words)
                    .padding([12, 1])
                    .on_press(go)
                    .into()
            });
        }
        let list = choice(c, here, Mark::Line, list);

        let mut right = row![self.rank_chip(full)].spacing(2).align_y(Center);
        if self.needs_cluster() {
            right = right.push(self.lab_chip(full));
        }
        let look = if self.page == Page::Settings {
            Look::Picked
        } else {
            Look::Quiet
        };
        let settings = round(c, look, Icon::Settings, Some(Message::Go(Page::Settings)));
        let settings = explained(
            self.colors(),
            settings,
            w.settings,
            tooltip::Position::Bottom,
        );
        let right = right.push(self.tongue()).push(self.sky()).push(settings);
        let line = row![home, course, list, space::horizontal(), right]
            .spacing(if slim { NEAR } else { ROOM })
            .align_y(Center)
            .height(TOP)
            .padding(padding::left(BUTTONS).right(NEAR));
        grip(container(line).style(theme::plain(c.ground)))
    }

    /// Everything that can be learned, under its button: how much of it is solved, and its lines.
    fn course_list(&self, size: Size) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let code = self.language.code();
        // A subject with several exams has its name above them. All others stand together.
        let all = &self.curriculum.exams;
        let exams = |id: &str| all.iter().filter(|e| e.subject == id).collect::<Vec<_>>();
        let (many, single): (Vec<_>, Vec<_>) = self
            .curriculum
            .subjects
            .iter()
            .partition(|s| exams(&s.id).len() > 1);
        let mut groups: Vec<(&str, Vec<&Exam>)> = Vec::new();
        for subject in many {
            let name = subject.translation.get(code).unwrap_or(&subject.name);
            groups.push((name, exams(&subject.id)));
        }
        let others: Vec<_> = single.iter().flat_map(|s| exams(&s.id)).collect();
        if !others.is_empty() {
            groups.push((w.tools, others));
        }
        // As many beside each other as there is room for, so that all are in view at once.
        let abreast = if size.width >= 1160.0 { 3 } else { 2 };
        let wide = if abreast == 3 { 1040 } else { 740 };
        let mut list = column![].spacing(ROOM);
        for (name, exams) in groups {
            let head = container(strong(name, theme::LABEL).color(c.text));
            let mut lines = column![
                head.padding(padding::left(GAP)),
                container(rule(c)).padding(padding::horizontal(GAP)),
            ]
            .spacing(NEAR);
            for pair in exams.chunks(abreast) {
                let mut line = row![].spacing(NEAR);
                for exam in pair {
                    line = line.push(self.course_entry(exam));
                }
                for _ in pair.len()..abreast {
                    line = line.push(space().width(Fill));
                }
                lines = lines.push(line);
            }
            list = list.push(lines);
        }
        let list = container(list).padding(padding::vertical(NEAR));
        let list = scrollable(list).direction(narrow()).style(theme::scroll(c));
        let card = container(list)
            .padding(NEAR)
            .width(wide)
            .max_height(760)
            .style(theme::afloat(c));
        self.beside(card, Message::Courses, true)
    }

    /// One course in the list: its name, what it is, and how far one has come.
    fn course_entry<'a>(&'a self, exam: &'a Exam) -> View<'a> {
        let c = self.colors();
        let look = if exam.id == self.exam {
            Look::Picked
        } else {
            Look::Quiet
        };
        let subject = self.curriculum.subjects.iter();
        let about = subject.filter(|s| s.id == exam.subject);
        let about = about
            .filter_map(|s| s.about.get(self.language.code()))
            .next()
            .unwrap_or(&exam.name);
        let (all, solved) = self.standing(&exam.id);
        let line = column![
            row![
                strong(exam.label(self.language), BODY)
                    .color(c.text)
                    .width(Fill),
                small(format!("{solved} / {all}"), c.soft)
            ]
            .align_y(Center),
            one_line(about.clone(), c.soft),
            self.stripes(exam)
        ]
        .spacing(TIGHT);
        let go = if self.page == Page::ExamIntro {
            Message::ExamFor(exam.id.clone())
        } else {
            Message::Exam(exam.id.clone())
        };
        smooth::press(c, look, line)
            .padding([GAP - 2.0, GAP])
            .width(Fill)
            .on_press(go)
            .into()
    }

    /// The topics of an exam as short lines beside each other, each built as far as it is solved.
    pub fn stripes<'a>(&self, exam: &Exam) -> View<'a> {
        let c = self.colors();
        let mut line = row![].spacing(3);
        for (i, domain) in exam.domains.iter().enumerate() {
            let tasks = self.tasks_of(exam, domain);
            let done = tasks.iter().filter(|t| self.progress.solved(&t.id)).count();
            let share = done as f32 / tasks.len().max(1) as f32;
            let tone = c.track(i);
            let bar = smooth::meter(share, theme::mix(tone, c.ground, 0.75), tone, 4.0);
            let wide = iced::Length::FillPortion(domain.weight.max(1) as u16);
            line = line.push(container(bar).width(wide));
        }
        line.into()
    }

    pub fn needs_cluster(&self) -> bool {
        self.subject().is_some_and(|s| s.lab == Place::Cluster)
    }

    /// The button with the language of the window.
    fn tongue(&self) -> View<'_> {
        let (c, w) = (self.colors().sign(), self.words());
        let look = if self.languages {
            Look::Picked
        } else {
            Look::Quiet
        };
        let ink = theme::paint(c, look, true, false, false).text;
        let words = strong(letters(self.language), SMALL)
            .color(ink)
            .wrapping(fragment::Wrapping::None);
        let button = smooth::press(c, look, container(words).center_x(18).center_y(18))
            .padding(10)
            .on_press(Message::Languages);
        explained(self.colors(), button, w.language, tooltip::Position::Bottom)
    }

    fn sky(&self) -> View<'_> {
        let w = self.words();
        let (sky, name) = if self.dark {
            (Icon::Sun, w.day)
        } else {
            (Icon::Moon, w.night)
        };
        let button = round(
            self.colors().sign(),
            Look::Quiet,
            sky,
            Some(Message::Theme(!self.dark)),
        );
        explained(self.colors(), button, name, tooltip::Position::Bottom)
    }

    /// The sign during an exam.
    fn bar(&self) -> View<'_> {
        let c = self.colors().sign();
        let sitting = self.sitting.as_ref();
        let exam = sitting.and_then(|s| self.curriculum.exam(&s.exam));
        let short = exam.map_or("", |e| e.label(self.language));
        let running = sitting.filter(|s| matches!(s.phase, Phase::Running | Phase::Asking));
        let called = running.and_then(|s| kubatlas_exam::called_out(&s.clock, self.now));
        // In place of the name, so that nothing below it moves or is covered.
        let name: View<'_> = if let Some(minutes) = called {
            let tone = c.signs[1];
            let words = self.words().exam_called;
            let words = words.replace("{n}", &minutes.to_string());
            let line = row![
                icon(Icon::Exam, tone.ink, 18.0),
                strong(words, BODY).color(tone.ink)
            ];
            container(line.spacing(NEAR).align_y(Center))
                .padding([6, 14])
                .style(theme::field(tone.wash, theme::RADIUS))
                .into()
        } else {
            strong(format!("{} {short}", self.exam_word()), BODY)
                .color(c.text)
                .into()
        };
        let mut right = row![].spacing(2).align_y(Center);
        if exam.is_some_and(|e| !e.docs.is_empty()) {
            let look = if self.books {
                Look::Picked
            } else {
                Look::Quiet
            };
            let ink = theme::paint(c, look, true, false, false).text;
            let words = strong(self.words().books, SMALL)
                .color(ink)
                .wrapping(fragment::Wrapping::None);
            let line = row![icon(Icon::Book, ink, 16.0), words].spacing(6);
            right = right.push(
                smooth::press(c, look, line.align_y(Center))
                    .padding([9, 8])
                    .on_press(Message::Books),
            );
        }
        if self.needs_cluster() {
            right = right.push(self.lab_chip(true));
        }
        let right = right.push(self.tongue()).push(self.sky());
        // The middle stays in the middle whatever stands beside it.
        let bar = row![
            space().width(Fill),
            name,
            container(right)
                .padding(padding::right(NEAR))
                .width(Fill)
                .align_x(iced::Right),
        ]
        .align_y(Center)
        .height(TOP);
        grip(container(bar).style(theme::plain(c.ground)))
    }

    /// Where a small card opens: under the sign, at the left or at the right.
    fn beside<'a>(&self, card: impl Into<View<'a>>, away: Message, left: bool) -> View<'a> {
        let card = rise(self.colors().ground, 0, opaque(card.into())).at_once();
        let place = container(card.radius(CARD))
            .width(Fill)
            .height(Fill)
            .padding(padding::top(TOP + 6.0).left(BUTTONS).right(NEAR))
            .align_x(if left { iced::Left } else { iced::Right });
        mouse_area(place).on_press(away).into()
    }

    /// How the cluster is, with the colour of that.
    pub fn lab_words(&self) -> (Color, &'static str) {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, bad] = c.signs;
        match self.lab_state {
            LabState::Unknown => (c.mark, w.lab_looking),
            LabState::Missing => (warn.bar, self.missing().sign),
            LabState::Absent => (c.mark, w.lab_none),
            LabState::Stopped => (c.mark, w.lab_off),
            LabState::Running => (good.bar, w.lab_on),
            LabState::Busy(_) => (warn.bar, w.lab_busy),
            LabState::Leaving => (warn.bar, w.lab_leaving),
            LabState::Going => (bad.bar, w.lab_going),
        }
    }

    fn lab_chip(&self, named: bool) -> View<'_> {
        let (c, w) = (self.colors().sign(), self.words());
        let (tone, state) = self.lab_words();
        let moving = matches!(
            self.lab_state,
            LabState::Busy(_) | LabState::Leaving | LabState::Going
        );
        let sign = if moving {
            ring(None, [c.line, tone], 13.0, 2.0, space())
        } else {
            dot(tone, 9.0)
        };
        let words = named.then(|| {
            strong(w.lab, SMALL)
                .color(c.soft)
                .wrapping(fragment::Wrapping::None)
        });
        let line = row![container(sign).center(18)]
            .push(words)
            .spacing(TIGHT)
            .align_y(Center);
        let button = smooth::press(c, Look::Quiet, line)
            .padding([9, 8])
            .on_press(Message::LabCard);
        let about = format!("{}: {state}", w.lab);
        explained(self.colors(), button, about, tooltip::Position::Bottom)
    }

    /// The documentation that may be read at this exam. It opens in the browser.
    fn book_list(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let exam = self
            .sitting
            .as_ref()
            .and_then(|s| self.curriculum.exam(&s.exam));
        let mut list = column![container(small(w.books_why, c.soft)).padding([NEAR, GAP])];
        for doc in exam.iter().flat_map(|e| &e.docs) {
            let line = row![
                text(&doc.label).size(BODY).width(Fill),
                icon(Icon::Link, c.accent, 14.0)
            ];
            list = list.push(
                smooth::press(c, Look::Quiet, line.align_y(Center))
                    .padding([9.0, GAP])
                    .width(Fill)
                    .on_press(Message::Link(doc.url.clone())),
            );
        }
        let card = container(list)
            .padding(6)
            .width(300)
            .style(theme::afloat(c));
        self.beside(card, Message::Books, false)
    }

    /// The languages to choose from, under their button.
    fn language_list(&self) -> View<'_> {
        let c = self.colors();
        let mut list = column![].width(190);
        for language in Language::ALL {
            let here = language == self.language;
            let mut line = row![text(name_of(language)).size(BODY).width(Fill)];
            if here {
                line = line.push(icon(Icon::Check, c.accent, 17.0));
            }
            let look = if here { Look::Chosen } else { Look::Quiet };
            list = list.push(
                smooth::press(c, look, line.align_y(Center))
                    .padding([10, 14])
                    .radius(theme::RADIUS)
                    .width(Fill)
                    .on_press(Message::Language(language)),
            );
        }
        let card = container(list).padding(6).style(theme::afloat(c));
        self.beside(card, Message::Languages, false)
    }

    /// What the cluster is for, and its switch.
    fn lab_card(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (tone, state) = self.lab_words();
        let free = !self.sitting_now() && !self.busy && !self.installing;
        let button = match self.lab_state {
            LabState::Running => Some((Icon::Power, w.lab_stop, Message::LabStop)),
            LabState::Stopped => Some((Icon::Power, w.lab_start, Message::LabUp)),
            LabState::Absent => Some((Icon::Lab, w.lab_make, Message::LabUp)),
            LabState::Missing => Some((Icon::Lab, self.missing().get, Message::LabInstall)),
            _ => None,
        };
        let head = row![dot(tone, 10.0), strong(w.lab, LARGE), small(state, c.soft)]
            .spacing(NEAR)
            .align_y(Center);
        let mut card = column![
            head,
            text(w.lab_text).size(theme::LABEL).color(c.soft),
            text(w.lab_why).size(theme::LABEL).color(c.soft)
        ]
        .spacing(GAP);
        if let LabState::Busy(_) = self.lab_state {
            card = card.push(working(c));
        }
        if let Some((which, name, message)) = button {
            card = card.push(press_with(
                c,
                Look::Plain,
                which,
                name,
                free.then_some(message),
            ));
        }
        if !self.sitting_now() {
            let more = smooth::press(c, Look::Link, text(w.to_settings).size(theme::LABEL))
                .padding(0)
                .on_press(Message::Go(Page::Settings));
            card = card.push(more);
        }
        let card = container(card)
            .padding(WIDE)
            .width(380)
            .style(theme::afloat(c));
        self.beside(card, Message::LabCard, false)
    }

    /// The steps of a solution, each on a card of its own with what can be done with it.
    pub fn steps<'a>(&'a self, steps: &'a [Step]) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        // Before the task is prepared its commands would find nothing in the cluster.
        let ready = |w: &Work| matches!(w.stage, Stage::Working | Stage::Checking);
        let there = self.terminal.as_ref().is_some_and(|t| !t.ended)
            && (self.page != Page::Task || self.work.as_ref().is_some_and(ready));
        let mut list = column![].spacing(GAP);
        for (i, step) in steps.iter().enumerate() {
            let copied = self
                .copied
                .as_ref()
                .is_some_and(|(code, _)| *code == step.code);
            let (which, name) = if copied {
                (Icon::Check, w.copied)
            } else {
                (Icon::Copy, w.copy)
            };
            let tool = |which, name, message| {
                let button = round(c, Look::Quiet, which, Some(message));
                explained(c, button, name, tooltip::Position::Top)
            };
            let mut tools = row![tool(which, name, Message::Copy(step.code.clone()))];
            if there {
                let into = tool(Icon::Terminal, w.type_in, Message::Type(step.code.clone()));
                tools = tools.push(into);
            }
            let head = row![
                strong((i + 1).to_string(), BODY + 1.0)
                    .color(c.hue.bar)
                    .width(14),
                note(c, &step.note),
                tools,
            ]
            .spacing(NEAR)
            .align_y(Center);
            let mut lines = column![];
            for line in &step.lines {
                lines = lines.push(code_line(c, line));
            }
            let code = container(lines)
                .padding([GAP, ROOM])
                .width(Fill)
                .style(theme::field(c.code.back, theme::RADIUS));
            list = list.push(rise(c.ground, 0, column![head, code].spacing(TIGHT)));
        }
        list.into()
    }

    pub fn prose<'a>(&self, items: &'a [markdown::Item]) -> View<'a> {
        prose(self.colors(), items)
    }

    /// The title of a task in the language of the window.
    pub fn title<'a>(&self, task: &'a Exercise) -> &'a str {
        let ours = task.translation.get(self.language.code());
        ours.map_or(task.title.as_str(), |t| t.title.as_str())
    }

    /// The card that asks something before anything else can be done.
    pub fn dialog<'a>(&self, content: impl Into<View<'a>>, away: Message) -> View<'a> {
        let card = container(content)
            .padding(FAR_IN)
            .width(Shrink)
            .style(theme::afloat(self.colors()));
        let card = rise(self.colors().ground, 0, opaque(card)).at_once();
        let all = mouse_area(center(card.radius(CARD))).on_press(away);
        opaque(all)
    }
}

const FAR_IN: f32 = 28.0;

/// What lies between the window and a card that asks something.
fn veil<'a>(down: bool) -> View<'a> {
    let tone = Color::from_rgba8(38, 42, 48, 0.55);
    canvas(crate::smooth::Veil { down, tone })
        .width(Fill)
        .height(Fill)
        .into()
}

/// A language in two letters.
fn letters(language: Language) -> &'static str {
    match language {
        Language::English => "EN",
        Language::Ukrainian => "UA",
        Language::Russian => "RU",
    }
}

/// The names of the languages in themselves.
pub fn name_of(language: Language) -> &'static str {
    match language {
        Language::English => "English",
        Language::Ukrainian => "Українська",
        Language::Russian => "Русский",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::renderer::Headless as _;
    use iced::advanced::{layout, widget::Tree};

    /// In every language and course the settings stay in the window, and nothing is squeezed.
    #[test]
    fn the_buttons_of_the_sign_are_always_there() {
        crate::load_font();
        let renderer = iced::futures::executor::block_on(iced::Renderer::new(
            theme::TEXT,
            16.0.into(),
            Some("tiny-skia"),
        ))
        .expect("a renderer");
        let mut app = App::with(kubatlas_content::Library::built_in().expect("tasks"));
        let exams: Vec<_> = app.curriculum.exams.iter().map(|e| e.id.clone()).collect();
        for exam in exams {
            app.exam = exam;
            for language in Language::ALL {
                app.language = language;
                for wide in [700.0, 899.0, 960.0, 1000.0, 1080.0, 1130.0, 1250.0, 1400.0] {
                    let mut sign = app.sign(wide);
                    let mut tree = Tree::new(&sign);
                    let limits = layout::Limits::new(Size::ZERO, Size::new(wide, TOP));
                    let node = sign.as_widget_mut().layout(&mut tree, &renderer, &limits);
                    let settings = last(&node, iced::Vector::ZERO);
                    let place = format!("{} {language:?} {wide}: {settings:?}", app.exam);
                    assert!(
                        (settings.x + settings.width - (wide - NEAR)).abs() < 1.0,
                        "{place}"
                    );
                    assert!(settings.width >= 38.0, "{place}");
                }
            }
        }
    }

    /// The last button of the row.
    fn last(node: &layout::Node, by: iced::Vector) -> iced::Rectangle {
        let here = node.bounds() + by;
        match node.children().last() {
            Some(child) if here.width > 60.0 || node.children().len() == 1 && here.width > 38.5 => {
                last(child, iced::Vector::new(here.x, here.y))
            }
            _ => here,
        }
    }
}
