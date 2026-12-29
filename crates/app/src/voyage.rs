//! The voyage: a solved task brings miles, miles bring a rank, and what was done well gets the
//! stamp of a port in the logbook.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Frame, Geometry, LineDash, Path, Stroke};
use iced::widget::{canvas as drawn, column, container, row, tooltip};
use iced::{Center, Event, Fill, Length, Point, Rectangle, Renderer, Theme, Vector, mouse};
use kubatlas_content::{Kind, Land, Language, Level, Task as Exercise};

use crate::app::{App, Message, Page};
use crate::chart::line;
use crate::smooth::{self, Glide, frame, meter};
use crate::theme::{BODY, CARD, Colors, GAP, Look, NEAR, ROOM, SMALL, TIGHT, field, mix};
use crate::view::{View, explained, loud, press, small, strong, text};
use crate::words;

/// How many miles each rank takes. The first is there from the beginning.
const RANKS: [u32; 8] = [0, 15, 50, 110, 220, 380, 580, 800];
/// What a practice exam brings when it is passed for the first time.
const EXAM: u32 = 60;

/// What a stamp is given for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    First,
    Clean,
    Swift,
    Storm,
    Mended,
    Days,
    Week,
    Harbour,
    Half,
    Coasts,
    Port,
    Flagship,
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
        Self::Harbour,
        Self::Half,
        Self::Coasts,
        Self::Port,
        Self::Flagship,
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
            Self::Harbour => "harbour",
            Self::Half => "half",
            Self::Coasts => "coasts",
            Self::Port => "port",
            Self::Flagship => "flagship",
        }
    }

    /// The picture in the middle, in a field of 24 by 24: `M` and `L` with two numbers, `Q` with
    /// four, `O` a circle with its middle and radius, `Z` closes.
    fn picture(self) -> &'static str {
        match self {
            // An anchor.
            Self::First => {
                "O 12 5 2 M 12 7 L 12 21 M 8 10 L 16 10 M 4 14 Q 5 21 12 21 Q 19 21 20 14 M 2.5 16 L 4 14 L 6 15.5 M 21.5 16 L 20 14 L 18 15.5"
            }
            // The needle of a compass.
            Self::Clean => "O 12 12 9 M 15.5 8.5 L 13.5 13.5 L 8.5 15.5 L 10.5 10.5 Z",
            // A boat under sail.
            Self::Swift => {
                "M 11 3 L 11 16 M 11 4 Q 18 8 18.5 16 L 11 16 M 9 7 L 4.5 16 L 9 16 Z M 3 18.5 L 21 18.5 Q 19 22 16 22 L 7.5 22 Q 4.5 22 3 18.5"
            }
            // Waves.
            Self::Storm => {
                "M 2 8 Q 5 3 8 8 Q 11 13 14 8 Q 17 3 20 8 Q 21 9.5 22 9.5 M 2 14 Q 5 9 8 14 Q 11 19 14 14 Q 17 9 20 14 Q 21 15.5 22 15.5 M 2 20 Q 5 15 8 20 Q 11 25 14 20 Q 17 15 20 20 Q 21 21.5 22 21.5"
            }
            // A course that turns round.
            Self::Mended => {
                "M 5 21 L 5 11 Q 5 4 12 4 Q 19 4 19 11 L 19 19 M 15 15.5 L 19 20 L 23 15.5"
            }
            // A ship's bell.
            Self::Days => {
                "M 12 2.5 L 12 5 M 5 18 Q 7 16 7 11 Q 7 5 12 5 Q 17 5 17 11 Q 17 16 19 18 Z M 10 18 Q 10 21 12 21 Q 14 21 14 18"
            }
            // The sun over the sea.
            Self::Week => {
                "M 6 15 Q 6 9 12 9 Q 18 9 18 15 M 12 3 L 12 6 M 4.5 6.5 L 6.5 8.5 M 19.5 6.5 L 17.5 8.5 M 1.5 15 L 22.5 15 M 5 19 L 19 19"
            }
            // A lighthouse.
            Self::Harbour => {
                "M 9 9 L 7.5 21 L 16.5 21 L 15 9 Z M 8 9 L 16 9 M 9.5 9 L 9.5 5 L 14.5 5 L 14.5 9 M 9 5 L 12 2.5 L 15 5 Z M 8.3 15 L 15.7 15 M 2 5 L 6.5 6.5 M 22 5 L 17.5 6.5"
            }
            // A course with half of it sailed.
            Self::Half => {
                "O 4 18 2 O 20 6 2 M 6 17 Q 10 16 12 12 M 13 10 L 13.8 8.8 M 15.5 7.4 L 17 6.7 M 9 9 L 15 15"
            }
            // Five islands.
            Self::Coasts => {
                "O 12 4.5 2.3 O 19.5 10 2.3 O 16.7 19 2.3 O 7.3 19 2.3 O 4.5 10 2.3 M 14 6 L 17.6 8.6 M 18.8 12.3 L 17.4 16.8 M 14.4 19 L 9.6 19 M 6.6 16.8 L 5.2 12.3 M 6.4 8.6 L 10 6"
            }
            // A ship at the quay.
            Self::Port => {
                "M 3 14 L 21 14 L 18 20 L 6 20 Z M 7 14 L 7 9 L 15 9 L 15 14 M 10 9 L 10 4 L 13.5 4 L 13.5 9 M 2 23 L 22 23"
            }
            // A flag on its mast.
            Self::Flagship => {
                "M 6 2.5 L 6 22 M 6 4 Q 10 1.5 13 4 Q 16 6.5 20 4 L 20 13 Q 16 15.5 13 13 Q 10 10.5 6 13 M 3.5 22 L 8.5 22"
            }
        }
    }

    pub fn name(self, language: Language, land: Land) -> &'static str {
        if land != Land::Sea {
            return self.plain_name(language);
        }
        let [en, uk, ru] = match self {
            Self::First => ["Casting off", "Відчалили", "Отчалили"],
            Self::Clean => ["No pilot", "Без лоцмана", "Без лоцмана"],
            Self::Swift => ["Fair wind", "Попутний вітер", "Попутный ветер"],
            Self::Storm => ["Rough sea", "Шторм", "Шторм"],
            Self::Mended => ["Back on course", "Знову на курсі", "Снова на курсе"],
            Self::Days => ["Three watches", "Три вахти", "Три вахты"],
            Self::Week => ["A week at sea", "Тиждень у морі", "Неделя в море"],
            Self::Harbour => ["First harbour", "Перша гавань", "Первая гавань"],
            Self::Half => ["Halfway", "Пів шляху", "Полпути"],
            Self::Coasts => ["All coasts", "Усі береги", "Все берега"],
            Self::Port => ["In port", "У порту", "В порту"],
            Self::Flagship => ["Flagship", "Флагман", "Флагман"],
        };
        pick(language, en, uk, ru)
    }

    /// What it is called where there is no sea.
    fn plain_name(self, language: Language) -> &'static str {
        let [en, uk, ru] = match self {
            Self::First => ["First step", "Перший крок", "Первый шаг"],
            Self::Clean => ["On your own", "Самотужки", "Без помощи"],
            Self::Swift => ["In good time", "Вчасно", "Точно в срок"],
            Self::Storm => ["A hard one", "Міцний горішок", "Крепкий орешек"],
            Self::Mended => ["Second try", "Друга спроба", "Вторая попытка"],
            Self::Days => ["Three days", "Три дні", "Три дня"],
            Self::Week => ["A whole week", "Цілий тиждень", "Целая неделя"],
            Self::Harbour => ["A whole topic", "Ціла тема", "Целая тема"],
            Self::Half => ["Halfway", "Пів шляху", "Полпути"],
            Self::Coasts => ["Everywhere", "Усюди", "Везде"],
            Self::Port => ["Exam passed", "Іспит складено", "Экзамен сдан"],
            Self::Flagship => ["With honours", "З відзнакою", "С отличием"],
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
            Self::Harbour => [
                "Solve everything in one topic of an exam.",
                "Розв’яжіть усе в одній темі іспиту.",
                "Решите всё в одной теме экзамена.",
            ],
            Self::Half => [
                "Solve half of the tasks of one exam.",
                "Розв’яжіть половину завдань одного іспиту.",
                "Решите половину заданий одного экзамена.",
            ],
            Self::Coasts => [
                "Solve something in every exam.",
                "Розв’яжіть хоч щось у кожному іспиті.",
                "Решите хоть что-нибудь в каждом экзамене.",
            ],
            Self::Port => [
                "Pass a practice exam.",
                "Складіть пробний іспит.",
                "Сдайте пробный экзамен.",
            ],
            Self::Flagship => [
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

pub fn rank_name(land: Land, language: Language, rank: usize) -> &'static str {
    let [en, uk, ru]: [[&str; 8]; 3] = match land {
        Land::Sea => [
            [
                "Deckhand",
                "Sailor",
                "Helmsman",
                "Boatswain",
                "Navigator",
                "First mate",
                "Captain",
                "Admiral",
            ],
            [
                "Юнга",
                "Матрос",
                "Стерновий",
                "Боцман",
                "Штурман",
                "Старпом",
                "Капітан",
                "Адмірал",
            ],
            [
                "Юнга",
                "Матрос",
                "Рулевой",
                "Боцман",
                "Штурман",
                "Старпом",
                "Капитан",
                "Адмирал",
            ],
        ],
        Land::Port => [
            [
                "Dockhand",
                "Loader",
                "Crane hand",
                "Tally clerk",
                "Foreman",
                "Dispatcher",
                "Pilot",
                "Harbour master",
            ],
            [
                "Вантажник",
                "Стропальник",
                "Кранівник",
                "Обліковець",
                "Бригадир",
                "Диспетчер",
                "Лоцман",
                "Начальник порту",
            ],
            [
                "Грузчик",
                "Стропальщик",
                "Крановщик",
                "Учётчик",
                "Бригадир",
                "Диспетчер",
                "Лоцман",
                "Начальник порта",
            ],
        ],
        Land::Trail => [
            [
                "Newcomer",
                "Walker",
                "Hiker",
                "Climber",
                "Pathfinder",
                "Rope leader",
                "Guide",
                "Summiteer",
            ],
            [
                "Новачок",
                "Мандрівник",
                "Турист",
                "Скелелаз",
                "Слідопит",
                "Ведучий зв’язки",
                "Провідник",
                "Підкорювач вершин",
            ],
            [
                "Новичок",
                "Путник",
                "Турист",
                "Скалолаз",
                "Следопыт",
                "Ведущий связки",
                "Проводник",
                "Покоритель вершин",
            ],
        ],
    };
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
    /// A minute of work is a mile.
    fn miles_of(task: &Exercise) -> u32 {
        task.minutes.max(1)
    }

    /// What the charts of this subject show.
    pub fn land(&self) -> Land {
        self.subject().map_or(Land::Sea, |s| s.chart)
    }

    /// Each subject is a voyage of its own.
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

    /// Stamps what has been earned and has no stamp yet. A stamp stays, whatever comes later.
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

    /// How much of what a stamp takes is done, and how much it takes.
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
            Seal::Harbour => {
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
            Seal::Coasts => {
                let exams = self.curriculum.exams.iter();
                let begun = exams.filter(|e| self.standing(&e.id).1 > 0).count();
                (begun, self.curriculum.exams.len().max(1))
            }
            Seal::Port => (usize::from(p.exams.iter().any(|e| e.passed)), 1),
            Seal::Flagship => {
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
        let next = rank_name(self.land(), self.language, here + 1);
        let miles = words::miles(self.language, left as usize);
        match self.language {
            Language::English => format!("{left} {miles} to the next rank: {next}"),
            Language::Ukrainian => format!("{left} {miles} до звання «{next}»"),
            Language::Russian => format!("{left} {miles} до звания «{next}»"),
        }
    }

    /// The rank at the foot of the pages: a press shows the logbook.
    pub fn rank_chip(&self, slim: bool) -> View<'_> {
        let c = self.colors();
        let (here, share, _) = self.rank_line();
        let sleeve = drawn(Sleeve {
            rank: here,
            c,
            text: false,
        });
        let name = rank_name(self.land(), self.language, here);
        let go = Message::Go(Page::Progress);
        let button: View<'_> = if slim {
            let sleeve = sleeve.width(26).height(26);
            smooth::press(c, Look::Quiet, container(sleeve).center_x(Fill))
                .padding([8, 0])
                .width(Fill)
                .on_press(go)
                .into()
        } else {
            let miles = self.miles();
            let count = format!("{miles} {}", words::miles(self.language, miles as usize));
            let names =
                column![strong(name, crate::theme::LABEL), small(count, c.soft)].width(Fill);
            let head = row![sleeve.width(26).height(30), names]
                .spacing(10)
                .align_y(Center);
            let bar = meter(share, c.line, c.signs[1].bar, 3.0);
            smooth::press(c, Look::Quiet, column![head, bar].spacing(NEAR))
                .padding([8, 9])
                .width(Fill)
                .on_press(go)
                .into()
        };
        explained(c, button, self.way_on(), tooltip::Position::Right)
    }

    /// The rank and all stamps, given or not.
    pub fn logbook(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (here, share, _) = self.rank_line();
        let miles = (self.miles() as f32 * self.counted()).round();
        let sleeve = drawn(Sleeve {
            rank: here,
            c,
            text: true,
        });
        let count = format!("{miles} {}", words::miles(self.language, miles as usize));
        let row_of_days = self.progress.row_of_days(self.now);
        let names = column![
            row![
                loud(
                    rank_name(self.land(), self.language, here),
                    crate::theme::TITLE
                )
                .width(Fill),
                strong(count, BODY)
            ]
            .align_y(Center),
            meter(share, c.line, c.signs[1].bar, 4.0),
            row![
                small(self.way_on(), c.soft).width(Fill),
                small(format!("{}: {row_of_days}", w.days_in_row), c.soft)
            ],
        ]
        .spacing(NEAR)
        .width(Fill);
        let head = row![sleeve.width(60).height(72), names]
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
            strong(seal.name(self.language, self.land()), SMALL)
                .color(ink)
                .align_x(Center)
        ]
        .align_x(Center);
        if !given && need > 1 {
            words = words.push(small(format!("{} / {need}", have.min(need)), c.faint));
        }
        let stamp = drawn(Stamp {
            seal,
            given,
            c,
            fresh: false,
        });
        let whole = column![stamp.width(74).height(74), words]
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
        let name = rank_name(self.land(), self.language, here);
        let title = if gain.rank {
            format!("{}: {name}", w.new_rank)
        } else if gain.miles > 0 {
            let count = words::miles(self.language, gain.miles as usize);
            format!("+{} {count}", gain.miles)
        } else {
            w.new_seal.into()
        };
        let sleeve = drawn(Sleeve {
            rank: here,
            c,
            text: true,
        });
        let words = column![
            strong(title, crate::theme::LARGE),
            meter(share, c.line, c.signs[1].bar, 4.0),
            small(self.way_on(), c.soft)
        ]
        .spacing(NEAR)
        .width(Fill);
        let head = row![sleeve.width(40).height(48), words]
            .spacing(ROOM)
            .align_y(Center);
        let mut all = column![head].spacing(GAP);
        for seal in &gain.seals {
            let stamp = drawn(Stamp {
                seal: *seal,
                given: true,
                c,
                fresh: true,
            });
            let words = column![
                small(w.new_seal, c.soft),
                strong(seal.name(self.language, self.land()), BODY),
                text(seal.why(self.language)).size(SMALL).color(c.soft),
            ]
            .width(Fill);
            all = all.push(
                row![stamp.width(74).height(74), words]
                    .spacing(ROOM)
                    .align_y(Center),
            );
        }
        let card = container(all)
            .padding(ROOM)
            .width(Fill)
            .style(field(c.signs[1].wash, CARD));
        Some(smooth::rise(c.ground, 3, card).at_once().into())
    }

    /// A new rank is worth a moment of its own.
    pub fn cheer_card(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let (here, share, _) = self.rank_line();
        let sleeve = drawn(Sleeve {
            rank: here,
            c,
            text: true,
        });
        let name = rank_name(self.land(), self.language, here);
        let words = column![
            small(w.new_rank, c.soft),
            sleeve.width(110).height(132),
            loud(name, crate::theme::HUGE),
            container(meter(share, c.line, c.signs[1].bar, 4.0)).width(260),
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

/// The stripes on the sleeve of a uniform: the higher the rank, the more of them.
struct Sleeve {
    rank: usize,
    c: Colors,
    /// Large, with a star for the highest.
    text: bool,
}

impl<Message> canvas::Program<Message> for Sleeve {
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
        let (w, h) = (bounds.width, bounds.height);
        let cloth = self.c.hue.fill;
        let gold = mix(self.c.signs[1].bar, self.c.on_accent, 0.35);
        let back = Path::rounded_rectangle(Point::ORIGIN, bounds.size(), (w * 0.14).into());
        frame.fill(&back, cloth);
        let thin = h * 0.045;
        // From the fourth rank on the lowest stripe is a wide one and counts for three.
        let wide = self.rank >= 4;
        let stripes = if wide { self.rank - 3 } else { self.rank };
        let mut y = h * 0.86;
        for i in 0..stripes {
            let high = if wide && i == 0 { thin * 3.0 } else { thin };
            y -= high;
            frame.fill_rectangle(Point::new(0.0, y), iced::Size::new(w, high), gold);
            y -= thin * 1.5;
        }
        // Above them the loop, or for who has just come aboard only a button.
        let middle = Point::new(w / 2.0, (y - h * 0.13).max(h * 0.2));
        if self.rank == 0 {
            frame.fill(&Path::circle(Point::new(w / 2.0, h / 2.0), w * 0.11), gold);
        } else if self.rank == 7 && self.text {
            frame.fill(&star(middle, w * 0.17), gold);
        } else {
            frame.stroke(&Path::circle(middle, w * 0.13), line(gold, thin));
        }
        vec![frame.into_geometry()]
    }
}

fn star(middle: Point, size: f32) -> Path {
    Path::new(|p| {
        for i in 0..10 {
            let far = if i % 2 == 0 { size } else { size * 0.42 };
            let turn = i as f32 * std::f32::consts::PI / 5.0;
            let at = middle + Vector::new(turn.sin() * far, -turn.cos() * far);
            if i == 0 {
                p.move_to(at);
            } else {
                p.line_to(at);
            }
        }
        p.close();
    })
}

/// The stamp of a port: two rings of ink with a picture, set down by hand and so a little askew.
struct Stamp {
    seal: Seal,
    given: bool,
    c: Colors,
    /// It comes down on the paper now.
    fresh: bool,
}

#[derive(Default)]
struct StampState {
    since: Option<Instant>,
    down: Glide<f32>,
}

/// How long the hand waits, and how long the stamp comes down.
const HAND: Duration = Duration::from_millis(350);
const DOWN: Duration = Duration::from_millis(260);

impl<Message> canvas::Program<Message> for Stamp {
    type State = StampState;

    fn update(
        &self,
        state: &mut StampState,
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
        state: &StampState,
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
        let tone = if self.given {
            self.c.chart.course.scale_alpha(down)
        } else {
            self.c.mark.scale_alpha(0.75)
        };
        let nth = Seal::ALL.iter().position(|s| *s == self.seal).unwrap_or(0);
        let askew = if self.given {
            [-0.16, 0.11, -0.07, 0.15, -0.12, 0.06][nth % 6]
        } else {
            0.0
        };
        // It comes from above, so it is larger at first. There is room for that within the field.
        let size = bounds.width.min(bounds.height) / 2.0;
        frame.translate(Vector::new(bounds.width / 2.0, bounds.height / 2.0));
        frame.rotate(askew);
        frame.scale(1.0 + 0.16 * (1.0 - down));
        let ring = size * 0.84;
        if self.given {
            frame.stroke(&Path::circle(Point::ORIGIN, ring), line(tone, 2.0));
            frame.stroke(&Path::circle(Point::ORIGIN, ring * 0.72), line(tone, 0.9));
            for i in 0..24 {
                let turn = i as f32 * std::f32::consts::TAU / 24.0;
                let way = Vector::new(turn.cos(), turn.sin());
                let (from, to) = (ring * 0.80, ring * if i % 2 == 0 { 0.92 } else { 0.86 });
                let mark = Path::line(Point::ORIGIN + way * from, Point::ORIGIN + way * to);
                frame.stroke(&mark, line(tone, 1.1));
            }
        } else {
            let dashes = Stroke {
                line_dash: LineDash {
                    segments: &[3.0, 4.0],
                    offset: 0,
                },
                ..line(tone, 1.2)
            };
            frame.stroke(&Path::circle(Point::ORIGIN, ring), dashes);
        }
        let scale = ring * 0.92 / 24.0;
        let stroke = line(tone, if self.given { 1.6 } else { 1.2 });
        frame.stroke(&path(self.seal.picture(), scale), stroke);
        vec![frame.into_geometry()]
    }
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
        assert_eq!((app.miles(), app.land()), (0, Land::Trail));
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
        assert!(app.gain.seals.is_empty(), "a stamp is given once");
    }

    /// Who has solved everything is at the top, and nearly every stamp can be had by then.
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
