// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! JPEG images (ISO/IEC 10918-1) in files of JFIF and Exif.

use crate::attachment::AttachmentError;
use crate::byte_reader::ByteReader;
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

/// The segments up to the end of the first image, with nothing that follows it.
fn segments(jpeg: &[u8]) -> Result<Vec<Segment<'_>>, AttachmentError> {
    let mut rest = ByteReader(jpeg);
    if rest.array() != Some([0xff, START]) {
        return Err(AttachmentError::Image);
    }
    let mut segments = Vec::new();
    loop {
        let segment = segment(&mut rest).ok_or(AttachmentError::Image)?;
        if segment.marker == END {
            return Ok(segments);
        }
        segments.push(segment);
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

/// What the image is like.
pub(crate) fn info(jpeg: &[u8]) -> Result<ImageInfo, AttachmentError> {
    info_of(&segments(jpeg)?)
}

fn info_of(segments: &[Segment<'_>]) -> Result<ImageInfo, AttachmentError> {
    let frame = segments.iter().find(|segment| is_frame(segment.marker));
    let has_pixels = segments.iter().any(|segment| segment.marker == SCAN);
    let Some([_precision, high, low, left, right, ..]) = frame.map(|frame| frame.data) else {
        return Err(AttachmentError::Image);
    };
    if !has_pixels {
        return Err(AttachmentError::Image);
    }
    let mut exif = segments
        .iter()
        .filter(|segment| segment.marker == EXIF)
        .filter_map(|segment| segment.data.strip_prefix(EXIF_NAME));
    let orientation = exif.next().map(Orientation::of_exif);
    ImageInfo::new(
        u16::from_be_bytes([*left, *right]).into(),
        u16::from_be_bytes([*high, *low]).into(),
        orientation.unwrap_or_default(),
    )
}

/// The image without the segments that do not say how it looks.
pub(crate) fn cleaned(jpeg: &[u8]) -> Result<Vec<u8>, AttachmentError> {
    let segments = segments(jpeg)?;
    let orientation = info_of(&segments)?.orientation;
    let (jfif, others): (Vec<_>, Vec<_>) = segments
        .iter()
        .partition(|segment| segment.marker == JFIF && segment.data.starts_with(JFIF_NAME));

    let mut clean = vec![0xff, START];
    if let Some([head @ .., _, _]) = jfif.first().and_then(|jfif| jfif.data.get(..JFIF_LENGTH)) {
        write(&mut clean, JFIF, &[head, &[0, 0]].concat());
    }
    if let Some(exif) = orientation.exif() {
        write(&mut clean, EXIF, &[EXIF_NAME, &exif].concat());
    }
    for segment in others {
        if is_look(segment) {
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
        let segments = segments(&clean).unwrap();
        let markers: Vec<_> = segments.iter().map(|segment| segment.marker).collect();
        assert_eq!(markers, [JFIF, EXIF, PROFILE, ADOBE, 0xdb, 0xc0, SCAN]);
        let scan = segments.last().unwrap();
        assert_eq!(scan.pixels, sample::PIXELS);
    }
}
