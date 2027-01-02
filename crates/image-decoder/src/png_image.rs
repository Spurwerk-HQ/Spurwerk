// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PNG images.

use std::io::Cursor;

use png::ColorType;
use png::Decoder;
use png::DecodingError;
use png::Reader;
use png::Transformations;

use crate::decode::DecodeError;
use crate::pixels::Channels;
use crate::pixels::OPAQUE;
use crate::pixels::Pixels;

/// The columns or rows of a pass over an image: from the first in steps.
#[derive(Clone, Copy)]
struct Steps {
    first: usize,
    step: usize,
}

impl Steps {
    const fn new(first: usize, step: usize) -> Self {
        Self { first, step }
    }

    fn below(self, end: usize) -> impl Iterator<Item = usize> + Clone {
        (self.first..end).step_by(self.step)
    }
}

/// The one pass over an image that is not interlaced, with its columns and rows.
const WHOLE: [(Steps, Steps); 1] = [(Steps::new(0, 1), Steps::new(0, 1))];
/// The passes over an interlaced image (W3C PNG, section 8).
const INTERLACED: [(Steps, Steps); 7] = [
    (Steps::new(0, 8), Steps::new(0, 8)),
    (Steps::new(4, 8), Steps::new(0, 8)),
    (Steps::new(0, 4), Steps::new(4, 8)),
    (Steps::new(2, 4), Steps::new(0, 4)),
    (Steps::new(0, 2), Steps::new(2, 4)),
    (Steps::new(1, 2), Steps::new(0, 2)),
    (Steps::new(0, 1), Steps::new(1, 2)),
];

/// An image whose head is read and whose pixels are read row by row.
pub(crate) struct PngImage<'a> {
    reader: Reader<Cursor<&'a [u8]>>,
    pub(crate) width: usize,
    pub(crate) height: usize,
    channels: Channels,
    has_opacity: bool,
}

impl<'a> PngImage<'a> {
    pub(crate) fn new(png: &'a [u8]) -> Result<Self, DecodeError> {
        let mut decoder = Decoder::new(Cursor::new(png));
        decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
        let reader = decoder.read_info().map_err(unreadable)?;
        let (channels, has_opacity) = match reader.output_color_type().0 {
            ColorType::Grayscale => (Channels::Grey, false),
            ColorType::Rgb => (Channels::Rgb, false),
            ColorType::GrayscaleAlpha => (Channels::Grey, true),
            ColorType::Rgba => (Channels::Rgb, true),
            ColorType::Indexed => return Err(DecodeError::Unreadable),
        };
        let (width, height) = reader.info().size();
        let side = |pixels: u32| usize::try_from(pixels).map_err(|_huge| DecodeError::Unreadable);
        Ok(Self {
            width: side(width)?,
            height: side(height)?,
            reader,
            channels,
            has_opacity,
        })
    }

    /// Gives every pixel once with its column, its row, its channels and its opacity.
    pub(crate) fn read(
        &mut self,
        mut take: impl FnMut(usize, usize, &[u8], u8),
    ) -> Result<(), DecodeError> {
        let (width, height) = (self.width, self.height);
        let passes: &[_] = if self.reader.info().interlaced {
            &INTERLACED
        } else {
            &WHOLE
        };
        // A pass without columns has no rows in the file.
        let passes = passes.iter().filter(|(columns, _)| columns.first < width);
        let mut rows =
            passes.flat_map(|(columns, rows)| rows.below(height).map(move |row| (*columns, row)));
        let bytes = self.channels.count() + usize::from(self.has_opacity);
        while let Some(row) = self.reader.next_interlaced_row().map_err(unreadable)? {
            let (columns, y) = rows.next().ok_or(DecodeError::Unreadable)?;
            for (x, pixel) in columns.below(width).zip(row.data().chunks_exact(bytes)) {
                let (colour, opacity) = pixel.split_at(self.channels.count());
                take(x, y, colour, opacity.first().copied().unwrap_or(OPAQUE));
            }
        }
        Ok(())
    }
}

/// The pixels with eight bits for each channel.
pub(crate) fn decode(png: &[u8]) -> Result<Pixels, DecodeError> {
    let mut image = PngImage::new(png)?;
    let count = image.width.checked_mul(image.height);
    let count = count.ok_or(DecodeError::TooManyPixels)?;
    let (width, channels) = (image.width, image.channels);
    let mut colours = vec![0; count * channels.count()];
    let mut opacity = image.has_opacity.then(|| vec![OPAQUE; count]);
    image.read(|x, y, colour, share| {
        let place = y * width + x;
        let start = place * channels.count();
        if let Some(pixel) = colours.get_mut(start..start + colour.len()) {
            pixel.copy_from_slice(colour);
        }
        if let Some(known) = opacity.as_mut().and_then(|all| all.get_mut(place)) {
            *known = share;
        }
    })?;
    let info = image.reader.info();
    Ok(Pixels {
        width,
        height: image.height,
        channels,
        colour: colours,
        opacity,
        profile: info.icc_profile.as_ref().map(|one| one.to_vec()),
    })
}

fn unreadable(_error: DecodingError) -> DecodeError {
    DecodeError::Unreadable
}
