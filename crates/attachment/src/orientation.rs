// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The orientation of an image in its Exif metadata (CIPA DC-008, tag 0x0112).

use crate::byte_reader::ByteReader;

/// How a stored image has to be turned to be seen upright.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// As it is.
    #[default]
    TopLeft,
    /// Mirrored from left to right.
    TopRight,
    /// Turned half around.
    BottomRight,
    /// Mirrored from top to bottom.
    BottomLeft,
    /// Mirrored from left to right, then turned a quarter against the clock.
    LeftTop,
    /// Turned a quarter with the clock.
    RightTop,
    /// Mirrored from left to right, then turned a quarter with the clock.
    RightBottom,
    /// Turned a quarter against the clock.
    LeftBottom,
}

const ORIENTATION: u16 = 0x0112;
/// The type of a value of two bytes.
const SHORT: u16 = 3;
/// The length of Exif data with one entry in one directory: the header, the number of entries, the
/// entry and the end of the directories.
const ALONE: usize = 8 + 2 + 12 + 4;
/// What follows the byte order in every header.
const MAGIC: u16 = 42;

impl Orientation {
    /// Every orientation in the order of its values, which begin with 1.
    pub const ALL: [Self; 8] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
        Self::LeftTop,
        Self::RightTop,
        Self::RightBottom,
        Self::LeftBottom,
    ];

    /// Whether the columns of the stored image are the rows of the upright one.
    #[must_use]
    pub const fn is_sideways(self) -> bool {
        match self {
            Self::TopLeft | Self::TopRight | Self::BottomRight | Self::BottomLeft => false,
            Self::LeftTop | Self::RightTop | Self::RightBottom | Self::LeftBottom => true,
        }
    }

    /// The value of the tag.
    fn value(self) -> u16 {
        (1..)
            .zip(Self::ALL)
            .find(|(_, one)| *one == self)
            .map_or(1, |(value, _)| value)
    }

    /// The orientation that Exif data beginning with its TIFF header states, upright if it states
    /// none that is known.
    pub(crate) fn of_exif(exif: &[u8]) -> Self {
        read(exif)
            .and_then(|value| value.checked_sub(1))
            .and_then(|place| Self::ALL.get(usize::from(place)))
            .copied()
            .unwrap_or_default()
    }

    /// Whether Exif data holds this tag and nothing else.
    pub(crate) fn is_alone(exif: &[u8]) -> bool {
        exif.len() == ALONE && read(exif).is_some()
    }

    /// Exif data with nothing but this orientation, or `None` for an upright image.
    pub(crate) fn exif(self) -> Option<Vec<u8>> {
        const FIRST_DIRECTORY: u32 = 8;
        const ONE: u16 = 1;
        if self == Self::TopLeft {
            return None;
        }
        let mut exif = b"MM".to_vec();
        exif.extend(MAGIC.to_be_bytes());
        exif.extend(FIRST_DIRECTORY.to_be_bytes());
        exif.extend(ONE.to_be_bytes());
        exif.extend(ORIENTATION.to_be_bytes());
        exif.extend(SHORT.to_be_bytes());
        exif.extend(u32::from(ONE).to_be_bytes());
        exif.extend(self.value().to_be_bytes());
        // The rest of the value, and the end of the directories.
        exif.extend([0; 6]);
        Some(exif)
    }
}

/// The value of the tag in the first directory.
fn read(exif: &[u8]) -> Option<u16> {
    let mut header = ByteReader(exif);
    let is_little = match &header.array()? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let short = |bytes: [u8; 2]| {
        if is_little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        }
    };
    let long = |bytes: [u8; 4]| {
        if is_little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        }
    };
    if short(header.array()?) != MAGIC {
        return None;
    }
    let start = usize::try_from(long(header.array()?)).ok()?;
    let mut directory = ByteReader(exif.get(start..)?);
    for _ in 0..short(directory.array()?) {
        let tag = short(directory.array()?);
        let kind = short(directory.array()?);
        let count = long(directory.array()?);
        let value = short(directory.array()?);
        directory.take(2)?;
        if tag == ORIENTATION {
            return (kind == SHORT && count == 1).then_some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_again() {
        for orientation in Orientation::ALL {
            let exif = orientation.exif().unwrap_or_default();
            assert_eq!(Orientation::of_exif(&exif), orientation);
            assert_eq!(Orientation::is_alone(&exif), !exif.is_empty());
        }
        assert_eq!(Orientation::RightTop.value(), 6);
    }

    #[test]
    fn a_damaged_directory_states_nothing() {
        let exif = Orientation::RightTop.exif().unwrap();
        for end in 0..20 {
            assert_eq!(Orientation::of_exif(&exif[..end]), Orientation::TopLeft);
        }
        let little = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x08\0\0\0";
        assert_eq!(Orientation::of_exif(little), Orientation::LeftBottom);
    }
}
