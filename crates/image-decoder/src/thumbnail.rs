// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small images for the screen.

use spwk_attachment::api::Attachment;
use spwk_attachment::api::MediaType;
use spwk_attachment::api::Orientation;
use zune_jpeg::JpegScale;

use crate::decode;
use crate::decode::DecodeError;
use crate::jpeg;
use crate::pixels::Pixels;

const OPAQUE: u8 = u8::MAX;
/// Red, green, blue and opacity.
const CHANNELS: usize = 4;

/// An upright image with few enough pixels to draw it in every frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbnail {
    /// The number of columns.
    pub width: usize,
    /// The number of rows.
    pub height: usize,
    /// The rows from the top, with red, green, blue and opacity of each pixel.
    pub pixels: Vec<[u8; CHANNELS]>,
}

/// `attachment` upright, with at most `side` columns and rows.
///
/// # Errors
///
/// Returns an error if the file is no image or cannot be read.
pub fn thumbnail(attachment: &Attachment, side: usize) -> Result<Thumbnail, DecodeError> {
    let info = attachment.image().ok_or(DecodeError::NoImage)?;
    let pixels = if attachment.media_type() == MediaType::Jpeg {
        let longest = usize::try_from(info.width.max(info.height)).unwrap_or(usize::MAX);
        jpeg::decode(attachment.content(), scale(longest, side))?
    } else {
        decode::decode(attachment)?
    };
    Ok(turned(&reduced(&pixels, side), info.orientation))
}

/// The strongest reduction that still leaves `side` of `longest` pixels.
fn scale(longest: usize, side: usize) -> Option<JpegScale> {
    [JpegScale::Eighth, JpegScale::Quarter, JpegScale::Half]
        .into_iter()
        .find(|scale| longest / scale.denominator() >= side)
}

/// The average of each square of pixels, as large as it has to be.
fn reduced(pixels: &Pixels, side: usize) -> Thumbnail {
    let step = pixels.width.max(pixels.height).div_ceil(side.max(1)).max(1);
    let (width, height) = (pixels.width.div_ceil(step), pixels.height.div_ceil(step));
    let average = |left: usize, top: usize| {
        let mut sum = [0_usize; CHANNELS];
        let mut count = 0;
        for y in top..(top + step).min(pixels.height) {
            for x in left..(left + step).min(pixels.width) {
                let pixel = pixel(pixels, x, y);
                for (sum, value) in sum.iter_mut().zip(pixel) {
                    *sum += usize::from(value);
                }
                count += 1;
            }
        }
        sum.map(|sum| u8::try_from(sum / count.max(1)).unwrap_or(u8::MAX))
    };
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    Thumbnail {
        width,
        height,
        pixels: places.map(|(x, y)| average(x * step, y * step)).collect(),
    }
}

fn pixel(pixels: &Pixels, x: usize, y: usize) -> [u8; CHANNELS] {
    let place = y * pixels.width + x;
    let start = place * pixels.channels.count();
    let colour = pixels.colour.get(start..start + pixels.channels.count());
    let opacity = pixels.opacity.as_ref();
    let opacity = opacity.and_then(|all| all.get(place)).copied();
    let opacity = opacity.unwrap_or(OPAQUE);
    match colour {
        Some([red, green, blue]) => [*red, *green, *blue, opacity],
        Some([grey]) => [*grey, *grey, *grey, opacity],
        Some(_) | None => [0; CHANNELS],
    }
}

/// `image`, as it is stored, turned upright.
fn turned(image: &Thumbnail, orientation: Orientation) -> Thumbnail {
    let (width, height) = if orientation.is_sideways() {
        (image.height, image.width)
    } else {
        (image.width, image.height)
    };
    let (right, bottom) = (
        image.width.saturating_sub(1),
        image.height.saturating_sub(1),
    );
    let source = |x: usize, y: usize| match orientation {
        Orientation::TopLeft => (x, y),
        Orientation::TopRight => (right - x, y),
        Orientation::BottomRight => (right - x, bottom - y),
        Orientation::BottomLeft => (x, bottom - y),
        Orientation::LeftTop => (y, x),
        Orientation::RightTop => (y, bottom - x),
        Orientation::RightBottom => (right - y, bottom - x),
        Orientation::LeftBottom => (right - y, x),
    };
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let pixels = places.filter_map(|(x, y)| {
        let (x, y) = source(x, y);
        image.pixels.get(y * image.width + x).copied()
    });
    Thumbnail {
        width,
        height,
        pixels: pixels.collect(),
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::sample_jpeg;
    use spwk_testkit::api::sample_photo;

    use super::*;

    #[test]
    fn a_photo_stands_upright() {
        let photo = Attachment::new(&sample_photo("someone"), "").unwrap();
        let image = thumbnail(&photo, 100).unwrap();
        assert_eq!((image.width, image.height), (24, 32));
        // Turned with the clock, the lowest row of the file is the left column.
        assert_eq!(image.pixels.first(), Some(&[0, 23 * 9, 160, OPAQUE]));
        assert_eq!(image.pixels.last(), Some(&[31 * 7, 0, 160, OPAQUE]));
    }

    #[test]
    fn a_large_image_becomes_small() {
        for (content, size) in [(sample_photo("someone"), (6, 8)), (sample_jpeg(), (8, 4))] {
            let photo = Attachment::new(&content, "").unwrap();
            let image = thumbnail(&photo, 8).unwrap();
            assert_eq!((image.width, image.height), size);
            assert_eq!(image.pixels.len(), image.width * image.height);
        }
    }

    #[test]
    fn every_orientation_moves_the_first_pixel_where_exif_says() {
        let marked = |place: usize| {
            let pixels = (0..6).map(|at| [u8::from(at == place); CHANNELS]);
            pixels.collect::<Vec<_>>()
        };
        let image = Thumbnail {
            width: 3,
            height: 2,
            pixels: marked(0),
        };
        // The corner in which the first pixel is seen, by its place in rows of the turned image.
        for (orientation, place) in Orientation::ALL.into_iter().zip([0, 2, 5, 3, 0, 1, 5, 4]) {
            let turned = turned(&image, orientation);
            assert_eq!(turned.pixels, marked(place), "{orientation:?}");
        }
    }
}
