// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The data that flows from a camera's receiver to its decoder and on to the view.

use std::time::Instant;

/// The codec of a camera's stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    H264,
    H265,
    Jpeg,
}

/// One encoded picture as the receiver handed it over.
pub struct Encoded {
    /// Annex B access unit with parameter sets before each key frame, or one JPEG picture.
    pub data: Vec<u8>,
    /// When the receiver had the whole picture.
    pub arrival: Instant,
    pub key: bool,
}

/// An 8-bit planar YCbCr picture; the chroma planes may be subsampled in either direction.
pub struct Planes {
    pub width: u32,
    pub height: u32,
    pub y_stride: u32,
    pub chroma_width: u32,
    pub chroma_height: u32,
    pub chroma_stride: u32,
    pub y: Vec<u8>,
    pub u: Vec<u8>,
    pub v: Vec<u8>,
    /// Full-range samples (JPEG) instead of limited range (H.264 and H.265 cameras).
    pub full_range: bool,
}

/// A decoded picture on its way to the view.
pub struct Picture {
    pub planes: Planes,
    pub arrival: Instant,
    /// Time inside the decoder call, in microseconds.
    pub decode_us: u32,
    /// Time to narrow or crop the decoder's planes, in microseconds.
    pub convert_us: u32,
}

/// Copies the `width` × `height` window at (`x`, `y`) of a `u16` plane with `stride`, narrowing
/// samples of `bit_depth` bits to 8 bits.
pub fn narrow_crop(
    plane: &[u16],
    stride: usize,
    (x, y, width, height): (usize, usize, usize, usize),
    bit_depth: u8,
) -> Vec<u8> {
    let shift = u32::from(bit_depth.saturating_sub(8));
    let mut out = Vec::with_capacity(width * height);
    for row in plane.chunks(stride).skip(y).take(height) {
        out.extend(
            row.iter()
                .skip(x)
                .take(width)
                .map(|&s| u8::try_from(s >> shift).unwrap_or(u8::MAX)),
        );
    }
    out
}
