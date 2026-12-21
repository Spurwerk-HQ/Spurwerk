// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The size limits of ADR-0047 rule 5, checked before a picture reaches a decoder.

use crate::frame::Codec;

/// H.264 level 5.2: at most 9,437,184 luma samples.
pub const H264_MAX_LUMA_SAMPLES: u64 = 9_437_184;
/// H.265 level 5.1: at most 8,912,896 luma samples.
pub const H265_MAX_LUMA_SAMPLES: u64 = 8_912_896;
/// An MJPEG or JPEG picture: at most 9,437,184 samples.
pub const JPEG_MAX_SAMPLES: u64 = 9_437_184;
/// An MJPEG or JPEG picture: at most 8 MiB.
pub const JPEG_MAX_BYTES: usize = 8 * 1024 * 1024;

/// Why a stream was refused.
#[derive(Debug)]
pub enum Refused {
    TooLarge { width: u32, height: u32 },
    TooManyBytes(usize),
    NoJpegHeader,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge { width, height } => write!(f, "picture {width} x {height} too large"),
            Self::TooManyBytes(n) => write!(f, "picture of {n} bytes too large"),
            Self::NoJpegHeader => write!(f, "no JPEG frame header"),
        }
    }
}

/// Checks a picture size from the parameter sets or the JPEG header.
///
/// # Errors
///
/// [`Refused::TooLarge`] when the picture exceeds the codec's limit.
pub fn check_size(codec: Codec, (width, height): (u32, u32)) -> Result<(), Refused> {
    let max = match codec {
        Codec::H264 => H264_MAX_LUMA_SAMPLES,
        Codec::H265 => H265_MAX_LUMA_SAMPLES,
        Codec::Jpeg => JPEG_MAX_SAMPLES,
    };
    if u64::from(width) * u64::from(height) > max {
        return Err(Refused::TooLarge { width, height });
    }
    Ok(())
}

/// Reads width and height from a JPEG's start-of-frame marker and checks both limits.
///
/// # Errors
///
/// [`Refused`] when the picture has too many bytes or samples, or no frame header.
pub fn check_jpeg(data: &[u8]) -> Result<(u32, u32), Refused> {
    if data.len() > JPEG_MAX_BYTES {
        return Err(Refused::TooManyBytes(data.len()));
    }
    let size = jpeg_size(data).ok_or(Refused::NoJpegHeader)?;
    check_size(Codec::Jpeg, size)?;
    Ok(size)
}

/// Walks the marker segments up to the first SOFn (T.81 B.2.2) and returns its size.
fn jpeg_size(data: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        let len = usize::from(u16::from_be_bytes([data[i + 2], data[i + 3]]));
        let is_sof = matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC);
        if is_sof {
            let s = data.get(i + 5..i + 9)?;
            let height = u32::from(u16::from_be_bytes([s[0], s[1]]));
            let width = u32::from(u16::from_be_bytes([s[2], s[3]]));
            return Some((width, height));
        }
        i += 2 + len;
    }
    None
}
