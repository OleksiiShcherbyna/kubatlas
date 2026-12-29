//! Ranks: every subject has a ladder of its own, and every rung a sign of its own.

use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path};
use iced::{Color, Event, Point, Rectangle, Renderer, Theme, Vector, mouse};
use kubatlas_content::Language;

use crate::network::line;
use crate::smooth::{self, Glide, frame};
use crate::theme::{Colors, mix};

/// How many rungs a ladder has.
pub const RUNGS: usize = 8;

/// One rank: what it is called in English, Ukrainian and Russian, and its picture in a field of
/// 24 by 24. How a picture is written says `path`.
struct Rung([&'static str; 3], &'static str);

/// The ranks of a subject.
pub struct Ladder {
    /// How many kilometres each rank takes. The first is there from the beginning.
    pub steps: [u32; RUNGS],
    rungs: [Rung; RUNGS],
    /// How square the sign is: 2 is a circle, and more comes ever closer to a square.
    square: f32,
}

/// Those who run a metro.
static METRO: Ladder = Ladder {
    steps: [0, 15, 50, 110, 220, 380, 580, 800],
    square: 2.0,
    rungs: [
        // A suitcase.
        Rung(
            ["Passenger", "Пасажир", "Пассажир"],
            "M 4 8 L 20 8 L 20 19 L 4 19 Z M 9 8 L 9 5 L 15 5 L 15 8 M 4 13 L 20 13",
        ),
        // The cap of a scholar.
        Rung(
            ["Trainee", "Стажер", "Стажёр"],
            "M 2 9.5 L 12 5 L 22 9.5 L 12 14 Z M 6.5 11.8 L 6.5 16.5 Q 12 20 17.5 16.5 L 17.5 11.8",
        ),
        // The cap of a uniform.
        Rung(
            ["Conductor", "Провідник", "Проводник"],
            "M 4 11 Q 4 5 12 5 Q 20 5 20 11 Z M 5.5 11 L 5.5 15 L 18.5 15 L 18.5 11 M 3.5 18.5 Q 12 14.5 20.5 18.5",
        ),
        // A way that parts.
        Rung(
            ["Signaller", "Стрілочник", "Стрелочник"],
            "M 5 9.5 L 5 4.5 L 10 4.5 M 14 4.5 L 19 4.5 L 19 9.5 M 5 4.5 L 12 12 L 19 4.5 M 12 12 L 12 20.5",
        ),
        // A train from the front.
        Rung(
            ["Driver", "Машиніст", "Машинист"],
            "M 7 3.5 L 17 3.5 Q 19.5 3.5 19.5 6 L 19.5 15 Q 19.5 17.5 17 17.5 L 7 17.5 Q 4.5 17.5 4.5 15 L 4.5 6 Q 4.5 3.5 7 3.5 M 4.5 10.5 L 19.5 10.5 O 8.3 14 0.8 O 15.7 14 0.8 M 8 17.5 L 6 21 M 16 17.5 L 18 21",
        ),
        // A voice that reaches everyone.
        Rung(
            ["Dispatcher", "Диспетчер", "Диспетчер"],
            "O 12 12 2.2 M 8 8 Q 4.8 12 8 16 M 16 8 Q 19.2 12 16 16 M 5 5 Q 0 12 5 19 M 19 5 Q 24 12 19 19",
        ),
        // A station with its clock.
        Rung(
            ["Station master", "Начальник станції", "Начальник станции"],
            "M 3 10.5 L 12 4 L 21 10.5 M 5 9.2 L 5 20 L 19 20 L 19 9.2 O 12 11.3 2 M 10 20 L 10 16 L 14 16 L 14 20",
        ),
        // A crown.
        Rung(
            ["Head of the line", "Начальник лінії", "Начальник линии"],
            "M 4.5 18.5 L 3 7.5 L 8 11.5 L 12 5 L 16 11.5 L 21 7.5 L 19.5 18.5 Z M 5 15.3 L 19 15.3",
        ),
    ],
};

/// Those who run a port full of containers.
static PORT: Ladder = Ladder {
    steps: [0, 6, 18, 36, 58, 82, 106, 130],
    square: 5.0,
    rungs: [
        // A box.
        Rung(
            ["Loader", "Вантажник", "Грузчик"],
            "M 4 8 L 12 4 L 20 8 L 20 16.5 L 12 20.5 L 4 16.5 Z M 4 8 L 12 12 L 20 8 M 12 12 L 12 20.5",
        ),
        // A hook.
        Rung(
            ["Rigger", "Стропальник", "Стропальщик"],
            "O 12 5 2 M 12 7 L 12 10.5 Q 17.5 11.5 17.5 15.7 Q 17.5 20.5 12 20.5 Q 6.5 20.5 6.5 15.5",
        ),
        // Shelves with something on them.
        Rung(
            ["Storekeeper", "Комірник", "Кладовщик"],
            "M 4 3.5 L 4 20.5 M 20 3.5 L 20 20.5 M 4 11 L 20 11 M 4 19 L 20 19 M 7 11 L 7 6 L 12 6 L 12 11 M 10 19 L 10 14 L 16.5 14 L 16.5 19",
        ),
        // A crane with its load.
        Rung(
            ["Crane operator", "Кранівник", "Крановщик"],
            "M 8 20.5 L 8 3.5 L 21 8 L 3 8 M 5 20.5 L 11 20.5 M 18 8 L 18 12.5 M 15.3 12.5 L 20.7 12.5 L 20.7 16.5 L 15.3 16.5 Z",
        ),
        // A helmet.
        Rung(
            ["Foreman", "Бригадир", "Бригадир"],
            "M 4.5 15.5 Q 4.5 6 12 6 Q 19.5 6 19.5 15.5 M 2.5 15.5 L 21.5 15.5 L 21.5 18.5 L 2.5 18.5 Z M 9.8 6.4 L 9.8 11 M 14.2 6.4 L 14.2 11",
        ),
        // Containers upon each other.
        Rung(
            ["Yard planner", "Диспетчер порту", "Диспетчер порта"],
            "M 2.5 13 L 11.3 13 L 11.3 19.5 L 2.5 19.5 Z M 12.7 13 L 21.5 13 L 21.5 19.5 L 12.7 19.5 Z M 7 5 L 17 5 L 17 11.5 L 7 11.5 Z M 10.3 7 L 10.3 9.5 M 13.7 7 L 13.7 9.5",
        ),
        // An anchor.
        Rung(
            ["Harbour master", "Капітан порту", "Капитан порта"],
            "O 12 4.8 2 M 12 6.8 L 12 20.5 M 8 10 L 16 10 M 3.8 13.5 Q 4.5 20.5 12 20.5 Q 19.5 20.5 20.2 13.5",
        ),
        // A ship with its load.
        Rung(
            ["Head of the port", "Начальник порту", "Начальник порта"],
            "M 2.5 14.5 L 21.5 14.5 L 18.8 20 L 5.2 20 Z M 5 14.5 L 5 10 L 11.5 10 L 11.5 14.5 M 11.5 10 L 11.5 5.5 L 18 5.5 L 18 14.5 M 11.5 10 L 18 10",
        ),
    ],
};

/// The ladder of a subject.
pub fn ladder(subject: &str) -> &'static Ladder {
    match subject {
        "docker" => &PORT,
        _ => &METRO,
    }
}

impl Ladder {
    /// The rank for so many kilometres, from 0.
    pub fn rank(&self, miles: u32) -> usize {
        self.steps.iter().rposition(|m| *m <= miles).unwrap_or(0)
    }

    pub fn name(&self, language: Language, rank: usize) -> &'static str {
        let Rung([en, uk, ru], _) = &self.rungs[rank.min(RUNGS - 1)];
        match language {
            Language::English => en,
            Language::Ukrainian => uk,
            Language::Russian => ru,
        }
    }

    /// The outline of a sign around the origin, from its top clockwise.
    fn outline(&self, radius: f32) -> Vec<Point> {
        const STEPS: u16 = 96;
        let bow = |v: f32| v.abs().powf(2.0 / self.square).copysign(v) * radius;
        (0..=STEPS)
            .map(|i| {
                let turn = std::f32::consts::TAU * f32::from(i) / f32::from(STEPS);
                Point::new(bow(turn.sin()), bow(-turn.cos()))
            })
            .collect()
    }
}

/// So much of a line through these points, from 0 to 1.
fn stretch(points: &[Point], share: f32) -> Path {
    let steps = || points.windows(2).map(|s| s[0].distance(s[1]));
    let mut left = steps().sum::<f32>() * share;
    Path::new(|p| {
        let Some(first) = points.first() else { return };
        p.move_to(*first);
        for (pair, long) in points.windows(2).zip(steps()) {
            if long >= left {
                p.line_to(pair[0] + (pair[1] - pair[0]) * (left / long.max(0.001)));
                return;
            }
            p.line_to(pair[1]);
            left -= long;
        }
    })
}

fn closed(points: &[Point]) -> Path {
    Path::new(|p| {
        for (i, at) in points.iter().enumerate() {
            if i == 0 {
                p.move_to(*at);
            } else {
                p.line_to(*at);
            }
        }
        p.close();
    })
}

/// How a rank stands with somebody.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Standing {
    /// It is the rank now, and so much of the way to the next one is done.
    Here(f32),
    /// It was passed.
    Passed,
    /// It is still to come.
    Ahead,
}

/// The sign of a rank: its picture on enamel of its colour, and around it a ring that fills up on
/// the way to the next one.
pub struct Badge {
    pub ladder: &'static Ladder,
    pub rank: usize,
    pub standing: Standing,
    pub c: Colors,
    /// It is handed over now: it grows into its place, and its ring runs round.
    pub fresh: bool,
}

#[derive(Default)]
pub struct Shown {
    since: Option<Instant>,
    grown: Glide<f32>,
    ring: Glide<f32>,
}

const GROW: Duration = Duration::from_millis(420);
const RUN: Duration = Duration::from_millis(900);

impl<Message> canvas::Program<Message> for Badge {
    type State = Shown;

    fn update(
        &self,
        state: &mut Shown,
        event: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let at = frame(event).filter(|_| self.fresh)?;
        if state.since.is_none() && !smooth::still() {
            state.grown.step(0.0, at, GROW);
            state.ring.step(0.0, at, RUN);
        }
        state.since.get_or_insert(at);
        let grows = state.grown.step(1.0, at, GROW);
        let runs = state.ring.step(1.0, at, RUN);
        (grows || runs).then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        state: &Shown,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let (grown, run) = if self.fresh {
            (state.grown.get(1.0), state.ring.get(1.0))
        } else {
            (1.0, 1.0)
        };
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(Vector::new(bounds.width / 2.0, bounds.height / 2.0));
        let size = bounds.width.min(bounds.height);
        self.sign(&mut frame, size * (0.8 + 0.2 * grown), grown, run);
        vec![frame.into_geometry()]
    }
}

impl Badge {
    fn sign(&self, frame: &mut Frame, size: f32, seen: f32, run: f32) {
        let c = &self.c;
        let tone = c.track(self.rank).scale_alpha(seen);
        let thick = (size * 0.06).max(1.8);
        let ring = self.ladder.outline((size - thick) / 2.0);
        let around = |color, wide| {
            line(color, wide)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round)
        };
        let whole = closed(&ring);
        let ink = match self.standing {
            Standing::Here(share) => {
                frame.stroke(&whole, around(c.line.scale_alpha(seen), thick));
                let share = (share * run).min(1.0);
                if share > 0.0 {
                    frame.stroke(&stretch(&ring, share), around(tone, thick));
                }
                c.on_line
            }
            Standing::Passed => {
                frame.stroke(&whole, around(tone, thick));
                c.on_line
            }
            Standing::Ahead => {
                frame.stroke(&whole, around(c.line, 1.2));
                c.mark
            }
        };
        if self.standing != Standing::Ahead {
            // Between the ring and the enamel a little of the ground is seen.
            let plate = size / 2.0 - thick * 2.1;
            let area = c.area(self.rank).scale_alpha(seen);
            frame.fill(&closed(&self.ladder.outline(plate)), area);
            if size >= 40.0 {
                // A fine line near the edge, as it is pressed into metal.
                let edge = self.ladder.outline(plate - (size * 0.035).max(2.0));
                let faint: Color = mix(c.area(self.rank), c.on_line, 0.35);
                frame.stroke(
                    &closed(&edge),
                    around(faint.scale_alpha(seen), (size * 0.012).max(0.8)),
                );
            }
        }
        let Rung(_, picture) = &self.ladder.rungs[self.rank.min(RUNGS - 1)];
        let scale = size * 0.5 / 24.0;
        let wide = (size * 0.034).clamp(1.2, 4.5);
        frame.stroke(&path(picture, scale), around(ink.scale_alpha(seen), wide));
    }
}

/// Reads a picture: `M` and `L` with two numbers, `Q` with four, `O` a circle with its middle and
/// radius, `Z` closes. Its middle comes to where the origin is.
pub fn path(picture: &str, scale: f32) -> Path {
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

/// Whether a picture can be read to its end.
#[cfg(test)]
pub fn readable(picture: &str) -> bool {
    let mut wanted = 0;
    for part in picture.split_whitespace() {
        if let Ok(n) = part.parse::<f32>() {
            if !(0.0..=25.0).contains(&n) {
                return false;
            }
            wanted -= 1;
        } else {
            if wanted != 0 {
                return false;
            }
            wanted = match part {
                "M" | "L" => 2,
                "O" => 3,
                "Q" => 4,
                "Z" => 0,
                _ => return false,
            };
        }
    }
    wanted == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ladder_goes_up_and_every_picture_can_be_read() {
        for ladder in [&METRO, &PORT] {
            assert_eq!(ladder.steps[0], 0);
            assert!(ladder.steps.windows(2).all(|s| s[0] < s[1]));
            for rung in &ladder.rungs {
                assert!(readable(rung.1), "{}", rung.0[0]);
            }
            for language in Language::ALL {
                let names = (0..RUNGS).map(|i| ladder.name(language, i));
                let names: std::collections::BTreeSet<_> = names.collect();
                assert_eq!(names.len(), RUNGS);
            }
        }
    }
}
