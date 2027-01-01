// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small images for the screen.

use spwk_attachment::api::Attachment;
use spwk_attachment::api::MediaType;
use spwk_attachment::api::Orientation;
use zune_jpeg::JpegScale;

use crate::decode::DecodeError;
use crate::jpeg;
use crate::pixels::OPAQUE;
use crate::png_image::PngImage;
use crate::reduction::CHANNELS;
use crate::reduction::Reduction;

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
    let reduction = match attachment.media_type() {
        MediaType::Jpeg => {
            let longest = usize::try_from(info.width.max(info.height)).unwrap_or(usize::MAX);
            let pixels = jpeg::decode(attachment.content(), scale(longest, side))?;
            let mut reduction = Reduction::new(pixels.width, pixels.height, side);
            let channels = pixels.channels.count();
            let rows = pixels.colour.chunks_exact(pixels.width * channels);
            for (y, row) in rows.enumerate() {
                for (x, colour) in row.chunks_exact(channels).enumerate() {
                    reduction.add(x, y, pixel(colour, OPAQUE));
                }
            }
            reduction
        }
        MediaType::Png => {
            let mut image = PngImage::new(attachment.content())?;
            let mut reduction = Reduction::new(image.width, image.height, side);
            image.read(|x, y, colour, opacity| reduction.add(x, y, pixel(colour, opacity)))?;
            reduction
        }
        MediaType::Other | _ => return Err(DecodeError::NoImage),
    };
    let ([width, height], pixels) = reduction.finish();
    let small = Thumbnail {
        width,
        height,
        pixels,
    };
    Ok(turned(&small, info.orientation))
}

/// The strongest reduction that still leaves `side` of `longest` pixels.
fn scale(longest: usize, side: usize) -> Option<JpegScale> {
    [JpegScale::Eighth, JpegScale::Quarter, JpegScale::Half]
        .into_iter()
        .find(|scale| longest / scale.denominator() >= side)
}

/// The channels of a pixel for the screen.
fn pixel(colour: &[u8], opacity: u8) -> [u8; CHANNELS] {
    match colour {
        [red, green, blue] => [*red, *green, *blue, opacity],
        [grey] => [*grey, *grey, *grey, opacity],
        _ => [0; CHANNELS],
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
