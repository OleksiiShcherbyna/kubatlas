//! The way: a solved task brings kilometres, kilometres bring a rank, and for what was done well
//! there is a ticket to collect.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::widget::text::Wrapping;
use iced::widget::{canvas as drawn, column, container, row, tooltip};
use iced::{Center, Event, Fill, Length, Point, Rectangle, Renderer, Theme, Vector, mouse};
use kubatlas_content::{Kind, Language, Level, Task as Exercise};

use crate::app::{App, Message, Page};
use crate::network::line;
use crate::smooth::{self, Glide, frame, meter};
use crate::theme::{BODY, CARD, Colors, GAP, Look, NEAR, ROOM, SIGN, SMALL, TIGHT, field};
use crate::view::{View, explained, loud, press, small, strong, text};
use crate::words;

/// How many miles each rank takes. The first is there from the beginning.
const RANKS: [u32; 8] = [0, 15, 50, 110, 220, 380, 580, 800];
/// What a practice exam brings when it is passed for the first time.
const EXAM: u32 = 60;

/// What a ticket is given for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    First,
    Clean,
    Swift,
    Storm,
    Mended,
    Days,
    Week,
    Topic,
    Half,
    Everywhere,
    Passed,
    Honours,
}

impl Seal {
    pub const ALL: [Self; 12] = [
        Self::First,
        Self::Clean,
        Self::Swift,
        Self::Storm,
        Self::Mended,
        Self::Days,
        Self::Week,
        Self::Topic,
        Self::Half,
        Self::Everywhere,
        Self::Passed,
        Self::Honours,
    ];

    /// By this name it is kept in the file.
    fn id(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Clean => "clean",
            Self::Swift => "swift",
            Self::Storm => "storm",
            Self::Mended => "mended",
            Self::Days => "days",
            Self::Week => "week",
            Self::Topic => "harbour",
            Self::Half => "half",
            Self::Everywhere => "coasts",
            Self::Passed => "port",
            Self::Honours => "flagship",
        }
    }

    /// The picture in the middle, in a field of 24 by 24: `M` and `L` with two numbers, `Q` with
    /// four, `O` a circle with its middle and radius, `Z` closes.
    fn picture(self) -> &'static str {
        match self {
            // A ticket, torn off at the side.
            Self::First => {
                "M 3 8 L 21 8 L 21 16 L 3 16 Z M 15.5 8 L 15.5 9.5 M 15.5 11.2 L 15.5 12.8 M 15.5 14.5 L 15.5 16"
            }
            // Somebody, alone.
            Self::Clean => "O 12 8 4 M 4.5 20.5 Q 5 14.5 12 14.5 Q 19 14.5 19.5 20.5",
            // A clock.
            Self::Swift => "O 12 12 9 M 12 6.5 L 12 12 L 16 14.5",
            // A mountain with a line through it.
            Self::Storm => "M 2 19 L 9.5 5 L 14 13 L 16.5 9.5 L 22 19 Z M 7 9.8 L 12 9.8",
            // A line that turns round.
            Self::Mended => {
                "M 5 21 L 5 11 Q 5 4 12 4 Q 19 4 19 11 L 19 19 M 15 15.5 L 19 20 L 23 15.5"
            }
            // Three days of a calendar.
            Self::Days => {
                "M 4 6 L 20 6 L 20 20 L 4 20 Z M 4 10.5 L 20 10.5 M 8 3.5 L 8 7 M 16 3.5 L 16 7 O 8 15.2 1 O 12 15.2 1 O 16 15.2 1"
            }
            // The sun, seven times.
            Self::Week => {
                "O 12 12 4.2 M 12 2.5 L 12 5 M 12 19 L 12 21.5 M 2.5 12 L 5 12 M 19 12 L 21.5 12 M 5.3 5.3 L 7 7 M 17 17 L 18.7 18.7 M 5.3 18.7 L 7 17 M 17 7 L 18.7 5.3"
            }
            // A line with all its stations.
            Self::Topic => {
                "O 4 12 2.2 O 12 12 2.2 O 20 12 2.2 M 6.2 12 L 9.8 12 M 14.2 12 L 17.8 12"
            }
            // Half of the way.
            Self::Half => {
                "O 4 18 2 O 20 6 2 M 6 17 Q 10 16 12 12 M 13 10 L 13.8 8.8 M 15.5 7.4 L 17 6.7 M 9 9 L 15 15"
            }
            // A ring line.
            Self::Everywhere => {
                "O 12 4.5 2.3 O 19.5 10 2.3 O 16.7 19 2.3 O 7.3 19 2.3 O 4.5 10 2.3 M 14 6 L 17.6 8.6 M 18.8 12.3 L 17.4 16.8 M 14.4 19 L 9.6 19 M 6.6 16.8 L 5.2 12.3 M 6.4 8.6 L 10 6"
            }
            // A paper that says so.
            Self::Passed => "M 5 3 L 19 3 L 19 21 L 5 21 Z M 8.3 12 L 11 14.8 L 15.8 9",
            // A star.
            Self::Honours => {
                "M 12 2.8 L 14.8 9 L 21.4 9.7 L 16.5 14.2 L 17.9 20.8 L 12 17.4 L 6.1 20.8 L 7.5 14.2 L 2.6 9.7 L 9.2 9 Z"
            }
        }
    }

    pub fn name(self, language: Language) -> &'static str {
        let [en, uk, ru] = match self {
            Self::First => ["First step", "Перший крок", "Первый шаг"],
            Self::Clean => ["On your own", "Самотужки", "Без помощи"],
            Self::Swift => ["In good time", "Вчасно", "Точно в срок"],
            Self::Storm => ["A hard one", "Міцний горішок", "Крепкий орешек"],
            Self::Mended => ["Second try", "Друга спроба", "Вторая попытка"],
            Self::Days => ["Three days", "Три дні", "Три дня"],
            Self::Week => ["A whole week", "Цілий тиждень", "Целая неделя"],
            Self::Topic => ["A whole topic", "Ціла тема", "Целая тема"],
            Self::Half => ["Halfway", "Пів шляху", "Полпути"],
            Self::Everywhere => ["Everywhere", "Усюди", "Везде"],
            Self::Passed => ["Exam passed", "Іспит складено", "Экзамен сдан"],
            Self::Honours => ["With honours", "З відзнакою", "С отличием"],
        };
        pick(language, en, uk, ru)
    }

    fn why(self, language: Language) -> &'static str {
        let [en, uk, ru] = match self {
            Self::First => [
                "Solve your first task.",
                "Розв’яжіть перше завдання.",
                "Решите первое задание.",
            ],
            Self::Clean => [
                "Solve five hands-on tasks without hints and without the solution.",
                "Розв’яжіть п’ять практичних завдань без підказок і без готового розв’язку.",
                "Решите пять практических заданий без подсказок и без готового решения.",
            ],
            Self::Swift => [
                "Solve five hands-on tasks within the time they are given.",
                "Розв’яжіть п’ять практичних завдань за відведений час.",
                "Решите пять практических заданий за отведённое время.",
            ],
            Self::Storm => [
                "Solve a hard task.",
                "Розв’яжіть складне завдання.",
                "Решите сложное задание.",
            ],
            Self::Mended => [
                "Solve three tasks that went wrong at first.",
                "Розв’яжіть три завдання, які спершу не вийшли.",
                "Решите три задания, которые сначала не получились.",
            ],
            Self::Days => [
                "Practise three days in a row.",
                "Займайтеся три дні поспіль.",
                "Занимайтесь три дня подряд.",
            ],
            Self::Week => [
                "Practise seven days in a row.",
                "Займайтеся сім днів поспіль.",
                "Занимайтесь семь дней подряд.",
            ],
            Self::Topic => [
                "Solve everything in one topic of an exam.",
                "Розв’яжіть усе в одній темі іспиту.",
                "Решите всё в одной теме экзамена.",
            ],
            Self::Half => [
                "Solve half of the tasks of one exam.",
                "Розв’яжіть половину завдань одного іспиту.",
                "Решите половину заданий одного экзамена.",
            ],
            Self::Everywhere => [
                "Solve something in every exam.",
                "Розв’яжіть хоч щось у кожному іспиті.",
                "Решите хоть что-нибудь в каждом экзамене.",
            ],
            Self::Passed => [
                "Pass a practice exam.",
                "Складіть пробний іспит.",
                "Сдайте пробный экзамен.",
            ],
            Self::Honours => [
                "Pass a practice exam with 90% or more.",
                "Складіть пробний іспит на 90% або краще.",
                "Сдайте пробный экзамен на 90% или лучше.",
            ],
        };
        pick(language, en, uk, ru)
    }
}

fn pick<'a>(language: Language, en: &'a str, uk: &'a str, ru: &'a str) -> &'a str {
    match language {
        Language::English => en,
        Language::Ukrainian => uk,
        Language::Russian => ru,
    }
}

/// The rank for so many miles, from 0.
pub fn rank(miles: u32) -> usize {
    RANKS.iter().rposition(|m| *m <= miles).unwrap_or(0)
}

pub fn rank_name(language: Language, rank: usize) -> &'static str {
    let [en, uk, ru]: [[&str; 8]; 3] = [
        [
            "Passenger",
            "Trainee",
            "Conductor",
            "Signaller",
            "Driver",
            "Dispatcher",
            "Station master",
            "Head of the line",
        ],
        [
            "Пасажир",
            "Стажер",
            "Провідник",
            "Стрілочник",
            "Машиніст",
            "Диспетчер",
            "Начальник станції",
            "Начальник лінії",
        ],
        [
            "Пассажир",
            "Стажёр",
            "Проводник",
            "Стрелочник",
            "Машинист",
            "Диспетчер",
            "Начальник станции",
            "Начальник линии",
        ],
    ];
    let of = |all: [&'static str; 8]| all[rank.min(7)];
    pick(language, of(en), of(uk), of(ru))
}

/// What the last solved task or passed exam has brought.
#[derive(Debug, Clone, Default)]
pub struct Gain {
    pub miles: u32,
    pub rank: bool,
    pub seals: Vec<Seal>,
}

/// How a task was solved.
#[derive(Debug, Clone, Copy, Default)]
pub struct How {
    pub clean: bool,
    pub swift: bool,
}

impl App {
    /// A minute of work is a kilometre.
    fn miles_of(task: &Exercise) -> u32 {
        task.minutes.max(1)
    }

    /// Each subject is a way of its own.
    pub fn miles(&self) -> u32 {
        let ours = |exam: &str| self.exams().any(|e| e.id == exam);
        let here = |t: &&Exercise| {
            let mut exams = t.topics.iter().filter_map(|topic| topic.split('/').next());
            exams.any(ours)
        };
        let solved = |t: &&Exercise| self.progress.solved(&t.id) && here(t);
        let tasks = self.library.tasks.iter().filter(solved).map(Self::miles_of);
        let passed = self
            .progress
            .exams
            .iter()
            .filter(|e| e.passed && ours(&e.exam));
        let exams: BTreeSet<&str> = passed.map(|e| e.exam.as_str()).collect();
        tasks.sum::<u32>() + EXAM * exams.len() as u32
    }

    /// Takes down tasks that were checked, and what that brings.
    pub fn take_down(&mut self, done: &[(String, u32, How)], now: u64) {
        let before = self.miles();
        for (id, percent, how) in done {
            self.progress.checked(id, *percent, now);
            if *percent >= 100 {
                self.progress.solved_so(id, how.clean, how.swift);
            }
        }
        self.progress.seen_on(now);
        self.gained(before, now);
    }

    /// Stamps what has been earned, and keeps what is new since there were so many miles.
    pub fn gained(&mut self, before: u32, now: u64) {
        let miles = self.miles();
        let seals = self.stamp(now);
        self.cheer |= rank(miles) > rank(before);
        self.gain = Gain {
            miles: miles.saturating_sub(before),
            rank: rank(miles) > rank(before),
            seals,
        };
    }

    /// Stamps what has been earned and has no ticket yet. A ticket stays, whatever comes later.
    pub fn stamp(&mut self, now: u64) -> Vec<Seal> {
        let mut new = Vec::new();
        for seal in Seal::ALL {
            let (have, need) = self.toward(seal);
            if have >= need && !self.progress.seals.contains_key(seal.id()) {
                self.progress.seals.insert(seal.id().into(), now);
                new.push(seal);
            }
        }
        new
    }

    /// How much of what a ticket takes is done, and how much it takes.
    fn toward(&self, seal: Seal) -> (usize, usize) {
        let p = &self.progress;
        let solved = |t: &&Exercise| p.solved(&t.id);
        let records = || p.tasks.values().filter(|t| t.best >= 100);
        match seal {
            Seal::First => (records().count().min(1), 1),
            Seal::Clean => (records().filter(|t| t.clean).count(), 5),
            Seal::Swift => (records().filter(|t| t.swift).count(), 5),
            Seal::Storm => {
                let hard = |t: &&Exercise| t.level == Level::Hard;
                let all = self.library.tasks.iter().filter(hard);
                (all.filter(solved).count().min(1), 1)
            }
            Seal::Mended => (records().filter(|t| t.mended).count(), 3),
            Seal::Days => (p.longest_row(), 3),
            Seal::Week => (p.longest_row(), 7),
            Seal::Topic => {
                let exams = self.curriculum.exams.iter();
                let full = exams.flat_map(|e| e.domains.iter().map(move |d| (e, d)));
                let full = full.filter(|(e, d)| {
                    let tasks = self.tasks_of(e, d);
                    !tasks.is_empty() && tasks.iter().all(solved)
                });
                (full.count().min(1), 1)
            }
            Seal::Half => {
                let standing = self.curriculum.exams.iter().map(|e| self.standing(&e.id));
                let far = standing.filter(|(all, _)| *all > 0);
                let far = far.map(|(all, solved)| (solved, all.div_ceil(2)));
                far.max_by_key(|(have, need)| have * 1000 / need)
                    .unwrap_or((0, 1))
            }
            Seal::Everywhere => {
                let exams = self.curriculum.exams.iter();
                let begun = exams.filter(|e| self.standing(&e.id).1 > 0).count();
                (begun, self.curriculum.exams.len().max(1))
            }
            Seal::Passed => (usize::from(p.exams.iter().any(|e| e.passed)), 1),
            Seal::Honours => {
                let best = p.exams.iter().any(|e| e.passed && e.percent >= 90);
                (usize::from(best), 1)
            }
        }
    }

    /// The rank and the way to the next one.
    fn rank_line(&self) -> (usize, f32, Option<u32>) {
        let miles = self.miles();
        let here = rank(miles);
        match RANKS.get(here + 1) {
            Some(next) => {
                let share = (miles - RANKS[here]) as f32 / (next - RANKS[here]) as f32;
                (here, share, Some(next - miles))
            }
            None => (here, 1.0, None),
        }
    }

    /// `34 miles to Captain`.
    fn way_on(&self) -> String {
        let (here, _, left) = self.rank_line();
        let Some(left) = left else {
            return self.words().at_the_top.into();
        };
        let next = rank_name(self.language, here + 1);
        let miles = words::miles(self.language);
        match self.language {
            Language::English => format!("{left} {miles} to the next rank: {next}"),
            Language::Ukrainian => format!("{left} {miles} до звання «{next}»"),
            Language::Russian => format!("{left} {miles} до звания «{next}»"),
        }
    }

    /// The rank in the sign over the pages: a press shows the journal.
    pub fn rank_chip(&self, named: bool) -> View<'_> {
        let c = SIGN;
        let (here, share, _) = self.rank_line();
        let badge = drawn(Badge {
            rank: here,
            share,
            c,
        });
        let miles = self.miles();
        let count = format!("{miles} {}", words::miles(self.language));
        let name = rank_name(self.language, here);
        let about = format!("{name}. {}", self.way_on());
        let words = named.then(|| strong(count, SMALL).color(c.soft).wrapping(Wrapping::None));
        let line = row![badge.width(28).height(28)]
            .push(words)
            .spacing(NEAR)
            .align_y(Center);
        let button = smooth::press(c, Look::Quiet, line)
            .padding([4, 6])
            .on_press(Message::Go(Page::Progress));
        explained(self.colors(), button, about, tooltip::Position::Bottom)
    }

    /// The rank and all tickets, given or not.
    pub fn logbook(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (here, share, _) = self.rank_line();
        let miles = (self.miles() as f32 * self.counted()).round();
        let badge = drawn(Badge {
            rank: here,
            share,
            c,
        });
        let count = format!("{miles} {}", words::miles(self.language));
        let row_of_days = self.progress.row_of_days(self.now);
        let names = column![
            row![
                loud(rank_name(self.language, here), crate::theme::TITLE).width(Fill),
                strong(count, BODY)
            ]
            .align_y(Center),
            meter(share, c.line, c.track(here), 4.0),
            row![
                small(self.way_on(), c.soft).width(Fill),
                small(format!("{}: {row_of_days}", w.days_in_row), c.soft)
            ],
        ]
        .spacing(NEAR)
        .width(Fill);
        let head = row![badge.width(72).height(72), names]
            .spacing(ROOM + NEAR)
            .align_y(Center);
        let mut seals = column![].spacing(ROOM);
        for part in Seal::ALL.chunks(6) {
            let mut line = row![].spacing(NEAR);
            for seal in part {
                line = line.push(self.seal(*seal));
            }
            seals = seals.push(line);
        }
        column![head, seals].spacing(ROOM + NEAR).into()
    }

    fn seal(&self, seal: Seal) -> View<'_> {
        let c = self.colors();
        let given = self.progress.seals.contains_key(seal.id());
        let (have, need) = self.toward(seal);
        let ink = if given { c.text } else { c.faint };
        let mut words = column![
            strong(seal.name(self.language), SMALL)
                .color(ink)
                .align_x(Center)
        ]
        .align_x(Center);
        if !given && need > 1 {
            words = words.push(small(format!("{} / {need}", have.min(need)), c.faint));
        }
        let ticket = drawn(Ticket {
            seal,
            given,
            c,
            fresh: false,
        });
        let whole = column![ticket.width(84).height(56), words]
            .spacing(TIGHT)
            .align_x(Center)
            .width(Fill);
        let whole = container(whole).width(Length::FillPortion(1));
        explained(c, whole, seal.why(self.language), tooltip::Position::Top)
    }

    /// What the last success has brought. Nothing new: nothing is said.
    pub fn gain_card(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let gain = &self.gain;
        if gain.miles == 0 && gain.seals.is_empty() {
            return None;
        }
        let (here, share, _) = self.rank_line();
        let name = rank_name(self.language, here);
        let title = if gain.rank {
            format!("{}: {name}", w.new_rank)
        } else if gain.miles > 0 {
            let count = words::miles(self.language);
            format!("+{} {count}", gain.miles)
        } else {
            w.new_seal.into()
        };
        let badge = drawn(Badge {
            rank: here,
            share,
            c,
        });
        let words = column![
            strong(title, crate::theme::LARGE),
            meter(share, c.line, c.track(here), 4.0),
            small(self.way_on(), c.soft)
        ]
        .spacing(NEAR)
        .width(Fill);
        let head = row![badge.width(48).height(48), words]
            .spacing(ROOM)
            .align_y(Center);
        let mut all = column![head].spacing(GAP);
        for seal in &gain.seals {
            let ticket = drawn(Ticket {
                seal: *seal,
                given: true,
                c,
                fresh: true,
            });
            let words = column![
                small(w.new_seal, c.soft),
                strong(seal.name(self.language), BODY),
                text(seal.why(self.language)).size(SMALL).color(c.soft),
            ]
            .width(Fill);
            all = all.push(
                row![ticket.width(84).height(56), words]
                    .spacing(ROOM)
                    .align_y(Center),
            );
        }
        let card = container(all)
            .padding(ROOM)
            .width(Fill)
            .style(field(c.side, CARD));
        Some(smooth::rise(c.ground, 3, card).at_once().into())
    }

    /// A new rank is worth a moment of its own.
    pub fn cheer_card(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (here, share, _) = self.rank_line();
        let badge = drawn(Badge {
            rank: here,
            share,
            c,
        });
        let name = rank_name(self.language, here);
        let words = column![
            small(w.new_rank, c.soft),
            badge.width(132).height(132),
            loud(name, crate::theme::HUGE),
            container(meter(share, c.line, c.track(here), 4.0)).width(260),
            small(self.way_on(), c.soft),
            press(c, Look::Primary, w.cheer, Some(Message::Cheered)),
        ]
        .spacing(ROOM)
        .align_x(Center);
        let card = container(words).padding([12, 48]);
        self.dialog(card, Message::Cheered)
    }

    /// How the open task was solved.
    pub fn how(work: &crate::app::Work) -> How {
        let hands_on = work.task.kind() == Kind::Task;
        let limit = u64::from(work.task.minutes) * 60;
        How {
            clean: hands_on && work.hints == 0 && !work.solution_shown,
            swift: hands_on && work.took.is_some_and(|took| took <= limit),
        }
    }
}

/// The sign of a rank: the number of a line in its colour, and a ring that fills up on the way to
/// the next one.
struct Badge {
    rank: usize,
    share: f32,
    c: Colors,
}

impl<Message> canvas::Program<Message> for Badge {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let size = bounds.width.min(bounds.height);
        let middle = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let tone = self.c.track(self.rank);
        let thick = size * 0.075;
        let ring = (size - thick) / 2.0;
        frame.stroke(&Path::circle(middle, ring), line(self.c.line, thick));
        if self.share > 0.0 {
            let up = -std::f32::consts::FRAC_PI_2;
            let way = Path::new(|p| {
                p.arc(canvas::path::Arc {
                    center: middle,
                    radius: ring,
                    start_angle: iced::Radians(up),
                    end_angle: iced::Radians(up + std::f32::consts::TAU * self.share.min(1.0)),
                });
            });
            frame.stroke(&way, line(tone, thick));
        }
        frame.fill(&Path::circle(middle, size * 0.36), tone);
        frame.fill_text(canvas::Text {
            content: (self.rank + 1).to_string(),
            position: middle,
            color: self.c.on_line,
            size: (size * 0.42).into(),
            font: crate::theme::LOUD,
            align_x: iced::advanced::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..canvas::Text::default()
        });
        vec![frame.into_geometry()]
    }
}

/// A ticket for something done well: punched at both sides, with a picture.
struct Ticket {
    seal: Seal,
    given: bool,
    c: Colors,
    /// It is handed over now.
    fresh: bool,
}

#[derive(Default)]
struct TicketState {
    since: Option<Instant>,
    down: Glide<f32>,
}

/// How long it waits, and how long it takes to come.
const HAND: Duration = Duration::from_millis(350);
const DOWN: Duration = Duration::from_millis(260);

impl<Message> canvas::Program<Message> for Ticket {
    type State = TicketState;

    fn update(
        &self,
        state: &mut TicketState,
        event: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let at = frame(event).filter(|_| self.fresh)?;
        let since = *state.since.get_or_insert(at);
        let waits = at.saturating_duration_since(since) < HAND && !smooth::still();
        let aim = if waits { 0.0 } else { 1.0 };
        let moves = state.down.step(aim, at, DOWN);
        (waits || moves).then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        state: &TicketState,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let down = state.down.get(1.0);
        if down <= 0.0 {
            return Vec::new();
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let nth = Seal::ALL.iter().position(|s| *s == self.seal).unwrap_or(0);
        let (w, h) = (bounds.width - 2.0, bounds.height - 2.0);
        // It slides out of the machine from below.
        frame.translate(Vector::new(
            bounds.width / 2.0,
            bounds.height / 2.0 + h * 0.5 * (1.0 - down),
        ));
        let ticket = ticket(w, h);
        let ink = if self.given {
            frame.fill(&ticket, self.c.track(nth).scale_alpha(down));
            self.c.on_line.scale_alpha(down)
        } else {
            frame.stroke(&ticket, line(self.c.mark.scale_alpha(0.7), 1.2));
            self.c.mark
        };
        let scale = h * 0.56 / 24.0;
        let stroke = line(ink, if self.given { 2.0 } else { 1.4 });
        frame.stroke(&path(self.seal.picture(), scale), stroke);
        vec![frame.into_geometry()]
    }
}

/// The outline of a ticket around the origin, with a half circle taken out at both sides.
fn ticket(w: f32, h: f32) -> Path {
    use std::f32::consts::{FRAC_PI_2, PI};
    let (x, y, hole) = (w / 2.0, h / 2.0, h * 0.13);
    Path::new(|p| {
        p.move_to(Point::new(-x, -y));
        p.line_to(Point::new(x, -y));
        p.line_to(Point::new(x, -hole));
        for i in 1..=10 {
            let turn = -FRAC_PI_2 - PI * i as f32 / 10.0;
            p.line_to(Point::new(x + turn.cos() * hole, turn.sin() * hole));
        }
        p.line_to(Point::new(x, y));
        p.line_to(Point::new(-x, y));
        p.line_to(Point::new(-x, hole));
        for i in 1..=10 {
            let turn = FRAC_PI_2 - PI * i as f32 / 10.0;
            p.line_to(Point::new(-x + turn.cos() * hole, turn.sin() * hole));
        }
        p.close();
    })
}

/// Reads a picture. Its middle comes to where the origin is.
fn path(picture: &str, scale: f32) -> Path {
    Path::new(|p| {
        let mut parts = picture.split_whitespace();
        while let Some(order) = parts.next() {
            let mut number = || parts.next().and_then(|n| n.parse::<f32>().ok());
            let mut at = || {
                let (x, y) = (number()?, number()?);
                Some(Point::new((x - 12.0) * scale, (y - 12.0) * scale))
            };
            match order {
                "M" => at().into_iter().for_each(|to| p.move_to(to)),
                "L" => at().into_iter().for_each(|to| p.line_to(to)),
                "Q" => {
                    if let (Some(by), Some(to)) = (at(), at()) {
                        p.quadratic_curve_to(by, to);
                    }
                }
                "O" => {
                    if let (Some(middle), Some(size)) = (at(), number()) {
                        p.circle(middle, size * scale);
                    }
                }
                _ => p.close(),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use kubatlas_content::Library;

    fn app() -> App {
        App::with(Library::built_in().expect("tasks"))
    }

    fn done(id: &str, percent: u32) -> Vec<(String, u32, How)> {
        let how = How {
            clean: true,
            swift: true,
        };
        vec![(id.into(), percent, how)]
    }

    #[test]
    fn a_new_rank_is_shown_until_it_was_seen() {
        let mut app = app();
        let all: Vec<_> = app.library.tasks.iter().map(|t| t.id.clone()).collect();
        for id in all.iter().filter(|id| id.starts_with("cka-")).take(4) {
            app.take_down(&done(id, 100), 1);
        }
        assert!(app.cheer && rank(app.miles()) > 0);
        assert!(crate::pictures::found(&app, "New rank"));
        drop(app.update(Message::Cheered));
        assert!(!app.cheer);
    }

    /// What is done for one subject brings nobody a rank in another.
    #[test]
    fn every_subject_has_miles_of_its_own() {
        let mut app = app();
        app.take_down(&done("cka-quiet-storefront", 100), 1);
        assert!(app.miles() > 0);
        crate::pictures::with_a_language(&mut app);
        app.exam = "rust-basics".into();
        assert_eq!(app.miles(), 0);
    }

    #[test]
    fn a_solved_task_brings_miles_once() {
        let mut app = app();
        app.take_down(&done("cka-quiet-storefront", 50), 1);
        assert_eq!((app.miles(), app.gain.miles), (0, 0));
        assert!(app.gain.seals.is_empty());
        app.take_down(&done("cka-quiet-storefront", 100), 2);
        assert!(app.gain.miles > 0 && app.gain.miles == app.miles());
        assert_eq!(app.gain.seals, [Seal::First]);
        app.take_down(&done("cka-quiet-storefront", 100), 3);
        assert_eq!(app.gain.miles, 0);
        assert!(app.gain.seals.is_empty(), "a ticket is given once");
    }

    /// Who has solved everything is at the top, and nearly every ticket can be had by then.
    #[test]
    fn the_highest_rank_can_be_reached() {
        let mut app = app();
        let ids: Vec<String> = app.library.tasks.iter().map(|t| t.id.clone()).collect();
        let mut ranks = BTreeSet::new();
        for (nth, id) in ids.iter().enumerate() {
            let day = (nth as u64 / 20) * 24 * 60 * 60;
            app.take_down(&done(id, 40), day);
            app.take_down(&done(id, 100), day);
            ranks.insert(rank(app.miles()));
        }
        assert_eq!(ranks.len(), RANKS.len(), "{} miles", app.miles());
        let open = Seal::ALL.map(Seal::id);
        let open = open
            .iter()
            .filter(|id| !app.progress.seals.contains_key(**id));
        assert_eq!(open.collect::<Vec<_>>(), [&"port", &"flagship"]);
    }

    #[test]
    fn every_picture_can_be_read() {
        for seal in Seal::ALL {
            let mut wanted = 0;
            for part in seal.picture().split_whitespace() {
                if let Ok(n) = part.parse::<f32>() {
                    assert!((0.0..=25.0).contains(&n), "{seal:?} {n}");
                    wanted -= 1;
                } else {
                    assert_eq!(wanted, 0, "{seal:?} before {part}");
                    wanted = match part {
                        "M" | "L" => 2,
                        "O" => 3,
                        "Q" => 4,
                        "Z" => 0,
                        _ => panic!("{seal:?}: {part}"),
                    };
                }
            }
            assert_eq!(wanted, 0, "{seal:?}");
        }
    }
}
