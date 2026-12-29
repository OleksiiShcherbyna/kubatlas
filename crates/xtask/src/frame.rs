//! Pictures of the pages for the README: a window with round corners and a soft shadow, and behind
//! it the relief of a map. The picture itself has round corners too.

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

/// The papers the ground is cut from, the lowest first. A picture takes one of these sets.
const PAPERS: [[Rgb; 2]; 5] = [
    [[158.0, 187.0, 208.0], [226.0, 235.0, 240.0]],
    [[164.0, 196.0, 178.0], [228.0, 238.0, 230.0]],
    [[222.0, 190.0, 158.0], [247.0, 236.0, 222.0]],
    [[211.0, 174.0, 186.0], [244.0, 230.0, 233.0]],
    [[184.0, 178.0, 212.0], [235.0, 232.0, 243.0]],
];
/// How many sheets lie on each other.
const SHEETS: f32 = 7.0;

/// The relief of a map, cut out of paper: sheets of one colour on each other, each with a small
/// shadow. `place` says which piece of the land is seen.
fn ground(width: u32, height: u32, place: f32, papers: [Rgb; 2]) -> RgbaImage {
    // Hills that never repeat within a picture.
    let sheet = |x: f32, y: f32| {
        let (u, v) = (x / 330.0 + place * 7.0, y / 330.0 + place * 3.0);
        let bend = (u * 0.9 + 1.3 * (v * 0.8).sin()).sin();
        let hill = (u * 0.7 + v * 0.5 + bend).sin()
            + 0.6 * (v * 1.1 - u * 0.6 + 1.7 * bend).sin()
            + 0.25 * (u * 2.3 + v * 1.9).sin();
        // A little of the next one at the edge makes it smooth.
        (hill / 3.7 + 0.5).clamp(0.0, 0.999) * SHEETS
    };
    let (w, h) = (width as f32, height as f32);
    RgbaImage::from_fn(width, height, |x, y| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let mut color = [0.0; 3];
        for (dx, dy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
            let here = sheet(px + dx, py + dy).floor();
            let tone = mix(papers[0], papers[1], here / (SHEETS - 1.0));
            // Light comes from above on the left: a higher sheet there throws a shadow.
            let shade = (1..=7)
                .filter(|n| sheet(px + dx - *n as f32, py + dy - 1.6 * *n as f32).floor() > here)
                .count() as f32;
            let tone = mix(tone, [70.0, 78.0, 92.0], shade / 7.0 * 0.2);
            color = [0, 1, 2].map(|i| color[i] + tone[i] / 4.0);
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
        let (x, y) = ((27.0 + i as f32 * 20.0) * scale, 26.0 * scale);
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
        // A hair of light around it, so that a dark window stands out from the dark ground.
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
    // Every picture shows another part of the map.
    let name = to.file_stem().unwrap_or_default().to_string_lossy();
    let sum = name.bytes().map(u32::from).sum::<u32>();
    let place = sum as f32 % 97.0 / 9.7;
    let papers = PAPERS[sum as usize % PAPERS.len()];
    let mut picture = ground(WIDTH, height + 2 * ROOM, place, papers);
    // The shadow is soft, so a small one that is blurred and enlarged looks the same.
    let mut shadow = RgbaImage::new(picture.width() / 4, picture.height() / 4);
    let strength = if dark { 170.0 } else { 140.0 };
    for (x, y, point) in shadow.enumerate_pixels_mut() {
        let at = |v: u32| (v * 4) as f32 - ROOM as f32;
        let share = inside(at(x), at(y) - 16.0, w, h, ROUND);
        *point = Rgba([8, 9, 10, (share * strength) as u8]);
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
