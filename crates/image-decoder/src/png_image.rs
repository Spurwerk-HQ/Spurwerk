// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PNG images.

use std::io::Cursor;

use png::ColorType;
use png::Decoder;
use png::DecodingError;
use png::Transformations;

use crate::decode::DecodeError;
use crate::pixels::Channels;
use crate::pixels::Pixels;

/// The pixels with eight bits for each channel.
pub(crate) fn decode(png: &[u8]) -> Result<Pixels, DecodeError> {
    let unreadable = |_error: DecodingError| DecodeError::Unreadable;
    let mut decoder = Decoder::new(Cursor::new(png));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let size = reader.output_buffer_size();
    let mut bytes = vec![0; size.ok_or(DecodeError::Unreadable)?];
    let frame = reader.next_frame(&mut bytes).map_err(unreadable)?;
    bytes.truncate(frame.buffer_size());

    let (channels, colour, opacity) = match frame.color_type {
        ColorType::Grayscale => (Channels::Grey, bytes, None),
        ColorType::Rgb => (Channels::Rgb, bytes, None),
        ColorType::GrayscaleAlpha => {
            let (colour, opacity) = split::<2>(&bytes);
            (Channels::Grey, colour, Some(opacity))
        }
        ColorType::Rgba => {
            let (colour, opacity) = split::<4>(&bytes);
            (Channels::Rgb, colour, Some(opacity))
        }
        ColorType::Indexed => return Err(DecodeError::Unreadable),
    };
    let info = reader.info();
    Ok(Pixels {
        width: usize::try_from(frame.width).map_err(|_huge| DecodeError::Unreadable)?,
        height: usize::try_from(frame.height).map_err(|_huge| DecodeError::Unreadable)?,
        channels,
        colour,
        opacity,
        profile: info.icc_profile.as_ref().map(|one| one.to_vec()),
    })
}

/// The colours and the opacity of pixels of `N` bytes, of which the last is the opacity.
fn split<const N: usize>(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (pixels, _rest) = bytes.as_chunks::<N>();
    let parts = pixels.iter().filter_map(|pixel| pixel.split_last());
    let colour = parts.clone().flat_map(|(_, colour)| colour).copied();
    (
        colour.collect(),
        parts.map(|(opacity, _)| *opacity).collect(),
    )
}
