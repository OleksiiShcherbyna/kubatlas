//! Pictures of the pages for the README: a window with round corners and a soft shadow on a
//! ground like a sea chart. The picture itself has round corners too.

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

/// The sea as a chart prints it: flat tones, one for each depth, with a thin line between them.
fn ground(width: u32, height: u32) -> RgbaImage {
    let tones: [Rgb; 4] = [
        [238.0, 246.0, 249.0],
        [207.0, 229.0, 239.0],
        [169.0, 208.0, 228.0],
        [241.0, 228.0, 189.0],
    ];
    let coast: Rgb = [51.0, 69.0, 79.0];
    let levels = [-0.35, 0.45, 1.25];
    let depth = |x: f32, y: f32| {
        (x * 0.0031 + 1.3).sin()
            + (y * 0.0043 + x * 0.0012).cos() * 0.8
            + ((x + y) * 0.0071).sin() * 0.28
            + ((x - y * 1.7) * 0.0127 + 0.6).sin() * 0.12
    };
    let (w, h) = (width as f32, height as f32);
    RgbaImage::from_fn(width, height, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let here = depth(px, py);
        // How much it changes from one point to the next: with it the edges are one point wide.
        let steep = (depth(px + 1.0, py) - here).hypot(depth(px, py + 1.0) - here);
        let steep = steep.max(1e-5);
        let mut color = tones[0];
        for (i, level) in levels.into_iter().enumerate() {
            let away = (here - level) / steep;
            color = mix(color, tones[i + 1], away + 0.5);
            let (thick, strong) = if i == 2 { (1.3, 0.9) } else { (0.8, 0.3) };
            let line = (thick + 0.5 - away.abs()).clamp(0.0, 1.0);
            color = mix(color, coast, line * strong);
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
