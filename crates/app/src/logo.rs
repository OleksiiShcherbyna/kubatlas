//! The sign of Kubatlas: a cube with a compass rose on it. Drawn, not stored, so it is sharp at
//! every size; the icon of the program is made from the same lines.

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, gradient};
use iced::{Color, Point, Rectangle, Renderer, Theme, Vector, mouse};

/// How the sign is drawn.
#[derive(Debug, Clone, Copy)]
pub struct Logo {
    /// On the dark tile of an icon, or by itself.
    pub tile: bool,
}

fn shade(v: u32) -> Color {
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn polygon(points: &[Point]) -> Path {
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

impl Logo {
    fn draw_in(self, frame: &mut Frame, side: f32) {
        let middle = Point::new(side / 2.0, side / 2.0);
        if self.tile {
            // The margin macOS leaves around its icons.
            let m = side * 0.098;
            let size = side - 2.0 * m;
            let tile = Path::rounded_rectangle(
                Point::new(m, m),
                iced::Size::new(size, size),
                iced::border::radius(size * 0.225),
            );
            let night = gradient::Linear::new(Point::new(m, m), Point::new(side - m, side - m))
                .add_stop(0.0, shade(0x1d3a52))
                .add_stop(1.0, shade(0x0a121c));
            frame.fill(&tile, night);
        }
        let r = side * if self.tile { 0.285 } else { 0.47 };
        let at = |angle: f32, by: f32| {
            let a = angle.to_radians();
            middle + Vector::new(a.cos() * by, a.sin() * by)
        };
        if self.tile {
            // Circles of a chart behind the cube.
            for (by, alpha) in [(1.13, 0.30), (1.27, 0.14)] {
                frame.stroke(
                    &Path::circle(middle, r * by),
                    Stroke::default()
                        .with_color(Color {
                            a: alpha,
                            ..shade(0x7be3d2)
                        })
                        .with_width(side * 0.006),
                );
            }
        }
        // The three faces that are seen of a cube.
        let corner: Vec<Point> = (0..6).map(|i| at(-90.0 + 60.0 * i as f32, r)).collect();
        for (face, from, to) in [
            (
                [corner[0], corner[1], middle, corner[5]],
                0x8ff0df,
                0x55d3bf,
            ),
            (
                [corner[5], middle, corner[3], corner[4]],
                0x2fa896,
                0x1f7f78,
            ),
            (
                [middle, corner[1], corner[2], corner[3]],
                0x1d766f,
                0x12504f,
            ),
        ] {
            let light = gradient::Linear::new(face[0], face[2])
                .add_stop(0.0, shade(from))
                .add_stop(1.0, shade(to));
            frame.fill(&polygon(&face), light);
        }
        // The rose: four long points and four short ones, each half in light, half in shadow.
        for (first, long, waist) in [(45.0, 0.44, 0.15), (0.0, 0.76, 0.17)] {
            for i in 0..4 {
                let a = first + 90.0 * i as f32;
                let tip = at(a, r * long);
                for (turn, tone) in [(-45.0, 0xffffff), (45.0, 0xc4d9e2)] {
                    let half = polygon(&[middle, at(a + turn, r * waist), tip]);
                    frame.fill(&half, shade(tone));
                }
            }
        }
        frame.fill(&Path::circle(middle, r * 0.075), shade(0xf0b44c));
    }
}

impl<Message> canvas::Program<Message> for Logo {
    type State = canvas::Cache;

    fn draw(
        &self,
        cache: &Self::State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        vec![cache.draw(renderer, bounds.size(), |frame| {
            self.draw_in(frame, bounds.width.min(bounds.height));
        })]
    }
}
