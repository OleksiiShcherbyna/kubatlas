//! The page of a living tree: the task and the terminal at the left, the tree in the middle, where
//! everything can be pressed and carried, and the goal beside it.

use super::*;
use crate::app::{Page, Sitting, Work};
use crate::book::{Event as Reading, Open};
use crate::layers::layers;
use crate::view::{dot, explained, round};
use iced::Length::FillPortion;
use iced::widget::column;
use iced::widget::tooltip::Position;

/// A phone, held upright: one thing below the other. The window of the program is never so narrow.
const SLIM: f32 = 620.0;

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

/// The bird of the tree or the penguin, that says what happened.
struct Speaker(Colors, bool);

impl canvas::Program<Message> for Speaker {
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
        let at = Point::new(bounds.width / 2.0 + 1.0, bounds.height / 2.0 - 1.0);
        if self.1 {
            ice::penguin(
                &mut frame,
                at + Vector::new(0.0, 17.0),
                0.74,
                true,
                0.0,
                false,
            );
            return vec![frame.into_geometry()];
        }
        garden::bird(
            &mut frame,
            at,
            true,
            0.0,
            self.0,
            &garden::Tones::of(self.0),
        );
        vec![frame.into_geometry()]
    }
}

/// What a command does, in a few words, for the card on which it can be pressed.
pub fn about(line: &str, language: Language) -> &'static str {
    let has = |part: &str| line.contains(part);
    let all = match line.split(' ').nth(1).unwrap_or_default() {
        _ if line.starts_with("echo") => ["writes into the file", "записує у файл", "пишет в файл"],
        _ if line.starts_with("pick") => ["stays as it is", "лишається як є", "остаётся как есть"],
        _ if line.starts_with("squash") => [
            "melts into the one above, both messages stay",
            "зливається з верхнім, обидва підписи лишаються",
            "сливается с верхним, обе подписи остаются",
        ],
        _ if line.starts_with("fixup") => [
            "melts into the one above, its message goes",
            "зливається з верхнім, його підпис зникає",
            "сливается с верхним, его подпись исчезает",
        ],
        _ if line.starts_with("drop") => ["is thrown out", "викидається", "выбрасывается"],
        _ if line.starts_with("up ") => ["one line up", "на рядок вище", "на строку выше"],
        _ if line.starts_with("down ") => ["one line down", "на рядок нижче", "на строку ниже"],
        _ if line.ends_with(":wq") => [
            "saves the list, and Git sets to work",
            "зберігає список, і Git береться до роботи",
            "сохраняет список, и Git берётся за работу",
        ],
        _ if line.ends_with(":q!") => [
            "closes the list, nothing happens",
            "закриває список, нічого не станеться",
            "закрывает список, ничего не произойдёт",
        ],
        _ if line.contains("--continue") => [
            "the answer is given, go on",
            "відповідь дано, далі",
            "ответ дан, дальше",
        ],
        _ if line.contains("--skip") => [
            "leaves this commit out",
            "пропускає цей коміт",
            "пропускает этот коммит",
        ],
        _ if line.contains("--abort") => [
            "everything as it was before",
            "усе як було до цього",
            "всё как было до этого",
        ],
        _ if line.starts_with("cat") => ["shows the file", "показує файл", "показывает файл"],
        _ if line.starts_with("./test") => {
            ["does it work here?", "чи тут працює?", "работает ли здесь?"]
        }
        "stash" if has("pop") => [
            "out of the drawer into the folder",
            "із шухляди назад у теку",
            "из ящика обратно в папку",
        ],
        "stash" if has("apply") => [
            "back into the folder, a copy stays",
            "назад у теку, копія лишається",
            "обратно в папку, копия остаётся",
        ],
        "stash" if has("drop") => [
            "throws the newest away for good",
            "викидає найновіше назавжди",
            "выбрасывает самое новое навсегда",
        ],
        "stash" if has("list") => [
            "what lies in the drawer",
            "що лежить у шухляді",
            "что лежит в ящике",
        ],
        "stash" if has("-u") => [
            "into the drawer, new files too",
            "у шухляду, і нові файли теж",
            "в ящик, и новые файлы тоже",
        ],
        "stash" => [
            "puts unfinished work into the drawer",
            "ховає недороблене в шухляду",
            "прячет недоделанное в ящик",
        ],
        "blame" => [
            "who wrote which line",
            "хто написав який рядок",
            "кто написал какую строку",
        ],
        "merge" if has("--squash") => [
            "the work of all its commits, for one of yours",
            "робота всіх її комітів для одного вашого",
            "работа всех её коммитов для одного вашего",
        ],
        "rebase" if has(" -i ") => [
            "opens a list of the commits after it",
            "відкриває список комітів після нього",
            "открывает список коммитов после него",
        ],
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
pub fn name_of(repo: &Repo, what: &Target, language: Language) -> String {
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
        let slim = size.width < SLIM;
        let edge_of = if slim { GAP } else { ROOM };
        let head = container(self.bench_of(stand, board, slim))
            .width(Fill)
            .padding(padding::horizontal(edge_of).top(GAP).bottom(GAP));
        let edge = container(space()).width(Fill).height(1);
        let below = match stand {
            Stand::Lesson(open) if board.words => self.lesson_page(open),
            Stand::Task(work) if board.words => {
                let why = column![
                    strong(self.words().tree_why, LARGE),
                    self.prose(&work.reading.explanation)
                ];
                crate::view::page(c, 760.0, why.spacing(GAP))
            }
            _ => {
                let list = (board.listed && matches!(stand, Stand::Lesson(_)))
                    .then(|| container(self.lesson_list()).height(Fill))
                    .map(|list| list.width(if slim { Fill } else { 330.into() }));
                // There is no room for the list and the tree side by side.
                let table = (!slim || list.is_none()).then(|| self.table(stand, board, size));
                row![]
                    .push(list)
                    .push(table)
                    .spacing(ROOM)
                    .padding(padding::all(edge_of).top(GAP))
                    .into()
            }
        };
        column![head, edge.style(theme::plain(c.line)), below].into()
    }

    /// Where one is, and the task.
    fn bench_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let look = |on| if on { Look::Picked } else { Look::Quiet };
        let own = board.tree.title.as_ref().map(|t| t.words(self.language));
        let (head, title) = match stand {
            Stand::Lesson(open) => {
                let lesson = self.lessons.get(open.which);
                (
                    self.levels_of(open, board, slim),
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
        let title = row![].push(title).push(dots).spacing(ROOM).align_y(Center);
        let over = board.done && !board.why.is_empty();
        let words = if over { &board.why } else { &board.reading };
        let task = column![title, self.prose(words)].spacing(TIGHT);
        if slim {
            // In an exam and in a practice nothing is searched for that the goal would tell.
            let any = board.step < board.tree.steps.len() && !board.searches();
            let aim = any.then(|| self.aim_of(board));
            let head = row![container(head).width(Fill)].push(aim);
            let head = head.spacing(GAP).align_y(Center);
            return column![head, task].spacing(NEAR).into();
        }
        let edge = container(space()).width(1).height(52);
        row![
            container(head).width(200),
            edge.style(theme::plain(c.line)),
            task.width(Fill)
        ]
        .spacing(ROOM)
        .align_y(Center)
        .into()
    }

    /// Which lesson of how many, the way to all of them, and the words.
    fn levels_of<'a>(&'a self, open: &'a Open, board: &'a Board, slim: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        let place = self.lessons_here().position(|(i, _)| i == open.which);
        let (nth, all) = (place.unwrap_or_default() + 1, self.lessons_here().count());
        // On a phone the word would push the switch beside it out of the line.
        let level = if board.alarm() {
            w.alarm.to_owned()
        } else if slim {
            format!("{nth} / {all}")
        } else {
            format!("{} {nth} / {all}", w.tree_level)
        };
        let look = |on| if on { Look::Picked } else { Look::Quiet };
        // A breakage has no words to read before.
        let book = (!board.alarm()).then(|| {
            let book = round(c, look(board.words), Icon::Book, Some(send(Event::Words)));
            explained(c, book, w.tree_words, Position::Bottom)
        });
        row![
            explained(
                c,
                round(c, look(board.listed), Icon::List, Some(send(Event::List))),
                w.tree_levels,
                Position::Bottom
            ),
            small(level, c.soft).width(Fill),
        ]
        .push(book)
        .spacing(TIGHT)
        .align_y(Center)
        .into()
    }

    /// Everything that was typed or done by hand, and the line for the next one.
    fn shell_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board) -> View<'a> {
        let dark = theme::DARK;
        let mut story = column![].spacing(2);
        for (typed, answer) in &board.story {
            let sign = if answer.ok { dark.good } else { dark.bad };
            story = story.push(row![
                code(format!("{} ", answer.sign), sign),
                code(typed.clone(), dark.text)
            ]);
            let lines = &answer.lines;
            for said in lines.iter().take(LINES) {
                story = story.push(code(said.clone(), dark.soft));
            }
            if let Some(more) = lines.len().checked_sub(LINES).filter(|n| *n > 0) {
                story = story.push(code(format!("… +{more}"), dark.soft));
            }
        }
        // While little is said it begins at the top, like any other terminal.
        let lines: usize = board.story.iter().map(|(_, a)| 1 + a.lines.len()).sum();
        let length = if lines > 2 { Fill } else { iced::Shrink };
        let story = scrollable(container(story).width(Fill).padding(padding::right(GAP)))
            .direction(crate::view::narrow())
            .style(theme::scroll(dark))
            .anchor_bottom()
            .height(length);
        let empty = match board.world {
            World::Git(_) => "git …",
            World::Ice(_) => "ls -l",
            World::Dock(_) => "docker …",
            World::Hive(_) => "kubectl …",
        };
        let due = self.due_of(stand, board).unwrap_or(empty);
        let entry = text_input(due, &board.typed)
            .id(FIELD)
            .on_input(|line| send(Event::Type(line)))
            .on_submit(send(Event::Enter))
            .font(theme::CODE)
            .size(17.0)
            .padding([TIGHT, 0.0])
            .style(theme::bare);
        let sign = code(board.world.sign(), dark.good).size(17.0);
        let line = row![sign, entry].spacing(NEAR).align_y(Center);
        let changed = (!board.back.is_empty()).then_some(());
        let still = (board.step < board.tree.steps.len() && !board.done).then_some(());
        let help = still.filter(|()| !matches!(stand, Stand::Exam(_)));
        // With their names: a sign alone is a riddle.
        let tool = |which, words, event: Event| {
            let name = row![icon(which, dark.soft, 15.0), small(words, dark.soft)];
            smooth::press(dark, Look::Quiet, name.spacing(TIGHT + 2.0).align_y(Center))
                .padding([4.0, NEAR])
                .on_press(send(event))
        };
        let w = self.words();
        let head = row![
            icon(Icon::Terminal, dark.soft, 16.0),
            small(w.tree_shell, dark.soft).width(Fill),
        ]
        .push(board.world.todo().map(|_| self.saving()))
        .push(help.map(|()| tool(Icon::Hint, w.tree_hint, Event::Show)))
        .push(changed.map(|()| tool(Icon::Back, w.tree_undo, Event::Undo)))
        .push(changed.map(|()| tool(Icon::Again, w.tree_again, Event::Again)))
        .spacing(NEAR)
        .height(28)
        .align_y(Center);
        let edge = container(space()).width(Fill).height(1);
        let words: View<'_> = match board.world.todo() {
            Some((repo, todo)) => column![self.list_of(repo, todo), line]
                .spacing(TIGHT)
                .into(),
            None => column![story, line].spacing(TIGHT).into(),
        };
        let words = container(words).padding(padding::horizontal(ROOM).top(NEAR).bottom(NEAR));
        container(column![
            container(head).padding(padding::left(ROOM).right(NEAR).top(TIGHT).bottom(TIGHT)),
            edge.style(theme::plain(dark.line)),
            words
        ])
        .width(Fill)
        .height(Fill)
        .style(theme::inlay(self.colors(), theme::TERMINAL))
        .into()
    }

    /// The two ways out of the open list.
    fn saving(&self) -> View<'_> {
        let (dark, w) = (theme::DARK, self.words());
        let finish = |look, line: &'static str, words: &'static str| {
            let name = row![
                code(
                    line,
                    if look == Look::Primary {
                        dark.on_accent
                    } else {
                        dark.text
                    }
                ),
                small(
                    words,
                    if look == Look::Primary {
                        dark.on_accent
                    } else {
                        dark.soft
                    }
                )
            ];
            smooth::press(dark, look, name.spacing(NEAR).align_y(Center))
                .padding([2.0, GAP])
                .on_press(send(Event::Do(line.into())))
        };
        row![
            finish(Look::Primary, ":wq", w.tree_list_save),
            finish(Look::Quiet, ":q!", w.tree_list_leave),
        ]
        .spacing(NEAR)
        .into()
    }

    /// The open list of a rebase: the lines of the editor, with everything to press.
    fn list_of<'a>(&'a self, repo: &'a Repo, todo: &'a Todo) -> View<'a> {
        let (dark, language) = (theme::DARK, self.language);
        let mut lines = column![].spacing(1);
        let last = todo.lines.len().saturating_sub(1);
        for (nth, (act, at)) in todo.lines.iter().enumerate() {
            let name = repo.name(*at);
            let go = |which, word: &str, can: bool| {
                let line = format!("{word} {name}");
                let words = about(&line, language);
                let ink = if can { dark.soft } else { dark.line };
                let arrow = smooth::press(dark, Look::Quiet, icon(which, ink, 15.0))
                    .padding(5)
                    .on_press(can.then(|| send(Event::Do(line))));
                explained(dark, arrow, words, Position::Top)
            };
            let mut acts = row![].spacing(2).align_y(Center);
            for one in Act::ALL {
                let on = one == *act;
                let line = format!("{} {name}", one.word());
                let words = about(&line, language);
                let (look, ink) = match one {
                    _ if !on => (Look::Quiet, dark.soft),
                    Act::Drop => (Look::Picked, dark.bad),
                    _ => (Look::Picked, dark.text),
                };
                let chip = smooth::press(dark, look, code(one.word(), ink).size(SMALL))
                    .padding([2.0, NEAR])
                    .on_press((!on).then(|| send(Event::Do(line))));
                acts = acts.push(explained(dark, chip, words, Position::Top));
            }
            let ink = if *act == Act::Drop {
                dark.mark
            } else {
                dark.text
            };
            // What melts into the line above stands a little further in.
            let melts = matches!(act, Act::Squash | Act::Fixup);
            let sign = melts.then(|| code("↳", dark.soft));
            let message = repo.commits.get(*at).map_or("", |c| &c.message);
            let own = row![].push(sign).push(code(name.clone(), ink));
            let own = own.push(code(
                message.to_owned(),
                if *act == Act::Drop {
                    dark.mark
                } else {
                    dark.soft
                },
            ));
            lines = lines.push(
                row![
                    go(Icon::Up, "up", nth > 0),
                    go(Icon::Down, "down", nth < last),
                    acts,
                    container(own.spacing(NEAR)).width(Fill).clip(true),
                ]
                .spacing(TIGHT)
                .align_y(Center),
            );
        }
        let list = scrollable(container(lines).width(Fill).padding(padding::right(GAP)))
            .direction(crate::view::narrow())
            .style(theme::scroll(dark))
            .height(Fill);
        list.into()
    }

    /// The tree, what can be done, and the goal.
    fn table<'a>(&'a self, stand: Stand<'a>, board: &'a Board, size: Size) -> View<'a> {
        let (c, language) = (self.colors(), self.language);
        let picture = responsive(move |place| {
            let (scene, natural) = board.laid(&board.world, c, language, place);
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
                live: Some(&board.world),
                goal: board.aim(),
                picked: board.picked.clone(),
                fresh: Vec::new(),
                done: board.done,
                sky: garden::Tones::of(c).sky,
            };
            stack![layers(chart, Fill)].push(card).into()
        });
        let picture = container(picture)
            .width(FillPortion(9))
            .height(Fill)
            .clip(true)
            .style(theme::inlay(c, garden::Tones::of(c).sky));
        // Where something is searched for, the goal would tell the answer.
        let any = !board.searches() && board.step < board.tree.steps.len();
        // Beside the tree where there is room for both. Or else one of the two, as one likes.
        let many = board.room.tree.width > 940.0;
        let beside = size.width >= 1080.0 && !many;
        let slim = size.width < SLIM;
        let turn = (any && !beside && !slim).then(|| self.aim_of(board));
        let instead = any && !beside && board.aimed;
        let goal = (any && beside && !board.hidden).then(|| self.goal_of(board, true));
        let picture = if instead {
            self.goal_of(board, false)
        } else {
            picture.into()
        };
        // In a small window they lie on the grass, where nothing else ever is.
        let turn = turn.map(|turn| {
            container(turn)
                .padding(NEAR)
                .width(Fill)
                .height(Fill)
                .align_right(Fill)
                .align_bottom(Fill)
        });
        let picture = stack![picture].push(turn);
        let low = (size.height * 0.26).clamp(150.0, 236.0);
        // The words and the commands to press come first: on a phone they are the quicker way.
        if slim {
            let low = (size.height * 0.23).clamp(140.0, 200.0);
            // On the smallest phones the tree needs the room more; the bird says the same.
            let shell = (size.height > 600.0).then(|| {
                container(self.shell_of(stand, board))
                    .height((size.height * 0.16).clamp(96.0, 150.0))
            });
            return column![
                container(picture).height(Fill),
                container(self.voice_of(stand, board, false)).height(low),
            ]
            .push(shell)
            .spacing(NEAR)
            .into();
        }
        let below = row![
            container(self.shell_of(stand, board)).width(FillPortion(9)),
            container(self.voice_of(stand, board, any && beside && board.hidden))
                .width(FillPortion(5)),
        ]
        .spacing(GAP)
        .height(low);
        column![]
            .push(row![picture].push(goal).spacing(GAP).height(Fill))
            .push(below)
            .spacing(GAP)
            .width(Fill)
            .into()
    }

    /// The tree alone, as large as it gets: for the moving pictures of the site.
    #[cfg(test)]
    #[allow(dead_code)] // Only the tests of the page in a browser film it.
    pub fn stage<'a>(&'a self, board: &'a Board, size: Size) -> View<'a> {
        let c = self.colors();
        let (scene, natural) = board.laid(&board.world, c, self.language, size);
        let chart = Chart {
            scene,
            c,
            natural,
            most: 3.0,
            live: Some(&board.world),
            goal: &board.goal,
            picked: None,
            fresh: Vec::new(),
            done: false,
            sky: garden::Tones::of(c).sky,
        };
        let sky = garden::Tones::of(c).sky;
        container(layers(chart, Fill))
            .style(theme::plain(sky))
            .into()
    }

    /// Either one's own or the goal, where there is no room for both.
    fn aim_of<'a>(&'a self, board: &'a Board) -> View<'a> {
        let c = self.colors();
        let w = self.words();
        let mine = match board.world {
            World::Git(_) => w.tree_mine,
            World::Ice(_) => w.ice_mine,
            World::Dock(_) => w.dock_mine,
            World::Hive(_) => w.hive_mine,
        };
        let names = [
            (mine, send(Event::Aim(false))),
            (w.tree_goal_name, send(Event::Aim(true))),
        ];
        crate::view::segments(c, Some(usize::from(board.aimed)), names)
    }

    /// The bird: what just happened, and what can be done now.
    fn voice_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board, goal: bool) -> View<'a> {
        let c = self.colors();
        let hands = if board.alarm() && board.done {
            small(self.words().alarm_more, c.soft).into()
        } else {
            self.hands_of(stand, board, goal)
        };
        let hands = scrollable(container(hands).width(Fill))
            .direction(crate::view::narrow())
            .style(theme::scroll(c))
            .height(Fill);
        container(column![self.note_of(stand, board), hands].spacing(GAP))
            .padding(padding::horizontal(ROOM).vertical(GAP))
            .width(Fill)
            .height(Fill)
            .style(theme::inlay(c, c.ground))
            .into()
    }

    /// How it should look in the end, as large as the tree. What is still to be made has a ring.
    fn goal_of<'a>(&'a self, board: &'a Board, beside: bool) -> View<'a> {
        let (c, w, language) = (self.colors(), self.words(), self.language);
        let picture = responsive(move |place| {
            let laid = |repo| board.laid(repo, c, language, place);
            let (scene, natural) = laid(&board.goal);
            let fresh = scene.beyond(&laid(&board.world).0);
            let chart = Chart {
                scene,
                c,
                natural,
                most: LARGEST,
                live: None,
                goal: &board.goal,
                picked: None,
                fresh,
                done: false,
                sky: c.hue.wash,
            };
            layers(chart, Fill).into()
        });
        let hide = beside.then(|| {
            smooth::press(c, Look::Quiet, small(w.tree_hide, c.soft))
                .padding([3.0, NEAR])
                .on_press(send(Event::Goal))
        });
        let legend = row![
            container(space().width(12).height(12)).style(move |_| container::Style {
                border: iced::border::rounded(6).width(2).color(c.hue.ink),
                ..container::Style::default()
            }),
            small(w.tree_missing, c.hue.ink).width(Fill),
        ]
        .spacing(NEAR)
        .align_y(Center);
        let head = row![
            icon(Icon::Flag, c.hue.ink, 18.0),
            strong(w.tree_goal_name, BODY).color(c.hue.ink).width(Fill),
        ]
        .push(hide)
        .spacing(NEAR)
        .align_y(Center);
        let head = if beside {
            column![head, legend]
        } else {
            column![legend]
        };
        let head = container(head.spacing(TIGHT)).padding(padding::horizontal(ROOM).top(GAP));
        container(column![head, picture])
            .width(FillPortion(5))
            .height(Fill)
            .clip(true)
            .style(theme::inlay(c, c.hue.wash))
            .into()
    }

    /// What just happened, or that everything can be touched.
    fn note_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board) -> View<'a> {
        let (c, w, language) = (self.colors(), self.words(), self.language);
        let line_of = |bad: bool, words: String| {
            let tone = if bad { c.signs[2].ink } else { c.text };
            let bird = drawn(Speaker(c, board.world.git().is_none()))
                .width(48)
                .height(38);
            row![bird, text(words).size(BODY).color(tone).width(Fill)]
                .spacing(NEAR)
                .align_y(Center)
        };
        let last = board.last.as_ref();
        let words = last.and_then(|(_, answer)| {
            let asked = !answer.lines.is_empty() && board.world.git().is_none();
            let words = board.world.words(&answer.say, language);
            let words = words.or_else(|| asked.then(|| w.ice_looked.to_owned()))?;
            Some(line_of(!answer.ok, words))
        });
        let words = words.unwrap_or_else(|| {
            let begin = if self.due_of(stand, board).is_some() {
                w.tree_begin
            } else {
                match board.world {
                    World::Git(_) => w.tree_touch,
                    World::Ice(_) => w.ice_touch,
                    World::Dock(_) => w.dock_touch,
                    World::Hive(_) => w.hive_touch,
                }
            };
            line_of(false, begin.to_owned())
        });
        let next = board.done.then(|| -> View<'a> {
            let (name, message) = match stand {
                _ if !board.at_the_end() => (w.tree_next, send(Event::Next)),
                // The oldest of them leads on to the lessons.
                Stand::Lesson(open)
                    if board.alarm()
                        && self.lessons_here().last().map(|(i, _)| i) != Some(open.which) =>
                {
                    (w.alarm_next, Message::Lesson(Reading::Read))
                }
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
            if board.alarm() {
                let share = if board.copied {
                    press_with(c, Look::Plain, Icon::Check, w.alarm_copied, None)
                } else {
                    let share = Some(send(Event::Share));
                    press_with(c, Look::Primary, Icon::Copy, w.alarm_share, share)
                };
                let score = row![
                    icon(Icon::Check, c.good, 20.0),
                    strong(board.score.as_str(), BODY).width(Fill),
                ];
                let more = press_with(c, Look::Plain, Icon::Next, name, Some(message));
                return column![
                    score.spacing(NEAR).align_y(Center),
                    row![share, more]
                        .spacing(NEAR)
                        .wrap()
                        .vertical_spacing(NEAR)
                ]
                .spacing(NEAR)
                .into();
            }
            row![
                icon(Icon::Check, c.good, 20.0),
                strong(w.tree_done, BODY).width(Fill),
                press_with(c, Look::Primary, Icon::Next, name, Some(message)),
            ]
            .spacing(NEAR)
            .align_y(Center)
            .into()
        });
        // The result of a breakage needs the room.
        let words = (!(board.alarm() && board.done)).then_some(words);
        column![].push(words).push(next).spacing(NEAR).into()
    }

    /// The command of the step, where its words name it. Outside a lesson nobody says it.
    fn due_of<'a>(&self, stand: Stand<'_>, board: &'a Board) -> Option<&'a str> {
        let lesson = matches!(stand, Stand::Lesson(_));
        board.named(self.language).filter(|_| lesson)
    }

    /// The commands that need no thing to point at, and the way back.
    fn hands_of<'a>(&'a self, stand: Stand<'a>, board: &'a Board, goal: bool) -> View<'a> {
        let (c, w, language) = (self.colors(), self.words(), self.language);
        let mut lines = row![].spacing(NEAR);
        let due = self.due_of(stand, board);
        // The one that is due comes first and stands for those that do the same.
        let kind = |line: &str| line.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let more = board.world.at_hand(board.aim()).into_iter();
        let more = more.filter(|line| due.is_none_or(|due| kind(due) != kind(line)));
        for (nth, line) in due.map(str::to_owned).into_iter().chain(more).enumerate() {
            let words = board.world.about(&line, language);
            let (look, ink) = if nth == 0 && due.is_some() {
                (Look::Primary, c.on_accent)
            } else {
                (Look::Plain, c.text)
            };
            let chip = smooth::press(c, look, code(line.clone(), ink))
                .padding([6.0, GAP])
                .on_press(send(Event::Do(line)));
            lines = lines.push(explained(c, chip, words, Position::Top));
        }
        let show = goal.then(|| {
            let name = row![icon(Icon::Flag, c.soft, 16.0), small(w.tree_goal, c.text)];
            smooth::press(c, Look::Quiet, name.spacing(TIGHT + 2.0).align_y(Center))
                .padding([6.0, NEAR])
                .on_press(send(Event::Goal))
        });
        lines.push(show).wrap().vertical_spacing(NEAR).into()
    }

    /// What can be done with the thing that was pressed, beside it.
    fn card_of<'a>(
        &'a self,
        board: &'a Board,
        what: &Who,
        thing: &Thing,
        lie: Lie,
        place: Size,
    ) -> View<'a> {
        let (c, language) = (self.colors(), self.language);
        let offers = board.world.offers(what, board.aim());
        let least = 56.0 + OFFER * offers.len() as f32;
        let tall = least.min(place.height - 2.0 * NEAR);
        let mut list = column![].spacing(2);
        for line in offers {
            let words = column![
                code(line.clone(), c.text),
                small(board.world.about(&line, language), c.soft)
            ];
            list = list.push(
                smooth::press(c, Look::Quiet, words)
                    .padding([5.0, GAP])
                    .width(Fill)
                    .on_press(send(Event::Do(line))),
            );
        }
        let head = row![
            strong(board.world.name_of(what, language), BODY).width(Fill),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever sees a command on a card also reads what it does.
    #[test]
    fn every_command_that_is_offered_is_explained() {
        let lessons = kubatlas_content::Lesson::built_in().into_iter();
        let lessons = lessons.filter_map(|l| l.tree);
        let mut silent = std::collections::BTreeSet::new();
        for tree in lessons.chain(Tree::of_tasks()) {
            let mut board = Board::new(&tree, Language::English).expect("a board");
            for _ in 0..60 {
                let here = &board.world;
                let targets = here.all();
                let cards = targets.iter().flat_map(|t| here.offers(t, &board.goal));
                for line in cards.chain(here.at_hand(&board.goal)) {
                    if here.about(&line, Language::English).is_empty() {
                        silent.insert(line);
                    }
                }
                board.next(Language::English);
                board.show();
                board.enter();
            }
        }
        assert!(silent.is_empty(), "{silent:#?}");
    }
}
