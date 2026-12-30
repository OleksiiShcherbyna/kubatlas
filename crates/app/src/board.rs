//! The living tree of a lesson on Git: what is typed under it happens in it. The small Git is in
//! `kubatlas-tree`; here it gets its looks, its movement and its words.

mod workshop;

pub use workshop::Stand;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Cache, Frame, Geometry, LineDash, Path, Text};
use iced::widget::{
    canvas as drawn, container, markdown, opaque, pin, responsive, row, scrollable, space, stack,
    text_input,
};
use iced::{
    Center, Color, Event as Happening, Fill, Point, Rectangle, Renderer, Size, Task, Theme, Vector,
    mouse, padding,
};
use kubatlas_content::Language;
use kubatlas_content::lesson::Tree;
use kubatlas_tree::{Flag, Mark, Oops, Plan, Repo, Said, Shelf, Sort, Target, Told};

use crate::app::{App, Message};
use crate::icon::{Icon, icon};
use crate::map::{pick, said};
use crate::scene::line;
use crate::smooth::{self, Glide, frame};
use crate::theme::{self, BODY, Colors, GAP, LARGE, Look, NEAR, ROOM, SMALL, TIGHT};
use crate::view::{View, press_with, small, strong, text, width_in};

const FIELD: &str = "tree-command";
/// How long something is on its way: long enough to see where it goes.
const GOING: Duration = Duration::from_millis(560);
const ROUND: f32 = 20.0;
/// From one commit to the next.
const PITCH: f32 = 96.0;
const EDGE: f32 = 18.0;
/// The middle of the first commit; a name on it is wider than itself.
const LEFT: f32 = 54.0;
/// How tall a name on a commit is, and from one to the next.
const SIGN: f32 = 22.0;
const SIGNS: f32 = 26.0;
const TITLE: f32 = 26.0;
const PAPER: Size = Size::new(164.0, 46.0);
/// So many lines of an answer are shown; the rest is said by a number.
const LINES: usize = 12;
/// So many commands stay in the terminal.
const STORY: usize = 40;
/// How large and how small the tree gets to fill its place.
const LARGEST: f32 = 1.5;
const SMALLEST: f32 = 0.45;
/// The goal is always in sight, but smaller.
const GOAL: f32 = 0.66;
/// A hand is never quite still: from here on something is carried.
const CARRIED: f32 = 6.0;
/// The card with what can be done.
const CARD: f32 = 330.0;
const OFFER: f32 = 52.0;

#[derive(Debug, Clone)]
pub enum Event {
    Type(String),
    Enter,
    Undo,
    /// The step from its beginning.
    Again,
    /// Something on the board was pressed, or the ground beside it.
    Pick(Option<Target>),
    /// A command that was pressed or carried instead of typed.
    Do(String),
    /// The goal goes out of the way, and comes back.
    Goal,
    /// The list of the lessons instead of the task.
    List,
    /// The words of the lesson instead of the tree.
    Words,
    /// Writes the next command into the line.
    Show,
    Next,
}

#[derive(Debug)]
pub struct Board {
    tree: Tree,
    repo: Repo,
    /// As it was when the step began.
    begun: Repo,
    goal: Repo,
    /// The number of steps means: all of them are done.
    step: usize,
    done: bool,
    /// What was before each command that changed something, and the command.
    back: Vec<(Repo, String)>,
    typed: String,
    last: Option<(String, Result<Said, Oops>)>,
    /// Everything that was typed, for the terminal.
    story: Vec<(String, Result<Said, Oops>)>,
    picked: Option<Target>,
    /// The goal was put away.
    hidden: bool,
    listed: bool,
    words: bool,
    /// Everything was done once, whatever is played afterwards.
    pub won: bool,
    reading: Vec<markdown::Item>,
    /// Room for everything that is to come, so that nothing jumps.
    room: Size,
}

fn lines(all: &[String]) -> impl Iterator<Item = &str> {
    all.iter().map(String::as_str)
}

impl Board {
    /// Nothing if the beginning cannot be made, which a test rules out.
    pub fn new(tree: &Tree, language: Language) -> Option<Self> {
        let repo = Repo::begin(lines(&tree.start)).ok()?;
        let mut room = Size::ZERO;
        let mut grow = |repo: &Repo| {
            let size = Scene::of(repo, theme::colors(true), language, 0.0).size;
            room = Size::new(room.width.max(size.width), room.height.max(size.height));
        };
        grow(&repo);
        let mut to_be = repo.clone();
        for step in &tree.steps {
            to_be.meanwhile(lines(&step.meanwhile)).ok()?;
            for line in &step.way {
                to_be.run(line).ok()?;
                grow(&to_be);
            }
        }
        let mut board = Self {
            tree: tree.clone(),
            begun: repo.clone(),
            goal: repo.clone(),
            repo,
            step: 0,
            done: false,
            back: Vec::new(),
            typed: String::new(),
            last: None,
            story: Vec::new(),
            picked: None,
            hidden: false,
            listed: false,
            words: false,
            won: false,
            reading: Vec::new(),
            room,
        };
        board.begin(language);
        Some(board)
    }

    /// Goes to the step that is chosen.
    fn begin(&mut self, language: Language) {
        self.done = false;
        self.picked = None;
        self.back.clear();
        self.last = None;
        self.typed.clear();
        if let Some(step) = self.tree.steps.get(self.step) {
            // The beginnings of all steps are proved by a test.
            let _ = self.repo.meanwhile(lines(&step.meanwhile));
            self.goal = self.repo.clone();
            for line in &step.way {
                let _ = self.goal.run(line);
            }
        }
        self.begun = self.repo.clone();
        self.read(language);
    }

    /// The words of the step, in the language of the window.
    pub fn read(&mut self, language: Language) {
        let words = match self.tree.steps.get(self.step) {
            Some(step) => step.words(language),
            None => pick(
                language,
                [
                    "All done. The tree is yours now: try whatever you like, nothing can break here.",
                    "Усе зроблено. Тепер дерево ваше: пробуйте що завгодно, тут нічого не зламати.",
                    "Всё сделано. Теперь дерево ваше: пробуйте что угодно, здесь ничего не сломать.",
                ],
            ),
        };
        self.reading = markdown::parse(&crate::app::apart(words)).collect();
    }

    fn enter(&mut self) {
        let line = std::mem::take(&mut self.typed);
        let line = line.trim();
        let line = line.strip_prefix("$ ").unwrap_or(line);
        if line.is_empty() {
            return;
        }
        self.picked = None;
        let before = self.repo.clone();
        let answer = self.repo.run(line);
        if self.repo != before {
            self.back.push((before, line.to_owned()));
        }
        self.last = Some((line.to_owned(), answer.clone()));
        self.story.push((line.to_owned(), answer));
        if self.story.len() > STORY {
            drop(self.story.remove(0));
        }
        self.look();
    }

    /// Whether anything was done at all.
    pub fn touched(&self) -> bool {
        !self.story.is_empty()
    }

    /// Whether this was the last step.
    fn at_the_end(&self) -> bool {
        self.step + 1 >= self.tree.steps.len()
    }

    /// Whether the step is done.
    fn look(&mut self) {
        self.done = self.step < self.tree.steps.len() && self.repo.like(&self.goal);
        self.won |= self.done && self.at_the_end();
    }

    /// The next command on the way that is known to lead there. Who took another one goes back.
    fn show(&mut self) {
        let Some(step) = self.tree.steps.get(self.step).filter(|_| !self.done) else {
            return;
        };
        self.picked = None;
        let way: Vec<&String> = step.way.iter().filter(|l| *l != "./test.sh").collect();
        let gone = self.back.iter().map(|(_, line)| line);
        let on_it = gone.clone().zip(&way).all(|(a, b)| a == *b);
        if !on_it || self.back.len() >= way.len() {
            self.repo = self.begun.clone();
            self.back.clear();
            self.last = None;
        }
        self.typed = way
            .get(self.back.len())
            .map_or(String::new(), |l| (*l).clone());
    }

    fn next(&mut self, language: Language) {
        if !self.done {
            return;
        }
        // Whoever took a longer way has other numbers, and the words of the steps name some.
        if self.repo.commits.len() != self.goal.commits.len() {
            self.repo = self.goal.clone();
        }
        self.step += 1;
        self.begin(language);
    }

    pub fn update(&mut self, event: Event, language: Language) -> Task<Message> {
        match event {
            Event::Type(line) => {
                self.typed = line;
                return Task::none();
            }
            Event::Enter if self.typed.trim().is_empty() => self.next(language),
            Event::Enter => self.enter(),
            Event::Undo => {
                if let Some((before, _)) = self.back.pop() {
                    self.repo = before;
                    self.last = None;
                    self.picked = None;
                    self.look();
                }
            }
            Event::Pick(what) => {
                self.picked = what.filter(|w| self.picked.as_ref() != Some(w));
                return Task::none();
            }
            Event::Do(line) => {
                self.typed = line;
                self.enter();
            }
            Event::List => {
                self.listed = !self.listed;
                return Task::none();
            }
            Event::Words => {
                self.words = !self.words;
                self.picked = None;
                return Task::none();
            }
            Event::Again => {
                self.repo = self.begun.clone();
                self.back.clear();
                self.last = None;
                self.picked = None;
                self.look();
            }
            Event::Goal => {
                self.hidden = !self.hidden;
                return Task::none();
            }
            Event::Show => self.show(),
            Event::Next => self.next(language),
        }
        // The next command is written at once, with the cursor behind what stands there.
        iced::widget::operation::focus(FIELD)
            .chain(iced::widget::operation::move_cursor_to_end(FIELD))
    }
}

/// What a thing on the board looks like.
#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Commit {
        name: String,
        sort: Sort,
        lost: bool,
        mark: Option<Mark>,
    },
    Head,
    Branch {
        name: String,
        here: bool,
    },
    Remote(String),
    Tag(String),
    Paper {
        name: String,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct Thing {
    key: String,
    /// Where it comes from when it is new: the first of these that is there.
    from: Vec<String>,
    at: Point,
    shape: Shape,
    edge: Color,
    area: Color,
    /// What a hand has hold of here.
    who: Target,
    /// What it says when the pointer is on it.
    note: String,
}

impl Thing {
    /// The place it takes.
    fn area(&self) -> Rectangle {
        let signed =
            |words: &str, font| Size::new((width_in(words, SMALL, font) + 14.0).max(30.0), SIGN);
        let size = match &self.shape {
            Shape::Commit { .. } => Size::new(2.0 * ROUND, 2.0 * ROUND),
            Shape::Paper { .. } => PAPER,
            Shape::Head => signed("HEAD", theme::STRONG),
            Shape::Branch { name, .. } => signed(name, theme::STRONG),
            Shape::Remote(name) | Shape::Tag(name) => signed(name, theme::TEXT),
        };
        let half = Vector::new(size.width / 2.0, size.height / 2.0);
        Rectangle::new(self.at - half, size)
    }

    /// Signs lie on papers, and papers on commits.
    fn layer(&self) -> u8 {
        match self.shape {
            Shape::Commit { .. } => 0,
            Shape::Paper { .. } => 1,
            _ => 2,
        }
    }
}

/// A line from a commit to the one before it.
#[derive(Debug, Clone, PartialEq)]
struct Way {
    from: String,
    to: String,
    lost: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Scene {
    things: Vec<Thing>,
    ways: Vec<Way>,
    titles: Vec<(Point, String)>,
    /// Where a line parts the server from the repository.
    parted: Option<f32>,
    /// Where the three places for files end, and how wide each of them is.
    shelves: Option<(f32, f32)>,
    size: Size,
}

impl Scene {
    fn of(repo: &Repo, c: Colors, language: Language, room: f32) -> Self {
        let say = |all| pick(language, all).to_owned();
        let mut scene = Self::default();
        let mut top = ROOM;
        if let Some(files) = &repo.files {
            let names = [
                say(["Folder", "Тека", "Папка"]),
                say(["Index", "Індекс", "Индекс"]),
                say(["Last commit", "Останній коміт", "Последний коммит"]),
            ];
            let last = repo.commits.get(repo.at());
            let last = last.map(|l| l.files.clone()).unwrap_or_default();
            top = scene.papers(
                repo,
                [&files.folder, &files.index, &last],
                names,
                c,
                room,
                top,
            );
        }
        let plan = Plan::of(repo);
        let server = Plan::server(repo);
        let across = plan
            .columns()
            .max(server.as_ref().map_or(0, Plan::columns))
            .max(1);
        let sides = LEFT + ROUND + EDGE;
        let pitch = ((room - sides) / (across.max(2) - 1) as f32).clamp(PITCH - 8.0, PITCH);
        if server.is_some() || repo.files.is_some() {
            let name = say(["Your repository", "Ваш репозиторій", "Ваш репозиторий"]);
            scene.titles.push((Point::new(EDGE, top + 10.0), name));
            top += TITLE;
        }
        top = scene.tree(&plan, 'c', c, pitch, top);
        if let Some(server) = &server {
            scene.parted = Some(top);
            top += GAP;
            let name = say(["Server (origin)", "Сервер (origin)", "Сервер (origin)"]);
            scene.titles.push((Point::new(EDGE, top + 10.0), name));
            top = scene.tree(server, 's', c, pitch, top + TITLE);
        }
        let wide = sides + pitch * (across - 1) as f32;
        let papers = 3.0 * PAPER.width + 24.0 + 2.0 * EDGE;
        let least = if repo.files.is_some() { papers } else { 0.0 };
        scene.size = Size::new(wide.max(room).max(least), top);
        scene
    }

    /// The three places, side by side. The same text has the same colour everywhere.
    fn papers(
        &mut self,
        repo: &Repo,
        shelves: [&Shelf; 3],
        names: [String; 3],
        c: Colors,
        room: f32,
        top: f32,
    ) -> f32 {
        let across = (room - 2.0 * EDGE).max(3.0 * PAPER.width + 24.0) / 3.0;
        let open = repo.clash.as_ref().map(|c| &c.files);
        let mut files: Vec<&String> = shelves.iter().flat_map(|s| s.keys()).collect();
        files.sort();
        files.dedup();
        for (nth, name) in names.into_iter().enumerate() {
            let at = Point::new(EDGE + across * nth as f32, top + 10.0);
            self.titles.push((at, name));
        }
        for (line, file) in files.iter().enumerate() {
            let past = repo.commits.iter().filter_map(|it| it.files.get(*file));
            let now = [2, 1, 0].into_iter().filter_map(|i| shelves[i].get(*file));
            let mut texts: Vec<&String> = Vec::new();
            for text in past.chain(now) {
                if !texts.contains(&text) {
                    texts.push(text);
                }
            }
            for (nth, shelf) in shelves.iter().enumerate() {
                let Some(text) = shelf.get(*file) else {
                    continue;
                };
                let tone = texts.iter().position(|t| *t == text).unwrap_or(0);
                let key = |place: usize| format!("f{place}:{file}:{text}");
                let from = match nth {
                    0 => vec![key(1), key(2)],
                    1 => vec![key(0), key(2)],
                    _ => vec![key(1)],
                };
                let x = EDGE + across * nth as f32 + PAPER.width / 2.0;
                let y = top + TITLE + PAPER.height / 2.0 + (PAPER.height + NEAR) * line as f32;
                // Where Git asks, both answers stand on the paper.
                let asked = open.and_then(|o| o.get(*file)).filter(|_| nth == 0);
                let asked = asked.filter(|_| text.contains("<<<<<<<"));
                let words = match asked {
                    Some((ours, theirs)) => {
                        let theirs = theirs.trim().rsplit(' ').next().unwrap_or_default();
                        format!("{} ? {theirs}", ours.trim())
                    }
                    None => text.lines().last().unwrap_or_default().to_owned(),
                };
                let (edge, area) = if asked.is_some() {
                    (c.signs[2].bar, c.signs[2].fill)
                } else {
                    (c.track(tone), c.area(tone))
                };
                self.things.push(Thing {
                    key: key(nth),
                    from,
                    at: Point::new(x, y),
                    shape: Shape::Paper {
                        name: (*file).clone(),
                        text: words,
                    },
                    edge,
                    area,
                    who: Target::Paper {
                        place: nth,
                        name: (*file).clone(),
                    },
                    note: String::new(),
                });
            }
        }
        let end = top + TITLE + (PAPER.height + NEAR) * files.len().max(1) as f32 + ROOM;
        self.shelves = Some((end, across));
        end
    }

    /// One tree below `top`. Says where it ends.
    fn tree(&mut self, plan: &Plan, side: char, c: Colors, pitch: f32, top: f32) -> f32 {
        let other = if side == 'c' { 's' } else { 'c' };
        let lane_of = |at: usize| plan.node(at).map_or(0, |n| n.lane);
        let head = |flag: &Flag| matches!(flag, Flag::Head);
        // Every lane is as tall as the names on its commits need.
        let mut middle = Vec::new();
        let mut y = top;
        for lane in 0..plan.lanes().max(1) {
            let here = plan.flags.iter().filter(|(at, _)| lane_of(*at) == lane);
            let above = here.clone().any(|(_, f)| head(f));
            let mut below = BTreeMap::new();
            for (at, _) in here.filter(|(_, f)| !head(f)) {
                *below.entry(at).or_insert(0_usize) += 1;
            }
            let below = below.values().max().copied().unwrap_or(0);
            y += if above { SIGNS + 4.0 } else { 0.0 } + ROUND;
            middle.push(y);
            y += ROUND + if below > 0 { 6.0 } else { 0.0 } + SIGNS * below as f32 + GAP;
        }
        let place = |at: usize| {
            let (column, lane) = plan.node(at).map_or((0, 0), |n| (n.column, n.lane));
            let x = LEFT + pitch * column as f32;
            Point::new(x, middle.get(lane).copied().unwrap_or(top))
        };
        for node in &plan.nodes {
            let at = place(node.commit);
            let key = |side: char| format!("{side}{}", node.commit);
            // A copy leaves the one it was made from, and what is fetched comes from the server.
            let mut from = vec![key(other)];
            if let Some(origin) = node.origin {
                from.push(format!("{side}{origin}"));
            }
            from.extend(node.parents.iter().map(|p| format!("{side}{p}")));
            let (edge, area) = match node.mark {
                Some(Mark::Good) => (c.signs[0].bar, c.signs[0].fill),
                Some(Mark::Bad) => (c.signs[2].bar, c.signs[2].fill),
                None if node.lost => (c.mark, c.side),
                None => (c.track(node.tone), c.area(node.tone)),
            };
            self.things.push(Thing {
                key: key(side),
                from,
                at,
                shape: Shape::Commit {
                    name: node.name.clone(),
                    sort: node.sort,
                    lost: node.lost,
                    mark: node.mark,
                },
                edge,
                area,
                who: if side == 'c' {
                    Target::Commit(node.commit)
                } else {
                    Target::Server(String::new())
                },
                note: node.message.clone(),
            });
            for parent in node.parents.iter().filter(|p| plan.node(**p).is_some()) {
                self.ways.push(Way {
                    from: format!("{side}{parent}"),
                    to: key(side),
                    lost: node.lost,
                });
            }
        }
        let mut stacked: BTreeMap<usize, usize> = BTreeMap::new();
        for (commit, flag) in &plan.flags {
            let at = place(*commit);
            let mut from = Vec::new();
            let who = match flag {
                Flag::Head => Target::Head,
                Flag::Branch { name, .. } if side == 's' => Target::Server(name.clone()),
                Flag::Branch { name, .. } => Target::Branch(name.clone()),
                Flag::Remote { name, .. } => {
                    Target::Remote(name.strip_prefix("origin/").unwrap_or(name).to_owned())
                }
                Flag::Tag(name) => Target::Tag(name.clone()),
            };
            let (key, shape, edge, area) = match flag {
                Flag::Head => ("head".to_owned(), Shape::Head, c.text, c.text),
                Flag::Branch { name, tone, here } => {
                    let (name, here) = (name.clone(), *here);
                    let key = format!("{side}b:{name}");
                    let area = if here { c.area(*tone) } else { c.ground };
                    (key, Shape::Branch { name, here }, c.track(*tone), area)
                }
                Flag::Remote { name, tone } => {
                    let short = name.strip_prefix("origin/").unwrap_or(name);
                    from.push(format!("sb:{short}"));
                    let shape = Shape::Remote(name.clone());
                    (format!("r:{name}"), shape, c.track(*tone), c.side)
                }
                Flag::Tag(name) => (
                    format!("t:{name}"),
                    Shape::Tag(name.clone()),
                    c.soft,
                    c.raised,
                ),
            };
            from.push(format!("{side}{commit}"));
            let y = if head(flag) {
                at.y - ROUND - 4.0 - SIGN / 2.0
            } else {
                let nth = stacked.entry(*commit).or_default();
                *nth += 1;
                at.y + ROUND + 6.0 + SIGN / 2.0 + SIGNS * (*nth - 1) as f32
            };
            self.things.push(Thing {
                key,
                from,
                at: Point::new(at.x, y),
                shape,
                edge,
                area,
                who,
                note: String::new(),
            });
        }
        y
    }
}

/// Something on its way to its place, or going away.
struct Moving {
    thing: Thing,
    x: Glide<f32>,
    y: Glide<f32>,
    grown: Glide<f32>,
    edge: Glide<Color>,
    area: Glide<Color>,
    leaves: bool,
}

impl Moving {
    fn new(thing: &Thing, from: Option<Point>, grown: f32) -> Self {
        let from = from.unwrap_or(thing.at);
        Self {
            thing: thing.clone(),
            x: Glide::at(from.x),
            y: Glide::at(from.y),
            grown: Glide::at(grown),
            edge: Glide::at(thing.edge),
            area: Glide::at(thing.area),
            leaves: false,
        }
    }

    fn at(&self) -> Point {
        Point::new(self.x.get(self.thing.at.x), self.y.get(self.thing.at.y))
    }

    fn step(&mut self, now: Instant) -> bool {
        let there = if self.leaves { 0.0 } else { 1.0 };
        let moves = [
            self.x.step(self.thing.at.x, now, GOING),
            self.y.step(self.thing.at.y, now, GOING),
            self.grown.step(there, now, GOING),
            self.edge.step(self.thing.edge, now, GOING),
            self.area.step(self.thing.area, now, GOING),
        ];
        moves.contains(&true)
    }
}

/// How the scene lies in its place: how large, and where it begins.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lie {
    scale: f32,
    at: Vector,
}

impl Lie {
    /// `natural` is what it needs. It fills the place, but never gets larger than `most`.
    fn of(natural: Size, place: Size, most: f32) -> Self {
        let wide = place.width / natural.width.max(1.0);
        let tall = place.height / natural.height.max(1.0);
        let scale = wide.min(tall).clamp(SMALLEST, most.max(SMALLEST));
        let left = (place.width - natural.width * scale) / 2.0;
        let top = (place.height - natural.height * scale) / 2.0;
        Self {
            scale,
            at: Vector::new(left.max(0.0), top.max(0.0)),
        }
    }

    fn back(self, at: Point) -> Point {
        let at = at - self.at;
        Point::new(at.x / self.scale, at.y / self.scale)
    }

    fn on(self, frame: &mut Frame) {
        frame.translate(self.at);
        frame.scale(self.scale);
    }
}

/// What the hand has hold of.
struct Held {
    thing: Thing,
    since: Point,
    /// It has left its place.
    carried: bool,
}

#[derive(Default)]
struct State {
    moving: BTreeMap<String, Moving>,
    known: Option<(Scene, Colors)>,
    /// What the pointer is on, by its key.
    over: Option<String>,
    held: Option<Held>,
    /// The place of the last frame. Where it changes, nothing glides.
    place: Size,
    scale: Glide<f32>,
    left: Glide<f32>,
    top: Glide<f32>,
    /// Something moved in the last frame, so this one shows where it arrived.
    going: bool,
    picture: Cache,
}

struct Chart<'a> {
    scene: Scene,
    c: Colors,
    natural: Size,
    most: f32,
    /// The repository a hand works on. The goal has none, it is only looked at.
    live: Option<&'a Repo>,
    picked: Option<Target>,
}

fn middle(content: &str, at: Point, bold: bool, color: Color) -> Text {
    Text {
        align_x: iced::advanced::text::Alignment::Center,
        ..said(content.to_owned(), at, SMALL, bold, color)
    }
}

/// The words of a sign on an area of its own, as wide as they need.
fn sign(frame: &mut Frame, at: Point, words: &str, bold: bool, paint: [Color; 3], dashed: bool) {
    let [edge, area, ink] = paint;
    let font = if bold { theme::STRONG } else { theme::TEXT };
    let wide = (width_in(words, SMALL, font) + 14.0).max(30.0);
    let corner = Point::new(at.x - wide / 2.0, at.y - SIGN / 2.0);
    let body = Path::rounded_rectangle(corner, Size::new(wide, SIGN), theme::RADIUS.into());
    frame.fill(&body, area);
    let mut stroke = line(edge, 1.4);
    if dashed {
        stroke.line_dash = LineDash {
            segments: &[4.0, 3.0],
            offset: 0,
        };
    }
    frame.stroke(&body, stroke);
    frame.fill_text(middle(words, at, bold, ink));
}

impl Chart<'_> {
    fn draw_thing(&self, frame: &mut Frame, one: &Moving) {
        let c = self.c;
        let share = one.grown.get(1.0).clamp(0.0, 1.0);
        let fade = |color: Color| color.scale_alpha(share);
        let (edge, area) = (one.edge.get(one.thing.edge), one.area.get(one.thing.area));
        let (edge, area) = (fade(edge), fade(area));
        let at = one.at();
        match &one.thing.shape {
            Shape::Commit {
                name,
                sort,
                lost,
                mark,
            } => {
                let round = ROUND * (0.4 + 0.6 * share);
                let body = Path::circle(at, round);
                frame.fill(&body, fade(c.side));
                frame.fill(&body, area);
                let mut stroke = line(edge, 2.0);
                if *lost {
                    stroke.line_dash = LineDash {
                        segments: &[4.0, 4.0],
                        offset: 0,
                    };
                }
                frame.stroke(&body, stroke);
                // Two lines come together in it.
                if *sort == Sort::Merge {
                    frame.stroke(&Path::circle(at, round - 4.0), line(edge, 1.0));
                }
                let ink = if *lost && mark.is_none() {
                    c.soft
                } else {
                    c.on_accent
                };
                frame.fill_text(middle(name, at, true, fade(ink)));
                // Not by the colour alone.
                if let Some(mark) = mark {
                    let words = if *mark == Mark::Good { "✓" } else { "×" };
                    let at = at + Vector::new(ROUND - 2.0, -ROUND + 2.0);
                    frame.fill(&Path::circle(at, 8.0), edge);
                    frame.fill_text(middle(words, at, true, fade(c.on_accent)));
                }
            }
            Shape::Head => sign(frame, at, "HEAD", true, [edge, area, fade(c.ground)], false),
            Shape::Branch { name, here } => {
                let ink = if *here { c.on_accent } else { c.text };
                sign(frame, at, name, *here, [edge, area, fade(ink)], false);
            }
            Shape::Remote(name) => sign(frame, at, name, false, [edge, area, fade(c.text)], true),
            Shape::Tag(name) => sign(frame, at, name, false, [edge, area, fade(c.text)], false),
            Shape::Paper { name, text } => {
                let corner = at - Vector::new(PAPER.width / 2.0, PAPER.height / 2.0);
                // A corner is folded, as of a sheet.
                let fold = 10.0;
                let (right, low) = (corner.x + PAPER.width, corner.y + PAPER.height);
                let body = Path::new(|p| {
                    p.move_to(corner);
                    p.line_to(Point::new(right - fold, corner.y));
                    p.line_to(Point::new(right, corner.y + fold));
                    p.line_to(Point::new(right, low));
                    p.line_to(Point::new(corner.x, low));
                    p.close();
                });
                frame.fill(&body, area);
                frame.stroke(&body, line(edge, 1.4));
                let turned = Path::new(|p| {
                    p.move_to(Point::new(right - fold, corner.y));
                    p.line_to(Point::new(right - fold, corner.y + fold));
                    p.line_to(Point::new(right, corner.y + fold));
                });
                frame.stroke(&turned, line(edge, 1.4));
                let at = corner + Vector::new(10.0, 14.0);
                frame.fill_text(said(name.clone(), at, SMALL, true, fade(c.on_accent)));
                let words = Text {
                    font: theme::CODE,
                    ..said(
                        text.clone(),
                        at + Vector::new(0.0, 18.0),
                        SMALL - 1.0,
                        false,
                        fade(c.on_accent),
                    )
                };
                frame.fill_text(words);
            }
        }
    }

    fn picture(&self, frame: &mut Frame, state: &State) {
        let c = self.c;
        for (at, words) in &self.scene.titles {
            frame.fill_text(said(words.clone(), *at, SMALL, true, c.soft));
        }
        if let Some(y) = self.scene.parted {
            let end = Point::new(self.scene.size.width - EDGE, y);
            frame.stroke(&Path::line(Point::new(EDGE, y), end), line(c.line, 1.0));
        }
        // Before the first frame everything simply stands where it belongs.
        let rest: Vec<Moving> = if state.known.is_none() {
            let things = self.scene.things.iter();
            things.map(|t| Moving::new(t, None, 1.0)).collect()
        } else {
            Vec::new()
        };
        let all: BTreeMap<&str, &Moving> = state
            .moving
            .values()
            .chain(&rest)
            .map(|one| (one.thing.key.as_str(), one))
            .collect();
        for way in &self.scene.ways {
            let (Some(from), Some(to)) = (all.get(way.from.as_str()), all.get(way.to.as_str()))
            else {
                continue;
            };
            let share = to.grown.get(1.0).min(from.grown.get(1.0));
            let color = if way.lost {
                c.mark
            } else {
                to.edge.get(to.thing.edge)
            };
            let mut stroke = line(color.scale_alpha(share), 2.0);
            if way.lost {
                stroke.line_dash = LineDash {
                    segments: &[4.0, 4.0],
                    offset: 0,
                };
            }
            let (a, b) = (from.at(), to.at());
            let half = Vector::new((b.x - a.x) / 2.0, 0.0);
            let path = Path::new(|p| {
                p.move_to(a);
                p.bezier_curve_to(a + half, b - half, b);
            });
            frame.stroke(&path, stroke);
        }
        // What leaves lies under what comes.
        let mut order: Vec<&Moving> = all.into_values().collect();
        order.sort_by_key(|one| (one.thing.layer(), !one.leaves));
        for one in order {
            self.draw_thing(frame, one);
        }
    }

    /// Where the scene lies in the end.
    fn lie(&self, place: Size) -> Lie {
        Lie::of(self.natural, place, self.most)
    }

    /// Where it lies just now, on the way there.
    fn lies(&self, state: &State, place: Size) -> Lie {
        let end = self.lie(place);
        Lie {
            scale: state.scale.get(end.scale),
            at: Vector::new(state.left.get(end.at.x), state.top.get(end.at.y)),
        }
    }

    fn find(&self, at: Point, near: f32) -> Option<&Thing> {
        let here = self.scene.things.iter();
        let here = here.filter(|t| t.area().expand(near).contains(at));
        here.max_by_key(|t| t.layer())
    }

    /// The command for letting something go here, and the thing it falls on.
    fn falls(&self, what: &Thing, at: Point) -> Option<(String, Option<&Thing>)> {
        let repo = self.live?;
        let under = self.find(at, 10.0).filter(|t| t.key != what.key);
        if let Some(under) = under
            && let Some(line) = repo.carried(&what.who, &under.who)
        {
            return Some((line, Some(under)));
        }
        // Not everything has to be hit: the server and the three places are large.
        let ground = match (self.scene.parted, self.scene.shelves) {
            (Some(y), _) if at.y > y => Target::Server(String::new()),
            (_, Some((end, across))) if at.y < end => Target::Paper {
                place: (((at.x - EDGE) / across).max(0.0) as usize).min(2),
                name: String::new(),
            },
            _ => return None,
        };
        repo.carried(&what.who, &ground).map(|line| (line, None))
    }

    /// A ring around something.
    fn ring(&self, frame: &mut Frame, thing: &Thing, color: Color, dashed: bool) {
        let area = thing.area().expand(5.0);
        let path = if matches!(thing.shape, Shape::Commit { .. }) {
            Path::circle(thing.at, ROUND + 5.0)
        } else {
            Path::rounded_rectangle(area.position(), area.size(), (theme::RADIUS + 3.0).into())
        };
        let mut stroke = line(color, 2.0);
        if dashed {
            stroke.line_dash = LineDash {
                segments: &[3.0, 4.0],
                offset: 0,
            };
        }
        frame.stroke(&path, stroke);
    }

    /// Words on a plate of their own, beside `at` and inside the place.
    fn plate(&self, frame: &mut Frame, lie: Lie, at: Point, words: &str, shell: bool) {
        let bounds = frame.size();
        let (font, size) = if shell {
            (theme::CODE, 14.0)
        } else {
            (theme::TEXT, SMALL)
        };
        let wide = width_in(words, size, font) + 24.0;
        let at = Point::new(at.x * lie.scale + lie.at.x, at.y * lie.scale + lie.at.y);
        let far = ROUND * lie.scale + 22.0;
        let last = (bounds.width - wide / 2.0 - 4.0).max(wide / 2.0 + 4.0);
        let x = at.x.clamp(wide / 2.0 + 4.0, last);
        // A hand hides what lies below it.
        let y = if (shell && at.y - far > 18.0) || at.y + far + 18.0 > bounds.height {
            at.y - far
        } else {
            at.y + far
        };
        let corner = Point::new(x - wide / 2.0, y - 15.0);
        let body = Path::rounded_rectangle(corner, Size::new(wide, 30.0), theme::RADIUS.into());
        let (back, ink) = if shell {
            (theme::TERMINAL, theme::DARK.text)
        } else {
            (self.c.text, self.c.ground)
        };
        frame.fill(&body, back);
        frame.fill_text(Text {
            size: size.into(),
            font,
            ..middle(words, Point::new(x, y), false, ink)
        });
    }

    /// A frame is due: everything goes on its way.
    fn step(&self, state: &mut State, now: Instant, place: Size) -> bool {
        let here = (&self.scene, &self.c);
        let same = state.known.as_ref().is_some_and(|(s, c)| (s, c) == here);
        if !same {
            let first = state.known.is_none();
            for one in state.moving.values_mut() {
                one.leaves = true;
            }
            for thing in &self.scene.things {
                if let Some(one) = state.moving.get_mut(&thing.key) {
                    one.thing = thing.clone();
                    one.leaves = false;
                    continue;
                }
                let from = thing.from.iter().find_map(|key| state.moving.get(key));
                let from = from.map(Moving::at);
                let grown = if first { 1.0 } else { 0.0 };
                let new = Moving::new(thing, from, grown);
                state.moving.insert(thing.key.clone(), new);
            }
            state.known = Some((self.scene.clone(), self.c));
        }
        let lie = self.lie(place);
        if state.place != place {
            state.place = place;
            (state.scale, state.left, state.top) = <_>::default();
        }
        let mut moves = [
            state.scale.step(lie.scale, now, GOING),
            state.left.step(lie.at.x, now, GOING),
            state.top.step(lie.at.y, now, GOING),
        ]
        .contains(&true);
        for one in state.moving.values_mut() {
            moves |= one.step(now);
        }
        state
            .moving
            .retain(|_, one| !one.leaves || one.grown.get(0.0) > 0.0);
        if moves || state.going || !same {
            state.picture.clear();
        }
        state.going = moves;
        moves
    }
}

impl canvas::Program<Message> for Chart<'_> {
    type State = State;

    fn update(
        &self,
        state: &mut State,
        event: &Happening,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Some(now) = frame(event) {
            let moves = self.step(state, now, bounds.size());
            return moves.then(canvas::Action::request_redraw);
        }
        self.live?;
        let Happening::Mouse(event) = event else {
            return None;
        };
        let send = |event| {
            let message = Message::Lesson(crate::book::Event::Board(event));
            Some(canvas::Action::publish(message).and_capture())
        };
        let lie = self.lies(state, bounds.size());
        let inside = cursor.position_in(bounds).map(|at| lie.back(at));
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let at = inside?;
                let Some(thing) = self.find(at, 2.0) else {
                    return self.picked.as_ref().and_then(|_| send(Event::Pick(None)));
                };
                state.held = Some(Held {
                    thing: thing.clone(),
                    since: at,
                    carried: false,
                });
                Some(canvas::Action::request_redraw().and_capture())
            }
            mouse::Event::CursorMoved { .. } => {
                if let Some(held) = &mut state.held {
                    let far = inside.is_some_and(|at| at.distance(held.since) > CARRIED);
                    held.carried |= far;
                    return Some(canvas::Action::request_redraw().and_capture());
                }
                let over = inside.and_then(|at| self.find(at, 2.0));
                let over = over.map(|t| t.key.clone());
                (over != state.over).then(|| {
                    state.over = over;
                    canvas::Action::request_redraw()
                })
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                let held = state.held.take()?;
                if !held.carried {
                    return send(Event::Pick(Some(held.thing.who)));
                }
                let falls = inside.and_then(|at| self.falls(&held.thing, at));
                match falls {
                    Some((line, _)) => send(Event::Do(line)),
                    None => Some(canvas::Action::request_redraw().and_capture()),
                }
            }
            mouse::Event::CursorLeft => {
                state.over = None;
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let lie = self.lies(state, bounds.size());
        let picture = state.picture.draw(renderer, bounds.size(), |frame| {
            lie.on(frame);
            self.picture(frame, state);
        });
        let Some(repo) = self.live else {
            return vec![picture];
        };
        let c = self.c;
        let mut above = Frame::new(renderer, bounds.size());
        let things = self.scene.things.iter();
        let at = cursor.position_in(bounds).map(|at| lie.back(at));
        let held = state.held.as_ref().filter(|h| h.carried);
        if let (Some(held), Some(at)) = (held, at) {
            let falls = self.falls(&held.thing, at);
            above.with_save(|frame| {
                lie.on(frame);
                // Where it may go is shown before it is there.
                for other in things.filter(|t| t.key != held.thing.key) {
                    if repo.carried(&held.thing.who, &other.who).is_some() {
                        self.ring(frame, other, c.mark, true);
                    }
                }
                if let Some((_, Some(onto))) = &falls {
                    self.ring(frame, onto, c.hue.bar, false);
                }
                let mut ghost = held.thing.clone();
                ghost.at = at;
                self.draw_thing(frame, &Moving::new(&ghost, None, 0.92));
            });
            if let Some((line, _)) = falls {
                self.plate(&mut above, lie, at, &format!("$ {line}"), true);
            }
            return vec![picture, above.into_geometry()];
        }
        let over = state.over.as_ref();
        let over = over.and_then(|key| things.clone().find(|t| t.key == *key));
        above.with_save(|frame| {
            lie.on(frame);
            if let Some(over) = over {
                self.ring(frame, over, c.mark, false);
            }
            let picked = self.picked.as_ref();
            for thing in things.filter(|t| Some(&t.who) == picked) {
                self.ring(frame, thing, c.hue.bar, false);
            }
        });
        if let Some(over) = over.filter(|t| !t.note.is_empty() && self.picked.is_none()) {
            self.plate(&mut above, lie, over.at, &over.note, false);
        }
        vec![picture, above.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.live.is_none() || !cursor.is_over(bounds) {
            mouse::Interaction::default()
        } else if state.held.as_ref().is_some_and(|h| h.carried) {
            mouse::Interaction::Grabbing
        } else if state.over.is_some() {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}

/// What happened, in one sentence.
fn told(repo: &Repo, what: &Told, language: Language) -> String {
    let say = |all| pick(language, all).to_owned();
    let name = |at: &usize| repo.name(*at);
    match what {
        Told::Committed { at, on: Some(on) } => say([
            "A new commit {a}. The sign {b} moved along with it.",
            "Новий коміт {a}. Табличка {b} пересунулася разом із ним.",
            "Новый коммит {a}. Табличка {b} передвинулась вместе с ним.",
        ])
        .replace("{a}", &name(at))
        .replace("{b}", on),
        Told::Committed { at, on: None } => say([
            "A new commit {a}, but no branch stands on it. If you leave, only the reflog remembers it.",
            "Новий коміт {a}, але жодна гілка на ньому не стоїть. Підете звідси, і його пам’ятатиме лише reflog.",
            "Новый коммит {a}, но ни одна ветка на нём не стоит. Уйдёте отсюда, и его запомнит только reflog.",
        ])
        .replace("{a}", &name(at)),
        Told::Amended { old, new } => say([
            "{a} was not changed. {b} took its place, and nothing leads to {a} any more.",
            "{a} не змінився. Його місце зайняв {b}, а до {a} більше ніщо не веде.",
            "{a} не изменился. Его место занял {b}, а к {a} больше ничто не ведёт.",
        ])
        .replace("{a}", &name(old))
        .replace("{b}", &name(new)),
        Told::Branched(on) => say([
            "A new sign {a}. No file was copied: a branch is only a name on a commit.",
            "Нова табличка {a}. Жодного файлу не скопійовано: гілка це лише назва на коміті.",
            "Новая табличка {a}. Ни один файл не скопирован: ветка это лишь имя на коммите.",
        ])
        .replace("{a}", on),
        Told::Switched(on) => say([
            "HEAD stands on {a} now. The next commit goes there.",
            "HEAD тепер стоїть на {a}. Наступний коміт потрапить туди.",
            "HEAD теперь стоит на {a}. Следующий коммит попадёт туда.",
        ])
        .replace("{a}", on),
        Told::Detached(at) => say([
            "HEAD stands on the commit {a} itself, on no branch. Look around, then go back to a branch.",
            "HEAD стоїть на самому коміті {a}, без гілки. Роззирніться й поверніться на гілку.",
            "HEAD стоит на самом коммите {a}, без ветки. Осмотритесь и вернитесь на ветку.",
        ])
        .replace("{a}", &name(at)),
        Told::Forward { branch, by } => say([
            "Fast-forward: {a} only moved ahead, commits passed: {b}. No new one was needed.",
            "Fast-forward: {a} просто проїхала вперед, комітів на шляху: {b}. Новий не знадобився.",
            "Fast-forward: {a} просто проехала вперёд, коммитов на пути: {b}. Новый не понадобился.",
        ])
        .replace("{a}", branch)
        .replace("{b}", &by.to_string()),
        Told::Merged { at, from } => say([
            "{a} has two parents: your line and {b}. Both stories are kept.",
            "{a} має двох батьків: вашу лінію і {b}. Обидві історії збережено.",
            "У {a} два родителя: ваша линия и {b}. Обе истории сохранены.",
        ])
        .replace("{a}", &name(at))
        .replace("{b}", from),
        Told::UpToDate => say([
            "Nothing to do: all of that is here already.",
            "Нічого робити: усе це тут уже є.",
            "Делать нечего: всё это здесь уже есть.",
        ]),
        Told::Copied { count, onto } => say([
            "Copied: {b}, one after another onto {a}. The mark ' means a copy: same work, new commit.",
            "Скопійовано: {b}, один за одним на {a}. Риска ' означає копію: та сама робота, новий коміт.",
            "Скопировано: {b}, один за другим на {a}. Штрих ' означает копию: та же работа, новый коммит.",
        ])
        .replace("{a}", &name(onto))
        .replace("{b}", &count.to_string()),
        Told::Moved { to, left: 0 } => say([
            "The sign stands on {a}.",
            "Табличка стоїть на {a}.",
            "Табличка стоит на {a}.",
        ])
        .replace("{a}", &name(to)),
        Told::Moved { to, .. } => say([
            "The sign went back to {a}. What was ahead is pale now, but not deleted.",
            "Табличка повернулася на {a}. Те, що було попереду, зблідло, але не видалене.",
            "Табличка вернулась на {a}. То, что было впереди, побледнело, но не удалено.",
        ])
        .replace("{a}", &name(to)),
        Told::Reverted { old, new } => say([
            "{b} does the opposite of {a}. History grew, nobody lost anything.",
            "{b} робить протилежне до {a}. Історія зросла, ніхто нічого не втратив.",
            "{b} делает противоположное {a}. История выросла, никто ничего не потерял.",
        ])
        .replace("{a}", &name(old))
        .replace("{b}", &name(new)),
        Told::Tagged(tag) => say([
            "The tag {a} will never move, unlike a branch.",
            "Тег {a} ніколи не рухатиметься, на відміну від гілки.",
            "Тег {a} никогда не сдвинется, в отличие от ветки.",
        ])
        .replace("{a}", tag),
        Told::Deleted(it) => say([
            "The sign {a} is gone. The commits themselves are still there.",
            "Таблички {a} більше немає. Самі коміти лишилися.",
            "Таблички {a} больше нет. Сами коммиты остались.",
        ])
        .replace("{a}", it),
        Told::Cloned => say([
            "There is a server now, with the same commits.",
            "Тепер є сервер із тими самими комітами.",
            "Теперь есть сервер с теми же коммитами.",
        ]),
        Told::Fetched(0) => say([
            "The server has nothing new.",
            "На сервері нічого нового.",
            "На сервере ничего нового.",
        ]),
        Told::Fetched(count) => say([
            "Commits brought: {a}. Only origin/… moved, your own branch did not.",
            "Привезено комітів: {a}. Пересунулася лише origin/…, ваша гілка ні.",
            "Привезено коммитов: {a}. Передвинулась только origin/…, ваша ветка нет.",
        ])
        .replace("{a}", &count.to_string()),
        Told::Pushed(count) => say([
            "The server has your work now. Commits sent: {a}.",
            "Тепер ваша робота на сервері. Надіслано комітів: {a}.",
            "Теперь ваша работа на сервере. Отправлено коммитов: {a}.",
        ])
        .replace("{a}", &count.to_string()),
        Told::Staged(0) => say([
            "Nothing new for the index.",
            "Для індексу нічого нового.",
            "Для индекса ничего нового.",
        ]),
        Told::Staged(_) => say([
            "It lies in the index: this is what the next commit will hold.",
            "Лежить в індексі: саме це увійде до наступного коміту.",
            "Лежит в индексе: именно это войдёт в следующий коммит.",
        ]),
        Told::Unstaged(file) => say([
            "{a} is out of the index again. The folder was not touched.",
            "{a} знову поза індексом. Теки це не торкнулося.",
            "{a} снова вне индекса. Папку это не затронуло.",
        ])
        .replace("{a}", file),
        Told::Restored(file) => say([
            "{a} in the folder is as in the index again. What stood there is lost for good.",
            "{a} у теці знову такий, як в індексі. Те, що там було, втрачено назавжди.",
            "{a} в папке снова такой, как в индексе. То, что там было, потеряно навсегда.",
        ])
        .replace("{a}", file),
        Told::Forgotten(file) => say([
            "Git no longer watches {a}.",
            "Git більше не стежить за {a}.",
            "Git больше не следит за {a}.",
        ])
        .replace("{a}", file),
        Told::Written(file) => say([
            "Only the folder changed: {a}. Git takes nothing by itself.",
            "Змінилася лише тека: {a}. Сам Git нічого не бере.",
            "Изменилась только папка: {a}. Сам Git ничего не берёт.",
        ])
        .replace("{a}", file),
        Told::Searching { at, left } => say([
            "Git stands on {a}, in the middle of what is left: {b}. Is it good or bad here?",
            "Git став на {a}, посередині того, що лишилося: {b}. Тут добре чи погано?",
            "Git встал на {a}, посередине того, что осталось: {b}. Здесь хорошо или плохо?",
        ])
        .replace("{a}", &name(at))
        .replace("{b}", &left.to_string()),
        Told::Found(at) => say([
            "{a} is the first one where it is broken.",
            "{a} це перший коміт, на якому зламано.",
            "{a} это первый коммит, на котором сломано.",
        ])
        .replace("{a}", &name(at)),
        Told::SearchOver => say([
            "The search is over, you are back.",
            "Пошук завершено, ви знову там, де були.",
            "Поиск окончен, вы снова там, где были.",
        ]),
        Told::Clashed(file) => say([
            "Both sides have changed {a}. Git does not guess, it asks you: press the red file.",
            "Обидва боки змінили {a}. Git не вгадує, а питає вас: натисніть червоний файл.",
            "Обе стороны изменили {a}. Git не гадает, а спрашивает вас: нажмите красный файл.",
        ])
        .replace("{a}", file),
        Told::Settled(file) => say([
            "{a} has its answer. Now a commit closes the merge.",
            "{a} має відповідь. Тепер злиття завершить коміт.",
            "У {a} есть ответ. Теперь слияние завершит коммит.",
        ])
        .replace("{a}", file),
        Told::Aborted => say([
            "The merge is called off. Everything is as it was before.",
            "Злиття скасовано. Усе так, як було до нього.",
            "Слияние отменено. Всё так, как было до него.",
        ]),
    }
}

/// Why nothing happened, and what helps.
fn oops(what: &Oops, language: Language) -> String {
    let say = |all| pick(language, all).to_owned();
    match what {
        Oops::Unknown(it) => say([
            "The tree does not know {a}. Here only the commands of the lessons work, the rest is for the real terminal.",
            "Дерево не знає {a}. Тут працюють лише команди з уроків, решта для справжнього термінала.",
            "Дерево не знает {a}. Здесь работают только команды из уроков, остальное для настоящего терминала.",
        ])
        .replace("{a}", it),
        Oops::NoSuch(it) => say([
            "There is no {a} here. Check the name: signs and commits are on the board.",
            "Тут немає {a}. Перевірте назву: таблички й коміти видно на дошці.",
            "Здесь нет {a}. Проверьте имя: таблички и коммиты видны на доске.",
        ])
        .replace("{a}", it),
        Oops::Exists(it) => say([
            "{a} is there already. Take another name.",
            "{a} вже є. Візьміть іншу назву.",
            "{a} уже есть. Возьмите другое имя.",
        ])
        .replace("{a}", it),
        Oops::NotMerged(it) => say([
            "The work of {a} is nowhere else. Merge it first, or insist with git branch -D {a}.",
            "Роботи з {a} більше ніде немає. Спершу злийте її або наполяжіть: git branch -D {a}.",
            "Работы из {a} больше нигде нет. Сначала слейте её или настойте: git branch -D {a}.",
        ])
        .replace("{a}", it),
        Oops::StandingOn(it) => say([
            "You are standing on {a}. Go to another branch first.",
            "Ви стоїте на {a}. Спершу перейдіть на іншу гілку.",
            "Вы стоите на {a}. Сначала перейдите на другую ветку.",
        ])
        .replace("{a}", it),
        Oops::NothingStaged => say([
            "The index holds nothing new, so there is nothing to commit. First git add.",
            "В індексі немає нічого нового, тож комітити нічого. Спершу git add.",
            "В индексе нет ничего нового, коммитить нечего. Сначала git add.",
        ]),
        Oops::NoServer => say([
            "There is no server yet. git clone brings one.",
            "Сервера ще немає. Він з’явиться після git clone.",
            "Сервера ещё нет. Он появится после git clone.",
        ]),
        Oops::Rejected => say([
            "Rejected: the server has commits that you do not have. Fetch them first with git pull or git pull --rebase.",
            "Відхилено: на сервері є коміти, яких у вас немає. Спершу заберіть їх: git pull або git pull --rebase.",
            "Отклонено: на сервере есть коммиты, которых у вас нет. Сначала заберите их: git pull или git pull --rebase.",
        ]),
        Oops::Stale => say([
            "The server has changed since you last asked. First git fetch, and look whose work you would wipe out.",
            "Сервер змінився, відколи ви питали востаннє. Спершу git fetch, і подивіться, чию роботу ви б затерли.",
            "Сервер изменился с тех пор, как вы спрашивали. Сначала git fetch, и посмотрите, чью работу вы бы затёрли.",
        ]),
        Oops::Needs(like) => say([
            "Something is missing. For example: {a}",
            "Чогось бракує. Наприклад: {a}",
            "Чего-то не хватает. Например: {a}",
        ])
        .replace("{a}", like),
        Oops::NoFile(it) => say([
            "There is no file {a}.",
            "Файлу {a} немає.",
            "Файла {a} нет.",
        ])
        .replace("{a}", it),
        Oops::NoSearch => say([
            "No search is running. It begins with git bisect start HEAD C1.",
            "Пошук не розпочато. Він починається з git bisect start HEAD C1.",
            "Поиск не начат. Он начинается с git bisect start HEAD C1.",
        ]),
        Oops::NoBranch => say([
            "You are on no branch. First go to one: git switch main.",
            "Ви не на гілці. Спершу перейдіть на неї: git switch main.",
            "Вы не на ветке. Сначала перейдите на неё: git switch main.",
        ]),
        Oops::MidMerge => say([
            "A merge is waiting for your answer. Finish it with a commit, or call it off: git merge --abort.",
            "Злиття чекає на вашу відповідь. Завершіть його комітом або скасуйте: git merge --abort.",
            "Слияние ждёт вашего ответа. Завершите его коммитом или отмените: git merge --abort.",
        ]),
        Oops::MarksLeft(it) => say([
            "{a} still has both answers in it. Decide first. The real Git would take it like this, marks and all.",
            "У {a} досі стоять обидві відповіді. Спершу вирішіть. Справжній Git узяв би файл так, разом із позначками.",
            "В {a} всё ещё стоят оба ответа. Сначала решите. Настоящий Git взял бы файл так, вместе с пометками.",
        ])
        .replace("{a}", it),
        Oops::Unsettled(it) => say([
            "{a} has no answer yet. Choose a side and lay the file into the index with git add.",
            "{a} ще без відповіді. Оберіть бік і покладіть файл в індекс: git add.",
            "У {a} ещё нет ответа. Выберите сторону и положите файл в индекс: git add.",
        ])
        .replace("{a}", it),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boards() -> impl Iterator<Item = (String, Board)> {
        let all = kubatlas_content::Lesson::built_in().into_iter();
        all.filter_map(|l| {
            let board = Board::new(l.tree.as_ref()?, Language::English);
            Some((l.id, board.expect("a beginning")))
        })
    }

    #[test]
    fn whoever_asks_for_every_command_comes_to_the_end() {
        let mut count = 0;
        for (id, mut board) in boards() {
            count += 1;
            for _ in 0..60 {
                if board.done {
                    drop(board.update(Event::Next, Language::English));
                    continue;
                }
                drop(board.update(Event::Show, Language::English));
                drop(board.update(Event::Enter, Language::English));
            }
            assert_eq!(board.step, board.tree.steps.len(), "{id}");
        }
        assert!(count >= 10);
    }

    #[test]
    fn whoever_went_astray_is_brought_back() {
        let (_, mut board) = boards().find(|(id, _)| id == "git-branches").expect("it");
        let say = |board: &mut Board, line: &str| {
            drop(board.update(Event::Type(line.into()), Language::English));
            drop(board.update(Event::Enter, Language::English));
        };
        say(&mut board, "git commit");
        say(&mut board, "git merge nobody");
        assert!(matches!(board.last, Some((_, Err(_)))) && board.back.len() == 1);
        drop(board.update(Event::Show, Language::English));
        assert_eq!(
            (board.typed.as_str(), board.back.len()),
            ("git switch -c fix", 0)
        );
        // Another way to the same tree is as good.
        say(&mut board, "git branch fix");
        say(&mut board, "git switch fix");
        say(&mut board, "git commit -m 'my words'");
        assert!(board.done);
        drop(board.update(Event::Undo, Language::English));
        assert!(!board.done);
    }

    /// Presses at `from`, goes to `to` and lets go. Says what comes of it.
    fn hand(board: &Board, from: &Target, to: &Target) -> Option<Event> {
        use canvas::Program;
        let place = Size::new(900.0, 520.0);
        let scene = Scene::of(&board.repo, theme::colors(true), Language::English, 740.0);
        let chart = Chart {
            natural: scene.size,
            scene,
            c: theme::colors(true),
            most: LARGEST,
            live: Some(&board.repo),
            picked: None,
        };
        let bounds = Rectangle::new(Point::new(40.0, 70.0), place);
        let lie = chart.lie(place);
        let at = |what: &Target| {
            let thing = chart.scene.things.iter().find(|t| t.who == *what);
            let at = thing.expect("it is there").at;
            let at = Point::new(at.x * lie.scale + lie.at.x, at.y * lie.scale + lie.at.y);
            mouse::Cursor::Available(at + Vector::new(bounds.x, bounds.y))
        };
        let mut state = State::default();
        let left = mouse::Button::Left;
        let mut last = None;
        for (event, cursor) in [
            (mouse::Event::ButtonPressed(left), at(from)),
            (
                mouse::Event::CursorMoved {
                    position: Point::ORIGIN,
                },
                at(to),
            ),
            (mouse::Event::ButtonReleased(left), at(to)),
        ] {
            let event = Happening::Mouse(event);
            last = chart.update(&mut state, &event, bounds, cursor);
        }
        match last?.into_inner().0? {
            Message::Lesson(crate::book::Event::Board(event)) => Some(event),
            _ => None,
        }
    }

    #[test]
    fn what_is_pressed_opens_and_what_is_carried_is_done() {
        crate::load_font();
        let (_, mut board) = boards().find(|(id, _)| id == "git-branches").expect("it");
        for line in ["git switch -c fix", "git commit", "git switch main"] {
            drop(board.update(Event::Do(line.into()), Language::English));
        }
        let (fix, main) = (Target::Branch("fix".into()), Target::Branch("main".into()));
        let pressed = hand(&board, &fix, &fix);
        assert!(matches!(&pressed, Some(Event::Pick(Some(what))) if *what == fix));
        let carried = hand(&board, &fix, &main).expect("a command");
        assert!(matches!(&carried, Event::Do(line) if line == "git merge fix"));
        drop(board.update(carried, Language::English));
        assert_eq!(board.repo.branches["main"], board.repo.branches["fix"]);
        // Where Git has nothing for it, everything stays.
        assert!(hand(&board, &Target::Commit(0), &main).is_none());
    }

    /// A frame that comes late shows the end of the way, not the beginning.
    #[test]
    fn a_late_frame_does_not_leave_anything_half_way() {
        crate::smooth::keep_still(false);
        let (_, mut board) = boards().find(|(id, _)| id == "git-tidy").expect("it");
        let place = Size::new(900.0, 520.0);
        let chart = |repo: &Repo| {
            let scene = Scene::of(repo, theme::colors(true), Language::English, 740.0);
            Chart {
                natural: scene.size,
                scene,
                c: theme::colors(true),
                most: LARGEST,
                live: None,
                picked: None,
            }
        };
        let (mut state, start) = (State::default(), Instant::now());
        chart(&board.repo).step(&mut state, start, place);
        chart(&board.repo).step(&mut state, start + 3 * GOING, place);
        drop(board.update(Event::Do("git rebase main".into()), Language::English));
        assert!(chart(&board.repo).step(&mut state, start + 4 * GOING, place));
        assert!(state.going);
        assert!(!chart(&board.repo).step(&mut state, start + 9 * GOING, place));
        for one in state.moving.values() {
            assert!(one.at().distance(one.thing.at) < 0.1);
        }
    }

    #[test]
    fn everything_on_the_board_can_be_reached() {
        crate::load_font();
        for (id, mut board) in boards() {
            while board.step < board.tree.steps.len() {
                for repo in [&board.begun, &board.goal] {
                    let scene = Scene::of(repo, theme::colors(true), Language::English, 740.0);
                    let natural = scene.size;
                    let chart = Chart {
                        scene,
                        natural,
                        c: theme::colors(true),
                        most: 1.0,
                        live: Some(repo),
                        picked: None,
                    };
                    for thing in &chart.scene.things {
                        let found = chart.find(thing.at, 2.0).map(|t| &t.key);
                        assert_eq!(found, Some(&thing.key), "{id}");
                        let area = thing.area();
                        assert!(
                            area.y >= 0.0 && area.y + area.height <= natural.height,
                            "{id}"
                        );
                        assert!(
                            area.x + area.width <= natural.width + 1.0,
                            "{id}: {}",
                            thing.key
                        );
                    }
                }
                board.repo = board.goal.clone();
                board.done = true;
                board.next(Language::English);
            }
        }
    }

    #[test]
    fn signs_do_not_lie_on_each_other() {
        crate::load_font();
        for (id, mut board) in boards() {
            while board.step < board.tree.steps.len() {
                for repo in [&board.begun, &board.goal] {
                    let scene = Scene::of(repo, theme::colors(true), Language::English, 740.0);
                    let mut taken: Vec<Rectangle> = Vec::new();
                    for thing in &scene.things {
                        let name = match &thing.shape {
                            Shape::Branch { name, .. } | Shape::Remote(name) | Shape::Tag(name) => {
                                name
                            }
                            Shape::Head => "HEAD",
                            _ => continue,
                        };
                        let wide = width_in(name, SMALL, theme::STRONG) + 14.0;
                        let corner = thing.at - Vector::new(wide / 2.0, SIGN / 2.0);
                        let own = Rectangle::new(corner, Size::new(wide, SIGN));
                        assert!(!taken.iter().any(|o| o.intersects(&own)), "{id}: {name}");
                        assert!(own.x >= 0.0, "{id}: {name}");
                        taken.push(own);
                    }
                }
                board.repo = board.goal.clone();
                board.done = true;
                board.next(Language::English);
            }
        }
    }
}
