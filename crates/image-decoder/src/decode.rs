// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoding whatever the format.

use spwk_attachment::api::Attachment;
use spwk_attachment::api::MediaType;

use crate::jpeg;
use crate::pixels::Pixels;
use crate::png_image;

/// Why there are no pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DecodeError {
    /// The file is no image.
    #[error("the file is no image")]
    NoImage,
    /// The image is damaged or uses something that is not read.
    #[error("the image is damaged or of a form that is not read")]
    Unreadable,
}

/// The pixels of `attachment` as stored.
///
/// # Errors
///
/// Returns an error if the file is no image or cannot be read.
pub fn decode(attachment: &Attachment) -> Result<Pixels, DecodeError> {
    match attachment.media_type() {
        MediaType::Jpeg => jpeg::decode(attachment.content(), None),
        MediaType::Png => png_image::decode(attachment.content()),
        MediaType::Other | _ => Err(DecodeError::NoImage),
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::sample_jpeg;
    use spwk_testkit::api::sample_photo;

    use super::*;
    use crate::jpeg::jpeg_head;
    use crate::pixels::Channels;

    #[test]
    fn a_png_gives_its_pixels() {
        let photo = Attachment::new(&sample_photo("someone"), "").unwrap();
        let pixels = decode(&photo).unwrap();
        assert_eq!((pixels.width, pixels.height), (32, 24));
        assert_eq!(pixels.channels, Channels::Rgb);
        assert_eq!(pixels.opacity, None);
        assert_eq!(pixels.colour.len(), 32 * 24 * 3);
        // The second pixel of the second row.
        assert_eq!(pixels.colour.get(99..102), Some([7, 9, 160].as_slice()));
    }

    #[test]
    fn a_jpeg_gives_its_pixels_and_what_a_pdf_has_to_know() {
        let photo = Attachment::new(&sample_jpeg(), "").unwrap();
        let pixels = decode(&photo).unwrap();
        assert_eq!((pixels.width, pixels.height), (16, 8));
        assert_eq!(pixels.colour, [128; 16 * 8 * 3]);
        let head = jpeg_head(&photo).unwrap();
        assert_eq!((head.channels, head.profile), (Channels::Rgb, None));
    }

    #[test]
    fn a_text_has_no_pixels() {
        let text = Attachment::new(b"Buy a signal", "txt").unwrap();
        assert_eq!(decode(&text), Err(DecodeError::NoImage));
        assert_eq!(jpeg_head(&text), None);
    }

    #[test]
    fn a_png_without_its_pixels_is_refused() {
        let mut photo = sample_photo("someone");
        let start = photo.windows(4).position(|name| name == b"IDAT").unwrap();
        // The header of the compressed data.
        photo[start + 4] ^= 0xff;
        let photo = Attachment::new(&photo, "").unwrap();
        assert_eq!(decode(&photo), Err(DecodeError::Unreadable));
    }
}
