//! The icon files of every system from one picture.
//!
//! The picture itself is drawn by the program:
//! `PICTURES=/tmp/k cargo test -p kubatlas icon -- --ignored`

use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::{DynamicImage, ImageFormat, imageops::FilterType};

use crate::Outcome;

/// The names macOS has for the sizes.
const APPLE: [(&[u8; 4], u32); 10] = [
    (b"icp4", 16),
    (b"icp5", 32),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic09", 512),
    (b"ic10", 1024),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic13", 256),
    (b"ic14", 512),
];

const WINDOWS: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn sized(picture: &DynamicImage, size: u32) -> DynamicImage {
    picture.resize_exact(size, size, FilterType::Lanczos3)
}

fn png(picture: &DynamicImage, size: u32) -> Outcome<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    sized(picture, size).write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

/// macOS: pictures one after another, each with its name and length.
fn icns(picture: &DynamicImage) -> Outcome<Vec<u8>> {
    let mut body = Vec::new();
    for (name, size) in APPLE {
        let png = png(picture, size)?;
        body.extend(name);
        body.extend(u32::try_from(png.len() + 8)?.to_be_bytes());
        body.extend(png);
    }
    let mut file = b"icns".to_vec();
    file.extend(u32::try_from(body.len() + 8)?.to_be_bytes());
    file.extend(body);
    Ok(file)
}

/// Windows: a table and the pictures behind it.
fn ico(picture: &DynamicImage) -> Outcome<Vec<u8>> {
    let mut table = vec![0, 0, 1, 0];
    table.extend(u16::try_from(WINDOWS.len())?.to_le_bytes());
    let mut start = 6 + 16 * WINDOWS.len();
    let mut pictures = Vec::new();
    for size in WINDOWS {
        let png = png(picture, size)?;
        // One byte for each side; 256 is written as zero.
        let side = u8::try_from(size).unwrap_or(0);
        table.extend([side, side, 0, 0, 1, 0, 32, 0]);
        table.extend(u32::try_from(png.len())?.to_le_bytes());
        table.extend(u32::try_from(start)?.to_le_bytes());
        start += png.len();
        pictures.extend(png);
    }
    table.extend(pictures);
    Ok(table)
}

pub fn make(assets: &Path) -> Outcome {
    let picture = image::open(assets.join("icon.png"))?;
    fs::write(assets.join("kubatlas.icns"), icns(&picture)?)?;
    fs::write(assets.join("kubatlas.ico"), ico(&picture)?)?;
    fs::write(assets.join("icon-256.png"), png(&picture, 256)?)?;
    // For the window: plain points, so that the program needs nothing to read pictures.
    fs::write(
        assets.join("icon-64.rgba"),
        sized(&picture, 64).into_rgba8().into_raw(),
    )?;
    println!("the icons are in {}", assets.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_say_how_long_they_are() {
        let picture = DynamicImage::new_rgba8(64, 64);
        let icns = icns(&picture).unwrap();
        let length = u32::from_be_bytes(icns[4..8].try_into().unwrap());
        assert_eq!(length as usize, icns.len());

        let ico = ico(&picture).unwrap();
        let last = &ico[6 + 16 * 6..6 + 16 * 7];
        let size = u32::from_le_bytes(last[8..12].try_into().unwrap());
        let start = u32::from_le_bytes(last[12..16].try_into().unwrap());
        assert_eq!((size + start) as usize, ico.len());
        assert_eq!(&ico[start as usize..][1..4], b"PNG");
    }
}
