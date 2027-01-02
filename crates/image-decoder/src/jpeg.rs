// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! JPEG images.

use spwk_attachment::api::Attachment;
use spwk_attachment::api::MediaType;
use zune_jpeg::JpegDecoder;
use zune_jpeg::JpegScale;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use crate::decode::DecodeError;
use crate::pixels::Channels;
use crate::pixels::Pixels;

/// The most columns and rows that a JPEG can have.
const MAX_SIDE: usize = 65_535;

/// The most pixels of an image whose coefficients the decoder keeps until the last scan, as it does
/// for a progressive one. They take up to six bytes for each pixel.
const MOST_KEPT_PIXELS: usize = 50_000_000;
/// The most pixels for each byte of the file, since a block of 64 pixels takes at least one bit
/// (ITU-T T.81, annex F and G).
const MOST_PIXELS_PER_BYTE: usize = 512;

/// What a reader has to know to decode a JPEG by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JpegHead {
    /// What its pixels hold.
    pub channels: Channels,
    /// Its ICC profile.
    pub profile: Option<Vec<u8>>,
}

/// The head of `attachment`, if it is a JPEG in grey or in red, green and blue whose coding every
/// reader knows.
#[must_use]
pub fn jpeg_head(attachment: &Attachment) -> Option<JpegHead> {
    if attachment.media_type() != MediaType::Jpeg {
        return None;
    }
    let mut decoder = decoder(attachment.content(), None);
    decoder.decode_headers().ok()?;
    let channels = channels(&decoder)?;
    Some(JpegHead {
        channels,
        profile: decoder.icc_profile(),
    })
}

/// The pixels in red, green and blue, fewer of them if `scale` says so.
pub(crate) fn decode(jpeg: &[u8], scale: Option<JpegScale>) -> Result<Pixels, DecodeError> {
    let unreadable = |_error| DecodeError::Unreadable;
    let mut decoder = decoder(jpeg, scale);
    decoder.decode_headers().map_err(unreadable)?;
    let (columns, rows) = decoder.dimensions().ok_or(DecodeError::Unreadable)?;
    let is_kept = decoder.buffers_all_coefficients().unwrap_or(true);
    check(columns.saturating_mul(rows), is_kept, jpeg.len())?;
    let colour = decoder.decode().map_err(unreadable)?;
    let size = decoder.output_dimensions();
    let (width, height) = size.ok_or(DecodeError::Unreadable)?;
    // The profile of an image for printing describes its inks, not red, green and blue.
    let is_rgb = channels(&decoder) == Some(Channels::Rgb);
    Ok(Pixels {
        width,
        height,
        channels: Channels::Rgb,
        colour,
        opacity: None,
        profile: decoder.icc_profile().filter(|_| is_rgb),
    })
}

/// Refuses an image with so many pixels in a file of so many bytes, before memory is taken for it.
fn check(pixels: usize, is_kept: bool, bytes: usize) -> Result<(), DecodeError> {
    if pixels.div_ceil(MOST_PIXELS_PER_BYTE) > bytes {
        return Err(DecodeError::Unreadable);
    }
    if is_kept && pixels > MOST_KEPT_PIXELS {
        return Err(DecodeError::TooManyPixels);
    }
    Ok(())
}

/// What the pixels in the file hold, or `None` for inks and other kinds.
fn channels(decoder: &JpegDecoder<ZCursor<&[u8]>>) -> Option<Channels> {
    let space = decoder.input_colorspace()?;
    if space == ColorSpace::Luma {
        Some(Channels::Grey)
    } else if [ColorSpace::RGB, ColorSpace::YCbCr].contains(&space) {
        Some(Channels::Rgb)
    } else {
        None
    }
}

fn decoder(jpeg: &[u8], scale: Option<JpegScale>) -> JpegDecoder<ZCursor<&[u8]>> {
    let options = DecoderOptions::default()
        .set_max_width(MAX_SIDE)
        .set_max_height(MAX_SIDE)
        .jpeg_set_out_colorspace(ColorSpace::RGB)
        .jpeg_set_scale(scale);
    JpegDecoder::new_with_options(ZCursor::new(jpeg), options)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A progressive JPEG with this number of columns and 8 rows for each of `rows`, and as many
    /// bytes as its blocks need at least.
    fn progressive(columns: u16, rows: u16, bytes: usize) -> Vec<u8> {
        let mut jpeg = b"\xff\xd8\xff\xdb\0\x43\0".to_vec();
        jpeg.extend([1; 64]);
        jpeg.extend(b"\xff\xc2\0\x0b\x08");
        jpeg.extend(rows.to_be_bytes());
        jpeg.extend(columns.to_be_bytes());
        jpeg.extend(b"\x01\x01\x11\0\xff\xc4\0\x14\0\x01");
        jpeg.extend([0; 16]);
        jpeg.extend(b"\xff\xda\0\x08\x01\x01\0\0\0\0");
        jpeg.resize(bytes - 2, 0);
        jpeg.extend(b"\xff\xd9");
        jpeg
    }

    #[test]
    fn an_image_that_is_kept_until_its_last_scan_has_fewer_pixels() {
        let large = progressive(10_000, 5_001, 200_000);
        assert_eq!(decode(&large, None), Err(DecodeError::TooManyPixels));
        let small = progressive(800, 64, 200);
        assert_eq!(decode(&small, None).unwrap().width, 800);
        assert_eq!(check(MOST_KEPT_PIXELS, true, usize::MAX), Ok(()));
        let refused = check(MOST_KEPT_PIXELS + 1, true, usize::MAX);
        assert_eq!(refused, Err(DecodeError::TooManyPixels));
        assert_eq!(check(MOST_KEPT_PIXELS + 1, false, usize::MAX), Ok(()));
    }

    #[test]
    fn a_file_without_a_bit_for_each_block_is_refused() {
        assert_eq!(check(51_200, false, 100), Ok(()));
        assert_eq!(check(51_201, false, 100), Err(DecodeError::Unreadable));
        let empty = progressive(4_000, 4_000, 200);
        assert_eq!(decode(&empty, None), Err(DecodeError::Unreadable));
    }
}
