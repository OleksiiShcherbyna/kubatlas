//! The page of one task: what is to be done at the left, the terminal at the right.

use std::cmp::Ordering;
use std::time::Duration;

use iced::mouse::Interaction;
use iced::widget::{column, container, mouse_area, row, space, stack, text as fragment};
use iced::{Center, Color, Fill, Length, Size, padding};
use kubatlas_content::Kind;
use kubatlas_exam::clock_face;
use kubatlas_grader::{Report, Verdict};
use kubatlas_lab::{Step, What};

use crate::app::{App, LabState, Message, Moment, Page, Stage, Tab, Work};
use crate::icon::{Icon, icon, popping};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT, WIDE};
use crate::view::{
    View, bullet, disc, dot, effort, exam_of, explained, link, loud, press, press_with, ring,
    round, rule, scrolling, small, strong, tabs, text, working,
};
use crate::words;

/// What is said while the program that carries the cluster is not there.
pub struct Missing {
    pub sign: &'static str,
    pub install: &'static str,
    pub get: &'static str,
    pub start: &'static str,
}

impl App {
    pub fn bench(&self, size: Size) -> View<'_> {
        let Some(work) = &self.work else {
            return space().into();
        };
        if let Some(board) = &work.trial {
            return self.workshop(crate::board::Stand::Task(work), board, size);
        }
        let (c, w) = (self.colors(), self.words());
        let task = &work.task;
        let mut facts = row![effort(c, task.level, w.level(task.level))]
            .spacing(GAP)
            .align_y(Center);
        facts = facts.push(small(format!("{} {}", task.minutes, w.minutes), c.soft));
        let track = self.track_of(task);
        if let Some((_, domain)) = track {
            let place = domain.title(self.language);
            facts = facts.push(small(place, c.soft).wrapping(fragment::Wrapping::None));
        }
        let title = loud(&work.reading.title, theme::HEAD).line_height(1.2);
        // The colour of the line one is on.
        let sign = track.map(|(nth, _)| bullet(c, nth, 30.0));
        let tone = track.map_or(c.text, |(nth, _)| c.track(nth));
        let mut head = row![round(
            c,
            Look::Quiet,
            Icon::Back,
            Some(Message::Go(Page::Practice))
        )]
        .push(sign)
        .push(
            container(column![title, facts].spacing(TIGHT))
                .width(Fill)
                .clip(true),
        )
        .spacing(GAP)
        .align_y(Center);
        if task.kind() == Kind::Question {
            // How far one is with all the questions of this exam.
            let (all, solved) = self.standing(exam_of(task));
            let share = solved as f32 / all.max(1) as f32;
            head = head
                .push(container(meter(share, c.line, tone, 4.0)).width(120))
                .push(small(format!("{solved} / {all}"), c.soft));
            let card = container(
                column![self.question(work)]
                    .push(self.actions(work))
                    .spacing(ROOM),
            );
            // As far from the edge as the answers, which leave room for the scrollbar.
            let head = head.padding(padding::right(ROOM));
            let page = column![head, card].spacing(WIDE).max_width(800);
            return container(page)
                .padding(padding::horizontal(WIDE).top(WIDE).bottom(WIDE))
                .center_x(Fill)
                .into();
        }
        if size.width >= 1100.0 {
            head = head.push(self.stepper(work));
        }
        if let Some(clock) = self.task_clock(work) {
            head = head.push(clock);
        }
        head = head.push(self.map_button()).push(self.widen());
        let taught = self.lessons_for(&work.task).next().is_some();
        let lesson = taught.then_some((Tab::Lesson, w.lesson));
        let others = [
            (Tab::Task, w.task),
            (Tab::Hints, w.hints),
            (Tab::Solution, w.solution),
            (Tab::Result, w.result),
        ];
        let names: Vec<_> = lesson.into_iter().chain(others).collect();
        let here = names.iter().position(|(tab, _)| *tab == work.tab);
        let names = names
            .into_iter()
            .map(|(tab, name)| (name, Message::Tab(tab)));
        let content = match work.tab {
            Tab::Lesson => self.lesson_beside(work),
            Tab::Task => self.question(work),
            Tab::Hints => self.hints(work),
            Tab::Solution => self.solution(work),
            Tab::Result => self.result(work),
        };
        let brief = column![
            column![tabs(c, here, names), rule(c)],
            container(self.soft(c.ground, content)).height(Fill),
            self.actions(work)
        ]
        .spacing(ROOM);
        let head = head.padding(padding::horizontal(ROOM).top(GAP).bottom(GAP));
        column![head, rule(c), self.beside_terminal(brief.into(), size)].into()
    }

    /// The words at the left, and the terminal at the right up to the edges of the window. The
    /// line between them can be moved.
    pub fn beside_terminal<'a>(&'a self, left: View<'a>, size: Size) -> View<'a> {
        let c = self.colors();
        if self.wide {
            return container(self.lab_side()).padding(GAP).into();
        }
        let share = self.progress.settings.split.clamp(28, 70);
        // In a small window the words need their half.
        let share = if size.width < 1000.0 {
            share.max(46)
        } else {
            share
        };
        let tone = if self.grabbed { c.hue.bar } else { c.mark };
        let knob = container(space())
            .width(4)
            .height(44)
            .style(theme::field(tone, 2.0));
        let line = mouse_area(container(knob).center_x(GAP).center_y(Fill))
            .on_press(Message::Grab(true))
            .interaction(Interaction::ResizingHorizontally);
        let both = row![
            container(left)
                .padding(padding::all(20).top(GAP).left(WIDE).right(NEAR))
                .width(Length::FillPortion(share))
                .height(Fill),
            line,
            container(self.lab_side())
                .padding(padding::all(GAP).left(0))
                .width(Length::FillPortion(100 - share))
                .height(Fill),
        ];
        let wide = size.width.max(1.0);
        // While it is moved the pointer belongs to it, also over the terminal.
        let hand = self.grabbed.then(|| {
            mouse_area(space().width(Fill).height(Fill))
                .on_move(move |at| Message::Split(at.x / wide))
                .on_release(Message::Grab(false))
                .interaction(Interaction::ResizingHorizontally)
        });
        stack![both].push(hand).into()
    }

    /// The button that shows the map of the cluster and hides it.
    fn map_button(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let on = self.progress.settings.map;
        let (look, name) = if on {
            (Look::Picked, w.map_hide)
        } else {
            (Look::Quiet, w.map_show)
        };
        let button = round(c, look, Icon::Map, Some(Message::Map));
        let side = iced::widget::tooltip::Position::Bottom;
        self.may_look().then(|| explained(c, button, name, side))
    }

    /// The button that gives the terminal the whole page.
    pub fn widen(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let there = self.lab_state == LabState::Running && self.terminal.is_some();
        let (which, name) = if self.wide {
            (Icon::Narrow, w.narrow)
        } else {
            (Icon::Widen, w.widen)
        };
        let button = round(c, Look::Quiet, which, Some(Message::Widen));
        let name = format!("{name}  {}", keys('E'));
        (there || self.wide)
            .then(|| explained(c, button, name, iced::widget::tooltip::Position::Bottom))
    }

    /// Where one is on the way: prepare, solve, check.
    fn stepper(&self, work: &Work) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let now = match work.stage {
            _ if work.report.as_ref().is_some_and(Report::passed) => 3,
            Stage::Fresh | Stage::Preparing => 0,
            Stage::Working => 1,
            Stage::Checking => 2,
        };
        let mut line = row![].spacing(NEAR).align_y(Center);
        for (i, name) in [w.step_start, w.step_solve, w.step_check]
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                line = line.push(icon(Icon::Forward, c.mark, 14.0));
            }
            let words = match i.cmp(&now) {
                Ordering::Less => small(name, c.good),
                Ordering::Equal => small(name, c.text).font(theme::STRONG),
                Ordering::Greater => small(name, c.faint),
            };
            line = line.push(words.wrapping(fragment::Wrapping::None));
        }
        line.into()
    }

    /// How long one has been at it, beside how long it should take.
    fn task_clock(&self, work: &Work) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let began = work.began?;
        let gone = work.took.unwrap_or(self.now.saturating_sub(began));
        let usual = u64::from(work.task.minutes) * 60;
        let tone = if work.took.is_some() {
            c.good
        } else if gone > usual {
            c.warn
        } else {
            c.text
        };
        let face = clock_face(Duration::from_secs(gone));
        let line = row![
            strong(face, LARGE).font(theme::CODE).color(tone),
            small(format!("/ {} {}", work.task.minutes, w.minutes), c.soft),
        ]
        .spacing(NEAR)
        .align_y(Center);
        Some(line.into())
    }

    pub fn question<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut content = column![self.prose(&work.reading.question)].spacing(WIDE);
        if let Some(need) = work.task.needs.first()
            && work.stage == Stage::Fresh
        {
            let words = w
                .needs_extra
                .replace("{it}", crate::app::extra(need).name());
            content = content.push(
                container(text(words).size(BODY))
                    .padding(ROOM)
                    .width(Fill)
                    .style(theme::field(c.signs[1].wash, theme::RADIUS)),
            );
        }
        if work.task.kind() == Kind::Question {
            content = content.push(self.choices(work));
        }
        if self.page == Page::Task
            && let Some(card) = self.lesson_card(work)
        {
            content = content.push(card);
        }
        if !work.task.docs.is_empty() {
            // Only the exams with practical tasks let one read the documentation.
            let own = self.current_exam().is_some_and(|e| e.own);
            let label = if own {
                w.papers
            } else if work.task.kind() == Kind::Question {
                w.read_more
            } else {
                w.docs
            };
            let mut docs = column![small(label, c.soft)].spacing(2);
            for doc in &work.task.docs {
                docs = docs.push(link(c, &doc.label, Message::Link(doc.url.clone())));
            }
            if let Some(exam) = self.current_exam() {
                docs = docs.push(small(self.freshness(exam), c.faint));
            }
            content = content.push(docs);
        }
        scrolling(c, content)
    }

    fn choices<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![].spacing(NEAR);
        let right = work.right_answers().len();
        if right > 1 {
            list = list.push(small(format!("{}: {right}", w.choose), c.soft));
        }
        for (i, choice) in work.task.choices.iter().enumerate() {
            let picked = work.picked.contains(&i);
            // After the answer the right ones are shown, and a wrong pick is marked.
            let (look, back, ink) = match work.answered {
                Some(_) if choice.correct => (Look::Right, c.signs[0].fill, c.on_accent),
                Some(_) if picked => (Look::Wrong, c.signs[2].fill, c.on_accent),
                None if picked => (Look::Picked, c.hue.fill, c.on_accent),
                _ => (Look::Answer, c.raised, c.soft),
            };
            let line = row![
                disc(
                    back,
                    24.0,
                    strong((i + 1).to_string(), theme::LABEL).color(ink)
                ),
                container(self.prose(&work.reading.choices[i])).width(Fill)
            ]
            .spacing(ROOM)
            .align_y(Center);
            let pick = work.answered.is_none().then_some(Message::Pick(i));
            list = list.push(
                smooth::press(c, look, line)
                    .padding([11.0, GAP])
                    .width(Fill)
                    .on_press(pick),
            );
        }
        if let Some(right) = work.answered {
            let (words, mark, sign) = if right {
                (w.right, Icon::Right, c.signs[0])
            } else {
                (w.wrong, Icon::Wrong, c.signs[2])
            };
            let verdict = row![
                popping(mark, sign.ink, 22.0, 0),
                strong(words, LARGE).color(sign.ink)
            ]
            .spacing(NEAR)
            .align_y(Center);
            let why = column![verdict, self.prose(&work.reading.explanation)].spacing(NEAR);
            let gain = right.then(|| self.gain_card()).flatten();
            list = list.push(space().height(NEAR)).push(gain).push(why);
        }
        list.into()
    }

    fn hints<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let all = work.reading.hints.len();
        let mut list = column![].spacing(GAP);
        for (i, hint) in work.reading.hints.iter().take(work.hints).enumerate() {
            let number = strong((i + 1).to_string(), BODY + 1.0).color(c.hue.bar);
            let line = row![number.width(14), container(self.prose(hint)).width(Fill)];
            let line = column![line.spacing(GAP), rule(c)].spacing(GAP);
            list = list.push(smooth::rise(c.ground, 1, line).at_once());
        }
        if all == 0 {
            list = list.push(text(w.no_hints).size(BODY).color(c.soft));
        } else if work.hints < all {
            let words = format!("{} ({} / {all})", w.next_hint, work.hints + 1);
            list = list.push(press_with(
                c,
                Look::Plain,
                Icon::Hint,
                words,
                Some(Message::Hint),
            ));
        }
        scrolling(c, list)
    }

    fn solution<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if work.task.solution.is_empty() {
            return scrolling(c, text(w.no_solution).size(BODY).color(c.soft));
        }
        if !work.solution_shown {
            // Whoever has solved it need not be told to try first.
            let mut ask = column![].spacing(ROOM);
            if work.typed.is_empty() {
                ask = ask.push(text(w.peek).size(BODY).color(c.soft));
            } else {
                ask = ask.push(self.own_way(work));
            }
            let show = press(c, Look::Plain, w.show_solution, Some(Message::Peek));
            return scrolling(c, ask.push(show));
        }
        let mut all = column![].spacing(WIDE);
        if !work.typed.is_empty() {
            all = all.push(self.own_way(work)).push(strong(w.our_way, LARGE));
        }
        let all = all
            .push(self.steps(&work.solution))
            .push(self.prose(&work.reading.explanation));
        scrolling(c, all)
    }

    /// What the learner typed, to hold it against the solution.
    fn own_way<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let mut lines = column![];
        for line in work.typed.iter().flat_map(|step| &step.lines) {
            lines = lines.push(crate::view::code_line(c, line));
        }
        let code = container(lines)
            .padding([GAP, ROOM])
            .width(Fill)
            .style(theme::field(c.code.back, theme::RADIUS));
        let mut whole = column![strong(w.your_way, LARGE), code].spacing(GAP);
        if let Some((seconds, line)) = &work.review.pause {
            let said = crate::review::paused(self.language, *seconds);
            let line = crate::code::block(line).into_iter().next();
            whole = whole.push(
                column![small(said, c.soft)].push(line.map(|l| crate::view::code_line(c, &l))),
            );
        }
        if !work.review.tips.is_empty() {
            whole = whole.push(strong(w.shorter, LARGE));
        }
        for tip in &work.review.tips {
            let lines = crate::code::block(tip.command()).into_iter();
            let lines = lines.map(|l| crate::view::code_line(c, &l));
            let words = crate::view::note(c, tip.words(self.language));
            whole = whole.push(column![words, column(lines)].spacing(TIGHT));
        }
        whole.into()
    }

    fn result<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let checking = work.stage == Stage::Checking;
        match &work.report {
            Some(report) => scrolling(c, self.report(work, report, checking)),
            None if checking => {
                let mut list = column![strong(w.checking, LARGE)].spacing(GAP);
                for (name, _) in &work.reading.checks {
                    let wheel = ring(None, [c.raised, c.hue.bar], 20.0, 3.0, space());
                    list = list.push(
                        row![wheel, text(plain(name)).size(BODY).width(Fill)]
                            .spacing(GAP)
                            .align_y(Center),
                    );
                }
                scrolling(c, list)
            }
            None => scrolling(c, text(w.not_checked).size(BODY).color(c.soft)),
        }
    }

    /// What the checks found.
    pub fn report<'a>(&'a self, work: &'a Work, report: &'a Report, checking: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let [good, warn, bad] = c.signs;
        let untouched = !checking && work.untouched();
        let earned = if untouched { 0 } else { report.earned() };
        let total = report.total();
        let share = earned as f32 / total.max(1) as f32;
        let (outcome, tone) = match () {
            () if untouched => (w.nothing_yet, c.hue),
            () if report.passed() => (w.all_right, good),
            () if checking => (w.checking, c.hue),
            () if earned == 0 => (w.none_right, bad),
            () => (w.not_yet, warn),
        };
        let mut words = column![
            strong(outcome, theme::LARGE),
            small(words::points(self.language, earned, total), c.soft),
        ]
        .spacing(TIGHT)
        .width(Fill);
        if untouched || checking {
            let why = if untouched {
                w.nothing_yet_why
            } else {
                w.looking_again
            };
            words = words.push(small(why, c.soft));
        }
        let counted = if checking { 1.0 } else { self.counted() };
        let percent = loud(format!("{:.0}%", share * counted * 100.0), theme::HUGE).color(tone.ink);
        let head = column![
            row![percent, words].spacing(ROOM).align_y(Center),
            meter(share, c.line, tone.bar, 4.0),
        ]
        .spacing(GAP);
        let gain = (!checking && report.passed())
            .then(|| self.gain_card())
            .flatten();
        let mut list = column![head].push(gain).spacing(ROOM);
        let rows = report.outcomes.iter().zip(&work.reading.checks);
        for (nth, (outcome, (name, why))) in rows.enumerate() {
            let quiet = outcome.verdict != Verdict::Passed && (untouched || checking);
            let mark: View<'_> = match outcome.verdict {
                _ if untouched => dot(c.mark, 10.0),
                Verdict::Passed => popping(Icon::Right, good.ink, 20.0, nth),
                _ if checking => ring(None, [c.raised, c.hue.bar], 18.0, 3.0, space()),
                Verdict::Failed { .. } => popping(Icon::Wrong, bad.ink, 20.0, nth),
                Verdict::Unknown(_) => popping(Icon::Begun, warn.ink, 20.0, nth),
            };
            let mut said = column![text(plain(name)).size(BODY)].spacing(6).width(Fill);
            match &outcome.verdict {
                Verdict::Failed { wanted, found, .. } if !quiet => {
                    if !why.is_empty() {
                        said = said.push(text(plain(why)).size(theme::LABEL).color(c.soft));
                    }
                    for (label, value, hue) in [
                        (w.wanted, w.said(wanted), good),
                        (w.found, w.said(found), bad),
                    ] {
                        if value.is_empty() {
                            continue;
                        }
                        let value = text(value)
                            .size(SMALL)
                            .font(theme::CODE)
                            .wrapping(fragment::Wrapping::WordOrGlyph)
                            .width(Fill);
                        let line = row![small(label, hue.ink).width(82), value].spacing(NEAR);
                        said = said.push(
                            container(line)
                                .padding([8, 12])
                                .style(theme::field(c.code.back, 4.0)),
                        );
                    }
                }
                Verdict::Unknown(_) if !quiet => {
                    said = said.push(text(w.unknown).size(theme::LABEL).color(c.soft));
                }
                _ => {}
            }
            let line = row![
                container(mark).center_x(22).height(22).align_y(Center),
                said
            ]
            .spacing(GAP);
            list = list.push(smooth::rise(c.ground, 2, line));
        }
        let ends = (!checking).then(|| self.way_ends(work, report)).flatten();
        list.push(ends).push(self.changes(work, checking)).into()
    }

    /// What has become of the cluster since the task was prepared.
    fn changes<'a>(&'a self, work: &'a Work, checking: bool) -> Option<View<'a>> {
        let (c, w) = (self.colors(), self.words());
        if checking || work.changes.is_empty() {
            return None;
        }
        let mut list = column![strong(w.changed, LARGE), small(w.changed_why, c.soft)].spacing(GAP);
        for change in &work.changes {
            let object = &change.object;
            let place = if object.namespace.is_empty() {
                w.whole_cluster
            } else {
                object.namespace.as_str()
            };
            let (sign, word) = match change.what {
                What::Made => (c.signs[0], w.made),
                What::Gone => (c.signs[2], w.gone),
                What::Changed(_) => (c.signs[1], w.altered),
            };
            let head = row![
                strong(format!("{} {}", object.kind, object.name), BODY).width(Fill),
                small(word, sign.ink),
            ]
            .spacing(NEAR);
            let mut card = column![head, small(place, c.faint)].spacing(TIGHT);
            if let What::Changed(lines) = &change.what {
                for [path, was, is] in lines {
                    let line = |mark: &'static str, value: &'a str, ink| {
                        let value = text(value)
                            .size(SMALL)
                            .font(theme::CODE)
                            .color(ink)
                            .wrapping(fragment::Wrapping::WordOrGlyph)
                            .width(Fill);
                        let mark = text(mark).size(SMALL).font(theme::CODE).color(ink);
                        row![mark.width(14), value]
                    };
                    let value = column![small(path, c.soft).font(theme::CODE)]
                        .push((!was.is_empty()).then(|| line("-", was, c.signs[2].ink)))
                        .push((!is.is_empty()).then(|| line("+", is, c.signs[0].ink)));
                    card = card.push(
                        container(value.spacing(2))
                            .padding([8, 12])
                            .width(Fill)
                            .style(theme::field(c.code.back, 4.0)),
                    );
                }
            }
            list = list.push(rule(c)).push(card);
        }
        Some(container(list).padding(padding::top(ROOM)).into())
    }

    fn actions<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if work.task.kind() == Kind::Question {
            return self.question_actions(work);
        }
        let running = self.lab_state == LabState::Running;
        let on = !self.busy;
        let again = || {
            let start = (on && running).then_some(Message::Start);
            press_with(c, Look::Plain, Icon::Again, w.restart, start)
        };
        let waiting = |words| -> View<'a> {
            let wheel = ring(None, [c.raised, c.hue.bar], 22.0, 3.0, space());
            row![wheel, text(words).size(BODY).color(c.soft)]
                .spacing(GAP)
                .height(42)
                .align_y(Center)
                .into()
        };
        match work.stage {
            Stage::Preparing => waiting(w.preparing),
            // The button is at the right then, where the terminal will be.
            Stage::Fresh if running => space().into(),
            Stage::Checking => waiting(w.checking),
            Stage::Fresh => {
                // One button, however far the cluster is. It does what is missing.
                let (note, ready) = match self.lab_state {
                    LabState::Stopped => (w.start_off, true),
                    LabState::Absent => (w.start_none, true),
                    LabState::Missing if self.installing => return waiting(w.waiting),
                    LabState::Missing => (self.missing().start, true),
                    LabState::Busy(_) => return waiting(w.waiting),
                    _ => ("", false),
                };
                let start = (on && ready).then_some(Message::Start);
                row![
                    press_with(c, Look::Primary, Icon::Start, w.start, start),
                    small(note, c.soft).width(Fill),
                ]
                .spacing(ROOM)
                .align_y(Center)
                .into()
            }
            Stage::Working => {
                let passed = work.report.as_ref().is_some_and(Report::passed);
                if let Some(next) = self.ahead().filter(|_| passed) {
                    let go = Message::Open(next.id.clone());
                    let next = press_with(c, Look::Primary, Icon::Next, w.next_task, Some(go));
                    return row![next, again()].spacing(NEAR).into();
                }
                let check = (on && running).then_some(Message::Check);
                match work.moment {
                    Moment::Keeping => return waiting(w.keeping),
                    Moment::Returning => return waiting(w.returning),
                    Moment::Not | Moment::Kept => {}
                }
                let check = press_with(c, Look::Primary, Icon::Check, w.check, check);
                let small = |which, name, message: Message| {
                    let button = round(c, Look::Quiet, which, (on && running).then_some(message));
                    explained(c, button, name, iced::widget::tooltip::Position::Top)
                };
                // Docker and Go have no cluster to keep.
                let keep =
                    (work.task.needs.is_empty()).then(|| small(Icon::Flag, w.keep, Message::Keep));
                let back = (work.moment == Moment::Kept)
                    .then(|| small(Icon::Back, w.back_to_kept, Message::Return));
                row![check, again()]
                    .push(keep)
                    .push(back)
                    .spacing(NEAR)
                    .align_y(Center)
                    .into()
            }
        }
    }

    fn question_actions<'a>(&'a self, work: &'a Work) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let Some(right) = work.answered else {
            let answer = (!work.picked.is_empty()).then_some(Message::Answer);
            return row![
                press(c, Look::Primary, w.answer, answer),
                small(w.keys, c.faint),
            ]
            .spacing(ROOM)
            .align_y(Center)
            .into();
        };
        let mut line = row![].spacing(NEAR);
        if self.another(work).is_some() {
            let next = Some(Message::Next);
            line = line.push(press_with(c, Look::Primary, Icon::Next, w.next, next));
        }
        if !right {
            let retry = Some(Message::Retry);
            line = line.push(press_with(c, Look::Plain, Icon::Again, w.again, retry));
        }
        line.into()
    }

    // ---- The cluster -----------------------------------------------------------------------

    /// Until a task is prepared there is nothing of it in the cluster. So there is no terminal
    /// yet, but the button that prepares it.
    fn not_ready(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let work = self.work.as_ref().filter(|_| self.page == Page::Task)?;
        if self.lab_state != LabState::Running {
            return None;
        }
        let words = match work.stage {
            Stage::Working | Stage::Checking => return None,
            Stage::Preparing => column![strong(w.preparing, theme::HEAD), working(c)],
            Stage::Fresh => {
                let on = !self.busy;
                column![
                    loud(w.not_ready, theme::TITLE),
                    text(w.not_ready_why).size(BODY).color(c.soft),
                    press(c, Look::Primary, w.start, on.then_some(Message::Start)),
                ]
            }
        };
        let panel = container(words.spacing(20).max_width(400))
            .center(Fill)
            .padding(WIDE)
            .style(theme::inlay(c, c.side));
        Some(panel.into())
    }

    /// The terminal, or the one place that shows how the cluster comes into being.
    fn lab_side(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        if let Some(panel) = self.not_ready() {
            return panel;
        }
        if let (LabState::Running, Some(terminal)) = (self.lab_state, &self.terminal) {
            let inside: View<'_> = if terminal.ended {
                let dark = theme::DARK;
                let again = Some(Message::TerminalOpen);
                let words = column![
                    text(w.shell_ended).size(BODY).color(dark.soft),
                    press(dark, Look::Plain, w.shell_open, again),
                ];
                container(words.spacing(GAP).align_x(Center))
                    .center(Fill)
                    .into()
            } else {
                terminal
                    .view(
                        self.notice.is_none() && !self.lab_card && !self.languages && !self.courses,
                    )
                    .map(Message::Terminal)
            };
            let terminal = container(inside)
                .padding(padding::all(ROOM).right(NEAR))
                .width(Fill)
                .height(Fill)
                .style(theme::inlay(c, theme::TERMINAL));
            if !self.mapped() {
                return terminal.into();
            }
            return column![
                container(self.map()).height(Length::FillPortion(35)),
                container(terminal).height(Length::FillPortion(65)),
            ]
            .spacing(NEAR)
            .into();
        }
        let mut words = column![
            loud(w.lab, theme::TITLE),
            text(w.lab_text).size(BODY).color(c.soft)
        ]
        .spacing(20)
        .max_width(440);
        match self.lab_state {
            LabState::Unknown | LabState::Running | LabState::Leaving | LabState::Going => {
                words = words.push(small(self.lab_words().1, c.soft));
            }
            LabState::Stopped => {
                let on = Some(Message::LabUp);
                words = words.push(press_with(c, Look::Primary, Icon::Power, w.lab_start, on));
            }
            LabState::Busy(step) => words = words.push(self.lab_steps(step)),
            LabState::Missing if self.installing => {
                words = words.push(self.installing_card());
            }
            LabState::Missing => {
                let get = Some(Message::LabInstall);
                words = words
                    .push(text(self.missing().install).size(BODY))
                    .push(press_with(
                        c,
                        Look::Primary,
                        Icon::Lab,
                        self.missing().get,
                        get,
                    ));
                words = words.push(self.docker_instead());
            }
            LabState::Absent => {
                let make = Some(Message::LabUp);
                words = words
                    .push(text(self.lab_price()).size(BODY).color(c.soft))
                    .push(press_with(c, Look::Primary, Icon::Lab, w.lab_make, make));
            }
        }
        container(words)
            .center(Fill)
            .padding(WIDE)
            .style(theme::inlay(c, c.side))
            .into()
    }

    /// What is said while the program that carries the cluster is not there.
    pub fn missing(&self) -> Missing {
        let w = self.words();
        if self.progress.settings.docker {
            Missing {
                sign: w.docker_missing,
                install: w.docker_silent,
                get: w.lab_look,
                start: w.docker_silent,
            }
        } else {
            Missing {
                sign: w.lab_missing,
                install: w.lab_install,
                get: w.lab_get,
                start: w.start_missing,
            }
        }
    }

    /// For those who have Docker already.
    pub fn docker_instead(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let there = self.docker_there && !self.progress.settings.docker;
        there.then(|| {
            press(
                c,
                Look::Plain,
                w.docker_instead,
                Some(Message::InDocker(true)),
            )
        })
    }

    /// While the installer of Multipass is open.
    pub fn installing_card(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        column![
            text(w.lab_wait).size(BODY),
            working(c),
            press(c, Look::Plain, w.lab_look, Some(Message::LabLook)),
        ]
        .spacing(ROOM)
        .into()
    }

    /// What the cluster takes, and whether anything is left to download.
    pub fn lab_price(&self) -> &'static str {
        let w = self.words();
        if self.lab_inside() {
            w.lab_inside
        } else {
            w.lab_cost
        }
    }

    /// The steps of a cluster being made: done, under way, still to come.
    pub fn lab_steps(&self, now: Step) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let mut list = column![meter(self.lab_share(now), c.line, c.hue.bar, 4.0)].spacing(GAP);
        for (step, name) in [
            (Step::Machine, w.step_machine),
            (Step::Kubernetes, w.step_kubernetes),
            (Step::Settling, w.step_settling),
        ] {
            let (mark, ink): (View<'_>, Color) = match step.cmp(&now) {
                Ordering::Less => (icon(Icon::Right, c.good, 20.0), c.soft),
                Ordering::Equal => (
                    ring(None, [c.raised, c.hue.bar], 20.0, 3.0, space()),
                    c.text,
                ),
                Ordering::Greater => (icon(Icon::Untouched, c.mark, 20.0), c.faint),
            };
            let line = row![mark, text(name).size(BODY).color(ink)];
            list = list.push(line.spacing(GAP).align_y(Center));
        }
        list.into()
    }
}

/// How the keys of a shortcut are written on this system.
pub fn keys(letter: char) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{letter}")
    } else {
        format!("Ctrl+Shift+{letter}")
    }
}

/// Words with Markdown's marks for code taken away, where plain text is drawn.
pub fn plain(words: &str) -> String {
    words.replace('`', "")
}
