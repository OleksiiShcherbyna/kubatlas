//! The living tree of a lesson on Git: what is typed under it happens in it. The small Git is in
//! `kubatlas-tree`; here it gets its looks, its movement and its words.

mod dock;
mod garden;
mod hive;
mod ice;
mod workshop;
mod world;

pub use workshop::Stand;
pub use world::Who;
use world::{Answer, World};

use iced::time::{Duration, Instant};
use std::collections::BTreeMap;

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
use kubatlas_tree::{Act, Flag, Mark, Oops, Plan, Repo, Shelf, Sort, Target, Todo, Told};

use crate::app::{App, Message};
use crate::icon::{Icon, icon};
use crate::scene::line;
use crate::smooth::{self, Glide, frame};
use crate::theme::{self, BODY, Colors, GAP, LABEL, LARGE, Look, NEAR, ROOM, SMALL, TIGHT};
use crate::view::{View, pick, press_with, said, small, strong, text, width_in};

const FIELD: &str = "tree-command";
/// How long something is on its way: long enough to see where it goes.
const GOING: Duration = Duration::from_millis(360);
/// How long leaves fall when a step is done.
const SHOWER: Duration = Duration::from_millis(1400);
const ROUND: f32 = 23.0;
/// From one commit to the next, and where there are many.
const PITCH: f32 = 102.0;
const PITCH_MANY: f32 = 78.0;
const EDGE: f32 = 12.0;
/// The middle of the first commit, behind its trunk, and what a name needs behind the last one.
const LEFT: f32 = 96.0;
const RIGHT: f32 = 78.0;
/// How tall a name on a commit is, and from one to the next.
const SIGN: f32 = 24.0;
const SIGNS: f32 = 32.0;
/// How far above the middle of a commit the bird sits, without the commit.
const PERCH: f32 = 19.0;
/// Between the lowest name and the ground, and the ground itself.
const FOOT: f32 = 14.0;
const SOIL: f32 = 36.0;
/// The name of a place for files, and what it is for.
const TITLE: f32 = 58.0;
const PAPER: f32 = 52.0;
/// What a place for files is made of: its front, and the shelf it stands on.
const LIP: f32 = 24.0;
const PLANK: f32 = 11.0;
/// The least and the greatest width of a place for files, and of the way to the next one.
const SHELF: f32 = 166.0;
const WIDEST: f32 = 230.0;
const WAY: f32 = 74.0;
/// Between the repository and the server, below or beside each other.
const SEAM: f32 = 40.0;
const ACROSS: f32 = 72.0;
/// So many lines of an answer are shown; the rest is said by a number.
const LINES: usize = 12;
/// From one small step of a cluster to the next.
const BEAT: Duration = Duration::from_millis(620);
/// So many commands stay in the terminal.
const STORY: usize = 40;
/// How large and how small the tree gets to fill its place.
const LARGEST: f32 = 1.45;
const SMALLEST: f32 = 0.45;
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
    Pick(Option<Who>),
    /// A command that was pressed or carried instead of typed.
    Do(String),
    /// The goal goes out of the way, and comes back.
    Goal,
    /// The goal in the place of the tree, or the tree again.
    Aim(bool),
    /// The list of the lessons instead of the task.
    List,
    /// The words of the lesson instead of the tree.
    Words,
    /// A cluster lives by itself: its next small step.
    Tick,
    /// Writes the next command into the line.
    Show,
    /// The result of a breakage goes to the clipboard. The page around the board does it.
    Share,
    Next,
}

#[derive(Debug)]
pub struct Board {
    tree: Tree,
    world: World,
    /// As it was when the step began.
    begun: World,
    goal: World,
    /// The number of steps means: all of them are done.
    step: usize,
    done: bool,
    /// What was before each command that changed something, and the command.
    back: Vec<(World, String)>,
    typed: String,
    last: Option<(String, Answer)>,
    /// Everything that was typed, for the terminal.
    story: Vec<(String, Answer)>,
    picked: Option<Who>,
    /// The goal was put away.
    hidden: bool,
    /// The goal stands where the tree was, in a window without room for both.
    aimed: bool,
    listed: bool,
    words: bool,
    /// Everything was done once, whatever is played afterwards.
    pub won: bool,
    /// Each command until it was done: whether it changed something.
    pub marks: Vec<bool>,
    /// So often the next command was asked for.
    pub helped: usize,
    /// How it went, and whether that was copied. Written by the page around the board.
    pub score: String,
    pub copied: bool,
    /// What it was, for the end of a breakage.
    why: Vec<markdown::Item>,
    reading: Vec<markdown::Item>,
    /// Room for everything that is to come, so that nothing jumps.
    room: Need,
}

fn lines(all: &[String]) -> impl Iterator<Item = &str> {
    all.iter().map(String::as_str)
}

impl Board {
    /// Nothing if the beginning cannot be made, which a test rules out.
    pub fn new(tree: &Tree, language: Language) -> Option<Self> {
        let world = World::begin(tree)?;
        let mut room = Need::of(&world);
        let mut to_be = world.clone();
        for step in &tree.steps {
            to_be.meanwhile(&step.meanwhile)?;
            for line in &step.way {
                if !to_be.run(line).ok && !tree.ice && !tree.dock && !tree.hive {
                    return None;
                }
                room = room.with(Need::of(&to_be));
                while to_be.tick() {
                    room = room.with(Need::of(&to_be));
                }
            }
        }
        let mut board = Self {
            tree: tree.clone(),
            begun: world.clone(),
            goal: world.clone(),
            world,
            step: 0,
            done: false,
            back: Vec::new(),
            typed: String::new(),
            last: None,
            story: Vec::new(),
            picked: None,
            hidden: false,
            aimed: false,
            listed: false,
            words: false,
            won: false,
            marks: Vec::new(),
            helped: 0,
            score: String::new(),
            copied: false,
            why: Vec::new(),
            reading: Vec::new(),
            room,
        };
        board.begin(language);
        Some(board)
    }

    /// The step where one is: as many as there are means that all are done.
    #[allow(dead_code)] // Only the page in a browser goes on in the middle of a lesson.
    pub fn step(&self) -> usize {
        self.step + usize::from(self.done)
    }

    /// Goes on at this step, as if those before it had just been done.
    #[allow(dead_code)]
    pub fn go_on(&mut self, step: usize, language: Language) {
        while self.step < step.min(self.tree.steps.len()) {
            self.world = self.goal.clone();
            self.step += 1;
            self.begin(language);
        }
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
            let _ = self.world.meanwhile(&step.meanwhile);
            self.goal = self.world.clone();
            for line in &step.way {
                let _ = self.goal.run(line);
                self.goal.settle();
            }
        }
        self.world.settle();
        self.begun = self.world.clone();
        self.read(language);
    }

    /// The words of the step, in the language of the window.
    pub fn read(&mut self, language: Language) {
        let words = match self.tree.steps.get(self.step) {
            Some(step) => step.words(language),
            None => pick(
                language,
                [
                    "All done. It is yours now: try whatever you like, nothing can break here.",
                    "Усе зроблено. Тепер тут усе ваше: пробуйте що завгодно, тут нічого не зламати.",
                    "Всё сделано. Теперь здесь всё ваше: пробуйте что угодно, здесь ничего не сломать.",
                ],
            ),
        };
        self.reading = markdown::parse(&crate::view::apart(words)).collect();
        let why = self.tree.why.as_ref().map(|w| w.words(language));
        let why = crate::view::apart(why.unwrap_or_default());
        self.why = markdown::parse(&why).collect();
    }

    fn enter(&mut self) {
        let line = std::mem::take(&mut self.typed);
        let line = line.trim();
        let line = line.strip_prefix("$ ").unwrap_or(line);
        if line.is_empty() {
            return;
        }
        self.picked = None;
        self.aimed = false;
        let before = self.world.clone();
        let answer = self.world.run(line);
        // A command that only looks is taken back by nobody, but it may be the next one of the way.
        let asked = !matches!(self.world, World::Git(_)) && self.next_line() == Some(line);
        let changed = match self.world {
            World::Git(_) => self.world != before,
            World::Ice(_) | World::Dock(_) | World::Hive(_) => !self.world.same(&before),
        };
        if !self.won {
            self.marks.push(changed);
        }
        if changed || asked {
            self.back.push((before, line.to_owned()));
        }
        self.last = Some((line.to_owned(), answer.clone()));
        self.story.push((line.to_owned(), answer));
        if self.story.len() > STORY {
            drop(self.story.remove(0));
        }
        self.look();
    }

    /// Whether something is to be found here that the goal would give away.
    fn searches(&self) -> bool {
        let search = self.goal.git().and_then(|r| r.search.as_ref());
        self.tree.alarm || search.is_some_and(|s| s.found.is_some())
    }

    /// It is broken, and nobody says how.
    pub fn alarm(&self) -> bool {
        self.tree.alarm
    }

    /// What the things that are offered are measured by. A breakage must not give itself away.
    fn aim(&self) -> &World {
        if self.tree.alarm {
            &self.begun
        } else {
            &self.goal
        }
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
        let reached = if self.tree.alarm {
            self.world.mended(&self.goal, &self.tree.proof)
        } else {
            self.world.reached(&self.begun, &self.goal)
        };
        self.done = self.step < self.tree.steps.len() && reached;
        self.won |= self.done && self.at_the_end();
    }

    /// How a repository lies in a place of this size, and how large that is without the scale.
    fn laid(&self, world: &World, c: Colors, language: Language, place: Size) -> (Scene, Size) {
        let repo = match world {
            World::Git(repo) => repo,
            World::Ice(linux) => {
                let scene = ice::scene(linux, c, language, self.room.tree, place);
                let size = scene.size;
                return (scene, size);
            }
            World::Dock(harbor) => {
                let scene = dock::scene(harbor, c, language, self.room.tree, place);
                let size = scene.size;
                return (scene, size);
            }
            World::Hive(cluster) => {
                let scene = hive::scene(cluster, c, language, self.room.tree, place);
                let size = scene.size;
                return (scene, size);
            }
        };
        let need = self.room.with(Need::of(world));
        let space = Space::of(need, place);
        (Scene::of(repo, c, language, space), space.size)
    }

    /// The commands of a step that change something. One that only looks counts until it was typed.
    fn way<'a>(&self, step: &'a kubatlas_content::lesson::Step) -> Vec<&'a String> {
        let seen = |line: &String| self.story.iter().any(|(typed, _)| typed == line);
        let looks = |line: &String| line.starts_with("git blame") && seen(line);
        let all = step.way.iter();
        all.filter(|l| *l != "./test.sh" && !looks(l)).collect()
    }

    /// The next command, as long as nobody left the known way.
    fn due(&self) -> Option<&str> {
        self.next_line()
    }

    fn next_line(&self) -> Option<&str> {
        let step = self.tree.steps.get(self.step).filter(|_| !self.done)?;
        let way = self.way(step);
        let gone = self.back.iter().map(|(_, line)| line);
        let on_it = gone.zip(&way).all(|(a, b)| a == *b);
        way.get(self.back.len())
            .filter(|_| on_it)
            .map(|l| l.as_str())
    }

    /// The same, where the words of the step name it anyway.
    fn named(&self, language: Language) -> Option<&str> {
        let words = self.tree.steps.get(self.step)?.words(language);
        self.due().filter(|line| words.contains(line))
    }

    /// The next command on the way that is known to lead there. Who took another one goes back.
    fn show(&mut self) {
        let Some(step) = self.tree.steps.get(self.step).filter(|_| !self.done) else {
            return;
        };
        self.picked = None;
        let way = self.way(step);
        let gone = self.back.iter().map(|(_, line)| line);
        let on_it = gone.clone().zip(&way).all(|(a, b)| a == *b);
        if !on_it || self.back.len() >= way.len() {
            self.world = self.begun.clone();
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
        let commits = |of: &World| of.git().map(|r| r.commits.len());
        if commits(&self.world).is_none_or(|n| Some(n) != commits(&self.goal)) {
            self.world = self.goal.clone();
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
                    self.world = before;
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
                self.world = self.begun.clone();
                self.back.clear();
                self.last = None;
                self.picked = None;
                self.look();
            }
            Event::Goal => {
                self.hidden = !self.hidden;
                return Task::none();
            }
            Event::Aim(goal) => {
                self.aimed = goal;
                self.picked = None;
                return Task::none();
            }
            Event::Tick => {
                // Whoever is typing goes on typing.
                if self.world.tick() {
                    self.look();
                }
                return Task::none();
            }
            Event::Show => {
                self.helped += usize::from(!self.won);
                self.show();
            }
            Event::Share => return Task::none(),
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
        wide: f32,
    },
    /// Something of the small Linux.
    Ice(ice::Shape),
    /// Something of the small Docker.
    Dock(dock::Shape),
    /// Something of the small Kubernetes.
    Hive(hive::Shape),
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
    who: Who,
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
            Shape::Paper { wide, .. } => Size::new(*wide, PAPER),
            // The bird, and the word beside it.
            Shape::Head => {
                let corner = self.at - Vector::new(20.0, 16.0);
                return Rectangle::new(corner, Size::new(84.0, 32.0));
            }
            Shape::Ice(shape) => return shape.area(self.at),
            Shape::Dock(shape) => return shape.area(self.at),
            Shape::Hive(shape) => return shape.area(self.at),
            Shape::Branch { name, .. } => signed(name, theme::STRONG),
            Shape::Remote(name) | Shape::Tag(name) => signed(name, theme::TEXT),
        };
        let half = Vector::new(size.width / 2.0, size.height / 2.0);
        Rectangle::new(self.at - half, size)
    }

    /// Whether other things stand on it and go where it goes.
    fn bears(&self) -> bool {
        match &self.shape {
            Shape::Ice(shape) => matches!(shape, ice::Shape::Floe { .. }),
            Shape::Dock(shape) => shape.bears(),
            Shape::Hive(shape) => shape.bears(),
            _ => false,
        }
    }

    /// Signs lie on papers, and papers on commits.
    fn layer(&self) -> u8 {
        match self.shape {
            Shape::Commit { .. } => 0,
            Shape::Paper { .. } => 1,
            Shape::Ice(ref shape) => shape.layer(),
            Shape::Dock(ref shape) => shape.layer(),
            Shape::Hive(ref shape) => shape.layer(),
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

/// What has to find room: lines of files, and the trees. No server has no height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Need {
    files: usize,
    /// Somewhere work is put aside, so there is a drawer from the beginning.
    drawer: bool,
    tree: Size,
    server: Size,
}

impl Need {
    fn of(world: &World) -> Self {
        let repo = match world {
            World::Git(repo) => repo,
            World::Ice(linux) => {
                return Self {
                    tree: ice::needs(linux),
                    ..Self::default()
                };
            }
            World::Dock(harbor) => {
                return Self {
                    tree: dock::needs(harbor),
                    ..Self::default()
                };
            }
            World::Hive(cluster) => {
                return Self {
                    tree: hive::needs(cluster),
                    ..Self::default()
                };
            }
        };
        let server = Plan::server(repo);
        let plan = Plan::of(repo);
        let pitch = pitch(&plan, server.as_ref());
        let size = |plan: &Plan| {
            let across = plan.columns().max(1) - 1;
            let wide = LEFT + RIGHT + pitch * across as f32;
            Size::new(wide, lanes(plan, 0.0).1 + FOOT + SOIL)
        };
        Self {
            files: papers(repo).map_or(0, |all| names(&all).len().max(1)),
            drawer: !repo.stash.is_empty(),
            tree: size(&plan),
            server: server.as_ref().map_or(Size::ZERO, size),
        }
    }

    fn with(self, other: Self) -> Self {
        let most = |a: Size, b: Size| Size::new(a.width.max(b.width), a.height.max(b.height));
        Self {
            files: self.files.max(other.files),
            drawer: self.drawer || other.drawer,
            tree: most(self.tree, other.tree),
            server: most(self.server, other.server),
        }
    }

    /// How tall the shelf with the files is, with the names above and the board below.
    fn shelf(self) -> f32 {
        if self.files == 0 {
            return 0.0;
        }
        TITLE + (PAPER + NEAR) * self.files as f32 + LIP + PLANK + GAP
    }
}

/// The three places of the files, if this tree has any, and what was put aside last.
fn papers(repo: &Repo) -> Option<[Shelf; 4]> {
    let files = repo.files.as_ref()?;
    let last = repo.commits.get(repo.at());
    let last = last.map(|l| l.files.clone()).unwrap_or_default();
    let aside = repo.stash.first().map(|s| &s.puts);
    let aside = aside.into_iter().flatten();
    let aside = aside.filter_map(|(name, put)| Some((name.clone(), put.now.clone()?)));
    Some([
        files.folder.clone(),
        files.index.clone(),
        last,
        aside.collect(),
    ])
}

fn names(shelves: &[Shelf; 4]) -> std::collections::BTreeSet<String> {
    shelves.iter().flat_map(|s| s.keys().cloned()).collect()
}

fn pitch(plan: &Plan, server: Option<&Plan>) -> f32 {
    let across = plan.columns().max(server.map_or(0, Plan::columns));
    if across > 8 { PITCH_MANY } else { PITCH }
}

/// The middle of every lane, and where the last one ends. A lane is as tall as the names on its
/// commits need.
fn lanes(plan: &Plan, top: f32) -> (Vec<f32>, f32) {
    let lane_of = |at: usize| plan.node(at).map_or(0, |n| n.lane);
    let head = |flag: &Flag| matches!(flag, Flag::Head);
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
        y += if above { PERCH + 18.0 } else { 9.0 } + ROUND;
        middle.push(y);
        y += ROUND + SIGNS * below as f32 + GAP;
    }
    (middle, y)
}

/// How everything lies in its place: it always fills it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Space {
    size: Size,
    need: Need,
    /// The server stands beside the repository and not below it.
    beside: bool,
}

impl Space {
    fn of(need: Need, place: Size) -> Self {
        let files = if need.files == 0 {
            0.0
        } else {
            let many = if need.drawer { 4.0 } else { 3.0 };
            many * SHELF + (many - 1.0) * WAY + 2.0 * GAP
        };
        let (tree, server) = (need.tree, need.server);
        let two = server.height > 0.0;
        let seam = if two { SEAM } else { 0.0 };
        let above = EDGE + need.shelf();
        let below = Size::new(
            files.max(tree.width).max(server.width),
            above + tree.height + seam + server.height,
        );
        let side = Size::new(
            files.max(tree.width + ACROSS + server.width),
            above + tree.height.max(server.height),
        );
        let scale = |size: Size| (place.width / size.width).min(place.height / size.height);
        let beside = two && scale(side) > scale(below);
        let least = if beside { side } else { below };
        let scale = scale(least).clamp(SMALLEST, LARGEST);
        let size = Size::new(
            (place.width / scale).max(least.width),
            (place.height / scale).max(least.height),
        );
        Self { size, need, beside }
    }
}

/// A place with a name in which something lies.
#[derive(Debug, Clone, PartialEq)]
struct Room {
    area: Rectangle,
    name: String,
    /// What it is for.
    note: String,
    /// What it is for a hand that lets something go here.
    is: Option<Who>,
    kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// The first, second or third place for files, and the drawer.
    Holder(usize),
    /// Ground with a tree on it. It begins at this height.
    Land(f32),
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Scene {
    things: Vec<Thing>,
    ways: Vec<Way>,
    rooms: Vec<Room>,
    /// Where a file could lie and does not.
    blanks: Vec<(Rectangle, String)>,
    /// Where a tree is still to grow.
    sprout: Option<(Point, String)>,
    /// The first commits, and where their trunks stand.
    trunks: Vec<(String, Point)>,
    /// What leads from one place to the next, and the command for it.
    arrows: Vec<(Point, Point, String)>,
    plank: Option<Rectangle>,
    /// Where the sky ends and the sea begins, for a small Linux.
    sea: Option<f32>,
    /// How the harbor lies, for a small Docker.
    port: Option<dock::Ground>,
    /// How the apiary lies, for a small Kubernetes.
    comb: Option<hive::Ground>,
    size: Size,
}

impl Scene {
    fn of(repo: &Repo, c: Colors, language: Language, space: Space) -> Self {
        let say = |all| pick(language, all).to_owned();
        let mut scene = Self {
            size: space.size,
            ..Self::default()
        };
        let need = space.need;
        let mut top = EDGE;
        if let Some(shelves) = papers(repo) {
            scene.shelves(repo, &shelves, c, language, space);
            top += need.shelf();
        }
        let plan = Plan::of(repo);
        let server = Plan::server(repo);
        let pitch = pitch(&plan, server.as_ref());
        let whole = space.size;
        // As long as there is no server, the tree has its room too.
        let two = server.is_some();
        let (mine, other) = if two && space.beside {
            let rest = (whole.width - need.tree.width - need.server.width - ACROSS) / 2.0;
            let wide = need.tree.width + rest;
            let tall = whole.height - top;
            (
                Rectangle::new(Point::new(0.0, top), Size::new(wide, tall)),
                Rectangle::new(
                    Point::new(wide + ACROSS, top),
                    Size::new(whole.width - wide - ACROSS, tall),
                ),
            )
        } else {
            let below = if two { SEAM + need.server.height } else { 0.0 };
            let rest = (whole.height - top - need.tree.height - below).max(0.0);
            let rest = if two { rest / 2.0 } else { rest };
            let tall = need.tree.height + rest;
            let end = top + tall + SEAM;
            (
                Rectangle::new(Point::new(0.0, top), Size::new(whole.width, tall)),
                Rectangle::new(
                    Point::new(0.0, end),
                    Size::new(whole.width, (whole.height - end).max(0.0)),
                ),
            )
        };
        scene.rooms.push(Room {
            area: mine,
            name: say(["Your repository", "Ваш репозиторій", "Ваш репозиторий"]),
            note: say([
                "commits grow on it",
                "на ньому ростуть коміти",
                "на нём растут коммиты",
            ]),
            is: None,
            kind: Kind::Land(mine.y + mine.height - SOIL),
        });
        // A tree stands on its ground, a tall place gives it a longer trunk.
        let first = |area: Rectangle, need: Size| {
            let rest = (area.height - need.height).max(0.0);
            Point::new(
                area.x + (area.width - need.width) / 2.0 + LEFT,
                area.y + rest * 0.4,
            )
        };
        let at = first(mine, need.tree);
        if repo.commits.is_empty() {
            let words = say([
                "Here the first commit will grow",
                "Тут виросте перший коміт",
                "Здесь вырастет первый коммит",
            ]);
            let foot = Point::new(whole.width / 2.0, mine.y + mine.height - SOIL + 2.0);
            scene.sprout = Some((foot, words));
        }
        scene.tree(&plan, 'c', c, pitch, at, mine.y + mine.height - SOIL);
        if let Some(server) = &server {
            scene.rooms.push(Room {
                area: other,
                name: say(["Server (origin)", "Сервер (origin)", "Сервер (origin)"]),
                note: say([
                    "the whole team sees it",
                    "його бачить уся команда",
                    "его видит вся команда",
                ]),
                is: Some(Who::Git(Target::Server(String::new()))),
                kind: Kind::Land(other.y + other.height - SOIL),
            });
            let (go, back) = if space.beside {
                let (a, b) = (mine.x + mine.width + 10.0, other.x - 10.0);
                let y = other.y + other.height * 0.45;
                (
                    (Point::new(a, y), Point::new(b, y)),
                    (Point::new(b, y + 46.0), Point::new(a, y + 46.0)),
                )
            } else {
                let (a, b) = (mine.y + mine.height + 6.0, other.y - 4.0);
                let x = whole.width / 2.0;
                (
                    (Point::new(x - 90.0, a), Point::new(x - 90.0, b)),
                    (Point::new(x + 30.0, b), Point::new(x + 30.0, a)),
                )
            };
            scene.arrows.push((go.0, go.1, "push".into()));
            scene.arrows.push((back.0, back.1, "fetch".into()));
            let at = first(other, need.server);
            scene.tree(server, 's', c, pitch, at, other.y + other.height - SOIL);
        }
        scene
    }

    /// The three places on their shelf. The same text has the same colour everywhere.
    fn shelves(
        &mut self,
        repo: &Repo,
        shelves: &[Shelf; 4],
        c: Colors,
        language: Language,
        space: Space,
    ) {
        let say = |all| pick(language, all).to_owned();
        let words = [
            (
                say(["Folder", "Тека", "Папка"]),
                say(["here you write", "тут ви пишете", "здесь вы пишете"]),
            ),
            (
                say(["Index", "Індекс", "Индекс"]),
                say([
                    "goes into the commit",
                    "увійде до коміту",
                    "войдёт в коммит",
                ]),
            ),
            (
                say(["Last commit", "Останній коміт", "Последний коммит"]),
                say(["is kept", "уже збережено", "уже сохранено"]),
            ),
            (
                say(["Drawer (stash)", "Шухляда (stash)", "Ящик (stash)"]),
                match repo.stash.len() {
                    0 | 1 => say(["put aside", "відкладене", "отложенное"]),
                    many => say([
                        "{n} in it, the newest",
                        "тут {n}, видно найновіше",
                        "здесь {n}, видно новое",
                    ])
                    .replace("{n}", &many.to_string()),
                },
            ),
        ];
        let drawer = space.need.drawer;
        let many = if drawer { 4.0 } else { 3.0 };
        let papers = (PAPER + NEAR) * space.need.files as f32;
        let one = (space.size.width - (many - 1.0) * WAY - 4.0 * GAP) / many;
        let one = one.clamp(SHELF, WIDEST);
        let whole = many * one + (many - 1.0) * WAY;
        let left = (space.size.width - whole) / 2.0;
        let top = EDGE + TITLE;
        let size = Size::new(one, papers + LIP);
        // The drawer stands at the left of the folder.
        let column = |nth: usize| if drawer { (nth + 1) % 4 } else { nth };
        let corner = |nth: usize| Point::new(left + (one + WAY) * column(nth) as f32, top);
        let sheet = one - 2.0 * GAP;
        let slot = |nth: usize, line: usize| {
            let down = (PAPER + NEAR) * line as f32;
            let at = corner(nth) + Vector::new(GAP, 2.0 + down);
            Rectangle::new(at, Size::new(sheet, PAPER))
        };
        self.plank = Some(Rectangle::new(
            Point::new(left - GAP, top + size.height),
            Size::new(whole + 2.0 * GAP, PLANK),
        ));
        let count = if drawer { 4 } else { 3 };
        for (nth, (name, note)) in words.into_iter().enumerate().take(count) {
            self.rooms.push(Room {
                area: Rectangle::new(corner(nth), size),
                name,
                note,
                is: Some(Who::Git(Target::Paper {
                    place: nth,
                    name: String::new(),
                })),
                kind: Kind::Holder(nth),
            });
            if shelves[nth].is_empty() {
                let words = say(["empty", "порожньо", "пусто"]);
                self.blanks.push((slot(nth, 0), words));
            }
            if let Some(command) = ["add", "commit"].get(nth) {
                let y = top + PAPER / 2.0 + 6.0;
                let x = corner(nth).x + one;
                let ends = (Point::new(x + 12.0, y), Point::new(x + WAY - 12.0, y));
                self.arrows.push((ends.0, ends.1, (*command).into()));
            }
            if nth == 3 {
                let x = corner(nth).x + one;
                let y = top + PAPER / 2.0 + 6.0;
                let ends = (Point::new(x + 12.0, y), Point::new(x + WAY - 12.0, y));
                self.arrows.push((ends.1, ends.0, "stash".into()));
            }
        }
        let open = repo.clash.as_ref().map(|c| &c.files);
        for (line, file) in names(shelves).iter().enumerate() {
            let past = repo.commits.iter().filter_map(|it| it.files.get(file));
            let now = [2, 1, 0, 3]
                .into_iter()
                .filter_map(|i| shelves[i].get(file));
            let mut texts: Vec<&String> = Vec::new();
            for text in past.chain(now) {
                if !texts.contains(&text) {
                    texts.push(text);
                }
            }
            for (nth, shelf) in shelves.iter().enumerate().take(count) {
                let Some(text) = shelf.get(file) else {
                    continue;
                };
                let tone = texts.iter().position(|t| *t == text).unwrap_or(0);
                let key = |place: usize| format!("f{place}:{file}:{text}");
                let from = match nth {
                    0 => vec![key(3), key(1), key(2)],
                    3 => vec![key(0)],
                    1 => vec![key(0), key(2)],
                    _ => vec![key(1)],
                };
                // Where Git asks, both answers stand on the paper.
                let asked = open.and_then(|o| o.get(file)).filter(|_| nth == 0);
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
                    at: slot(nth, line).center(),
                    shape: Shape::Paper {
                        name: file.clone(),
                        text: words,
                        wide: sheet,
                    },
                    edge,
                    area,
                    who: Who::Git(Target::Paper {
                        place: nth,
                        name: file.clone(),
                    }),
                    note: String::new(),
                });
            }
        }
    }

    /// What this one has and `other` has not, or has elsewhere.
    fn beyond(&self, other: &Self) -> Vec<String> {
        let there = |t: &&Thing| {
            let cold = self.sea.is_some() || self.comb.is_some();
            let same = |o: &Thing| (cold || o.key == t.key) && o.from.last() == t.from.last();
            !other.things.iter().any(same)
        };
        let new = self.things.iter().filter(there);
        // What was only thrown away is nothing to make.
        let new = new.filter(|t| !matches!(t.shape, Shape::Commit { lost: true, .. }));
        new.map(|t| t.key.clone()).collect()
    }

    /// One tree with its first commit at `first`, standing on the ground at `floor`.
    fn tree(&mut self, plan: &Plan, side: char, c: Colors, pitch: f32, first: Point, floor: f32) {
        let top = first.y;
        let other = if side == 'c' { 's' } else { 'c' };
        let head = |flag: &Flag| matches!(flag, Flag::Head);
        let (middle, _) = lanes(plan, top);
        let place = |at: usize| {
            let (column, lane) = plan.node(at).map_or((0, 0), |n| (n.column, n.lane));
            let x = first.x + pitch * column as f32;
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
                None if node.lost => (c.mark, c.ground),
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
                who: Who::Git(if side == 'c' {
                    Target::Commit(node.commit)
                } else {
                    Target::Server(String::new())
                }),
                note: node.message.clone(),
            });
            if node.parents.is_empty() {
                let foot = Point::new(at.x - 62.0, floor + 3.0);
                self.trunks.push((key(side), foot));
            }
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
                    (format!("r:{name}"), shape, c.track(*tone), c.ground)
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
                at.y - ROUND - PERCH
            } else {
                let nth = stacked.entry(*commit).or_default();
                *nth += 1;
                at.y + ROUND + 8.0 + SIGN / 2.0 + SIGNS * (*nth - 1) as f32
            };
            self.things.push(Thing {
                key,
                from,
                at: Point::new(at.x, y),
                shape,
                edge,
                area,
                who: Who::Git(who),
                note: String::new(),
            });
        }
    }
}

/// Something on its way to its place, or going away.
struct Moving {
    thing: Thing,
    /// Where it set out.
    since: Point,
    x: Glide<f32>,
    y: Glide<f32>,
    grown: Glide<f32>,
    /// How far it has come forward, because the pointer is on it.
    lift: Glide<f32>,
    edge: Glide<Color>,
    area: Glide<Color>,
    leaves: bool,
}

impl Moving {
    fn new(thing: &Thing, from: Option<Point>, grown: f32) -> Self {
        let from = from.unwrap_or(thing.at);
        Self {
            thing: thing.clone(),
            since: from,
            x: Glide::at(from.x),
            y: Glide::at(from.y),
            grown: Glide::at(grown),
            lift: Glide::at(0.0),
            edge: Glide::at(thing.edge),
            area: Glide::at(thing.area),
            leaves: false,
        }
    }

    fn at(&self) -> Point {
        Point::new(self.x.get(self.thing.at.x), self.y.get(self.thing.at.y))
    }

    /// How much of its way it has made.
    fn gone(&self) -> f32 {
        let whole = self.since.distance(self.thing.at);
        if whole < 1.0 {
            return 1.0;
        }
        (1.0 - self.at().distance(self.thing.at) / whole).clamp(0.0, 1.0)
    }

    /// Where it is seen: a bird and a paper fly in a bow.
    fn seen(&self) -> Point {
        let far = self.since.distance(self.thing.at);
        let high = match self.thing.shape {
            Shape::Head => (far * 0.45).min(70.0),
            Shape::Paper { .. } => (far * 0.25).min(44.0),
            Shape::Ice(ref shape) => shape.bow(far),
            Shape::Dock(ref shape) => shape.bow(far),
            Shape::Hive(ref shape) => shape.bow(far),
            _ => 0.0,
        };
        let gone = self.gone();
        self.at() - Vector::new(0.0, 4.0 * gone * (1.0 - gone) * high)
    }

    /// The room it takes just now.
    fn area(&self) -> Rectangle {
        self.thing.area() + (self.seen() - self.thing.at)
    }

    /// Whether it needs a sheet of its own, above everything that stands still.
    fn apart(&self) -> bool {
        let still = self.gone() >= 1.0 && self.grown.get(1.0) >= 1.0;
        self.leaves || !still || self.lift.get(0.0) > 0.0
    }

    fn step(&mut self, now: Instant, over: bool) -> bool {
        let there = if self.leaves { 0.0 } else { 1.0 };
        let up = if over { 1.0 } else { 0.0 };
        let moves = [
            self.lift.step(up, now, smooth::QUICK),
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
    from_left: Glide<f32>,
    from_top: Glide<f32>,
    /// Something moved in the last frame, so this one shows where it arrived.
    going: bool,
    /// The bird looks to where the pointer is.
    left: bool,
    /// What is drawn on a sheet of its own.
    apart: Vec<String>,
    was_done: bool,
    /// When the last leaves began to fall, and the time of this frame.
    shower: Option<Instant>,
    now: Option<Instant>,
    /// When the next small step of a cluster is due.
    beat: Option<Instant>,
    picture: Cache,
}

struct Chart<'a> {
    scene: Scene,
    c: Colors,
    natural: Size,
    most: f32,
    /// The repository a hand works on. The goal has none, it is only looked at.
    live: Option<&'a World>,
    goal: &'a World,
    picked: Option<Who>,
    /// What the goal has and the board has not: it gets a ring.
    fresh: Vec<String>,
    /// The step is done, which is a reason for joy.
    done: bool,
    /// What it is painted on.
    sky: Color,
}

fn middle(content: &str, at: Point, bold: bool, color: Color) -> Text {
    Text {
        align_x: iced::advanced::text::Alignment::Center,
        ..said(content.to_owned(), at, SMALL, bold, color)
    }
}

/// The words of a sign on an area of its own, as wide as they need. It hangs on two strings, and
/// `swing` is how far it is aside.
fn sign(
    frame: &mut Frame,
    at: Point,
    words: &str,
    bold: bool,
    paint: [Color; 3],
    dashed: bool,
    [swing, lift]: [f32; 2],
) {
    let [edge, area, ink] = paint;
    let font = if bold { theme::STRONG } else { theme::TEXT };
    let wide = (width_in(words, SMALL, font) + 14.0).max(30.0);
    let nail = at - Vector::new(0.0, SIGN / 2.0 + 8.0);
    frame.with_save(|frame| {
        let at = at + Vector::new(swing * 14.0, 0.0);
        let corner = Point::new(at.x - wide / 2.0, at.y - SIGN / 2.0);
        let strings = Path::new(|p| {
            for side in [-1.0, 1.0] {
                p.move_to(nail + Vector::new(side * 5.0, 0.0));
                p.line_to(Point::new(
                    at.x + side * (wide / 2.0 - 8.0).min(14.0),
                    corner.y,
                ));
            }
        });
        frame.stroke(&strings, line(edge, 1.3));
        // It gets larger, its words stay as they are.
        let more = 3.0 * lift;
        let body = Path::rounded_rectangle(
            corner - Vector::new(more, more),
            Size::new(wide + 2.0 * more, SIGN + 2.0 * more),
            theme::RADIUS.into(),
        );
        frame.fill(&body, area);
        let mut stroke = line(edge, 1.6);
        if dashed {
            stroke.line_dash = LineDash {
                segments: &[4.0, 3.0],
                offset: 0,
            };
        }
        frame.stroke(&body, stroke);
        frame.fill_text(middle(words, at, bold, ink));
    });
}

impl Chart<'_> {
    fn draw_thing(&self, frame: &mut Frame, one: &Moving, left: bool) {
        let c = self.c;
        let t = garden::Tones::of(c);
        let share = one.grown.get(1.0).clamp(0.0, 1.0);
        let fade = |color: Color| color.scale_alpha(share);
        let (edge, area) = (one.edge.get(one.thing.edge), one.area.get(one.thing.area));
        let (edge, area) = (fade(edge), fade(area));
        let at = one.seen();
        let lift = one.lift.get(0.0);
        let gone = one.gone();
        // What arrives swings a little and comes to rest.
        let swing = if gone < 1.0 {
            (gone * 9.0).sin() * (1.0 - gone) * 0.35
        } else {
            (share * 9.0).sin() * (1.0 - share) * 0.35
        };
        match &one.thing.shape {
            Shape::Commit {
                name,
                sort,
                lost,
                mark,
            } => {
                let round = (ROUND * garden::pop(share)).max(1.0) + 3.5 * lift;
                garden::apple(frame, at, round, [edge, area], *lost, &t);
                // Several were melted into one.
                if *sort == Sort::Joined {
                    for x in [-7.0, 0.0, 7.0] {
                        let dot = Path::circle(at + Vector::new(x, 13.0), 2.0);
                        frame.fill(&dot, fade(c.on_accent));
                    }
                }
                // Two boughs come together in it.
                if *sort == Sort::Merge {
                    frame.stroke(&Path::circle(at, round * 0.74), line(edge, 1.2));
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
                    let at = at + Vector::new(round - 2.0, -round + 2.0);
                    frame.fill(&Path::circle(at, 8.0), edge);
                    frame.fill_text(middle(words, at, true, fade(c.on_accent)));
                }
            }
            Shape::Ice(shape) => {
                let pose = ice::Pose {
                    gone,
                    lift,
                    left,
                    share,
                };
                ice::draw(frame, shape, at, [edge, area], pose, c);
            }
            Shape::Dock(shape) => {
                let pose = ice::Pose {
                    gone,
                    lift,
                    left,
                    share,
                };
                dock::draw(frame, shape, at, [edge, area], pose, c);
            }
            Shape::Hive(shape) => {
                let pose = ice::Pose {
                    gone,
                    lift,
                    left,
                    share,
                };
                hive::draw(frame, shape, at, [edge, area], pose, c);
            }
            Shape::Head => {
                let plate = Rectangle::new(at + Vector::new(20.0, -9.0), Size::new(44.0, 20.0));
                let body =
                    Path::rounded_rectangle(plate.position(), plate.size(), theme::RADIUS.into());
                frame.fill(&body, area);
                let words = Text {
                    size: (SMALL - 2.0).into(),
                    ..middle("HEAD", plate.center(), true, fade(c.ground))
                };
                frame.fill_text(words);
                let flap = if gone < 1.0 {
                    0.9 + (gone * 26.0).sin() * 0.8
                } else {
                    0.0
                };
                let on_way = one.thing.at.x - one.since.x;
                let left = if gone < 1.0 && on_way.abs() > 4.0 {
                    on_way < 0.0
                } else {
                    left
                };
                // Under the pointer it hops.
                garden::bird(frame, at - Vector::new(0.0, 4.0 * lift), left, flap, c, &t);
            }
            Shape::Branch { name, here } => {
                let ink = if *here { c.on_accent } else { c.text };
                sign(
                    frame,
                    at,
                    name,
                    *here,
                    [edge, area, fade(ink)],
                    false,
                    [swing, lift],
                );
            }
            Shape::Remote(name) => sign(
                frame,
                at,
                name,
                false,
                [edge, area, fade(c.text)],
                true,
                [swing, lift],
            ),
            Shape::Tag(name) => sign(
                frame,
                at,
                name,
                false,
                [edge, area, fade(c.text)],
                false,
                [swing, lift],
            ),
            Shape::Paper { name, text, wide } => {
                let words_at = at - Vector::new(wide / 2.0 - 10.0, PAPER / 2.0 - 16.0);
                // The sheet gets larger, what is written on it stays where it is.
                let more = 3.0 * lift;
                let corner = at - Vector::new(wide / 2.0 + more, PAPER / 2.0 + more);
                // A corner is folded, as of a sheet.
                let fold = 10.0;
                let (right, low) = (corner.x + wide + 2.0 * more, corner.y + PAPER + 2.0 * more);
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
                let at = words_at;
                frame.fill_text(said(name.clone(), at, SMALL, true, fade(c.on_accent)));
                // A long line gets smaller instead of running over the edge.
                let needs = width_in(text, SMALL - 1.0, theme::CODE);
                let size = (SMALL - 1.0) * ((wide - 16.0) / needs.max(1.0)).min(1.0);
                let words = Text {
                    font: theme::CODE,
                    ..said(
                        text.clone(),
                        at + Vector::new(0.0, 20.0),
                        size,
                        false,
                        fade(c.on_accent),
                    )
                };
                frame.fill_text(words);
            }
        }
    }

    /// Everything that does not move: sky and ground, the shelf and what stands on it.
    fn scenery(&self, frame: &mut Frame, t: &garden::Tones) {
        let c = self.c;
        let scene = &self.scene;
        let night = c.ground.r < 0.5;
        let lands = scene.rooms.iter().filter_map(|r| match r.kind {
            Kind::Land(floor) => Some((r, floor)),
            Kind::Holder(_) => None,
        });
        // One sky for both where they stand side by side.
        let mut told = None;
        for (room, floor) in lands.clone() {
            if told.is_none_or(|y: f32| (y - floor).abs() > 1.0) {
                let top = if told.is_none() {
                    room.area.y
                } else {
                    room.area.y - SEAM
                };
                garden::sky(frame, scene.size, top, floor, t, [night, told.is_none()]);
                let ground =
                    Rectangle::new(Point::new(0.0, floor), Size::new(scene.size.width, SOIL));
                garden::ground(frame, ground, c, t);
            }
            told = Some(floor);
            let name = Point::new(room.area.x + ROOM, floor + SOIL / 2.0 + 3.0);
            frame.fill_text(said(room.name.clone(), name, SMALL, true, c.text));
            let wide = width_in(&room.name, SMALL, theme::STRONG) + GAP;
            let whole = wide + width_in(&room.note, SMALL - 1.0, theme::TEXT) + 2.0 * ROOM;
            if whole < room.area.width {
                let at = name + Vector::new(wide, 0.0);
                frame.fill_text(said(room.note.clone(), at, SMALL - 1.0, false, c.text));
            }
        }
        if let Some(plank) = scene.plank {
            garden::plank(frame, plank, t);
        }
        for room in &scene.rooms {
            let Kind::Holder(nth) = room.kind else {
                continue;
            };
            let area = room.area;
            garden::holder(frame, area, LIP, nth, c, t);
            let at = Point::new(area.x + 2.0, EDGE + 8.0);
            frame.fill_text(said(room.name.clone(), at, LABEL, true, c.text));
            let at = at + Vector::new(0.0, 19.0);
            frame.fill_text(said(room.note.clone(), at, SMALL - 1.0, false, c.soft));
        }
        for (blank, words) in &scene.blanks {
            let radius = theme::RADIUS.into();
            let body = Path::rounded_rectangle(blank.position(), blank.size(), radius);
            let mut stroke = line(t.wood, 1.4);
            stroke.line_dash = LineDash {
                segments: &[5.0, 5.0],
                offset: 0,
            };
            frame.stroke(&body, stroke);
            frame.fill_text(middle(words, blank.center(), false, c.soft));
        }
    }

    fn picture(&self, frame: &mut Frame, state: &State) {
        let c = self.c;
        let t = garden::Tones {
            sky: self.sky,
            ..garden::Tones::of(c)
        };
        match (self.scene.sea, &self.scene.port) {
            _ if self.scene.comb.is_some() => {
                if let Some(ground) = &self.scene.comb {
                    hive::scenery(frame, self.scene.size, ground, c);
                }
            }
            (Some(sea), _) => ice::scenery(frame, self.scene.size, sea, c),
            (_, Some(port)) => dock::scenery(frame, self.scene.size, port, c),
            _ => self.scenery(frame, &t),
        }
        for (from, to, words) in &self.scene.arrows {
            let along = *to - *from;
            let long = along.x.hypot(along.y).max(1.0);
            let ahead = Vector::new(along.x / long, along.y / long);
            let aside = Vector::new(-ahead.y, ahead.x);
            let path = Path::new(|p| {
                p.move_to(*from);
                p.line_to(*to);
                p.move_to(*to - ahead * 7.0 + aside * 5.0);
                p.line_to(*to);
                p.line_to(*to - ahead * 7.0 - aside * 5.0);
            });
            frame.stroke(&path, line(c.hue.ink, 2.2));
            // Above an arrow that lies, beside one that stands.
            let half = Point::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
            let wide = width_in(words, SMALL - 1.0, theme::CODE);
            let at = if along.y.abs() > along.x.abs() {
                half + Vector::new(GAP + wide / 2.0, 0.0)
            } else {
                half - Vector::new(0.0, 13.0)
            };
            frame.fill_text(Text {
                font: theme::CODE,
                size: (SMALL - 1.0).into(),
                ..middle(words, at, false, c.text)
            });
        }
        if let Some((foot, words)) = &self.scene.sprout {
            garden::sprout(frame, *foot, &t);
            let at = *foot - Vector::new(0.0, 62.0);
            frame.fill_text(middle(words, at, true, c.text));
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
        for (key, foot) in &self.scene.trunks {
            if let Some(one) = all.get(key.as_str()) {
                let share = one.grown.get(1.0);
                let bow = garden::trunk(*foot, one.at());
                garden::limb(frame, bow, 24.0, 11.0, share, &t);
                garden::leaves(frame, bow, share, 40, &t);
            }
        }
        for (nth, way) in self.scene.ways.iter().enumerate() {
            let (Some(from), Some(to)) = (all.get(way.from.as_str()), all.get(way.to.as_str()))
            else {
                continue;
            };
            let share = to.grown.get(1.0).min(from.grown.get(1.0));
            if self.scene.sea.is_some() {
                ice::way(frame, from, to, way.lost, share, c);
                continue;
            }
            if self.scene.port.is_some() {
                dock::way(frame, from, to, way.lost, share, c);
                continue;
            }
            if self.scene.comb.is_some() {
                hive::way(frame, from, to, way.lost, share, c);
                continue;
            }
            let bow = garden::way(from.at(), to.at());
            if way.lost {
                let mut stroke = line(c.mark.scale_alpha(share), 1.8);
                stroke.line_dash = LineDash {
                    segments: &[3.0, 5.0],
                    offset: 0,
                };
                let [a, b, d, e] = bow;
                let path = Path::new(|p| {
                    p.move_to(a);
                    p.bezier_curve_to(b, d, e);
                });
                frame.stroke(&path, stroke);
            } else {
                // The further out, the thinner.
                let thick = |at: Point| (11.0 - at.x / 150.0).max(5.0);
                let (a, b) = (thick(from.at()), thick(to.at()));
                garden::limb(frame, bow, a, b, share, &t);
                garden::leaves(frame, bow, share, nth * 5, &t);
            }
        }
        // What leaves lies under what comes.
        let mut order: Vec<&Moving> = all.into_values().collect();
        order.sort_by_key(|one| (one.thing.layer(), !one.leaves));
        for one in order {
            if state.apart.contains(&one.thing.key) {
                continue;
            }
            self.draw_thing(frame, one, state.left);
        }
        for thing in &self.scene.things {
            if self.fresh.contains(&thing.key) && !state.apart.contains(&thing.key) {
                self.ring(frame, thing, c.hue.ink, 2.5, false);
            }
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
            at: Vector::new(state.from_left.get(end.at.x), state.from_top.get(end.at.y)),
        }
    }

    fn find(&self, at: Point, near: f32) -> Option<&Thing> {
        let here = self.scene.things.iter();
        let here = here.filter(|t| t.area().expand(near).contains(at));
        here.max_by_key(|t| t.layer())
    }

    /// What lies on a floe goes where the floe goes.
    fn riders(&self, held: &Thing) -> Vec<&Thing> {
        if !held.bears() {
            return Vec::new();
        }
        let place = held.area();
        let all = self.scene.things.iter();
        all.filter(|t| t.layer() > held.layer() && place.contains(t.at))
            .collect()
    }

    /// The command for letting something go here, and the thing it falls on.
    fn falls(&self, what: &Thing, at: Point) -> Option<(String, Option<&Thing>)> {
        let repo = self.live?;
        let things = self.scene.things.iter();
        let mut here: Vec<&Thing> = things
            .filter(|t| t.key != what.key && t.area().expand(10.0).contains(at))
            .collect();
        // What lies on top comes first. Where that takes nothing, what is under it may.
        here.sort_by_key(|t| std::cmp::Reverse(t.layer()));
        for under in here {
            if let Some(line) = repo.carried(&what.who, &under.who, self.goal) {
                return Some((line, Some(under)));
            }
        }
        // Not everything has to be hit: the server and the three places are large.
        let rooms = &self.scene.rooms;
        let ground = &rooms.iter().find(|r| r.area.contains(at))?.is;
        let ground = ground.clone()?;
        repo.carried(&what.who, &ground, self.goal)
            .map(|line| (line, None))
    }

    /// A ring around something.
    fn ring(&self, frame: &mut Frame, thing: &Thing, color: Color, off: f32, dashed: bool) {
        let area = thing.area().expand(off);
        let path = if matches!(thing.shape, Shape::Commit { .. }) {
            Path::circle(thing.at, ROUND + off)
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
        if shell {
            // By night it would melt into the sky.
            frame.stroke(&body, line(self.c.mark, 1.0));
        }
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
                    if one.thing.at != thing.at {
                        one.since = one.at();
                    }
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
            (state.scale, state.from_left, state.from_top) = <_>::default();
            // With the window everything goes at once.
            for one in state.moving.values_mut() {
                (one.x, one.y) = <_>::default();
                one.since = one.thing.at;
            }
        }
        let mut moves = [
            state.scale.step(lie.scale, now, GOING),
            state.from_left.step(lie.at.x, now, GOING),
            state.from_top.step(lie.at.y, now, GOING),
        ]
        .contains(&true);
        for one in state.moving.values_mut() {
            let over = state.over.as_ref() == Some(&one.thing.key) && state.held.is_none();
            moves |= one.step(now, over);
        }
        state
            .moving
            .retain(|_, one| !one.leaves || one.grown.get(0.0) > 0.0);
        if moves || state.going || !same {
            state.picture.clear();
        }
        state.going = moves;
        let first = state.now.replace(now).is_none();
        if self.done && !state.was_done && !first && !smooth::still() {
            state.shower = Some(now);
        }
        state.was_done = self.done;
        state.shower = state
            .shower
            .filter(|at| now.saturating_duration_since(*at) < SHOWER);
        let carried = state.held.as_ref().filter(|h| h.carried);
        let carried = carried.map(|h| h.thing.key.as_str());
        let (mut apart, mut rest): (Vec<&Moving>, Vec<&Moving>) = state
            .moving
            .values()
            .partition(|one| one.apart() || Some(one.thing.key.as_str()) == carried);
        // What lies on something comes up with it, or else it would be covered.
        let mut nth = 0;
        while let Some(under) = apart.get(nth).copied() {
            let room = under.area().expand(8.0);
            let on = |one: &&Moving| {
                one.thing.layer() > under.thing.layer() && one.area().intersects(&room)
            };
            let (up, stay) = rest.into_iter().partition::<Vec<_>, _>(on);
            apart.extend(up);
            rest = stay;
            nth += 1;
        }
        // What leaves lies under what comes.
        apart.sort_by_key(|one| (one.thing.layer(), !one.leaves));
        let apart: Vec<String> = apart.into_iter().map(|o| o.thing.key.clone()).collect();
        if apart != state.apart {
            state.apart = apart;
            state.picture.clear();
        }
        moves || state.shower.is_some()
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
            // What lives by itself takes its next step when it is time.
            if self.live.is_some_and(World::moves) {
                let due = *state.beat.get_or_insert(now + BEAT);
                if now >= due {
                    state.beat = Some(now + BEAT);
                    let message = Message::Lesson(crate::book::Event::Board(Event::Tick));
                    return Some(canvas::Action::publish(message));
                }
                return Some(if moves {
                    canvas::Action::request_redraw()
                } else {
                    canvas::Action::request_redraw_at(due)
                });
            }
            state.beat = None;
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
                let head = state
                    .moving
                    .get("head")
                    .or(state.moving.get("me"))
                    .map(|one| one.at().x);
                let left = match (inside, head) {
                    (Some(at), Some(x)) if (at.x - x).abs() > 12.0 => at.x < x,
                    _ => state.left,
                };
                let turned = left != state.left;
                if turned {
                    state.left = left;
                    state.picture.clear();
                }
                if over != state.over {
                    state.over = over;
                    return Some(canvas::Action::request_redraw());
                }
                turned.then(canvas::Action::request_redraw)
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
        // Each on a sheet of its own: what is covered must not shine through.
        let mut all = vec![picture];
        let mut sheet = |draw: &dyn Fn(&mut Frame)| {
            let mut frame = Frame::new(renderer, bounds.size());
            draw(&mut frame);
            all.push(frame.into_geometry());
        };
        let held = state.held.as_ref().filter(|h| h.carried);
        let riders = held.map_or_else(Vec::new, |h| self.riders(&h.thing));
        for key in &state.apart {
            if riders.iter().any(|t| t.key == *key) {
                continue;
            }
            let Some(one) = state.moving.get(key) else {
                continue;
            };
            sheet(&|frame| {
                lie.on(frame);
                if held.is_some_and(|h| h.thing.key == *key) {
                    // It is in the hand, only its place is left.
                    self.ring(frame, &one.thing, self.c.mark, 0.0, true);
                } else {
                    self.draw_thing(frame, one, state.left);
                    if self.fresh.contains(key) {
                        self.ring(frame, &one.thing, self.c.hue.ink, 2.5, false);
                    }
                }
            });
        }
        let Some(repo) = self.live else {
            return all;
        };
        let c = self.c;
        let things = &self.scene.things;
        let at = cursor.position_in(bounds).map(|at| lie.back(at));
        if let (Some(held), Some(at)) = (held, at) {
            let falls = self.falls(&held.thing, at);
            sheet(&|frame| {
                lie.on(frame);
                // Where it may go is shown before it is there.
                for other in things.iter().filter(|t| t.key != held.thing.key) {
                    if repo
                        .carried(&held.thing.who, &other.who, self.goal)
                        .is_some()
                    {
                        self.ring(frame, other, c.mark, 5.0, true);
                    }
                }
                match &falls {
                    Some((_, Some(onto))) => self.ring(frame, onto, c.hue.bar, 5.0, false),
                    Some((_, None)) => {
                        let rooms = &self.scene.rooms;
                        if let Some(room) = rooms.iter().find(|r| r.area.contains(at)) {
                            let area = room.area;
                            let round = theme::CARD.into();
                            let body = Path::rounded_rectangle(area.position(), area.size(), round);
                            frame.stroke(&body, line(c.hue.bar, 2.0));
                        }
                    }
                    None => {}
                }
                let mut ghost = held.thing.clone();
                ghost.at = at;
                let mut ghost = Moving::new(&ghost, None, 1.0);
                ghost.lift = Glide::at(1.0);
                self.draw_thing(frame, &ghost, state.left);
            });
            for rider in &riders {
                let mut ghost = (*rider).clone();
                ghost.at = at + (rider.at - held.thing.at);
                let ghost = Moving::new(&ghost, None, 1.0);
                sheet(&|frame| {
                    lie.on(frame);
                    self.draw_thing(frame, &ghost, state.left);
                });
            }
            if let Some((line, _)) = &falls {
                sheet(&|frame| self.plate(frame, lie, at, &format!("$ {line}"), true));
            }
            return all;
        }
        if self.picked.is_some() {
            sheet(&|frame| {
                lie.on(frame);
                for thing in things
                    .iter()
                    .filter(|t| Some(&t.who) == self.picked.as_ref())
                {
                    self.ring(frame, thing, c.hue.bar, 5.0, false);
                }
            });
        }
        let over = state.over.as_ref().filter(|_| self.picked.is_none());
        let over = over.and_then(|key| things.iter().find(|t| t.key == *key));
        if let Some(over) = over.filter(|t| !t.note.is_empty()) {
            sheet(&|frame| self.plate(frame, lie, over.at, &over.note, false));
        }
        if let (Some(began), Some(now)) = (state.shower, state.now) {
            let time = now.saturating_duration_since(began).as_secs_f32() / SHOWER.as_secs_f32();
            let tones = garden::Tones::of(c);
            sheet(&|frame| garden::shower(frame, bounds.size(), time, c, &tones));
        }
        all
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
        Told::Listed => say([
            "The list is open, the oldest commit on top. Say what is to become of each, then save.",
            "Список відкрито, найстаріший коміт угорі. Скажіть, що зробити з кожним, і збережіть.",
            "Список открыт, самый старый коммит сверху. Скажите, что сделать с каждым, и сохраните.",
        ]),
        Told::Stashed(_) => say([
            "Your work lies in the drawer, the folder is clean. git stash pop brings it back.",
            "Ваша робота в шухляді, тека чиста. Повернути її: git stash pop.",
            "Ваша работа в ящике, папка чистая. Вернуть её: git stash pop.",
        ]),
        Told::Unstashed { kept: false } => say([
            "Your work is back in the folder, and the drawer has one thing less.",
            "Ваша робота знову в теці, а в шухляді на одну річ менше.",
            "Ваша работа снова в папке, а в ящике на одну вещь меньше.",
        ]),
        Told::Unstashed { kept: true } => say([
            "Your work is back in the folder. A copy still lies in the drawer.",
            "Ваша робота знову в теці. Копія ще лежить у шухляді.",
            "Ваша работа снова в папке. Копия ещё лежит в ящике.",
        ]),
        Told::Dropped => say([
            "Thrown away. It is not in the drawer any more.",
            "Викинуто. У шухляді цього більше немає.",
            "Выброшено. В ящике этого больше нет.",
        ]),
        Told::Squashed(from) => say([
            "All the work of {a} is here, but not one of its commits. Now make one of your own.",
            "Уся робота з {a} тут, але жодного її коміту. Тепер зробіть один свій.",
            "Вся работа из {a} здесь, но ни одного её коммита. Теперь сделайте один свой.",
        ])
        .replace("{a}", from),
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
            "Git is still waiting for your answer. Finish that first or call it off: the commands are beside me.",
            "Git ще чекає на вашу відповідь. Спершу завершіть це або скасуйте: команди поруч зі мною.",
            "Git ещё ждёт вашего ответа. Сначала завершите это или отмените: команды рядом со мной.",
        ]),
        Oops::InTheWay(it) => say([
            "{a} has changes that are not saved, and they would be lost. Commit them or put them aside: git stash.",
            "У {a} є незбережені зміни, і вони б загубилися. Закомітьте їх або відкладіть: git stash.",
            "В {a} есть несохранённые изменения, и они бы пропали. Закоммитьте их или отложите: git stash.",
        ])
        .replace("{a}", it),
        Oops::NothingToStash => say([
            "Nothing has changed, so there is nothing to put aside. New files go along only with -u.",
            "Нічого не змінено, тож відкладати нічого. Нові файли йдуть лише з -u.",
            "Ничего не изменено, откладывать нечего. Новые файлы идут только с -u.",
        ]),
        Oops::NoStash => say([
            "The drawer is empty.",
            "Шухляда порожня.",
            "Ящик пустой.",
        ]),
        Oops::NothingWaits => say([
            "There is nothing to go on with here.",
            "Тут немає чого продовжувати.",
            "Здесь нечего продолжать.",
        ]),
        Oops::NothingAbove => say([
            "The first line has nothing above it to melt into. It has to stay pick.",
            "Над першим рядком нічого немає, йому ні з чим злитися. Він має лишитися pick.",
            "Над первой строкой ничего нет, ей не с чем слиться. Она должна остаться pick.",
        ]),
        Oops::Editing => say([
            "The list is open. Here only its own words work: pick, squash, fixup, drop, up, down. Save with :wq, leave with :q!",
            "Список відкрито. Тут діють лише його слова: pick, squash, fixup, drop, up, down. Зберегти: :wq, вийти: :q!",
            "Список открыт. Здесь действуют только его слова: pick, squash, fixup, drop, up, down. Сохранить: :wq, выйти: :q!",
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

    /// Every breakage of the day is broken, can be mended, and does not tell how.
    #[test]
    fn every_breakage_can_be_mended() {
        let mut wrong = Vec::new();
        for tree in Tree::alarms() {
            let id = tree.task.clone();
            let mut board = Board::new(&tree, Language::English).expect("a beginning");
            assert!(
                tree.alarm && tree.why.is_some() && tree.steps.len() == 1,
                "{id}"
            );
            assert!(
                tree.hive || !tree.proof.is_empty(),
                "{id}: nothing proves it"
            );
            board.look();
            if board.done {
                wrong.push(format!("{id}: nothing is broken"));
            }
            let way = &tree.steps[0].way;
            for line in board.world.at_hand(board.aim()) {
                if way.contains(&line) {
                    wrong.push(format!("{id}: `{line}` lies at hand"));
                }
            }
            for line in way {
                if board.done {
                    wrong.push(format!("{id}: mended before `{line}`"));
                }
                drop(board.update(Event::Do(line.clone()), Language::English));
                while board.world.moves() {
                    drop(board.update(Event::Tick, Language::English));
                }
            }
            for line in &tree.proof {
                let said = board.world.clone().run(line);
                if !said.ok || said.lines.is_empty() {
                    wrong.push(format!("{id}: `{line}` says {:?}", said.lines));
                }
            }
            if !board.done {
                let said: Vec<_> = board.story.iter().map(|(t, a)| (t, &a.lines)).collect();
                wrong.push(format!("{id}: not mended: {said:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Another way than ours is as good.
    #[test]
    fn any_repair_counts() {
        let ways: [(&str, &[&str]); 4] = [
            (
                "the-update-that-hangs",
                &["kubectl set image deployment shop shop=shop:2.0"],
            ),
            (
                "fell-out-of-memory",
                &["kubectl set resources deployment shop --limits=memory=96Mi"],
            ),
            ("four-ordered-two-came", &["kubectl uncordon node-2"]),
            ("one-of-two-is-missing", &["docker compose start cache"]),
        ];
        let all = Tree::alarms();
        for (id, way) in ways {
            let tree = all.iter().find(|t| t.task == id).expect(id);
            let mut board = Board::new(tree, Language::English).expect(id);
            for line in way {
                drop(board.update(Event::Do((*line).into()), Language::English));
                while board.world.moves() {
                    drop(board.update(Event::Tick, Language::English));
                }
            }
            assert!(board.done, "{id}: {:?}", board.story);
        }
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
                while board.world.moves() {
                    assert!(!board.done, "{id}: done before it is at rest");
                    drop(board.update(Event::Tick, Language::English));
                }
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
        assert!(board.last.as_ref().is_some_and(|(_, a)| !a.ok) && board.back.len() == 1);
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
    fn hand(board: &Board, from: &Who, to: &Who) -> Option<Event> {
        use canvas::Program;
        let place = Size::new(900.0, 520.0);
        let c = theme::colors(true);
        let (scene, natural) = board.laid(&board.world, c, Language::English, place);
        let chart = Chart {
            natural,
            scene,
            fresh: Vec::new(),
            done: false,
            sky: theme::colors(true).side,
            c: theme::colors(true),
            most: LARGEST,
            live: Some(&board.world),
            goal: &board.goal,
            picked: None,
        };
        let bounds = Rectangle::new(Point::new(40.0, 70.0), place);
        let lie = chart.lie(place);
        let at = |what: &Who| {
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
        let (fix, main) = (
            Who::Git(Target::Branch("fix".into())),
            Who::Git(Target::Branch("main".into())),
        );
        let pressed = hand(&board, &fix, &fix);
        assert!(matches!(&pressed, Some(Event::Pick(Some(what))) if *what == fix));
        let carried = hand(&board, &fix, &main).expect("a command");
        assert!(matches!(&carried, Event::Do(line) if line == "git merge fix"));
        drop(board.update(carried, Language::English));
        assert_eq!(
            board.world.git().expect("git").branches["main"],
            board.world.git().expect("git").branches["fix"]
        );
        // Where Git has nothing for it, everything stays.
        assert!(hand(&board, &Who::Git(Target::Commit(0)), &main).is_none());
    }

    /// A frame that comes late shows the end of the way, not the beginning.
    #[test]
    fn a_late_frame_does_not_leave_anything_half_way() {
        crate::smooth::keep_still(false);
        let (_, mut board) = boards().find(|(id, _)| id == "git-tidy").expect("it");
        let place = Size::new(900.0, 520.0);
        fn chart(board: &Board, place: Size) -> Chart<'_> {
            let c = theme::colors(true);
            let (scene, natural) = board.laid(&board.world, c, Language::English, place);
            Chart {
                natural,
                scene,
                fresh: Vec::new(),
                done: false,
                sky: theme::colors(true).side,
                c: theme::colors(true),
                most: LARGEST,
                live: None,
                goal: &board.goal,
                picked: None,
            }
        }
        let (mut state, start) = (State::default(), Instant::now());
        chart(&board, place).step(&mut state, start, place);
        chart(&board, place).step(&mut state, start + 3 * GOING, place);
        drop(board.update(Event::Do("git rebase main".into()), Language::English));
        assert!(chart(&board, place).step(&mut state, start + 4 * GOING, place));
        assert!(state.going);
        assert!(!chart(&board, place).step(&mut state, start + 9 * GOING, place));
        for one in state.moving.values() {
            assert!(one.at().distance(one.thing.at) < 0.1);
        }
    }

    /// As it begins and as it ends, on the board and in the goal.
    fn both(board: &Board) -> Vec<(&World, Size)> {
        let places = [
            Size::new(860.0, 440.0),
            Size::new(480.0, 440.0),
            Size::new(600.0, 300.0),
        ];
        let both = [&board.begun, &board.goal];
        let all = both.into_iter();
        all.flat_map(|repo| places.map(|place| (repo, place)))
            .collect()
    }

    #[test]
    fn everything_on_the_board_can_be_reached() {
        crate::load_font();
        for (id, mut board) in boards() {
            while board.step < board.tree.steps.len() {
                for (repo, place) in both(&board) {
                    let c = theme::colors(true);
                    let (scene, natural) = board.laid(repo, c, Language::English, place);
                    let chart = Chart {
                        scene,
                        natural,
                        fresh: Vec::new(),
                        done: false,
                        sky: theme::colors(true).side,
                        c: theme::colors(true),
                        most: 1.0,
                        live: Some(repo),
                        goal: &board.goal,
                        picked: None,
                    };
                    for thing in &chart.scene.things {
                        // On a floe lie the files, but its name is free.
                        let at = if thing.bears() {
                            thing.area().position() + Vector::new(20.0, 18.0)
                        } else {
                            thing.at
                        };
                        let found = chart.find(at, 2.0).map(|t| &t.key);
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
                board.world = board.goal.clone();
                board.done = true;
                board.next(Language::English);
            }
        }
    }

    /// Whatever the pointer is on comes forward, and what lies on it must not vanish behind it.
    #[test]
    fn nothing_vanishes_under_the_pointer() {
        crate::load_font();
        crate::smooth::keep_still(false);
        let place = Size::new(860.0, 440.0);
        for (id, mut board) in boards() {
            while board.step < board.tree.steps.len() {
                stays_in_sight(&id, &board, place);
                board.world = board.goal.clone();
                board.done = true;
                board.next(Language::English);
            }
        }
    }

    fn stays_in_sight(id: &str, board: &Board, place: Size) {
        let c = theme::colors(true);
        let (scene, natural) = board.laid(&board.begun, c, Language::English, place);
        let chart = Chart {
            scene,
            natural,
            fresh: Vec::new(),
            done: false,
            sky: c.side,
            c,
            most: LARGEST,
            live: Some(&board.begun),
            goal: &board.goal,
            picked: None,
        };
        let start = Instant::now();
        for thing in &chart.scene.things {
            let mut state = State::default();
            chart.step(&mut state, start, place);
            state.over = Some(thing.key.clone());
            chart.step(&mut state, start + GOING / 9, place);
            chart.step(&mut state, start + GOING / 5, place);
            let nth = |key: &String| state.apart.iter().position(|k| k == key);
            let under = nth(&thing.key).expect(&thing.key);
            for other in &chart.scene.things {
                let on = other.layer() > thing.layer();
                if on && other.area().intersects(&thing.area()) {
                    let up = nth(&other.key).is_some_and(|at| at > under);
                    assert!(up, "{id}: {} hides {}", thing.key, other.key);
                }
            }
        }
    }

    #[test]
    fn signs_do_not_lie_on_each_other() {
        crate::load_font();
        for (id, mut board) in boards() {
            while board.step < board.tree.steps.len() {
                for (repo, place) in both(&board) {
                    let c = theme::colors(true);
                    let (scene, _) = board.laid(repo, c, Language::English, place);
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
                board.world = board.goal.clone();
                board.done = true;
                board.next(Language::English);
            }
        }
    }
}
