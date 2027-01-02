// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! JPEG images (ISO/IEC 10918-1) in files of JFIF and Exif.

use crate::attachment::AttachmentError;
use crate::byte_reader::ByteReader;
use crate::image::ImageHead;
use crate::image::ImageInfo;
use crate::orientation::Orientation;

const START: u8 = 0xd8;
const END: u8 = 0xd9;
const SCAN: u8 = 0xda;
const JFIF: u8 = 0xe0;
const EXIF: u8 = 0xe1;
const PROFILE: u8 = 0xe2;
const ADOBE: u8 = 0xee;
const JFIF_NAME: &[u8] = b"JFIF\0";
const EXIF_NAME: &[u8] = b"Exif\0\0";
const PROFILE_NAME: &[u8] = b"ICC_PROFILE\0";
const ADOBE_NAME: &[u8] = b"Adobe";
/// What a JFIF segment holds without its thumbnail: name, version, unit, density and an empty size.
const JFIF_LENGTH: usize = 14;
/// Version, flags and the colour transformation, which decoders need.
const ADOBE_LENGTH: usize = 12;

/// A marker with what belongs to it.
struct Segment<'a> {
    marker: u8,
    data: &'a [u8],
    /// The coded pixels that follow a scan header.
    pixels: &'a [u8],
}

/// The segments up to the end of the first image. An error is the last one.
struct Segments<'a> {
    /// What follows the segments that were taken.
    rest: ByteReader<'a>,
    is_ended: bool,
}

impl<'a> Segments<'a> {
    fn new(jpeg: &'a [u8]) -> Result<Self, AttachmentError> {
        let mut rest = ByteReader(jpeg);
        let is_jpeg = rest.array() == Some([0xff, START]);
        is_jpeg
            .then_some(Self {
                rest,
                is_ended: false,
            })
            .ok_or(AttachmentError::Image)
    }
}

impl<'a> Iterator for Segments<'a> {
    type Item = Result<Segment<'a>, AttachmentError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_ended {
            return None;
        }
        match segment(&mut self.rest) {
            Some(segment) if segment.marker != END => Some(Ok(segment)),
            Some(_end) => {
                self.is_ended = true;
                None
            }
            None => {
                self.is_ended = true;
                Some(Err(AttachmentError::Image))
            }
        }
    }
}

fn segment<'a>(rest: &mut ByteReader<'a>) -> Option<Segment<'a>> {
    if rest.byte()? != 0xff {
        return None;
    }
    let mut marker = rest.byte()?;
    while marker == 0xff {
        marker = rest.byte()?;
    }
    if marker == END {
        return Some(Segment {
            marker,
            data: &[],
            pixels: &[],
        });
    }
    // The markers without a length occur only at the start and among pixels.
    if marker < 0xc0 || (0xd0..=START).contains(&marker) {
        return None;
    }
    let length = usize::from(rest.u16()?).checked_sub(2)?;
    let data = rest.take(length)?;
    let pixels = if marker == SCAN {
        rest.take(pixel_length(rest.0))?
    } else {
        &[]
    };
    Some(Segment {
        marker,
        data,
        pixels,
    })
}

/// How far the coded pixels go: up to a marker that neither restarts them nor stands for 0xff.
fn pixel_length(rest: &[u8]) -> usize {
    let is_end = |pair: &[u8]| matches!(pair, [0xff, 1..=0xcf | START..]);
    let end = rest.windows(2).position(is_end);
    end.unwrap_or(rest.len())
}

/// Whether `marker` begins a frame, whose header gives the size (Table B.1).
const fn is_frame(marker: u8) -> bool {
    matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc)
}

/// What the image is like and what else it holds.
pub(crate) fn head(jpeg: &[u8]) -> Result<ImageHead, AttachmentError> {
    let mut segments = Segments::new(jpeg)?;
    let mut frame = None;
    let mut orientation = None;
    let mut has_pixels = false;
    let mut has_metadata = false;
    for segment in &mut segments {
        let segment = segment?;
        has_metadata |= !is_look(&segment) && !is_bare(&segment);
        if is_frame(segment.marker) {
            frame.get_or_insert(segment.data);
        } else if let Some(exif) = exif(&segment) {
            orientation.get_or_insert_with(|| Orientation::of_exif(exif));
        }
        has_pixels |= segment.marker == SCAN;
    }
    has_metadata |= !segments.rest.0.is_empty();
    let Some([_precision, high, low, left, right, ..]) = frame.filter(|_| has_pixels) else {
        return Err(AttachmentError::Image);
    };
    let info = ImageInfo::new(
        u16::from_be_bytes([*left, *right]).into(),
        u16::from_be_bytes([*high, *low]).into(),
        orientation.unwrap_or_default(),
    )?;
    Ok(ImageHead { info, has_metadata })
}

/// The Exif data in a segment.
fn exif<'a>(segment: &Segment<'a>) -> Option<&'a [u8]> {
    let data = (segment.marker == EXIF).then_some(segment.data)?;
    data.strip_prefix(EXIF_NAME)
}

/// Whether a segment that does not say how the image looks holds nothing but a density without a
/// thumbnail or the orientation.
fn is_bare(segment: &Segment<'_>) -> bool {
    let is_density = segment.marker == JFIF
        && segment.data.starts_with(JFIF_NAME)
        && segment.data.len() == JFIF_LENGTH;
    is_density || exif(segment).is_some_and(Orientation::is_alone)
}

/// The image without the segments that do not say how it looks.
pub(crate) fn cleaned(jpeg: &[u8]) -> Result<Vec<u8>, AttachmentError> {
    let orientation = head(jpeg)?.info.orientation;
    let mut segments = Segments::new(jpeg)?.filter_map(Result::ok);
    let jfif =
        segments.find(|segment| segment.marker == JFIF && segment.data.starts_with(JFIF_NAME));

    let mut clean = vec![0xff, START];
    if let Some([head @ .., _, _]) = jfif.and_then(|jfif| jfif.data.get(..JFIF_LENGTH)) {
        write(&mut clean, JFIF, &[head, &[0, 0]].concat());
    }
    if let Some(exif) = orientation.exif() {
        write(&mut clean, EXIF, &[EXIF_NAME, &exif].concat());
    }
    for segment in Segments::new(jpeg)? {
        let segment = segment?;
        if is_look(&segment) {
            write(&mut clean, segment.marker, segment.data);
            clean.extend(segment.pixels);
        }
    }
    clean.extend([0xff, END]);
    Ok(clean)
}

/// Whether the image looks otherwise without the segment.
fn is_look(segment: &Segment<'_>) -> bool {
    match segment.marker {
        0xc0..=0xdf => true,
        PROFILE => segment.data.starts_with(PROFILE_NAME),
        ADOBE => segment.data.starts_with(ADOBE_NAME) && segment.data.len() == ADOBE_LENGTH,
        _ => false,
    }
}

fn write(jpeg: &mut Vec<u8>, marker: u8, data: &[u8]) {
    let length = u16::try_from(data.len() + 2).unwrap_or(u16::MAX);
    jpeg.extend([0xff, marker]);
    jpeg.extend(length.to_be_bytes());
    jpeg.extend(data);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    #[test]
    fn what_follows_the_image_and_the_thumbnail_go() {
        let clean = cleaned(&sample::jpeg()).unwrap();
        assert!(clean.ends_with(&[0xff, END]));
        assert!(clean.starts_with(b"\xff\xd8\xff\xe0\0\x10JFIF\0\x01\x02\0\0\x01\0\x01\0\0"));
        let segments: Result<Vec<_>, _> = Segments::new(&clean).unwrap().collect();
        let segments = segments.unwrap();
        let markers: Vec<_> = segments.iter().map(|segment| segment.marker).collect();
        assert_eq!(markers, [JFIF, EXIF, PROFILE, ADOBE, 0xdb, 0xc0, SCAN]);
        let scan = segments.last().unwrap();
        assert_eq!(scan.pixels, sample::PIXELS);
    }
}
