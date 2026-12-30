//! The live map: what the learner has in the cluster right now, and what leads where. It stands
//! above the terminal, and after a check it says where the way of a request ends.

use std::collections::BTreeMap;
use std::time::Duration;

use iced::widget::canvas::{self, Cache, Frame, Geometry, LineDash, Path, Text};
use iced::widget::{canvas as drawn, column, container, responsive, row, scrollable, space};
use iced::{
    Center, Color, Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse,
};
use kubatlas_content::{Kind as TaskKind, Language};
use kubatlas_grader::Report;
use kubatlas_lab::{Fault, Group, Health, Place, Pod, Sight};

use crate::app::{App, LabState, Message, Page, Stage, Work};
use crate::scene::line;
use crate::smooth::{Glide, frame};
use crate::theme::{self, BODY, Colors, GAP, NEAR, ROOM, SMALL, TIGHT};
use crate::view::{View, icon_of_break, narrow, small, strong, text, width_in};

/// How long something new grows, and a line is drawn.
const GROWING: Duration = Duration::from_millis(420);
const EDGE: f32 = 16.0;
/// Between two cards that stand on each other.
const APART: f32 = 10.0;
const LOW: f32 = 46.0;
/// Half the width of a pod, and from the middle of one to the next.
const POD: f32 = 10.0;
const STEP: f32 = 23.0;
/// So many pods stand beside the name. More of them stand below it.
const BESIDE: usize = 4;
const MOST: usize = 40;

/// How something is, by its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Good,
    Waiting,
    Bad,
    Quiet,
}

impl Tone {
    fn of(health: Health) -> Self {
        match health {
            Health::Good => Self::Good,
            Health::Waiting => Self::Waiting,
            Health::Bad => Self::Bad,
            Health::Done => Self::Quiet,
        }
    }

    /// The edge and the area.
    fn paint(self, c: Colors) -> [Color; 2] {
        let [good, warn, bad] = c.signs;
        match self {
            Self::Good => [good.bar, good.fill],
            Self::Waiting => [warn.bar, warn.fill],
            Self::Bad => [bad.bar, bad.fill],
            Self::Quiet => [c.mark, c.raised],
        }
    }
}

/// A piece of the map that answers to the pointer.
#[derive(Debug, Clone, PartialEq)]
struct Spot {
    key: String,
    at: Rectangle,
    name: String,
    how: String,
    /// What a press types into the terminal.
    ask: String,
}

#[derive(Debug, Clone, PartialEq)]
struct Card {
    key: String,
    at: Rectangle,
    name: String,
    under: String,
    tone: Tone,
    guarded: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Dot {
    key: String,
    at: Point,
    /// Nothing: one that is wanted and not there yet.
    tone: Option<Tone>,
}

#[derive(Debug, Clone, PartialEq)]
struct Link {
    key: String,
    from: Point,
    to: Point,
    tone: Tone,
    /// It does not arrive.
    cut: bool,
}

/// Everything in its place.
#[derive(Debug, Clone, PartialEq, Default)]
struct Plan {
    titles: Vec<(Point, String)>,
    cards: Vec<Card>,
    dots: Vec<Dot>,
    links: Vec<Link>,
    /// The small ones first: a pod lies on the card of its group.
    spots: Vec<Spot>,
    tall: f32,
}

/// What a pod says about itself, in one line.
fn how(pod: &Pod, language: Language) -> String {
    let mut said = if pod.why.is_empty() {
        "Running".to_owned()
    } else {
        pod.why.clone()
    };
    if pod.restarts > 0 {
        let name = match language {
            Language::English => "restarts",
            Language::Ukrainian => "перезапусків",
            Language::Russian => "перезапусков",
        };
        said = format!("{said}, {name}: {}", pod.restarts);
    }
    said
}

fn rows_of(group: &Group, wide: f32) -> (usize, usize) {
    let all = group.pods.len().max(group.want).min(MOST);
    let across = (((wide - 24.0) / STEP) as usize).max(1);
    (all, across)
}

fn height_of(group: &Group, wide: f32) -> f32 {
    let (all, across) = rows_of(group, wide);
    if all <= BESIDE {
        LOW
    } else {
        LOW + 2.0 + all.div_ceil(across) as f32 * STEP
    }
}

impl Plan {
    fn of(sight: &Sight, wide: f32, told: bool, language: Language) -> Self {
        let mut plan = Self {
            tall: NEAR,
            ..Self::default()
        };
        for place in &sight.places {
            let title = Point::new(EDGE, plan.tall + 10.0);
            plan.titles.push((title, place.name.clone()));
            plan.tall += 26.0;
            plan.place(place, wide, told, language);
            plan.tall += NEAR;
        }
        plan
    }

    /// A small one stands in the middle of the room. The name of the namespace stays above.
    fn centred(mut self, room: Size) -> Self {
        if self.titles.len() != 1 || self.tall >= room.height {
            return self;
        }
        let right = self.cards.iter().map(|c| c.at.x + c.at.width);
        let x = ((room.width - right.fold(0.0, f32::max) - EDGE) / 2.0).max(0.0);
        // The name takes room at the top, so the middle of the rest lies a little higher.
        let by = Vector::new(x, (room.height - self.tall - 12.0).max(0.0) / 2.0);
        for card in &mut self.cards {
            card.at = card.at + by;
        }
        for spot in &mut self.spots {
            spot.at = spot.at + by;
        }
        for dot in &mut self.dots {
            dot.at += by;
        }
        for link in &mut self.links {
            link.from += by;
            link.to += by;
        }
        self
    }

    fn place(&mut self, place: &Place, wide: f32, told: bool, language: Language) {
        let (top, room) = (self.tall, wide - 2.0 * EDGE);
        let ns = &place.name;
        if place.doors.is_empty() && place.services.is_empty() {
            // Nothing leads anywhere: they stand side by side.
            let across = ((room / 230.0) as usize).clamp(1, 4);
            let each = (room - (across - 1) as f32 * APART) / across as f32;
            for line in place.groups.chunks(across) {
                let tall = line.iter().map(|g| height_of(g, each));
                let tall = tall.fold(LOW, f32::max);
                for (i, group) in line.iter().enumerate() {
                    let x = EDGE + i as f32 * (each + APART);
                    let at = Rectangle::new(Point::new(x, self.tall), Size::new(each, tall));
                    self.group(ns, group, at, language);
                }
                self.tall += tall + APART;
            }
            return;
        }
        let between = (room * 0.08).clamp(30.0, 72.0);
        let small = (room * 0.25).clamp(104.0, 200.0);
        let doors = !place.doors.is_empty();
        let services_at = if doors { EDGE + small + between } else { EDGE };
        let groups_at = services_at + small + between;
        let last = (EDGE + room - groups_at).clamp(130.0, 460.0);

        let stack = |n: usize| (n as f32 * (LOW + APART) - APART).max(0.0);
        let groups: Vec<f32> = place.groups.iter().map(|g| height_of(g, last)).collect();
        let high = groups.iter().sum::<f32>() + APART * groups.len().saturating_sub(1) as f32;
        let tall = high
            .max(stack(place.doors.len()))
            .max(stack(place.services.len()));

        let mut y = top + (tall - high) / 2.0;
        let mut entries = Vec::new();
        for (group, high) in place.groups.iter().zip(groups) {
            let at = Rectangle::new(Point::new(groups_at, y), Size::new(last, high));
            self.group(ns, group, at, language);
            entries.push(Point::new(at.x, at.center_y()));
            y += high + APART;
        }

        let mut middle = BTreeMap::new();
        let mut y = top + (tall - stack(place.services.len())) / 2.0;
        for service in &place.services {
            let at = Rectangle::new(Point::new(services_at, y), Size::new(small, LOW));
            y += LOW + APART;
            middle.insert(service.name.as_str(), at);
            let from = Point::new(at.x + at.width, at.center_y());
            // The numbers of ports are not to be seen from outside, so only a check tells of them.
            let secret = matches!(service.fault, Some(Fault::Port { .. })) && !told;
            let tone = match &service.fault {
                _ if secret => Tone::Quiet,
                None if service.leads.is_empty() => Tone::Quiet,
                None => Tone::Good,
                Some(Fault::NotReady) => Tone::Waiting,
                Some(_) => Tone::Bad,
            };
            let key = format!("{ns}/service/{}", service.name);
            for lead in &service.leads {
                if let Some(to) = entries.get(*lead) {
                    self.links.push(Link {
                        key: format!("{key}/{lead}"),
                        from,
                        to: *to,
                        tone,
                        cut: tone == Tone::Bad,
                    });
                }
            }
            if matches!(service.fault, Some(Fault::Label { .. })) {
                self.links.push(Link {
                    key: format!("{key}/end"),
                    from,
                    to: from + Vector::new(between * 0.55, 0.0),
                    tone,
                    cut: true,
                });
            }
            let found = service.leads.len();
            let how = match language {
                _ if found > 0 => format!("Service :{}", service.ports),
                Language::English => "finds no pod".into(),
                Language::Ukrainian => "не знаходить жодного пода".into(),
                Language::Russian => "не находит ни одного пода".into(),
            };
            self.spots.push(Spot {
                key: key.clone(),
                at,
                name: service.name.clone(),
                how,
                ask: format!("kubectl -n {ns} describe service {}", service.name),
            });
            let under = if service.ports.is_empty() {
                "Service".into()
            } else {
                format!("Service :{}", service.ports)
            };
            self.cards.push(Card {
                key,
                at,
                name: service.name.clone(),
                under,
                tone,
                guarded: false,
            });
        }

        let mut y = top + (tall - stack(place.doors.len())) / 2.0;
        for door in &place.doors {
            let at = Rectangle::new(Point::new(EDGE, y), Size::new(small, LOW));
            y += LOW + APART;
            let from = Point::new(at.x + at.width, at.center_y());
            let key = format!("{ns}/{}/{}", door.kind, door.name);
            for way in &door.ways {
                let there = middle.get(way.service.as_str());
                // As with a Service: only a check tells of a wrong port.
                let secret = matches!(way.fault, Some(Fault::NoPort { .. })) && !told;
                let bad = way.fault.is_some() && !secret;
                let end = from + Vector::new(between * 0.55, 0.0);
                self.links.push(Link {
                    key: format!("{key}/{}", way.service),
                    from,
                    to: there.map_or(end, |s| Point::new(s.x, s.center_y())),
                    tone: match way.fault {
                        None => Tone::Good,
                        Some(_) if secret => Tone::Quiet,
                        Some(_) => Tone::Bad,
                    },
                    cut: bad,
                });
            }
            let shows = |f: &Fault| told || !matches!(f, Fault::NoPort { .. });
            let lost = door
                .ways
                .iter()
                .any(|w| w.fault.as_ref().is_some_and(shows));
            let host = if door.host.is_empty() {
                "*"
            } else {
                &door.host
            };
            self.spots.push(Spot {
                key: key.clone(),
                at,
                name: door.name.clone(),
                how: format!("{} {host}", door.kind),
                ask: format!(
                    "kubectl -n {ns} describe {} {}",
                    door.kind.to_lowercase(),
                    door.name
                ),
            });
            self.cards.push(Card {
                key,
                at,
                name: door.name.clone(),
                under: format!("{} {host}", door.kind),
                tone: if lost { Tone::Bad } else { Tone::Good },
                guarded: false,
            });
        }
        self.tall = top + tall + APART;
    }

    fn group(&mut self, ns: &str, group: &Group, at: Rectangle, language: Language) {
        let key = format!("{ns}/{}/{}", group.kind, group.name);
        let (all, across) = rows_of(group, at.width);
        let beside = all <= BESIDE;
        let first = if beside {
            let x = at.x + at.width - 12.0 - POD - (all.max(1) - 1) as f32 * STEP;
            Point::new(x, at.y + LOW / 2.0)
        } else {
            Point::new(at.x + 12.0 + POD, at.y + LOW + POD)
        };
        for nth in 0..all {
            let (x, y) = if beside {
                (nth, 0)
            } else {
                (nth % across, nth / across)
            };
            let middle = first + Vector::new(x as f32 * STEP, y as f32 * STEP);
            let pod = group.pods.get(nth);
            let key = pod.map_or_else(
                || format!("{key}/{nth}"),
                |p| format!("{ns}/pod/{}", p.name),
            );
            if let Some(pod) = pod {
                self.spots.insert(
                    0,
                    Spot {
                        key: key.clone(),
                        at: Rectangle::new(middle, Size::ZERO).expand(STEP / 2.0),
                        name: pod.name.clone(),
                        how: how(pod, language),
                        ask: format!("kubectl -n {ns} describe pod {}", pod.name),
                    },
                );
            }
            self.dots.push(Dot {
                key,
                at: middle,
                tone: pod.map(|p| Tone::of(p.state)),
            });
        }
        let worst = |h: Health| group.pods.iter().any(|p| p.state == h);
        let tone = if worst(Health::Bad) {
            Tone::Bad
        } else if worst(Health::Waiting) || group.pods.len() < group.want {
            Tone::Waiting
        } else {
            Tone::Quiet
        };
        let count = if group.kind == "Pod" || group.want == 0 && group.pods.is_empty() {
            group.kind.clone()
        } else {
            format!("{} {}/{}", group.kind, group.ready(), group.want)
        };
        let mut how = count.clone();
        if group.guarded {
            how += " + NetworkPolicy";
        }
        self.spots.push(Spot {
            key: key.clone(),
            at,
            name: group.name.clone(),
            how,
            ask: format!(
                "kubectl -n {ns} describe {} {}",
                group.kind.to_lowercase(),
                group.name
            ),
        });
        self.cards.push(Card {
            key,
            at,
            name: group.name.clone(),
            under: count,
            tone,
            guarded: group.guarded,
        });
    }
}

/// The map as a drawing.
struct Chart {
    plan: Plan,
    c: Colors,
}

/// Something on its way to its place.
struct Moving {
    x: Glide<f32>,
    y: Glide<f32>,
    grown: Glide<f32>,
    edge: Glide<Color>,
    area: Glide<Color>,
}

impl Default for Moving {
    /// Where it stands and its colours are simply there; it grows out of nothing.
    fn default() -> Self {
        Self {
            x: Glide::default(),
            y: Glide::default(),
            grown: Glide::at(0.0),
            edge: Glide::default(),
            area: Glide::default(),
        }
    }
}

impl Moving {
    fn step(&mut self, at: Point, colors: [Color; 2], now: std::time::Instant) -> bool {
        let moves = [
            self.grown.step(1.0, now, GROWING),
            self.x.step(at.x, now, GROWING),
            self.y.step(at.y, now, GROWING),
            self.edge.step(colors[0], now, GROWING),
            self.area.step(colors[1], now, GROWING),
        ];
        moves.contains(&true)
    }
}

#[derive(Default)]
struct State {
    moving: BTreeMap<String, Moving>,
    over: Option<usize>,
    known: Option<(Plan, Colors)>,
    picture: Cache,
}

/// One pod: a hexagon, as in the sign of Kubernetes software everywhere.
fn hexagon(at: Point, size: f32) -> Path {
    Path::new(|p| {
        for i in 0..6 {
            let turn = std::f32::consts::FRAC_PI_3 * i as f32 - std::f32::consts::FRAC_PI_2;
            let corner = at + Vector::new(turn.cos() * size, turn.sin() * size);
            if i == 0 {
                p.move_to(corner);
            } else {
                p.line_to(corner);
            }
        }
        p.close();
    })
}

/// From one card to another, level at both ends.
fn bow(from: Point, to: Point, share: f32) -> (Path, Point) {
    let half = (to.x - from.x) / 2.0;
    let at = |t: f32| {
        let (a, b) = (from + Vector::new(half, 0.0), to - Vector::new(half, 0.0));
        let s = 1.0 - t;
        let mix = |p: [f32; 4]| {
            s * s * s * p[0] + 3.0 * s * s * t * p[1] + 3.0 * s * t * t * p[2] + t * t * t * p[3]
        };
        Point::new(mix([from.x, a.x, b.x, to.x]), mix([from.y, a.y, b.y, to.y]))
    };
    let path = Path::new(|p| {
        p.move_to(from);
        for i in 1..=24 {
            p.line_to(at(share * i as f32 / 24.0));
        }
    });
    (path, at(0.5))
}

fn cross(frame: &mut Frame, at: Point, c: Colors, tone: Tone) {
    let [edge, _] = tone.paint(c);
    frame.fill(&Path::circle(at, 9.0), c.side);
    let arm = 4.5;
    for way in [-1.0, 1.0] {
        let end = Vector::new(arm, arm * way);
        frame.stroke(&Path::line(at - end, at + end), line(edge, 2.4));
    }
}

/// As much of the words as there is room for.
fn cut(words: &str, size: f32, bold: bool, room: f32) -> String {
    let font = if bold { theme::STRONG } else { theme::TEXT };
    if width_in(words, size, font) <= room {
        return words.to_owned();
    }
    let mut kept = words.to_owned();
    while kept.pop().is_some() {
        let shown = format!("{kept}…");
        if width_in(&shown, size, font) <= room {
            return shown;
        }
    }
    String::new()
}

fn said(content: String, position: Point, size: f32, bold: bool, color: Color) -> Text {
    Text {
        content,
        position,
        color,
        size: size.into(),
        font: if bold { theme::STRONG } else { theme::TEXT },
        align_y: iced::alignment::Vertical::Center,
        ..Text::default()
    }
}

impl Chart {
    fn find(&self, cursor: Point) -> Option<usize> {
        self.plan.spots.iter().position(|s| s.at.contains(cursor))
    }

    fn picture(&self, frame: &mut Frame, state: &State) {
        let c = self.c;
        for (at, name) in &self.plan.titles {
            frame.fill_text(said(name.clone(), *at, SMALL, true, c.soft));
        }
        let grown = |key: &str| state.moving.get(key).map_or(1.0, |m| m.grown.get(1.0));
        for link in &self.plan.links {
            let share = grown(&link.key);
            let [edge, _] = link.tone.paint(c);
            let (path, middle) = bow(link.from, link.to, share);
            let mut pen = line(edge.scale_alpha(share), 2.0);
            if link.cut {
                let segments: &'static [f32] = &[5.0, 5.0];
                pen.line_dash = LineDash {
                    segments,
                    offset: 0,
                };
            }
            frame.stroke(&path, pen);
            // Where it starts and where it arrives.
            frame.fill(&Path::circle(link.from, 3.0), edge);
            if link.cut {
                // On its way to a card the cross stands between the two, not under the card.
                let inside = link.to + Vector::new(1.0, 0.0);
                let arrives = self.plan.cards.iter().any(|card| card.at.contains(inside));
                let at = if arrives { middle } else { link.to };
                cross(frame, at, c, link.tone);
            } else if share > 0.98 {
                frame.fill(&Path::circle(link.to, 3.0), edge);
            }
        }
        for card in &self.plan.cards {
            let moving = state.moving.get(&card.key);
            let share = grown(&card.key);
            let x = moving.map_or(card.at.x, |m| m.x.get(card.at.x));
            let y = moving.map_or(card.at.y, |m| m.y.get(card.at.y)) + (1.0 - share) * 8.0;
            let edge = match card.tone {
                Tone::Bad | Tone::Waiting => {
                    let [edge, _] = card.tone.paint(c);
                    moving.map_or(edge, |m| m.edge.get(edge))
                }
                _ => c.line,
            };
            let at = Point::new(x, y);
            let body = Path::rounded_rectangle(at, card.at.size(), theme::CARD.into());
            frame.fill(&body, c.ground.scale_alpha(share));
            frame.stroke(&body, line(edge.scale_alpha(share), 1.2));
            if card.guarded {
                // A second wall around it.
                let around = Rectangle::new(at, card.at.size()).expand(3.5);
                let wall = Path::rounded_rectangle(
                    around.position(),
                    around.size(),
                    (theme::CARD + 3.0).into(),
                );
                let mut pen = line(c.lines[5].scale_alpha(share), 1.4);
                let segments: &'static [f32] = &[7.0, 4.0];
                pen.line_dash = LineDash {
                    segments,
                    offset: 0,
                };
                frame.stroke(&wall, pen);
            }
            // Beside the name there may be pods.
            let own = |d: &&Dot| card.at.contains(d.at) && d.at.y < card.at.y + LOW;
            let left = self.plan.dots.iter().filter(own).map(|d| d.at.x - POD);
            let end = left.fold(card.at.x + card.at.width - 2.0, f32::min);
            let room = end - card.at.x - 12.0 - 8.0;
            let name = cut(&card.name, SMALL + 1.0, true, room);
            let under = cut(&card.under, SMALL - 1.0, false, room);
            let ink = |tone: Color| tone.scale_alpha(share);
            frame.fill_text(said(
                name,
                at + Vector::new(12.0, 16.0),
                SMALL + 1.0,
                true,
                ink(c.text),
            ));
            frame.fill_text(said(
                under,
                at + Vector::new(12.0, 32.0),
                SMALL - 1.0,
                false,
                ink(c.soft),
            ));
        }
        for dot in &self.plan.dots {
            let moving = state.moving.get(&dot.key);
            let at = Point::new(
                moving.map_or(dot.at.x, |m| m.x.get(dot.at.x)),
                moving.map_or(dot.at.y, |m| m.y.get(dot.at.y)),
            );
            let Some(tone) = dot.tone else {
                frame.stroke(&hexagon(at, POD - 1.0), line(c.mark.scale_alpha(0.7), 1.0));
                continue;
            };
            let [edge, area] = tone.paint(c);
            let share = grown(&dot.key);
            let edge = moving.map_or(edge, |m| m.edge.get(edge));
            let area = moving.map_or(area, |m| m.area.get(area));
            let shape = hexagon(at, POD * share.max(0.05));
            frame.fill(&shape, area);
            frame.stroke(&shape, line(edge, 1.6));
            // Not by the colour alone.
            let sign = match tone {
                Tone::Bad => "!",
                Tone::Waiting => "…",
                Tone::Quiet => "✓",
                Tone::Good => continue,
            };
            let ink = if tone == Tone::Quiet {
                c.soft
            } else {
                c.on_accent
            };
            frame.fill_text(Text {
                align_x: iced::advanced::text::Alignment::Center,
                ..said(sign.into(), at, SMALL, true, ink.scale_alpha(share))
            });
        }
    }

    /// The name of what the pointer is on, and what a press does.
    fn label(&self, frame: &mut Frame, spot: &Spot) {
        let c = self.c;
        let lines = [(&spot.name, true), (&spot.how, false)];
        let most = frame.width() - 40.0;
        let lines = lines.map(|(l, bold)| (cut(l, SMALL, bold, most), bold));
        let font = |bold| if bold { theme::STRONG } else { theme::TEXT };
        let wide = lines
            .iter()
            .map(|(l, bold)| width_in(l, SMALL, font(*bold)))
            .fold(0.0, f32::max)
            + 24.0;
        let size = Size::new(wide, 46.0);
        let x = spot.at.center_x() - wide / 2.0;
        let x = x.clamp(4.0, (frame.width() - wide - 4.0).max(4.0));
        let below = spot.at.y + spot.at.height + 6.0;
        let y = if below + size.height <= frame.height() {
            below
        } else {
            (spot.at.y - size.height - 6.0).max(2.0)
        };
        let at = Point::new(x, y);
        let body = Path::rounded_rectangle(at, size, theme::RADIUS.into());
        frame.fill(&body, c.text);
        for (i, (words, bold)) in lines.into_iter().enumerate() {
            let place = at + Vector::new(12.0, 14.0 + 18.0 * i as f32);
            frame.fill_text(said(words, place, SMALL, bold, c.ground));
        }
    }
}

impl canvas::Program<Message> for Chart {
    type State = State;

    fn update(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Some(now) = frame(event) {
            let mut moves = false;
            let (cards, dots, links) = (&self.plan.cards, &self.plan.dots, &self.plan.links);
            let cards = cards.iter().map(|x| (&x.key, x.at.position(), x.tone));
            let dots = dots.iter();
            let dots = dots.filter_map(|x| Some((&x.key, x.at, x.tone?)));
            let links = links.iter().map(|x| (&x.key, x.from, x.tone));
            let all: Vec<_> = cards.chain(dots).chain(links).collect();
            state.moving.retain(|key, _| all.iter().any(|a| a.0 == key));
            for (key, at, tone) in all {
                let one = state.moving.entry(key.clone()).or_default();
                moves |= one.step(at, tone.paint(self.c), now);
            }
            let here = (&self.plan, &self.c);
            let same = state.known.as_ref().is_some_and(|(p, c)| (p, c) == here);
            if !same {
                state.known = Some((self.plan.clone(), self.c));
                state.over = cursor.position_in(bounds).and_then(|at| self.find(at));
            }
            if moves || !same {
                state.picture.clear();
            }
            return moves.then(canvas::Action::request_redraw);
        }
        let over = cursor.position_in(bounds).and_then(|at| self.find(at));
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        if pressed && let Some(spot) = over.and_then(|i| self.plan.spots.get(i)) {
            let ask = Message::Type(spot.ask.clone());
            return Some(canvas::Action::publish(ask).and_capture());
        }
        (over != state.over).then(|| {
            state.over = over;
            canvas::Action::request_redraw()
        })
    }

    fn mouse_interaction(
        &self,
        state: &State,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.over.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        state: &State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let picture = state
            .picture
            .draw(renderer, bounds.size(), |frame| self.picture(frame, state));
        let mut above = Frame::new(renderer, bounds.size());
        if let Some(spot) = state.over.and_then(|i| self.plan.spots.get(i)) {
            let edge =
                Path::rounded_rectangle(spot.at.position(), spot.at.size(), theme::CARD.into());
            above.stroke(&edge, line(self.c.hue.bar, 1.6));
            self.label(&mut above, spot);
        }
        vec![picture, above.into_geometry()]
    }
}

/// One place where a way ends: what it comes from, what it does not reach, and why.
struct Break {
    from: String,
    to: String,
    why: String,
}

fn pick(language: Language, all: [&str; 3]) -> &str {
    let [en, uk, ru] = all;
    match language {
        Language::English => en,
        Language::Ukrainian => uk,
        Language::Russian => ru,
    }
}

/// Why the way ends here, in words.
fn because(fault: &Fault, language: Language) -> (String, String) {
    let say = |all| pick(language, all);
    let pods = say(["pods", "поди", "поды"]).to_owned();
    match fault {
        Fault::Label {
            wants,
            has: Some(has),
        } => (
            has.clone(),
            say([
                "The Service looks for pods with {a}, but the closest ones carry {b}.",
                "Service шукає поди з {a}, а в найближчих стоїть {b}.",
                "Service ищет поды с {a}, а у ближайших стоит {b}.",
            ])
            .replace("{a}", wants)
            .replace("{b}", has),
        ),
        Fault::Label { wants, has: None } => (
            pods,
            say([
                "The Service looks for pods with {a}, and there are none.",
                "Service шукає поди з {a}, а таких немає.",
                "Service ищет поды с {a}, а таких нет.",
            ])
            .replace("{a}", wants),
        ),
        Fault::NotReady => (
            pods,
            say([
                "The pods are found, but none is ready, so no request goes to them.",
                "Поди знайдено, але жоден не готовий, тому запити до них не йдуть.",
                "Поды найдены, но ни один не готов, поэтому запросы к ним не идут.",
            ])
            .to_owned(),
        ),
        Fault::Port { wants, has } if has.is_empty() => (
            pods,
            say([
                "The Service sends to the port {a}, but the pods name no such port.",
                "Service надсилає на порт {a}, але в подах такого порту не названо.",
                "Service отправляет на порт {a}, но в подах такой порт не назван.",
            ])
            .replace("{a}", wants),
        ),
        Fault::Port { wants, has } => (
            format!("{pods} :{has}"),
            say([
                "The Service sends to the port {a}, but the container names {b}.",
                "Service надсилає на порт {a}, а в контейнері вказано {b}.",
                "Service отправляет на порт {a}, а в контейнере указан {b}.",
            ])
            .replace("{a}", wants)
            .replace("{b}", has),
        ),
        Fault::NoService { name } => (
            format!("Service {name}"),
            say([
                "There is no Service {a} in this namespace.",
                "У цьому просторі імен немає Service {a}.",
                "В этом пространстве имён нет Service {a}.",
            ])
            .replace("{a}", name),
        ),
        Fault::NoPort { name, wants } => (
            format!("Service {name}"),
            say([
                "The Service {a} is there, but it has no port {b}.",
                "Service {a} є, але порту {b} в нього немає.",
                "Service {a} есть, но порта {b} у него нет.",
            ])
            .replace("{a}", name)
            .replace("{b}", wants),
        ),
    }
}

/// What the word of Kubernetes for a pod in trouble means, and where to look.
fn trouble(why: &str, language: Language) -> &str {
    pick(
        language,
        match why {
            "ImagePullBackOff" | "ErrImagePull" | "InvalidImageName" => [
                "The image cannot be fetched. Look at its name and its tag.",
                "Образ не вдається завантажити. Перевірте його ім’я й тег.",
                "Образ не удаётся скачать. Проверьте его имя и тег.",
            ],
            "CrashLoopBackOff" | "Error" => [
                "The program ends again and again. Its last words are in the logs, with --previous.",
                "Програма знову й знову завершується. Її останні слова в журналі, з --previous.",
                "Программа снова и снова завершается. Её последние слова в журнале, с --previous.",
            ],
            "OOMKilled" => [
                "It needs more memory than its limit allows.",
                "Йому потрібно більше пам’яті, ніж дозволяє ліміт.",
                "Ему нужно больше памяти, чем разрешает лимит.",
            ],
            "Unschedulable" | "SchedulingGated" => [
                "No node takes it. The events of the pod say what is missing.",
                "Жоден вузол його не бере. Події пода кажуть, чого бракує.",
                "Ни один узел его не берёт. События пода говорят, чего не хватает.",
            ],
            "CreateContainerConfigError" => [
                "A ConfigMap, a Secret or a key in it is missing.",
                "Бракує ConfigMap, Secret або ключа в ньому.",
                "Не хватает ConfigMap, Secret или ключа в нём.",
            ],
            _ => [
                "The pod does not start. Its events say why.",
                "Под не запускається. Його події кажуть чому.",
                "Под не запускается. Его события говорят почему.",
            ],
        },
    )
}

/// Every place where a way ends, from the outside inwards.
fn breaks(sight: &Sight, language: Language) -> Vec<Break> {
    let mut all = Vec::new();
    for place in &sight.places {
        for door in &place.doors {
            for fault in door.ways.iter().filter_map(|w| w.fault.as_ref()) {
                let (to, why) = because(fault, language);
                let from = format!("{} {}", door.kind, door.name);
                all.push(Break { from, to, why });
            }
        }
        for service in &place.services {
            if let Some(fault) = &service.fault {
                let (to, why) = because(fault, language);
                let from = format!("Service {}", service.name);
                all.push(Break { from, to, why });
            }
        }
        for group in &place.groups {
            if let Some(pod) = group.pods.iter().find(|p| p.state == Health::Bad) {
                all.push(Break {
                    from: format!("{} {}", group.kind, group.name),
                    to: pod.why.clone(),
                    why: trouble(&pod.why, language).to_owned(),
                });
            }
        }
    }
    all
}

impl App {
    /// Whether the task that is open has something to do with the cluster and may be looked at.
    /// An exam gives no such help.
    pub fn may_look(&self) -> bool {
        let work = self.work.as_ref().filter(|_| self.page == Page::Task);
        let begun = |w: &Work| matches!(w.stage, Stage::Working | Stage::Checking);
        self.lab_state == LabState::Running
            && work.is_some_and(|w| {
                begun(w) && w.task.kind() == TaskKind::Task && w.task.needs.is_empty()
            })
    }

    /// The map stands above the terminal.
    pub fn mapped(&self) -> bool {
        self.progress.settings.map && self.may_look()
    }

    pub fn map(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let note = |words| -> View<'_> {
            let words = text(words).size(BODY).color(c.soft);
            container(words).center(Fill).padding(ROOM).into()
        };
        let inside = match &self.sight {
            _ if self.blind > 1 => note(w.map_blind),
            None => note(w.map_looking),
            Some(sight) if sight.places.is_empty() => note(w.map_empty),
            Some(sight) => {
                let told = self.told();
                let language = self.language;
                responsive(move |room| {
                    // On the right there is room for the scrollbar.
                    let plan = Plan::of(sight, room.width - 6.0, told, language).centred(room);
                    let tall = plan.tall.max(room.height);
                    let chart = drawn(Chart { plan, c }).width(Fill).height(tall);
                    scrollable(chart)
                        .direction(narrow())
                        .style(theme::scroll(c))
                        .into()
                })
                .into()
            }
        };
        container(inside)
            .width(Fill)
            .height(Fill)
            .clip(true)
            .style(theme::inlay(c, c.side))
            .into()
    }

    /// Whether the learner has asked for a check and has done something before.
    fn told(&self) -> bool {
        let checked = |w: &Work| w.report.is_some() && !w.untouched();
        self.work.as_ref().is_some_and(checked)
    }

    /// Below what the checks have found: where the way of a request ends, drawn and in words.
    pub fn way_ends(&self, work: &Work, report: &Report) -> Option<View<'_>> {
        const SHOWN: usize = 3;
        let (c, w) = (self.colors(), self.words());
        if report.passed() || work.untouched() || !self.may_look() {
            return None;
        }
        let all = breaks(self.sight.as_ref()?, self.language);
        if all.is_empty() {
            return None;
        }
        let bad = c.signs[2];
        let sign = move |words: String, edge: Color| {
            container(
                strong(words, SMALL)
                    .color(c.text)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            )
            .padding([7, 11])
            .style(move |_| container::Style {
                background: Some(c.ground.into()),
                border: iced::border::rounded(theme::CARD).width(1.2).color(edge),
                ..container::Style::default()
            })
        };
        let mut list = column![strong(w.way_ends, BODY)].spacing(ROOM);
        for one in all.into_iter().take(SHOWN) {
            let piece = move || {
                container(space())
                    .width(Length::Fixed(16.0))
                    .height(2)
                    .style(theme::field(bad.bar, 1.0))
            };
            let way = row![
                sign(one.from, c.line),
                piece(),
                icon_of_break(c),
                piece(),
                sign(one.to, bad.bar)
            ]
            .align_y(Center);
            list = list.push(column![way, small(one.why, c.soft)].spacing(NEAR));
        }
        Some(
            container(list.spacing(ROOM).padding(TIGHT))
                .width(Fill)
                .padding(GAP)
                .style(theme::inlay(c, c.side))
                .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shop(replicas: usize) -> Sight {
        let pods: Vec<_> = (0..replicas)
            .map(|i| format!(r#"{{"kind":"Pod","metadata":{{"name":"web-{i}","namespace":"shop","labels":{{"app":"web"}},"ownerReferences":[{{"kind":"StatefulSet","name":"web"}}]}},"status":{{"phase":"Running","containerStatuses":[{{"ready":true}}]}}}}"#))
            .collect();
        let json = format!(
            r#"{{"items":[{{"kind":"StatefulSet","metadata":{{"name":"web","namespace":"shop"}},"spec":{{"replicas":{replicas}}}}},{{"kind":"Service","metadata":{{"name":"web","namespace":"shop"}},"spec":{{"selector":{{"app":"web"}},"ports":[{{"port":80}}]}}}},{}]}}"#,
            pods.join(",")
        );
        Sight::read(&json).unwrap()
    }

    #[test]
    fn everything_stays_inside_at_every_width() {
        crate::load_font();
        for wide in [360.0, 470.0, 620.0, 1300.0] {
            for replicas in [1, 4, 5, 30] {
                let plan = Plan::of(&shop(replicas), wide, true, Language::Russian);
                assert_eq!(plan.dots.len(), replicas);
                for card in &plan.cards {
                    assert!(
                        card.at.x >= 0.0 && card.at.x + card.at.width <= wide,
                        "{wide}"
                    );
                    assert!(card.at.y + card.at.height <= plan.tall);
                }
                for dot in &plan.dots {
                    let own = plan.cards.iter().any(|c| c.at.contains(dot.at));
                    assert!(own, "{replicas} at {wide}: a pod outside of its card");
                }
                assert_eq!(plan.links.len(), 1);
            }
        }
    }

    #[test]
    fn what_is_new_grows_to_its_full_size() {
        let mut one = Moving::default();
        let start = std::time::Instant::now();
        let colors = [theme::DARK.text, theme::DARK.ground];
        let mut last = -1.0;
        for ms in (0..=GROWING.as_millis() as u64 + 40).step_by(20) {
            let now = start + std::time::Duration::from_millis(ms);
            one.step(Point::new(5.0, 5.0), colors, now);
            assert!(one.grown.get(0.0) >= last, "it shrank at {ms}");
            last = one.grown.get(0.0);
        }
        assert!((last - 1.0).abs() < f32::EPSILON, "stuck at {last}");
    }

    #[test]
    fn a_pod_is_found_before_the_card_it_lies_on() {
        let plan = Plan::of(&shop(2), 700.0, false, Language::English);
        let pod = plan.dots[0].at;
        let c = theme::DARK;
        let chart = Chart { plan, c };
        let found = chart.find(pod).map(|i| chart.plan.spots[i].ask.clone());
        let ask = found.unwrap();
        assert!(
            ask.starts_with("kubectl -n shop describe pod web-"),
            "{ask}"
        );
    }
}
