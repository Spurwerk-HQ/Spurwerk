// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An image of the user's in a document (ADR-0013 rule 10).

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_attachment::api::ImageInfo;

/// No image is enlarged until it has fewer pixels per millimetre than this.
const LEAST_PIXELS_PER_MILLIMETRE: f64 = 4.0;

/// An image with its size on paper.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The image.
    pub attachment: Attachment,
    /// How to turn what is stored, and how much of it there is.
    pub image: ImageInfo,
    /// The width and height in millimetres of the image as it is seen upright.
    pub size: DVec2,
}

impl Picture {
    /// `attachment` as large as it fits into `room` millimetres without looking coarse, or `None`
    /// for a file that is no image.
    #[must_use]
    pub fn fitting(attachment: Attachment, room: DVec2) -> Option<Self> {
        let image = attachment.image()?;
        let stored = DVec2::new(image.width.into(), image.height.into());
        let pixels = if image.orientation.is_sideways() {
            DVec2::new(stored.y, stored.x)
        } else {
            stored
        };
        let scale = (room / pixels).min_element();
        Some(Self {
            attachment,
            image,
            size: pixels * scale.min(LEAST_PIXELS_PER_MILLIMETRE.recip()),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An image without a visible detail.
    pub(crate) fn picture() -> Picture {
        Picture::fitting(image(40, 20), DVec2::splat(10.0)).unwrap()
    }

    /// A PNG header with this size; its pixels are not read.
    fn image(width: u32, height: u32) -> Attachment {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut chunk = |name: &[u8], data: &[u8]| {
            png.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
            png.extend(name);
            png.extend(data);
            png.extend(spwk_shared_kernel::api::crc32(&[name, data].concat()).to_be_bytes());
        };
        let size = [width.to_be_bytes(), height.to_be_bytes()].concat();
        chunk(b"IHDR", &[size.as_slice(), &[8, 0, 0, 0, 0]].concat());
        chunk(b"IDAT", &[0]);
        chunk(b"IEND", &[]);
        Attachment::new(&png, "").unwrap()
    }

    #[test]
    fn an_image_fills_the_room_unless_it_is_coarse() {
        let room = DVec2::new(180.0, 90.0);
        for (width, height, expected) in [
            (4_000, 3_000, DVec2::new(120.0, 90.0)),
            (4_000, 1_000, DVec2::new(180.0, 45.0)),
            (40, 20, DVec2::new(10.0, 5.0)),
        ] {
            let picture = Picture::fitting(image(width, height), room).unwrap();
            assert!(picture.size.abs_diff_eq(expected, 1e-9), "{picture:?}");
        }
        let text = Attachment::new(b"Buy a signal", "txt").unwrap();
        assert_eq!(Picture::fitting(text, room), None);
    }
}
