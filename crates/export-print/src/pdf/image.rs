// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Images of the user, each embedded once (ISO 32000-2 §8.9.5).

use pdf_writer::Filter;
use pdf_writer::Pdf;
use pdf_writer::Ref;
use spwk_attachment::api::Attachment;
use spwk_attachment::api::Orientation;
use spwk_document::api::Picture;
use spwk_image_decoder::api::Channels;
use spwk_image_decoder::api::JpegHead;
use spwk_image_decoder::api::Pixels;
use spwk_image_decoder::api::decode;
use spwk_image_decoder::api::jpeg_head;

use super::PdfError;
use super::compressed;
use super::icc_profile;

const BITS_PER_CHANNEL: i32 = 8;

/// The images of a document. An image is named by its place.
#[derive(Default)]
pub(super) struct ImageSet {
    images: Vec<Attachment>,
}

/// The name of the image at `place` in the resources of every page.
pub(super) fn resource_name(place: usize) -> String {
    format!("I{place}")
}

/// Turns the unit square of an image as stored into that of the upright one, with y pointing up:
/// the images of (1, 0) and (0, 1), then that of the origin.
pub(super) const fn upright(orientation: Orientation) -> [[f32; 2]; 3] {
    match orientation {
        Orientation::TopLeft => [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0]],
        Orientation::TopRight => [[-1.0, 0.0], [0.0, 1.0], [1.0, 0.0]],
        Orientation::BottomRight => [[-1.0, 0.0], [0.0, -1.0], [1.0, 1.0]],
        Orientation::BottomLeft => [[1.0, 0.0], [0.0, -1.0], [0.0, 1.0]],
        Orientation::LeftTop => [[0.0, -1.0], [-1.0, 0.0], [1.0, 1.0]],
        Orientation::RightTop => [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0]],
        Orientation::RightBottom => [[0.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        Orientation::LeftBottom => [[0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]],
    }
}

impl ImageSet {
    /// The place of the image of `picture`.
    pub(super) fn place(&mut self, picture: &Picture) -> usize {
        let hash = picture.attachment.hash();
        let known = self.images.iter().position(|image| image.hash() == hash);
        known.unwrap_or_else(|| {
            self.images.push(picture.attachment.clone());
            self.images.len() - 1
        })
    }

    /// The hashes of the images, which tell files with other images apart.
    pub(super) fn hashes(&self) -> Vec<String> {
        let hashes = self.images.iter().map(|image| image.hash().to_string());
        hashes.collect()
    }

    /// Writes the images; returns their objects in the order of their places.
    pub(super) fn write(&self, pdf: &mut Pdf, next: &mut Ref) -> Result<Vec<Ref>, PdfError> {
        self.images
            .iter()
            .map(|image| match jpeg_head(image) {
                Some(head) => write_jpeg(pdf, next, image, head),
                None => write_pixels(pdf, next, decode(image).map_err(|_error| PdfError::Image)?),
            })
            .collect()
    }
}

/// The samples of an image, coded for a stream.
struct Samples<'a> {
    size: [i32; 2],
    channels: Channels,
    coded: &'a [u8],
    filter: Filter,
}

/// Embeds a JPEG as it is.
fn write_jpeg(
    pdf: &mut Pdf,
    next: &mut Ref,
    image: &Attachment,
    head: JpegHead,
) -> Result<Ref, PdfError> {
    let info = image.image().ok_or(PdfError::Image)?;
    let samples = Samples {
        size: size([info.width, info.height])?,
        channels: head.channels,
        coded: image.content(),
        filter: Filter::DctDecode,
    };
    let profile = write_profile(pdf, next, head.channels, head.profile)?;
    Ok(write_samples(pdf, next, &samples, (profile, None)))
}

fn write_pixels(pdf: &mut Pdf, next: &mut Ref, pixels: Pixels) -> Result<Ref, PdfError> {
    let size = size([pixels.width, pixels.height])?;
    let mut opacity = None;
    if let Some(shares) = &pixels.opacity {
        let samples = Samples {
            size,
            channels: Channels::Grey,
            coded: &compressed(shares)?,
            filter: Filter::FlateDecode,
        };
        opacity = Some(write_samples(pdf, next, &samples, (None, None)));
    }
    let samples = Samples {
        size,
        channels: pixels.channels,
        coded: &compressed(&pixels.colour)?,
        filter: Filter::FlateDecode,
    };
    let profile = write_profile(pdf, next, pixels.channels, pixels.profile)?;
    Ok(write_samples(pdf, next, &samples, (profile, opacity)))
}

fn write_samples(
    pdf: &mut Pdf,
    next: &mut Ref,
    samples: &Samples<'_>,
    (profile, opacity): (Option<Ref>, Option<Ref>),
) -> Ref {
    let id = next.bump();
    let [width, height] = samples.size;
    let mut writer = pdf.image_xobject(id, samples.coded);
    writer.filter(samples.filter);
    writer.width(width).height(height);
    // Without a profile the colours are sRGB, which is the output intent of the file.
    let space = writer.color_space();
    match (profile, samples.channels) {
        (Some(profile), _) => space.icc_based(profile),
        (None, Channels::Grey) => space.device_gray(),
        (None, Channels::Rgb) => space.device_rgb(),
    }
    writer.bits_per_component(BITS_PER_CHANNEL);
    if let Some(opacity) = opacity {
        writer.s_mask(opacity);
    }
    id
}

fn size<T>(size: [T; 2]) -> Result<[i32; 2], PdfError>
where
    i32: TryFrom<T>,
{
    let [Ok(width), Ok(height)] = size.map(i32::try_from) else {
        return Err(PdfError::TooLarge);
    };
    Ok([width, height])
}
/// Writes the profile of an image, unless a PDF/A cannot hold it.
fn write_profile(
    pdf: &mut Pdf,
    next: &mut Ref,
    channels: Channels,
    profile: Option<Vec<u8>>,
) -> Result<Option<Ref>, PdfError> {
    let Some(profile) = profile.filter(|profile| icc_profile::describes(profile, channels)) else {
        return Ok(None);
    };
    let id = next.bump();
    let count = i32::try_from(channels.count()).map_err(|_too_many| PdfError::TooLarge)?;
    pdf.icc_profile(id, &compressed(&profile)?)
        .n(count)
        .filter(Filter::FlateDecode);
    Ok(Some(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_pixel_is_seen_in_the_corner_that_exif_names() {
        let [left, right] = [0.0, 1.0];
        let [bottom, top] = [0.0, 1.0];
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let corners = corners.into_iter().cycle();
        for (orientation, corner) in Orientation::ALL.into_iter().zip(corners) {
            let [_, first, origin] = upright(orientation);
            // The first pixel of an image lies at (0, 1) of its unit square.
            assert_eq!(
                [first[0] + origin[0], first[1] + origin[1]],
                corner,
                "{orientation:?}"
            );
        }
    }
}
