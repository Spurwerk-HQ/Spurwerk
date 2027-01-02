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
    /// Decoding the image takes more memory than its form allows.
    #[error("the image has too many pixels for its form")]
    TooManyPixels,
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
    use std::collections::BTreeMap;

    use spwk_testkit::api::check_fuzz_seed;
    use spwk_testkit::api::sample_images;
    use spwk_testkit::api::sample_jpeg;
    use spwk_testkit::api::sample_photo;

    use super::*;
    use crate::jpeg::jpeg_head;
    use crate::pixels::Channels;
    use crate::thumbnail::thumbnail;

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
    fn every_kind_of_image_gives_its_pixels() {
        let mut decoded = BTreeMap::new();
        for (name, content) in sample_images() {
            let image = Attachment::new(&content, "").unwrap();
            let pixels = decode(&image).expect(name);
            let count = pixels.width * pixels.height;
            assert_eq!(
                pixels.colour.len(),
                count * pixels.channels.count(),
                "{name}"
            );
            let opacity = pixels.opacity.as_ref();
            assert!(opacity.is_none_or(|shares| shares.len() == count), "{name}");
            let small = thumbnail(&image, 4).unwrap();
            assert_eq!(small.width.max(small.height), 4, "{name}");
            for target in ["image", "attachment"] {
                check_fuzz_seed(target, name, &content).unwrap();
            }
            decoded.insert(name, (pixels, small));
        }
        for kind in ["grey-alpha", "rgb-alpha-16"] {
            let plain = &decoded[&*format!("{kind}.png")];
            assert_eq!(
                &decoded[&*format!("{kind}-interlaced.png")],
                plain,
                "{kind}"
            );
        }
        let (palette, _) = &decoded["palette-2.png"];
        // Index 7 & 3 in the second column stands for blue, which is opaque.
        assert_eq!(palette.colour.get(3..6), Some([0, 0, 255].as_slice()));
        assert_eq!(palette.opacity.as_ref().unwrap()[..2], [255, 255]);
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
