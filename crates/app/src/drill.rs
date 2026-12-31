//! Commands from memory: a line to type in, a clock, and at once what was wrong with it.

use std::collections::BTreeSet;

use iced::widget::{column, container, markdown, row, space, text_input, tooltip};
use iced::{Center, Fill, Task, padding};
use kubatlas_content::drill::Topic;
use kubatlas_content::{Drill, Seed, Slip};
use kubatlas_exam::clock_face;

use crate::app::{App, Message, Page, seconds};
use crate::icon::{Icon, icon, popping};
use crate::smooth;
use crate::theme::{self, BODY, Colors, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE};
use crate::view::{
    MARGIN, View, code_line, dot, explained, loud, page, press, press_with, ring, round, rule,
    section, small, strong, tabs, text,
};

/// The field a command is typed into.
const FIELD: &str = "command";
/// How many commands make a round.
const ROUND: usize = 10;

/// How one trains.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Mode {
    /// Without a clock and without an end, of all topics or of one.
    #[default]
    Calm,
    Topic(String),
    /// Ten against the clock.
    Round,
}

/// The commands that are being trained.
#[derive(Debug, Default)]
pub struct Run {
    pub mode: Mode,
    subject: String,
    /// Which are still to come, the next one last. What went wrong comes once more.
    ahead: Vec<usize>,
    /// How many there are.
    all: usize,
    pub typed: String,
    /// What was wrong with the last one. Nothing while one is being typed.
    pub slips: Option<Vec<Slip>>,
    /// When the round began, and when the command on screen came.
    began: u64,
    since: u64,
    /// Those that are done, with their seconds, and whether they went well at once.
    pub done: Vec<(usize, u64, bool)>,
    missed: BTreeSet<usize>,
    reading: Vec<markdown::Item>,
    /// How long the whole round took.
    pub took: Option<u64>,
}

/// What happens on the page of the commands.
#[derive(Debug, Clone)]
pub enum Event {
    /// A round against the clock.
    Start,
    Mode(Mode),
    /// This command is to be trained now.
    Pick(usize),
    Type(String),
    /// Return: the command is looked at, or the next one comes.
    Enter,
    Stop,
    /// The keys, or the book with all answers.
    Book(bool),
}

impl App {
    /// The commands of the subject that is chosen.
    pub fn drills(&self) -> impl Iterator<Item = (usize, &Drill)> {
        let subject = self.subject().map_or("", |s| s.id.as_str());
        let all = self.drill_book.iter().enumerate();
        all.filter(move |(_, d)| d.subject == subject)
    }

    /// Whether a round is on and its clock is to be seen running.
    pub fn drilling(&self) -> bool {
        let on = |r: &Run| r.mode == Mode::Round && r.took.is_none();
        self.page == Page::Drill && self.run.as_ref().is_some_and(on)
    }

    /// How often a command was right at once since it last went wrong.
    fn knows(&self, drill: &Drill) -> u32 {
        self.progress.drills.get(&drill.id).copied().unwrap_or(0)
    }

    /// Commands for this way to train, the next one last. What is not known yet comes first.
    fn draw_drills(&self, mode: &Mode) -> Vec<usize> {
        let seed = Seed::fresh();
        let meant = |d: &Drill| match mode {
            Mode::Topic(topic) => d.topic == *topic,
            Mode::Calm | Mode::Round => true,
        };
        let mut all: Vec<_> = self
            .drills()
            .filter(|(_, d)| meant(d))
            .map(|(i, d)| (self.knows(d).min(2), seed.number(&d.id), i))
            .collect();
        all.sort_unstable();
        if *mode == Mode::Round {
            all.truncate(ROUND);
        }
        all.into_iter().rev().map(|(_, _, i)| i).collect()
    }

    fn begin_drill(&mut self, mode: Mode) -> Task<Message> {
        let ahead = self.draw_drills(&mode);
        self.run = Some(Run {
            mode,
            subject: self.subject().map_or(String::new(), |s| s.id.clone()),
            all: ahead.len(),
            ahead,
            began: self.now,
            since: self.now,
            ..Run::default()
        });
        self.read_drill();
        iced::widget::operation::focus(FIELD)
    }

    /// The page is opened: there is a command to type at once, and what was begun goes on.
    pub fn open_drills(&mut self) -> Task<Message> {
        self.now = seconds();
        let subject = self.subject().map_or("", |s| s.id.as_str());
        if self.run.as_ref().is_some_and(|r| r.subject == subject) {
            return iced::widget::operation::focus(FIELD);
        }
        self.begin_drill(Mode::Calm)
    }

    pub fn update_drill(&mut self, event: Event) -> Task<Message> {
        self.now = seconds();
        match event {
            Event::Start => return self.begin_drill(Mode::Round),
            Event::Stop => return self.begin_drill(Mode::Calm),
            Event::Mode(mode) => return self.begin_drill(mode),
            Event::Book(open) => self.drill_answers = open,
            Event::Pick(which) => {
                if let Some(run) = self.run.as_mut().filter(|r| r.mode != Mode::Round) {
                    run.ahead.retain(|i| *i != which);
                    run.ahead.push(which);
                    run.typed.clear();
                    run.slips = None;
                    run.since = self.now;
                }
                self.read_drill();
                return iced::widget::operation::focus(FIELD);
            }
            Event::Type(line) => {
                if let Some(run) = self.run.as_mut().filter(|r| r.slips.is_none()) {
                    run.typed = line;
                }
            }
            Event::Enter => {
                self.enter_drill();
                return iced::widget::operation::focus(FIELD);
            }
        }
        Task::none()
    }

    fn enter_drill(&mut self) {
        let now = self.now;
        let Some(run) = self.run.as_mut().filter(|r| r.took.is_none()) else {
            return;
        };
        let Some(here) = run.ahead.last().copied() else {
            return;
        };
        if run.slips.take().is_some() {
            // What was wrong was read: on to the next one. This one comes again, in a round at its
            // end, else after two others.
            run.ahead.pop();
            let back = match run.mode {
                Mode::Round => 0,
                _ => run.ahead.len().saturating_sub(2),
            };
            run.ahead.insert(back, here);
        } else {
            let Some(drill) = self.drill_book.get(here) else {
                return;
            };
            let slips = drill.slips(&run.typed);
            let known = self.progress.drills.entry(drill.id.clone()).or_default();
            if !slips.is_empty() {
                *known = 0;
                run.missed.insert(here);
                run.slips = Some(slips);
                return;
            }
            // Without a clock a mistake is made good by being right the next time.
            let at_once = match run.mode {
                Mode::Round => !run.missed.contains(&here),
                _ => !run.missed.remove(&here),
            };
            *known += u32::from(at_once);
            run.done
                .push((here, now.saturating_sub(run.since), at_once));
            run.ahead.pop();
            // One right command is practice too, and nobody has to come to the end for it.
            self.progress.seen_on(crate::date::here(now));
        }
        run.typed.clear();
        run.since = now;
        if run.ahead.is_empty() {
            self.end_drill();
        }
        self.save();
        self.read_drill();
    }

    /// All were right once: a round is over, and without a clock it goes on from the beginning.
    fn end_drill(&mut self) {
        let now = self.now;
        let mode = self.run.as_ref().map(|r| r.mode.clone());
        if mode != Some(Mode::Round) {
            let more = self.draw_drills(&mode.unwrap_or_default());
            if let Some(run) = &mut self.run {
                run.ahead = more;
            }
            return;
        }
        let Some(run) = &mut self.run else { return };
        let took = now.saturating_sub(run.began).max(1);
        run.took = Some(took);
        if run.done.iter().all(|(_, _, at_once)| *at_once) {
            let subject = run.subject.clone();
            let best = self.progress.best_round.entry(subject).or_insert(took);
            *best = took.min(*best);
        }
    }

    /// Reads what is to be done, in the language of the window.
    pub fn read_drill(&mut self) {
        let language = self.language;
        if let Some(run) = &mut self.run
            && let Some(drill) = run.ahead.last().and_then(|i| self.drill_book.get(*i))
        {
            run.reading = markdown::parse(&crate::view::apart(drill.words(language))).collect();
        }
    }

    pub fn drill_page(&self) -> View<'_> {
        let c = self.colors();
        let content = match &self.run {
            Some(run) if run.took.is_some() => self.drill_result(run),
            Some(run) if run.mode == Mode::Round => self.trainer(run),
            run => self.drill_desk(run.as_ref()),
        };
        page(c, 1080.0, content)
    }

    /// The page as it is found: a command to type, and all commands as keys below.
    fn drill_desk<'a>(&'a self, run: Option<&'a Run>) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let all = self.drills().count();
        let known = self.drills().filter(|(_, d)| self.knows(d) > 0).count();
        let share = known as f32 / all.max(1) as f32;
        let ring = ring(Some(share), [c.line, c.hue.bar], 34.0, 4.0, space());
        let mut facts = row![
            row![
                ring,
                column![
                    strong(format!("{known} / {all}"), BODY),
                    small(w.drill_known, c.soft)
                ]
            ]
            .spacing(NEAR)
            .align_y(Center)
        ]
        .spacing(WIDE);
        let subject = self.subject().map_or("", |s| s.id.as_str());
        if let Some(best) = self.progress.best_round.get(subject) {
            let best = clock_face(std::time::Duration::from_secs(*best));
            facts = facts.push(column![
                text(best).size(BODY).font(theme::CODE),
                small(w.drill_best, c.soft)
            ]);
        }
        let round = press_with(
            c,
            Look::Plain,
            Icon::Exam,
            w.drill_round_of,
            Some(Message::Drill(Event::Start)),
        );
        let head = row![
            column![
                loud(w.drill_title, TITLE),
                text(w.drill_why).size(BODY).color(c.soft)
            ]
            .spacing(NEAR)
            .width(Fill),
            column![facts, round].spacing(ROOM).align_x(iced::Right),
        ]
        .spacing(40)
        .align_y(iced::Top);
        let which = usize::from(self.drill_answers);
        let names = [(w.drill_keys, false), (w.drill_book, true)];
        let names = names.map(|(name, open)| (name, Message::Drill(Event::Book(open))));
        let below = if self.drill_answers {
            self.drill_sheet()
        } else {
            self.keyboard(run)
        };
        column![head]
            .push(run.map(|run| self.trainer(run)))
            .push(column![tabs(c, Some(which), names), rule(c)])
            .push(smooth::rise(c.ground, which as u64, below))
            .push(space().height(NEAR))
            .spacing(WIDE)
            .into()
    }

    /// The topics of the commands of this subject, each with its commands.
    fn drill_topics(&self) -> impl Iterator<Item = (usize, &Topic, Vec<(usize, &Drill)>)> {
        let subject = self.subject().map_or("", |s| s.id.as_str());
        let topics = self.drill_topics.get(subject).into_iter().flatten();
        topics.enumerate().map(|(nth, topic)| {
            let own = self.drills().filter(|(_, d)| d.topic == topic.id);
            (nth, topic, own.collect())
        })
    }

    /// All commands as keys. The better one is known, the more colour it has.
    fn keyboard<'a>(&'a self, run: Option<&'a Run>) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let here = run.and_then(|r| r.ahead.last().copied());
        let on = run.and_then(|r| match &r.mode {
            Mode::Topic(topic) => Some(topic.as_str()),
            _ => None,
        });
        let mut list = column![].spacing(ROOM + TIGHT);
        for (nth, topic, own) in self.drill_topics() {
            let known = own.iter().filter(|(_, d)| self.knows(d) > 0).count();
            let chosen = on == Some(topic.id.as_str());
            // Pressed once more, all topics are trained again.
            let mode = if chosen {
                Mode::Calm
            } else {
                Mode::Topic(topic.id.clone())
            };
            let look = if chosen { Look::Picked } else { Look::Quiet };
            let name = row![
                dot(c.track(nth), 10.0),
                column![
                    strong(topic.name(self.language), BODY).color(c.text),
                    small(format!("{known} / {}", own.len()), c.soft)
                ]
                .width(Fill),
            ]
            .spacing(GAP)
            .align_y(Center);
            let name = smooth::press(c, look, name)
                .padding([NEAR, GAP])
                .width(210)
                .on_press(Message::Drill(Event::Mode(mode)));
            let name = explained(c, name, w.drill_topic, tooltip::Position::Bottom);
            let keys = own.iter().map(|(i, drill)| {
                let words = drill.words(self.language).replace('`', "");
                let key = key(
                    c,
                    nth,
                    self.knows(drill),
                    here == Some(*i),
                    drill.key(self.knows(drill) > 0),
                )
                .on_press(Message::Drill(Event::Pick(*i)));
                explained(c, key, words, tooltip::Position::Bottom)
            });
            let keys = row(keys).spacing(NEAR).wrap().vertical_spacing(NEAR);
            list = list.push(
                row![
                    name,
                    container(keys).width(Fill).padding(padding::top(TIGHT))
                ]
                .spacing(ROOM),
            );
        }
        let sample = |known, name| {
            let back = cap(c, 0, known, false);
            let cap = container(container(space()).width(20).height(14).style(back.1))
                .padding(padding::all(1).bottom(3))
                .style(back.0);
            row![cap, small(name, c.soft)].spacing(NEAR).align_y(Center)
        };
        let legend = row![
            sample(0, w.drill_new),
            sample(1, w.drill_once),
            sample(2, w.drill_sits),
        ]
        .spacing(WIDE);
        column![list, legend].spacing(WIDE).into()
    }

    /// Every command with what it is for, to read and to copy.
    fn drill_sheet(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut all = column![].spacing(WIDE + NEAR);
        for (nth, topic, own) in self.drill_topics() {
            let mut list = column![];
            for (at, (i, drill)) in own.iter().enumerate() {
                let answer = drill.answers.first().map_or("", String::as_str);
                let copied = self.copied.as_ref().is_some_and(|(code, _)| code == answer);
                let (which, name) = if copied {
                    (Icon::Check, w.copied)
                } else {
                    (Icon::Copy, w.copy)
                };
                let copy = round(c, Look::Quiet, which, Some(Message::Copy(answer.into())));
                let train = round(
                    c,
                    Look::Quiet,
                    Icon::Terminal,
                    Some(Message::Drill(Event::Pick(*i))),
                );
                let line = row![
                    small(drill.words(self.language).replace('`', ""), c.soft).width(Fill),
                    container(code_line(c, &crate::code::inline(answer))).width(Fill),
                    explained(c, train, w.drill_train, tooltip::Position::Bottom),
                    explained(c, copy, name, tooltip::Position::Bottom),
                ]
                .spacing(NEAR)
                .align_y(Center);
                list = list.push((at > 0).then(|| rule(c)));
                list = list.push(container(line).padding([TIGHT, 0.0]));
            }
            let name = row![
                dot(c.track(nth), 10.0),
                strong(topic.name(self.language), LARGE)
            ]
            .spacing(GAP)
            .align_y(Center);
            all = all.push(column![name, rule(c), list].spacing(NEAR));
        }
        all.into()
    }

    /// The command that is asked for, the line to type it into, and what was wrong with it.
    fn trainer<'a>(&'a self, run: &'a Run) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let drill = run.ahead.last().and_then(|i| self.drill_book.get(*i));
        let topic = self
            .drill_topics()
            .find(|(_, t, _)| drill.is_some_and(|d| d.topic == t.id));
        let mut head = row![].spacing(NEAR).align_y(Center);
        if let Some((nth, topic, _)) = topic {
            let name = small(topic.name(self.language), c.soft);
            head = head.push(dot(c.track(nth), 10.0)).push(name);
        }
        head = head.push(space().width(Fill));
        let round = run.mode == Mode::Round;
        if round {
            let clock = std::time::Duration::from_secs(self.now.saturating_sub(run.began));
            head = head
                .push(
                    text(clock_face(clock))
                        .size(LARGE)
                        .font(theme::CODE)
                        .color(c.text),
                )
                .push(space().width(NEAR))
                .push(press(
                    c,
                    Look::Quiet,
                    w.drill_stop,
                    Some(Message::Drill(Event::Stop)),
                ));
        } else {
            head = head.push(small(w.drill_calm, c.faint));
        }
        let wrong = run.slips.is_some();
        let edge = if wrong { c.signs[2].bar } else { c.hue.bar };
        let hint = match self.subject().map_or("", |s| s.id.as_str()) {
            "docker" => "docker …",
            "go" => "go …",
            "git" => "git …",
            // Many programs, and kubectl for Kustomize.
            "helm" | "linux" => "…",
            _ => "k …",
        };
        let entry = text_input(hint, &run.typed)
            .id(FIELD)
            .on_input(|line| Message::Drill(Event::Type(line)))
            .on_submit(Message::Drill(Event::Enter))
            .font(theme::CODE)
            .size(19.0)
            .padding([18.0, 0.0])
            .style(theme::bare);
        let prompt = text("$")
            .font(theme::CODE)
            .size(19.0)
            .color(theme::DARK.good);
        let entry = container(row![prompt, entry].spacing(GAP).align_y(Center))
            .padding([0.0, ROOM])
            .style(theme::framed(theme::TERMINAL, edge));
        let mut content = column![head]
            .push(round.then(|| self.drill_marks(run)))
            .push(container(self.prose(&run.reading)).padding([TIGHT, 0.0]))
            .push(entry)
            .spacing(ROOM);
        if let Some(slips) = &run.slips {
            let said = self.drill_slips(run, drill, slips);
            content = content.push(smooth::rise(c.ground, 0, said).at_once());
        } else {
            let show = Some(Message::Drill(Event::Enter));
            let show = if run.typed.trim().is_empty() {
                press(c, Look::Plain, w.drill_show, show)
            } else {
                press(c, Look::Primary, w.drill_check, show)
            };
            let last = run.done.last().filter(|_| run.typed.is_empty());
            let last = last.and_then(|(i, took, _)| Some((self.drill_book.get(*i)?, took)));
            // What was just right stands there until the next one is typed.
            let note: View<'a> = if let Some((drill, took)) = last {
                let answer = drill.answers.first().map_or("", String::as_str);
                let said = row![
                    popping(Icon::Check, c.good, 18.0, run.done.len()),
                    small(format!("{} {took} {}", w.drill_right, w.seconds), c.good),
                    container(code_line(c, &crate::code::inline(answer))).width(Fill),
                ];
                said.spacing(NEAR).align_y(Center).width(Fill).into()
            } else {
                let kubectl = self.subject().is_some_and(|s| s.id == "kubernetes");
                let more = if kubectl { w.drill_short } else { "" };
                small(format!("{} {more}", w.drill_note), c.soft)
                    .width(Fill)
                    .into()
            };
            content = content.push(row![show, note].spacing(ROOM).align_y(Center));
        }
        container(content)
            .padding([ROOM, WIDE])
            .width(Fill)
            .style(theme::card(c))
            .into()
    }

    /// One short bar for each command of a round: done, done after a mistake, still to come.
    fn drill_marks<'a>(&self, run: &Run) -> View<'a> {
        let c = self.colors();
        let mut line = row![].spacing(5);
        for nth in 0..run.all {
            let tone = match run.done.get(nth) {
                Some((_, _, true)) => c.signs[0].bar,
                Some((_, _, false)) => c.signs[1].bar,
                None if nth == run.done.len() => c.hue.bar,
                None => c.line,
            };
            let bar = container(space()).width(Fill).height(5);
            line = line.push(bar.style(theme::field(tone, 2.5)));
        }
        line.into()
    }

    /// What was missing, what was too much, and the command that does it.
    fn drill_slips<'a>(&self, run: &Run, drill: Option<&'a Drill>, slips: &'a [Slip]) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut said = column![].spacing(TIGHT);
        // Who typed nothing only wants to see it, and where nearly everything is different a list
        // of it says nothing.
        let close = !run.typed.trim().is_empty() && slips.len() <= 4;
        let missing = slips.iter().filter_map(|s| match s {
            Slip::Missing(part) => Some(part.as_str()),
            Slip::Extra(_) => None,
        });
        let extra = slips.iter().filter_map(|s| match s {
            Slip::Extra(part) => Some(part.as_str()),
            Slip::Missing(_) => None,
        });
        for (label, parts, ink) in [
            (w.slip_missing, missing.collect::<Vec<_>>(), c.signs[1].ink),
            (w.slip_extra, extra.collect(), c.signs[2].ink),
        ] {
            if parts.is_empty() || !close {
                continue;
            }
            let parts = text(parts.join("   "))
                .size(14.0)
                .font(theme::CODE)
                .color(ink);
            said = said.push(
                row![small(label, c.soft).width(110), parts]
                    .spacing(NEAR)
                    .align_y(Center),
            );
        }
        let answer = drill.and_then(|d| d.answers.first()).map(|a| {
            let line = container(code_line(c, &crate::code::inline(a)))
                .padding([GAP, ROOM])
                .width(Fill)
                .style(theme::field(c.code.back, theme::RADIUS));
            column![small(w.drill_answer, c.soft), line].spacing(TIGHT)
        });
        let next = press(
            c,
            Look::Primary,
            w.drill_next,
            Some(Message::Drill(Event::Enter)),
        );
        column![]
            .push(close.then_some(said))
            .push(answer)
            .push(next)
            .spacing(ROOM)
            .into()
    }

    fn drill_result<'a>(&'a self, run: &'a Run) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let took = clock_face(std::time::Duration::from_secs(run.took.unwrap_or(0)));
        let well = run.done.iter().filter(|(_, _, at_once)| *at_once).count();
        let fact = |number: String, name| column![loud(number, theme::HUGE), small(name, c.soft)];
        let facts = row![
            fact(format!("{well} / {}", run.all), w.drill_at_once),
            fact(took, w.drill_time),
        ]
        .spacing(WIDE * 2.0);
        let buttons = row![
            press_with(
                c,
                Look::Primary,
                Icon::Start,
                w.drill_again,
                Some(Message::Drill(Event::Start))
            ),
            press(c, Look::Quiet, w.close, Some(Message::Drill(Event::Stop))),
        ]
        .spacing(NEAR);
        let mut list = column![];
        for (nth, (i, took, at_once)) in run.done.iter().enumerate() {
            let Some(drill) = self.drill_book.get(*i) else {
                continue;
            };
            let (mark, ink) = if *at_once {
                (Icon::Check, c.good)
            } else {
                (Icon::Again, c.warn)
            };
            let answer = drill.answers.first().map_or("", String::as_str);
            let line = row![
                icon(mark, ink, 17.0),
                container(code_line(c, &crate::code::inline(answer))).width(Fill),
                small(format!("{took} {}", w.seconds), c.soft),
            ]
            .spacing(GAP)
            .align_y(Center);
            list = list.push((nth > 0).then(|| rule(c)));
            list = list.push(container(line).padding([NEAR, 0.0]));
        }
        column![
            loud(w.drill, TITLE),
            facts,
            buttons,
            section(c, w.drill_round, list),
            space().height(MARGIN),
        ]
        .spacing(WIDE)
        .into()
    }
}

/// The rim of a key and its face.
type Cap = (
    Box<dyn Fn(&iced::Theme) -> container::Style>,
    Box<dyn Fn(&iced::Theme) -> container::Style>,
);

/// How a key looks: a rim that is thicker below, and a face with as much colour as is known.
fn cap(c: Colors, nth: usize, known: u32, here: bool) -> Cap {
    let tone = c.track(nth);
    let face = match known {
        0 => c.ground,
        1 => theme::mix(c.ground, c.area(nth), 0.35),
        _ => c.area(nth),
    };
    let rim = match (here, known) {
        (true, _) => c.text,
        (false, 0) => c.mark,
        (false, _) => tone,
    };
    (
        Box::new(theme::field(rim, theme::CARD)),
        Box::new(theme::field(face, theme::CARD - 1.0)),
    )
}

/// A command as a key.
fn key<'a>(
    c: Colors,
    nth: usize,
    known: u32,
    here: bool,
    name: String,
) -> smooth::Press<'a, Message> {
    let (rim, face) = cap(c, nth, known, here);
    let ink = if known > 1 { c.on_line } else { c.text };
    let name = text(name).size(SMALL).font(theme::CODE).color(ink);
    let face = container(name).padding([6, 12]).style(face);
    let key = container(face)
        .padding(padding::all(1).bottom(3))
        .style(rim);
    smooth::press(c, Look::Quiet, key)
        .padding(0)
        .radius(theme::CARD)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::{found, fresh};

    fn answer(app: &App) -> String {
        let here = *app.run.as_ref().unwrap().ahead.last().unwrap();
        app.drill_book[here].answers[0].clone()
    }

    #[test]
    fn a_round_goes_on_until_every_command_was_right_once() {
        let mut app = fresh();
        drop(app.update(Message::Go(Page::Drill)));
        assert!(!app.drilling(), "no clock before a round");
        drop(app.update(Message::Drill(Event::Start)));
        assert!(app.drilling());
        drop(app.update(Message::Drill(Event::Type("k get nothing".into()))));
        drop(app.update(Message::Drill(Event::Enter)));
        assert!(app.run.as_ref().unwrap().slips.is_some());
        assert!(found(&app, "Next command"));
        drop(app.update(Message::Drill(Event::Enter)));
        assert!(app.run.as_ref().unwrap().done.is_empty());
        for _ in 0..ROUND {
            assert!(app.drilling());
            let line = answer(&app);
            drop(app.update(Message::Drill(Event::Type(line))));
            drop(app.update(Message::Drill(Event::Enter)));
        }
        let run = app.run.as_ref().unwrap();
        assert_eq!((run.done.len(), run.missed.len()), (ROUND, 1));
        assert!(run.took.is_some() && !app.drilling());
        assert!(app.progress.best_round.is_empty(), "one went wrong");
        assert_eq!(app.progress.drills.values().filter(|k| **k > 0).count(), 9);
        assert!(found(&app, "Once more"));
    }

    #[test]
    fn without_a_clock_it_never_ends_and_any_key_can_be_picked() {
        let mut app = fresh();
        drop(app.update(Message::Go(Page::Drill)));
        let topic = app.drill_topics["kubernetes"][5].id.clone();
        drop(app.update(Message::Drill(Event::Mode(Mode::Topic(topic.clone())))));
        for _ in 0..40 {
            let here = *app.run.as_ref().unwrap().ahead.last().unwrap();
            assert_eq!(app.drill_book[here].topic, topic);
            let line = answer(&app);
            drop(app.update(Message::Drill(Event::Type(line))));
            drop(app.update(Message::Drill(Event::Enter)));
        }
        let run = app.run.as_ref().unwrap();
        assert!(run.took.is_none() && run.slips.is_none());
        drop(app.update(Message::Drill(Event::Pick(3))));
        assert_eq!(app.run.as_ref().unwrap().ahead.last(), Some(&3));
        // One that went wrong comes again soon, and counts only when it is right at once.
        drop(app.update(Message::Drill(Event::Enter)));
        drop(app.update(Message::Drill(Event::Enter)));
        let run = app.run.as_ref().unwrap();
        assert!(run.ahead.iter().rev().take(4).any(|i| *i == 3));
        assert_eq!(app.progress.drills[&app.drill_book[3].id], 0);
        // Another subject has its own.
        drop(app.update(Message::Exam("docker".into())));
        drop(app.update(Message::Go(Page::Drill)));
        assert!(answer(&app).starts_with("docker "));
    }
}
