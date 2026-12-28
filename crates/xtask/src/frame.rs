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
/// The bar at the top of the window with its three buttons.
const BAR: u32 = 44;

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Dusk for dark pages, morning for light ones: a slope of two colours with glows and waves on it.
fn ground(width: u32, height: u32, dark: bool) -> RgbaImage {
    // From where, to where; the glows: left above, right above, right below, left below.
    let (from, to, glows): (Rgb, Rgb, [Rgb; 4]) = if dark {
        (
            [18.0, 70.0, 96.0],
            [58.0, 44.0, 122.0],
            [
                [64.0, 204.0, 180.0],
                [70.0, 110.0, 214.0],
                [214.0, 120.0, 150.0],
                [22.0, 118.0, 128.0],
            ],
        )
    } else {
        (
            [176.0, 228.0, 220.0],
            [200.0, 206.0, 246.0],
            [
                [255.0, 226.0, 178.0],
                [178.0, 214.0, 250.0],
                [246.0, 200.0, 216.0],
                [150.0, 222.0, 208.0],
            ],
        )
    };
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

/// The page below the bar that every window has.
fn window(page: &RgbaImage, dark: bool) -> RgbaImage {
    // The bar takes the colour of the top of the page.
    let bar = |x: u32| *page.get_pixel(x, 2);
    let line = if dark { 24.0 } else { -20.0 };
    let edge = |x: u32| {
        let [r, g, b, _] = bar(x).0.map(|v| (f32::from(v) + line) as u8);
        Rgba([r, g, b, 255])
    };
    let mut all = RgbaImage::from_fn(page.width(), page.height() + BAR, |x, _| bar(x));
    imageops::overlay(&mut all, page, 0, i64::from(BAR));
    for x in 0..all.width() {
        all.put_pixel(x, BAR - 1, edge(x));
    }
    let buttons: [Rgb; 3] = [
        [255.0, 95.0, 87.0],
        [254.0, 188.0, 46.0],
        [40.0, 200.0, 64.0],
    ];
    let middle = BAR as f32 / 2.0;
    for (i, color) in buttons.into_iter().enumerate() {
        let center = 28.0 + i as f32 * 28.0;
        for (x, y) in (0..BAR).flat_map(|y| (0..28).map(move |x| (x, y))) {
            let x = x + center as u32 - 14;
            let away = (x as f32 + 0.5 - center).hypot(y as f32 + 0.5 - middle);
            let under = all.get_pixel(x, y).0;
            let share = (8.5 - away).clamp(0.0, 1.0);
            let [r, g, b] = mix([0, 1, 2].map(|i| f32::from(under[i])), color, share);
            all.put_pixel(x, y, Rgba([r as u8, g as u8, b as u8, 255]));
        }
    }
    all
}

/// Puts the picture of a page into its frame.
pub fn make(from: &Path, to: &Path) -> Outcome {
    let page = image::open(from)?.to_rgba8();
    // On the left there is never a terminal, which is dark on light pages too.
    let dark = page.get_pixel(page.width() / 5, page.height() - 4).0[0] < 128;
    let width = WIDTH - 2 * ROOM;
    let height = page.height() * width / page.width();
    let page = imageops::resize(&page, width, height, FilterType::Lanczos3);
    let mut page = window(&page, dark);
    let height = page.height();
    let (w, h) = (width as f32, height as f32);
    let shape = |x: u32, y: u32| inside(x as f32 + 0.5, y as f32 + 0.5, w, h, ROUND);
    for (x, y, point) in page.enumerate_pixels_mut() {
        point.0[3] = (shape(x, y) * 255.0) as u8;
    }
    let mut picture = ground(WIDTH, height + 2 * ROOM, dark);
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
