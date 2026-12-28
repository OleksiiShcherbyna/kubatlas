//! Pictures of the pages for the README: a window with round corners and a soft shadow on a
//! ground of the colours of the program.

use std::path::Path;

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::Outcome;

/// How wide a finished picture is.
const WIDTH: u32 = 1800;
/// Room around the window, and how round its corners are, in points of a finished picture.
const ROOM: u32 = 90;
const ROUND: f32 = 18.0;

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Dusk for dark pages, morning for light ones: a slope of two colours with two glows on it.
fn ground(width: u32, height: u32, dark: bool) -> RgbaImage {
    let (from, to, glow, second): (Rgb, Rgb, Rgb, Rgb) = if dark {
        (
            [22.0, 48.0, 66.0],
            [24.0, 30.0, 58.0],
            [72.0, 176.0, 160.0],
            [122.0, 98.0, 176.0],
        )
    } else {
        (
            [206.0, 234.0, 228.0],
            [214.0, 222.0, 244.0],
            [255.0, 236.0, 206.0],
            [176.0, 222.0, 214.0],
        )
    };
    let (w, h) = (width as f32, height as f32);
    RgbaImage::from_fn(width, height, |x, y| {
        let (x, y) = (x as f32 / w, y as f32 / h);
        let near = |cx: f32, cy: f32, r: f32| {
            let d = ((x - cx).powi(2) + ((y - cy) * h / w).powi(2)).sqrt() / r;
            (1.0 - d).clamp(0.0, 1.0).powi(2)
        };
        let base = mix(from, to, (x + y) / 2.0);
        let lit = mix(base, glow, near(0.08, 0.05, 0.75) * 0.75);
        let [r, g, b] = mix(lit, second, near(0.98, 0.95, 0.7) * 0.7).map(|v| v.round() as u8);
        Rgba([r, g, b, 255])
    })
}

/// How much of a point lies in a rectangle with round corners, from 0 to 1.
fn inside(x: f32, y: f32, w: f32, h: f32, round: f32) -> f32 {
    let dx = (x - w / 2.0).abs() - (w / 2.0 - round);
    let dy = (y - h / 2.0).abs() - (h / 2.0 - round);
    let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round;
    (0.5 - out).clamp(0.0, 1.0)
}

/// Puts the picture of a page into its frame.
pub fn make(from: &Path, to: &Path) -> Outcome {
    let page = image::open(from)?.to_rgba8();
    // On the left there is never a terminal, which is dark on light pages too.
    let dark = page.get_pixel(page.width() / 5, page.height() - 4).0[0] < 128;
    let width = WIDTH - 2 * ROOM;
    let height = page.height() * width / page.width();
    let mut page = imageops::resize(&page, width, height, FilterType::Lanczos3);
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
    image::DynamicImage::ImageRgba8(picture)
        .to_rgb8()
        .save(to)?;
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
