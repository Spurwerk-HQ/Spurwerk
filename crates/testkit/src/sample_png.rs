// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small images of every kind of PNG (W3C PNG, third edition).

use crate::sample_photo::chunk;
use crate::sample_photo::compressed;

/// The columns and rows of each image.
const SIZE: [u32; 2] = [16, 8];
/// The first column, the distance of the columns, the first row and the distance of the rows of each
/// pass over an interlaced image (section 8).
const PASSES: [[u32; 4]; 7] = [
    [0, 8, 0, 8],
    [4, 8, 0, 8],
    [0, 4, 4, 8],
    [2, 4, 0, 4],
    [0, 2, 2, 4],
    [1, 2, 0, 2],
    [0, 1, 1, 2],
];
const WHOLE: [[u32; 4]; 1] = [[0, 1, 0, 1]];

/// The colour types (section 6.1).
const GREY: u8 = 0;
const RGB: u8 = 2;
const PALETTE: u8 = 3;
const GREY_ALPHA: u8 = 4;
const RGB_ALPHA: u8 = 6;

/// A PNG image of every kind that programs write, each with a name. An interlaced one has the pixels
/// of the one before it.
pub(crate) fn sample_pngs() -> Vec<(&'static str, Vec<u8>)> {
    let palette: (_, &[u8]) = (*b"PLTE", &[0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
    vec![
        ("grey-1.png", png(GREY, 1, false, &[(*b"tRNS", &[0, 1])])),
        ("grey-16.png", png(GREY, 16, false, &[])),
        ("rgb-16.png", png(RGB, 16, false, &[])),
        (
            "palette-2.png",
            png(PALETTE, 2, false, &[palette, (*b"tRNS", &[255, 128])]),
        ),
        ("grey-alpha.png", png(GREY_ALPHA, 8, false, &[])),
        ("grey-alpha-interlaced.png", png(GREY_ALPHA, 8, true, &[])),
        ("rgb-alpha-16.png", png(RGB_ALPHA, 16, false, &[])),
        ("rgb-alpha-16-interlaced.png", png(RGB_ALPHA, 16, true, &[])),
    ]
}

fn png(colour: u8, depth: u8, is_interlaced: bool, chunks: &[([u8; 4], &[u8])]) -> Vec<u8> {
    let [width, height] = SIZE;
    let mut header = [width, height].map(u32::to_be_bytes).concat();
    header.extend([depth, colour, 0, 0, u8::from(is_interlaced)]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut png, *b"IHDR", &header);
    for (name, data) in chunks {
        chunk(&mut png, *name, data);
    }
    let passes: &[_] = if is_interlaced { &PASSES } else { &WHOLE };
    let rows = passes.iter().flat_map(|[left, columns, top, rows]| {
        let across = move || (*left..width).step_by(step(*columns));
        let down = (*top..height).step_by(step(*rows));
        down.map(move |y| row(colour, depth, across().map(|x| [x, y])))
    });
    let rows: Vec<_> = rows.flatten().collect();
    chunk(&mut png, *b"IDAT", &compressed(&rows));
    chunk(&mut png, *b"IEND", &[]);
    png
}

fn step(distance: u32) -> usize {
    usize::try_from(distance).unwrap_or(1)
}

/// A row that is not filtered, with a pattern in each channel.
fn row(colour: u8, depth: u8, places: impl Iterator<Item = [u32; 2]>) -> Vec<u8> {
    let channels = match colour {
        RGB => 3,
        GREY_ALPHA => 2,
        RGB_ALPHA => 4,
        _ => 1,
    };
    let samples = places.flat_map(|[x, y]| (0..channels).map(move |c| x * 7 + y * 9 + c * 40));
    let mut row = vec![0];
    let mut free = 0;
    for sample in samples {
        let [.., high, low] = sample.to_be_bytes();
        match depth {
            16 => row.extend([low, high]),
            8 => row.push(low),
            _ => {
                if free == 0 {
                    row.push(0);
                    free = 8;
                }
                free -= depth;
                if let Some(last) = row.last_mut() {
                    *last |= (low & ((1 << depth) - 1)) << free;
                }
            }
        }
    }
    row
}
