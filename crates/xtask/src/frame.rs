//! Pictures of the pages for the README: a window with round corners and a soft shadow on a
//! ground of the colours of the program. The picture itself has round corners too.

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

/// A slope from blue to green with glows and waves on it.
fn ground(width: u32, height: u32) -> RgbaImage {
    // From where, to where; the glows: left above, right above, right below, left below.
    let from = [112.0, 158.0, 240.0];
    let to = [122.0, 200.0, 142.0];
    let glows: [Rgb; 4] = [
        [168.0, 204.0, 255.0],
        [190.0, 168.0, 250.0],
        [176.0, 230.0, 160.0],
        [92.0, 190.0, 196.0],
    ];
    let (w, h) = (width as f32, height as f32);
    // Where each wave runs, how high it is and how far it reaches, and how bright it is.
    let waves = [
        (0.20, 0.10, 1.1, 0.10),
        (0.62, 0.13, 0.9, 0.09),
        (0.88, 0.07, 1.5, 0.12),
    ];
    RgbaImage::from_fn(width, height, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let (x, y) = (px / w, py / h);
        let near = |cx: f32, cy: f32, r: f32| {
            let d = ((x - cx).powi(2) + ((y - cy) * h / w).powi(2)).sqrt() / r;
            (1.0 - d).clamp(0.0, 1.0).powf(1.6)
        };
        let mut color = mix(from, to, x * 0.7 + y * 0.3);
        let places = [(0.0, 0.0), (0.8, 0.0), (1.0, 0.95), (0.05, 1.0)];
        for (glow, (cx, cy)) in glows.into_iter().zip(places) {
            color = mix(color, glow, near(cx, cy, 0.62) * 0.85);
        }
        for (i, (level, swing, length, light)) in waves.into_iter().enumerate() {
            let edge =
                level + swing * ((x / length) * std::f32::consts::TAU + i as f32 * 1.9).sin();
            // Sharp at the crest, and lost further down.
            let below = ((y - edge) * h / 1.5).clamp(0.0, 1.0);
            let fades = (1.0 - (y - edge) / 0.45).clamp(0.0, 1.0);
            color = mix(color, [255.0; 3], below * fades * light);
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
        point.0[3] = (shape(x, y) * 255.0) as u8;
    }
    let mut picture = ground(WIDTH, height + 2 * ROOM);
    // The shadow is soft, so a small one that is blurred and enlarged looks the same.
    let mut shadow = RgbaImage::new(picture.width() / 4, picture.height() / 4);
    let strength = if dark { 150.0 } else { 70.0 };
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
