//! The page of a living tree: the task and the terminal at the left, the tree in the middle, where
//! everything can be pressed and carried, and the goal below it.

use super::*;
use crate::app::{Page, Sitting, Work};
use crate::book::{Event as Reading, Open};
use crate::view::{dot, explained, round};
use iced::Length::FillPortion;
use iced::widget::column;
use iced::widget::tooltip::Position;

fn send(event: Event) -> Message {
    Message::Lesson(Reading::Board(event))
}

fn code<'a>(words: impl Into<String>, color: Color) -> iced::widget::Text<'a> {
    text(words.into())
        .size(14.0)
        .line_height(1.45)
        .font(theme::CODE)
        .color(color)
}

/// Where a tree stands: what is around it differs.
#[derive(Clone, Copy)]
pub enum Stand<'a> {
    Lesson(&'a Open),
    Task(&'a Work),
    /// The task that is open in a practice exam. There nobody helps.
    Exam(&'a Sitting),
}

/// How wide the task and the terminal are.
fn bench(window: f32) -> f32 {
    if window < 1100.0 { 320.0 } else { 370.0 }
}

/// What a command does, in a few words, for the card on which it can be pressed.
fn about(line: &str, language: Language) -> &'static str {
    let has = |part: &str| line.contains(part);
    let all = match line.split(' ').nth(1).unwrap_or_default() {
        _ if line.starts_with("echo") => ["writes into the file", "записує у файл", "пишет в файл"],
        _ if line.starts_with("cat") => ["shows the file", "показує файл", "показывает файл"],
        _ if line.starts_with("./test") => {
            ["does it work here?", "чи тут працює?", "работает ли здесь?"]
        }
        "commit" if has("--amend") => [
            "closes the last commit anew",
            "закриває останній коміт наново",
            "закрывает последний коммит заново",
        ],
        "commit" => ["makes a commit", "створює коміт", "создаёт коммит"],
        "switch" if has(" -c ") => [
            "a new branch, and you stand on it",
            "нова гілка, і ви вже на ній",
            "новая ветка, и вы уже на ней",
        ],
        "switch" if has("--detach") => [
            "HEAD goes there, without a branch",
            "HEAD іде туди без гілки",
            "HEAD идёт туда без ветки",
        ],
        "switch" => [
            "you go to this branch",
            "ви переходите на цю гілку",
            "вы переходите на эту ветку",
        ],
        "branch" if has(" -d ") => [
            "takes the sign away if nothing is lost",
            "прибирає табличку, якщо нічого не загубиться",
            "убирает табличку, если ничего не потеряется",
        ],
        "branch" if has(" -D ") => [
            "takes the sign away in any case",
            "прибирає табличку за будь-яких умов",
            "убирает табличку в любом случае",
        ],
        "branch" => [
            "one more sign, you stay here",
            "ще одна табличка, ви лишаєтеся тут",
            "ещё одна табличка, вы остаётесь здесь",
        ],
        "merge" if has("--abort") => [
            "back to before the merge",
            "назад, до злиття",
            "назад, до слияния",
        ],
        "merge" => [
            "brings that work to you",
            "приносить ту роботу до вас",
            "приносит ту работу к вам",
        ],
        "rebase" if has("--onto") => [
            "sets only your own commits there",
            "ставить туди лише ваші власні коміти",
            "ставит туда только ваши собственные коммиты",
        ],
        "rebase" => [
            "sets your commits behind it, as copies",
            "ставить ваші коміти після нього, копіями",
            "ставит ваши коммиты после него, копиями",
        ],
        "cherry-pick" => [
            "copies this one commit to you",
            "копіює до вас лише цей коміт",
            "копирует к вам только этот коммит",
        ],
        "reset" if has("--soft") => [
            "the sign goes back, the work stays in the index",
            "табличка йде назад, робота лишається в індексі",
            "табличка идёт назад, работа остаётся в индексе",
        ],
        "reset" => [
            "the sign goes there, files too",
            "табличка йде туди, і файли теж",
            "табличка идёт туда, и файлы тоже",
        ],
        "revert" => [
            "a new commit that does the opposite",
            "новий коміт, що робить протилежне",
            "новый коммит, который делает обратное",
        ],
        "tag" => [
            "a name that never moves",
            "назва, що ніколи не рухається",
            "имя, которое никогда не движется",
        ],
        "clone" => [
            "makes a server with the same commits",
            "створює сервер із тими самими комітами",
            "создаёт сервер с теми же коммитами",
        ],
        "fetch" => [
            "asks the server, your branch stays",
            "питає сервер, ваша гілка стоїть",
            "спрашивает сервер, ваша ветка стоит",
        ],
        "pull" if has("--rebase") => [
            "brings theirs, sets yours behind it",
            "приносить чуже, ваше ставить після нього",
            "приносит чужое, ваше ставит после него",
        ],
        "pull" => [
            "brings theirs and merges it",
            "приносить чуже і зливає",
            "приносит чужое и сливает",
        ],
        "push" if has("--force") => [
            "overwrites, if nobody was quicker",
            "перезаписує, якщо ніхто не випередив",
            "перезаписывает, если никто не опередил",
        ],
        "push" => [
            "sends yours to the server",
            "надсилає ваше на сервер",
            "отправляет ваше на сервер",
        ],
        "add" => [
            "from the folder into the index",
            "з теки в індекс",
            "из папки в индекс",
        ],
        "restore" if has("--staged") => [
            "out of the index again",
            "назад з індексу",
            "обратно из индекса",
        ],
        "restore" => [
            "the folder as in the index",
            "тека стає як індекс",
            "папка становится как индекс",
        ],
        "rm" => [
            "Git no longer watches it",
            "Git більше за ним не стежить",
            "Git больше за ним не следит",
        ],
        "checkout" if has("--ours") => ["takes our side", "бере наш бік", "берёт нашу сторону"],
        "checkout" => ["takes their side", "бере їхній бік", "берёт их сторону"],
        "diff" => ["what has changed", "що змінилося", "что изменилось"],
        "status" => ["how things are", "який зараз стан", "каково положение дел"],
        "log" => ["the history", "історія", "история"],
        "reflog" => ["where HEAD has been", "де побував HEAD", "где побывал HEAD"],
        "bisect" => [
            "the search for the culprit",
            "пошук винного",
            "поиск виновного",
        ],
        _ => ["", "", ""],
    };
    pick(language, all)
}

/// How the card is called.
fn name_of(repo: &Repo, what: &Target, language: Language) -> String {
    match what {
        Target::Commit(at) => repo.name(*at),
        Target::Branch(name) | Target::Tag(name) => name.clone(),
        Target::Remote(name) => format!("origin/{name}"),
        Target::Head => "HEAD".into(),
        Target::Server(name) if name.is_empty() => {
            pick(language, ["Server", "Сервер", "Сервер"]).into()
        }
        Target::Server(name) => {
            let server = pick(language, ["server", "сервер", "сервер"]);
            format!("{name} ({server})")
        }
        Target::Paper { name, .. } => name.clone(),
    }
}

impl App {
    /// The whole page of a lesson with a tree.
    pub fn workshop<'a>(&'a self, stand: Stand<'a>, board: &'a Board, size: Size) -> View<'a> {
        let c = self.colors();
        let wide = bench(size.width);
        let left = container(self.bench_of(stand, board))
            .width(wide)
            .height(Fill)
            .padding(padding::all(ROOM).top(GAP));
        let edge = container(space()).width(1).height(Fill);
        let right = match stand {
            Stand::Lesson(open) if board.words => self.lesson_page(open),
            Stand::Task(work) if board.words => {
                let why = column![
                    strong(self.words().tree_why, LARGE),
                    self.prose(&work.reading.explanation)
                ];
                crate::view::page(c, 760.0, why.spacing(GAP))
            }
            _ => container(self.table(stand, board, size))
                .padding(padding::all(ROOM).top(GAP))
                .into(),
        };
        row![left, edge.style(theme::plain(c.line)), right].into()
    }

    /// The task, and the terminal under it.
    fn bench_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let look = |on| if on { Look::Picked } else { Look::Quiet };
        let own = board.tree.title.as_ref().map(|t| t.words(self.language));
        let (head, title) = match stand {
            Stand::Lesson(open) => {
                let lesson = self.lessons.get(open.which);
                (
                    self.levels_of(open, board),
                    lesson.map(|l| l.title(self.language)),
                )
            }
            Stand::Task(work) => {
                let back = round(
                    c,
                    Look::Quiet,
                    Icon::Back,
                    Some(Message::Go(Page::Practice)),
                );
                // Why it is so is told when it is done.
                let why = board.won.then_some(send(Event::Words));
                let facts = row![
                    crate::view::effort(c, work.task.level, w.level(work.task.level)),
                    small(format!("{} {}", work.task.minutes, w.minutes), c.soft),
                ]
                .spacing(GAP)
                .align_y(Center);
                let head = row![
                    explained(c, back, w.practice, Position::Bottom),
                    container(facts).width(Fill),
                    explained(
                        c,
                        round(c, look(board.words), Icon::Book, why),
                        w.tree_why,
                        Position::Bottom
                    ),
                ]
                .spacing(TIGHT)
                .align_y(Center);
                (head.into(), Some(self.title(&work.task)))
            }
            Stand::Exam(sitting) => {
                let turn =
                    |which, to: Option<usize>| round(c, Look::Plain, which, to.map(Message::Turn));
                let last = sitting.at + 1 >= sitting.works.len();
                let flagged = sitting.flags.contains(&sitting.at);
                let head = row![
                    small(
                        format!(
                            "{} {} / {}",
                            w.exam_task,
                            sitting.at + 1,
                            sitting.works.len()
                        ),
                        c.soft
                    )
                    .width(Fill),
                    round(c, look(flagged), Icon::Flag, Some(Message::Flag)),
                    turn(Icon::Back, sitting.at.checked_sub(1)),
                    turn(Icon::Forward, (!last).then_some(sitting.at + 1)),
                ]
                .spacing(NEAR)
                .align_y(Center);
                (head.into(), None)
            }
        };
        if board.listed && matches!(stand, Stand::Lesson(_)) {
            return column![head, self.lesson_list()].spacing(GAP).into();
        }
        // An exam names nothing that would remind of something practised.
        let title = title.map(|t| crate::view::loud(own.unwrap_or(t), LARGE + 3.0));
        let mut dots = row![].spacing(TIGHT + 2.0).align_y(Center);
        for nth in 0..board.tree.steps.len() {
            let gone = nth < board.step || (nth == board.step && board.done);
            let color = if gone {
                c.good
            } else if nth == board.step {
                c.hue.bar
            } else {
                c.line
            };
            dots = dots.push(dot(color, if nth == board.step { 11.0 } else { 8.0 }));
        }
        let dots = (board.tree.steps.len() > 1).then_some(dots);
        column![head]
            .push(title)
            .push(dots)
            .push(self.prose(&board.reading))
            .push(self.shell_of(board))
            .spacing(GAP)
            .into()
    }

    /// Which lesson of how many, the way to all of them, and the words.
    fn levels_of<'a>(&'a self, open: &'a Open, board: &'a Board) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let place = self.lessons_here().position(|(i, _)| i == open.which);
        let level = format!(
            "{} {} / {}",
            w.tree_level,
            place.unwrap_or_default() + 1,
            self.lessons_here().count()
        );
        let look = |on| if on { Look::Picked } else { Look::Quiet };
        row![
            explained(
                c,
                round(c, look(board.listed), Icon::List, Some(send(Event::List))),
                w.tree_levels,
                Position::Bottom
            ),
            small(level, c.soft).width(Fill),
            explained(
                c,
                round(c, look(board.words), Icon::Book, Some(send(Event::Words))),
                w.tree_words,
                Position::Bottom
            ),
        ]
        .spacing(TIGHT)
        .align_y(Center)
        .into()
    }

    /// Everything that was typed or done by hand, and the line for the next one.
    fn shell_of<'a>(&'a self, board: &'a Board) -> View<'a> {
        let dark = theme::DARK;
        let mut story = column![].spacing(2);
        for (typed, answer) in &board.story {
            let sign = if answer.is_ok() { dark.good } else { dark.bad };
            story = story.push(row![code("$ ", sign), code(typed.clone(), dark.text)]);
            let lines = answer.as_ref().map_or(&[][..], |said| &said.lines);
            for said in lines.iter().take(LINES) {
                story = story.push(code(said.clone(), dark.soft));
            }
            if let Some(more) = lines.len().checked_sub(LINES).filter(|n| *n > 0) {
                story = story.push(code(format!("… +{more}"), dark.soft));
            }
        }
        let story = scrollable(container(story).width(Fill).padding(padding::right(GAP)))
            .direction(crate::view::narrow())
            .style(theme::scroll(dark))
            .anchor_bottom()
            .height(Fill);
        let entry = text_input("git …", &board.typed)
            .id(FIELD)
            .on_input(|line| send(Event::Type(line)))
            .on_submit(send(Event::Enter))
            .font(theme::CODE)
            .size(16.0)
            .padding([TIGHT, 0.0])
            .style(theme::bare);
        let sign = code("$", dark.good).size(16.0);
        let line = row![sign, entry].spacing(NEAR).align_y(Center);
        container(column![story, line].spacing(NEAR))
            .padding(padding::vertical(GAP).horizontal(ROOM))
            .width(Fill)
            .height(Fill)
            .style(theme::framed(theme::TERMINAL, theme::TERMINAL))
            .into()
    }

    /// The tree, what can be done, and the goal.
    fn table<'a>(&'a self, stand: Stand<'a>, board: &'a Board, size: Size) -> View<'a> {
        let (c, language) = (self.colors(), self.language);
        let picture = responsive(move |place| {
            let scene = Scene::of(&board.repo, c, language, board.room.width);
            let natural = Size::new(
                scene.size.width.max(board.room.width),
                scene.size.height.max(board.room.height),
            );
            let lie = Lie::of(natural, place, LARGEST);
            let card = board.picked.as_ref().and_then(|what| {
                let thing = scene.things.iter().find(|t| t.who == *what)?;
                Some(self.card_of(board, what, thing, lie, place))
            });
            let chart = Chart {
                scene,
                c,
                natural,
                most: LARGEST,
                live: Some(&board.repo),
                picked: board.picked.clone(),
            };
            stack![drawn(chart).width(Fill).height(Fill)]
                .push(card)
                .into()
        });
        let picture = container(picture)
            .width(FillPortion(9))
            .height(Fill)
            .clip(true)
            .style(theme::inlay(c, c.side));
        // Beside the tree where there is room for both, or else below it.
        let beside = size.width - bench(size.width) >= 900.0 && board.room.width < 760.0;
        // Where something is searched for, the goal would tell the answer.
        let searched = board
            .goal
            .search
            .as_ref()
            .is_some_and(|s| s.found.is_some());
        let any = !searched && board.step < board.tree.steps.len();
        // In a low window one takes the place of the other: the button shows the goal instead.
        let cramped = !beside && size.height < 740.0;
        if cramped && any && board.hidden {
            return column![
                self.goal_of(board, None),
                self.note_of(stand, board),
                self.hands_of(stand, board, true)
            ]
            .spacing(GAP)
            .into();
        }
        let goal = (any && !board.hidden && !cramped)
            .then(|| self.goal_of(board, (!beside).then_some(size.height)));
        let (right, below) = if beside { (goal, None) } else { (None, goal) };
        column![
            row![picture].push(right).spacing(GAP).height(Fill),
            self.note_of(stand, board),
            self.hands_of(stand, board, any && (cramped || board.hidden))
        ]
        .push(below)
        .spacing(GAP)
        .into()
    }

    /// How it should look in the end, small and always in sight.
    fn goal_of<'a>(&'a self, board: &'a Board, below: Option<f32>) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let scene = Scene::of(&board.goal, c, self.language, board.room.width);
        let chart = Chart {
            scene,
            c,
            natural: board.room,
            // Hidden and yet drawn: it stands where the tree was.
            most: if board.hidden { LARGEST } else { GOAL },
            live: None,
            picked: None,
        };
        let head = row![
            icon(Icon::Flag, c.hue.ink, 16.0),
            strong(w.tree_goal_name, BODY).color(c.hue.ink).width(Fill),
            smooth::press(c, Look::Quiet, small(w.tree_hide, c.soft))
                .padding([3.0, NEAR])
                .on_press(send(Event::Goal)),
        ]
        .spacing(NEAR)
        .align_y(Center);
        let (wide, tall) = match below {
            Some(tall) => (Fill, (board.room.height * GOAL).min(tall * 0.27).into()),
            None => (FillPortion(5), Fill),
        };
        container(column![head, drawn(chart).width(Fill).height(tall)])
            .padding(padding::horizontal(ROOM).vertical(NEAR))
            .width(wide)
            .style(theme::inlay(c, c.hue.wash))
            .into()
    }

    /// What just happened, or that everything can be touched.
    fn note_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board) -> View<'a> {
        let (c, w, language) = (self.colors(), self.words(), self.language);
        let line_of = |which, tone, words: String| {
            row![icon(which, tone, 18.0), text(words).size(BODY).width(Fill)]
                .spacing(NEAR)
                .align_y(Center)
        };
        let words = match &board.last {
            Some((_, Ok(said))) => said
                .told
                .last()
                .map(|what| line_of(Icon::Next, c.hue.bar, told(&board.repo, what, language))),
            Some((_, Err(why))) => Some(line_of(Icon::Wrong, c.signs[2].bar, oops(why, language))),
            None => None,
        };
        let words = words.unwrap_or_else(|| line_of(Icon::Hint, c.soft, w.tree_touch.to_owned()));
        let next = board.done.then(|| {
            let (name, message) = match stand {
                _ if !board.at_the_end() => (w.tree_next, send(Event::Next)),
                Stand::Lesson(_) => (w.tree_level_next, Message::Lesson(Reading::Read)),
                Stand::Task(work) => match self.next_trial(&work.task.id) {
                    Some(next) => (w.tree_level_next, Message::Open(next)),
                    None => (w.practice, Message::Go(Page::Practice)),
                },
                Stand::Exam(sitting) if sitting.at + 1 < sitting.works.len() => {
                    (w.tree_level_next, Message::Turn(sitting.at + 1))
                }
                Stand::Exam(_) => (w.exam_finish, Message::Finish(true)),
            };
            row![
                icon(Icon::Check, c.good, 18.0),
                strong(w.tree_done, BODY),
                press_with(c, Look::Primary, Icon::Next, name, Some(message)),
            ]
            .spacing(NEAR)
            .align_y(Center)
        });
        // As tall as with the button, so that the tree does not jump when it comes.
        container(row![words].push(next).spacing(GAP).align_y(Center))
            .width(Fill)
            .height(44)
            .align_y(Center)
            .into()
    }

    /// The commands that need no thing to point at, and the way back.
    fn hands_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board, goal: bool) -> View<'a> {
        let (c, w, language) = (self.colors(), self.words(), self.language);
        let mut lines = row![].spacing(NEAR);
        for line in board.repo.at_hand(&board.goal) {
            let words = about(&line, language);
            let chip = smooth::press(c, Look::Plain, code(line.clone(), c.text))
                .padding([6.0, GAP])
                .on_press(send(Event::Do(line)));
            lines = lines.push(explained(c, chip, words, Position::Top));
        }
        let changed = (!board.back.is_empty()).then_some(());
        let still = (board.step < board.tree.steps.len() && !board.done).then_some(());
        let tool = |which, words, message: Option<Event>| {
            explained(
                c,
                round(c, Look::Quiet, which, message.map(send)),
                words,
                Position::Top,
            )
        };
        let help = (!matches!(stand, Stand::Exam(_)))
            .then(|| tool(Icon::Hint, w.tree_show, still.map(|()| Event::Show)));
        let tools = row![]
            .push(help)
            .push(row![
                tool(Icon::Back, w.tree_undo, changed.map(|()| Event::Undo)),
                tool(Icon::Again, w.tree_again, changed.map(|()| Event::Again)),
            ])
            .push(goal.then(|| tool(Icon::Flag, w.tree_goal, Some(Event::Goal))));
        row![
            // The tools keep their place, the commands take what is left.
            container(lines.wrap().vertical_spacing(NEAR)).width(Fill),
            tools
        ]
        .spacing(GAP)
        .align_y(Center)
        .into()
    }

    /// What can be done with the thing that was pressed, beside it.
    fn card_of<'a>(
        &'a self,
        board: &'a Board,
        what: &Target,
        thing: &Thing,
        lie: Lie,
        place: Size,
    ) -> View<'a> {
        let (c, language) = (self.colors(), self.language);
        let offers = board.repo.offers(what, &board.goal);
        let least = 56.0 + OFFER * offers.len() as f32;
        let tall = least.min(place.height - 2.0 * NEAR);
        let mut list = column![].spacing(2);
        for line in offers {
            let words = column![
                code(line.clone(), c.text),
                small(about(&line, language), c.soft)
            ];
            list = list.push(
                smooth::press(c, Look::Quiet, words)
                    .padding([5.0, GAP])
                    .width(Fill)
                    .on_press(send(Event::Do(line))),
            );
        }
        let head = row![
            strong(name_of(&board.repo, what, language), BODY).width(Fill),
            round(c, Look::Quiet, Icon::Close, Some(send(Event::Pick(None)))),
        ]
        .align_y(Center);
        let list = scrollable(list)
            .direction(crate::view::narrow())
            .style(theme::scroll(c));
        let card = container(column![container(head).padding(padding::left(GAP)), list])
            .padding(TIGHT)
            .width(CARD)
            .max_height(tall)
            .style(theme::afloat(c));
        let area = thing.area();
        let (left, right) = (
            area.x * lie.scale + lie.at.x,
            (area.x + area.width) * lie.scale + lie.at.x,
        );
        let x = if right + GAP + CARD < place.width {
            right + GAP
        } else {
            (left - GAP - CARD).max(NEAR)
        };
        let y = area.center_y() * lie.scale + lie.at.y - 30.0;
        let y = y.min(place.height - tall - NEAR).max(NEAR);
        pin(opaque(card)).x(x).y(y).into()
    }
}
