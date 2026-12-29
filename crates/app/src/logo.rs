//! The sign of Kubatlas: a cube drawn as the map of a metro. Three lines run along its edges and
//! meet at one station in the middle. Drawn, not stored, so it is sharp at every size; the icon of
//! the program is made from the same lines.

use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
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

impl Logo {
    fn draw_in(self, frame: &mut Frame, side: f32) {
        let middle = Point::new(side / 2.0, side / 2.0);
        let ink = shade(0x0c0d0e);
        if self.tile {
            // The margin macOS leaves around its icons.
            let m = side * 0.098;
            let size = side - 2.0 * m;
            let tile = Path::rounded_rectangle(
                Point::new(m, m),
                iced::Size::new(size, size),
                iced::border::radius(size * 0.225),
            );
            frame.fill(&tile, ink);
        }
        let r = side * if self.tile { 0.275 } else { 0.41 };
        let thick = r * 0.27;
        let corner = |i: usize| {
            let a = (-90.0 + 60.0 * i as f32).to_radians();
            middle + Vector::new(a.cos() * r, a.sin() * r)
        };
        // Each line comes along two edges of the cube and then in to the middle.
        for (first, tone) in [(0, 0x4b97ff), (2, 0xffc62e), (4, 0xff5a36)] {
            let way = Path::new(|p| {
                p.move_to(corner(first));
                p.line_to(corner(first + 1));
                p.line_to(middle);
            });
            let edge = Path::line(corner(first + 1), corner(first + 2));
            let stroke = Stroke::default()
                .with_color(shade(tone))
                .with_width(thick)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round);
            frame.stroke(&way, stroke);
            frame.stroke(&edge, stroke);
        }
        frame.fill(&Path::circle(middle, r * 0.33), shade(0xffffff));
        frame.fill(&Path::circle(middle, r * 0.15), ink);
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
