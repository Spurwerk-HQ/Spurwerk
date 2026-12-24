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
