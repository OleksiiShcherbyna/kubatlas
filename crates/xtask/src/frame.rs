//! Pictures of the pages for the README: a window with round corners and a soft shadow on the
//! chart of a sea at night. The picture itself has round corners too.

use std::path::Path;

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::Outcome;

/// How wide a finished picture is.
const WIDTH: u32 = 1800;
/// Room around the window, and how round its corners are, in points of a finished picture.
const ROOM: u32 = 90;
const ROUND: f32 = 18.0;
/// How round the corners of the whole picture are.
const OUTER: f32 = 44.0;

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// The sea at night as a chart prints it: a line for each depth, a grid, the border with its black
/// and white parts, a compass rose and a course. `place` says which part of the sea is seen.
fn ground(width: u32, height: u32, place: f32) -> RgbaImage {
    const DEEP: Rgb = [12.0, 38.0, 54.0];
    const SHALLOW: Rgb = [30.0, 88.0, 114.0];
    const INK: Rgb = [176.0, 214.0, 230.0];
    const COURSE: Rgb = [240.0, 106.0, 168.0];
    let depth = |x: f32, y: f32| {
        let (x, y) = (x + place * 730.0, y + place * 410.0);
        (x * 0.0031 + 1.3).sin()
            + (y * 0.0043 + x * 0.0012).cos() * 0.8
            + ((x + y) * 0.0071).sin() * 0.28
            + ((x - y * 1.7) * 0.0127 + 0.6).sin() * 0.12
    };
    let (w, h) = (width as f32, height as f32);
    // A line of this width at this distance, with soft edges.
    let stroke = |away: f32, wide: f32| (wide / 2.0 + 0.5 - away.abs()).clamp(0.0, 1.0);
    // It lies half behind the lower right corner of the window.
    let (rose_x, rose_y) = (w - ROOM as f32, h - ROOM as f32);
    let course = |x: f32| h * 0.5 + (x * 0.0042 + place * 2.0).sin() * h * 0.16;
    RgbaImage::from_fn(width, height, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let here = depth(px, py);
        // How much it changes from one point to the next: with it the lines are equally wide.
        let steep = (depth(px + 1.0, py) - here).hypot(depth(px, py + 1.0) - here);
        let steep = steep.max(1e-5);
        let step = 0.2;
        let band = (here / step).floor();
        let mut color = mix(DEEP, SHALLOW, (band * step + 2.0) / 4.2);
        let nearest = (here / step).round();
        let away = (here - nearest * step) / steep;
        let main = nearest.rem_euclid(4.0) < 0.5;
        let (wide, strong) = if main { (1.6, 0.42) } else { (1.0, 0.17) };
        color = mix(color, INK, stroke(away, wide) * strong);
        for at in [px, py] {
            let away = (at + 112.5).rem_euclid(225.0) - 112.5;
            color = mix(color, INK, stroke(away, 1.0) * 0.1);
        }

        let from = (px - rose_x).hypot(py - rose_y);
        if from < 180.0 {
            for (radius, wide) in [(72.0, 1.2), (68.0, 0.8), (50.0, 0.8)] {
                color = mix(color, INK, stroke(from - radius, wide) * 0.75);
            }
            let turn = (py - rose_y).atan2(px - rose_x).to_degrees();
            for (every, inner) in [(5.0, 62.0), (30.0, 54.0)] {
                let off = (turn + every / 2.0).rem_euclid(every) - every / 2.0;
                let side = off.to_radians() * from;
                if (inner..68.0).contains(&from) {
                    color = mix(color, INK, stroke(side, 1.1) * 0.75);
                }
            }
        }

        let bend = (course(px + 1.0) - course(px)).hypot(1.0);
        let away = (py - course(px)) / bend;
        if px.rem_euclid(26.0) < 16.0 {
            color = mix(color, COURSE, stroke(away, 3.2));
        }

        // The border: two thin lines, and between them every second part is filled.
        let (left, top) = (px.min(w - px), py.min(h - py));
        let rim = {
            let round = OUTER - 20.0;
            let dx = (px - w / 2.0).abs() - (w / 2.0 - 20.0 - round);
            let dy = (py - h / 2.0).abs() - (h / 2.0 - 20.0 - round);
            round - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
        };
        color = mix(color, INK, stroke(rim, 1.4) * 0.8);
        color = mix(color, INK, stroke(rim - 9.0, 1.0) * 0.6);
        let along = if top < left { px } else { py };
        if (1.5..7.5).contains(&rim) && along.rem_euclid(120.0) < 60.0 {
            color = mix(color, INK, 0.62);
        }

        let [r, g, b] = color.map(|v| v.round() as u8);
        let shape = inside(px, py, w, h, OUTER);
        Rgba([r, g, b, (shape * 255.0).round() as u8])
    })
}

/// How much of a point lies in a rectangle with round corners, from 0 to 1.
fn inside(x: f32, y: f32, w: f32, h: f32, round: f32) -> f32 {
    let dx = (x - w / 2.0).abs() - (w / 2.0 - round);
    let dy = (y - h / 2.0).abs() - (h / 2.0 - round);
    let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round;
    (0.5 - out).clamp(0.0, 1.0)
}

/// Puts the three buttons of the window on the empty part of its bar.
fn window(page: &mut RgbaImage) {
    let buttons: [Rgb; 3] = [
        [255.0, 95.0, 87.0],
        [254.0, 188.0, 46.0],
        [40.0, 200.0, 64.0],
    ];
    // In points of the window.
    let scale = page.width() as f32 / 1360.0;
    for (i, color) in buttons.into_iter().enumerate() {
        let (x, y) = ((20.0 + i as f32 * 20.0) * scale, 14.0 * scale);
        let reach = 8.0 * scale;
        for at_y in (y - reach) as u32..=(y + reach) as u32 {
            for at_x in (x - reach) as u32..=(x + reach) as u32 {
                let away = (at_x as f32 + 0.5 - x).hypot(at_y as f32 + 0.5 - y);
                let point = page.get_pixel_mut(at_x, at_y);
                let under = [0, 1, 2].map(|i| f32::from(point.0[i]));
                let [r, g, b] = mix(under, color, 6.0 * scale + 0.5 - away);
                *point = Rgba([r as u8, g as u8, b as u8, 255]);
            }
        }
    }
}

/// Puts the picture of a page into its frame.
pub fn make(from: &Path, to: &Path) -> Outcome {
    let page = image::open(from)?.to_rgba8();
    // On the left there is never a terminal, which is dark on light pages too.
    let dark = page.get_pixel(page.width() / 5, page.height() - 4).0[0] < 128;
    let width = WIDTH - 2 * ROOM;
    let height = page.height() * width / page.width();
    let mut page = imageops::resize(&page, width, height, FilterType::Lanczos3);
    window(&mut page);
    let (w, h) = (width as f32, height as f32);
    let shape = |x: u32, y: u32| inside(x as f32 + 0.5, y as f32 + 0.5, w, h, ROUND);
    for (x, y, point) in page.enumerate_pixels_mut() {
        // A hair of light around it, so that a dark window stands out from the dark sea.
        let near = inside(
            x as f32 + 0.5 - 1.5,
            y as f32 + 0.5 - 1.5,
            w - 3.0,
            h - 3.0,
            ROUND,
        );
        if dark {
            let under = [0, 1, 2].map(|i| f32::from(point.0[i]));
            let [r, g, b] = mix([92.0, 128.0, 146.0], under, near);
            *point = Rgba([r as u8, g as u8, b as u8, 255]);
        }
        point.0[3] = (shape(x, y) * 255.0) as u8;
    }
    // Every picture shows another part of the sea.
    let name = to.file_stem().unwrap_or_default().to_string_lossy();
    let place = name.bytes().map(u32::from).sum::<u32>() as f32 % 97.0 / 9.7;
    let mut picture = ground(WIDTH, height + 2 * ROOM, place);
    // The shadow is soft, so a small one that is blurred and enlarged looks the same.
    let mut shadow = RgbaImage::new(picture.width() / 4, picture.height() / 4);
    let strength = if dark { 170.0 } else { 140.0 };
    for (x, y, point) in shadow.enumerate_pixels_mut() {
        let at = |v: u32| (v * 4) as f32 - ROOM as f32;
        let share = inside(at(x), at(y) - 16.0, w, h, ROUND);
        *point = Rgba([8, 20, 32, (share * strength) as u8]);
    }
    let shadow = imageops::blur(&shadow, 8.0);
    let (full, tall) = picture.dimensions();
    let shadow = imageops::resize(&shadow, full, tall, FilterType::Triangle);
    imageops::overlay(&mut picture, &shadow, 0, 0);
    imageops::overlay(&mut picture, &page, i64::from(ROOM), i64::from(ROOM));
    picture.save(to)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corners_are_round_and_the_middle_is_whole() {
        assert_eq!(inside(0.5, 0.5, 100.0, 80.0, 18.0), 0.0);
        assert_eq!(inside(50.0, 0.5, 100.0, 80.0, 18.0), 1.0);
        assert_eq!(inside(50.0, 40.0, 100.0, 80.0, 18.0), 1.0);
    }
}
