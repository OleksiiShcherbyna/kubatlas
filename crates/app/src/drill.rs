//! Commands from memory: a line to type in, a clock, and at once what was wrong with it.

use std::collections::BTreeSet;

use iced::widget::{column, container, markdown, row, space, text_input};
use iced::{Center, Fill, Task};
use kubatlas_content::{Drill, Seed, Slip};
use kubatlas_exam::clock_face;

use crate::app::{App, Message, Page, seconds};
use crate::icon::{Icon, icon};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE};
use crate::view::{
    MARGIN, View, code_line, loud, page, press, press_with, rule, section, small, strong, text,
};

/// The field a command is typed into.
const FIELD: &str = "command";
/// How many commands make a round.
const ROUND: usize = 10;

/// A round of commands.
#[derive(Debug, Default)]
pub struct Run {
    /// Which are still to come. What went wrong comes once more at the end.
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

/// What happens in a round.
#[derive(Debug, Clone)]
pub enum Event {
    Start,
    Type(String),
    /// Return: the command is looked at, or the next one comes.
    Enter,
    Stop,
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
        self.page == Page::Drill && self.run.as_ref().is_some_and(|r| r.took.is_none())
    }

    pub fn update_drill(&mut self, event: Event) -> Task<Message> {
        self.now = seconds();
        match event {
            Event::Start => {
                let seed = Seed::fresh();
                let mut all: Vec<_> = self
                    .drills()
                    .map(|(i, d)| {
                        let known = self.progress.drills.get(&d.id);
                        // What is not known yet comes first.
                        (known.copied().unwrap_or(0).min(2), seed.number(&d.id), i)
                    })
                    .collect();
                all.sort_unstable();
                all.truncate(ROUND);
                // The first in the list is the last to come.
                let ahead: Vec<usize> = all.into_iter().rev().map(|(_, _, i)| i).collect();
                self.run = Some(Run {
                    all: ahead.len(),
                    ahead,
                    began: self.now,
                    since: self.now,
                    ..Run::default()
                });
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
            Event::Stop => self.run = None,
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
            // What was wrong was read: on to the next one, and this one comes again.
            run.ahead.pop();
            run.ahead.insert(0, here);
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
            let at_once = !run.missed.contains(&here);
            *known += u32::from(at_once);
            run.done
                .push((here, now.saturating_sub(run.since), at_once));
            run.ahead.pop();
        }
        run.typed.clear();
        run.since = now;
        if run.ahead.is_empty() {
            let took = now.saturating_sub(run.began).max(1);
            run.took = Some(took);
            let subject = self.subject().map_or(String::new(), |s| s.id.clone());
            let clean = self.run.as_ref().is_some_and(|r| r.missed.is_empty());
            if clean {
                let best = self.progress.best_round.entry(subject).or_insert(took);
                *best = took.min(*best);
            }
            self.progress.seen_on(now);
        }
        self.save();
        self.read_drill();
    }

    /// Reads what is to be done, in the language of the window.
    pub fn read_drill(&mut self) {
        let language = self.language;
        if let Some(run) = &mut self.run
            && let Some(drill) = run.ahead.last().and_then(|i| self.drill_book.get(*i))
        {
            run.reading = markdown::parse(&crate::app::apart(drill.words(language))).collect();
        }
    }

    pub fn drill_page(&self) -> View<'_> {
        let c = self.colors();
        let content = match &self.run {
            None => self.drill_intro(),
            Some(run) if run.took.is_some() => self.drill_result(run),
            Some(run) => self.drill_run(run),
        };
        page(c, 820.0, content)
    }

    fn drill_intro(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let all = self.drills().count();
        let known = |(_, d): &(usize, &Drill)| self.progress.drills.get(&d.id) > Some(&0);
        let known = self.drills().filter(known).count();
        let fact = |number: String, name| column![loud(number, theme::TITLE), small(name, c.soft)];
        let mut facts = row![fact(format!("{known} / {all}"), w.drill_known)].spacing(32);
        let subject = self.subject().map_or("", |s| s.id.as_str());
        if let Some(best) = self.progress.best_round.get(subject) {
            let best = clock_face(std::time::Duration::from_secs(*best));
            facts = facts.push(fact(best, w.drill_best));
        }
        let start = Some(Message::Drill(Event::Start));
        let mut list = column![].spacing(ROOM);
        for (_, drill) in self.drills() {
            let known = self.progress.drills.get(&drill.id) > Some(&0);
            // An answer is shown only when it was given once: the rest would be given away.
            if known && let Some(answer) = drill.answers.first() {
                let what = text(drill.words(self.language).replace('`', ""))
                    .size(SMALL)
                    .color(c.soft);
                list = list.push(column![code_line(c, &crate::code::inline(answer)), what]);
            }
        }
        let mut content = column![
            column![
                loud(w.drill, TITLE),
                text(w.drill_why).size(BODY).color(c.soft)
            ]
            .spacing(NEAR),
            facts,
            press_with(c, Look::Primary, Icon::Start, w.exam_start, start),
        ]
        .spacing(WIDE);
        if known > 0 {
            content = content.push(section(c, w.drill_yours, list));
        }
        content.into()
    }

    fn drill_run<'a>(&'a self, run: &'a Run) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let clock = clock_face(std::time::Duration::from_secs(
            self.now.saturating_sub(run.began),
        ));
        let share = run.done.len() as f32 / run.all.max(1) as f32;
        let head = row![
            strong(format!("{} / {}", run.done.len(), run.all), LARGE).width(Fill),
            text(clock).size(LARGE).font(theme::CODE),
            press(
                c,
                Look::Quiet,
                w.drill_stop,
                Some(Message::Drill(Event::Stop))
            ),
        ]
        .spacing(ROOM)
        .align_y(Center);
        let wrong = run.slips.is_some();
        let edge = if wrong { c.signs[2].bar } else { c.hue.bar };
        let entry = text_input("k …", &run.typed)
            .id(FIELD)
            .on_input(|line| Message::Drill(Event::Type(line)))
            .on_submit(Message::Drill(Event::Enter))
            .font(theme::CODE)
            .size(17.0)
            .padding([14.0, 0.0])
            .style(theme::bare);
        let prompt = text("$")
            .font(theme::CODE)
            .size(17.0)
            .color(theme::DARK.good);
        let entry = container(row![prompt, entry].spacing(NEAR).align_y(Center))
            .padding([0.0, ROOM])
            .style(theme::framed(theme::TERMINAL, edge));
        let mut content = column![
            head,
            meter(share, c.line, c.chart.course, 3.0),
            container(self.prose(&run.reading)).padding([ROOM, 0.0]),
            entry,
        ]
        .spacing(ROOM);
        if let Some(slips) = &run.slips {
            let answer = run.ahead.last().and_then(|i| self.drill_book.get(*i));
            let answer = answer.and_then(|d| d.answers.first());
            let mut said = column![].spacing(TIGHT);
            // Who typed nothing only wants to see it, and where nearly everything is different a
            // list of it says nothing.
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
            let answer = answer.map(|a| {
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
            let card = column![]
                .push(close.then_some(said))
                .push(answer)
                .push(next)
                .spacing(ROOM);
            content = content.push(smooth::rise(c.ground, 0, card).at_once());
        } else {
            let show = Some(Message::Drill(Event::Enter));
            let show = if run.typed.trim().is_empty() {
                press(c, Look::Plain, w.drill_show, show)
            } else {
                press(c, Look::Primary, w.drill_check, show)
            };
            let note = small(w.drill_note, c.soft).width(Fill);
            content = content.push(row![show, note].spacing(ROOM).align_y(Center));
        }
        content.into()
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
}
