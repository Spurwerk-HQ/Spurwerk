// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the fields of a file one after the other; `None` where the file ends within a field.

use spwk_shared_kernel::api::windows_1252;

/// In place of the length of a text: the length follows in two bytes.
const LONG_TEXT: u8 = 0xff;
/// Lengths from here on stand for texts of another kind.
const OTHER_TEXT: u16 = 0xfffe;

/// The part of a file that is not read yet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ByteReader<'a> {
    file: &'a [u8],
    place: usize,
}

impl<'a> ByteReader<'a> {
    pub(crate) const fn new(file: &'a [u8]) -> Self {
        Self { file, place: 0 }
    }

    /// How many bytes were read.
    pub(crate) const fn place(&self) -> usize {
        self.place
    }

    pub(crate) const fn is_at_end(&self) -> bool {
        self.place == self.file.len()
    }

    pub(crate) fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.place.checked_add(count)?;
        let bytes = self.file.get(self.place..end)?;
        self.place = end;
        Some(bytes)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.first_chunk().copied()
    }

    pub(crate) fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_le_bytes)
    }

    pub(crate) fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    pub(crate) fn i16(&mut self) -> Option<i16> {
        self.array().map(i16::from_le_bytes)
    }

    pub(crate) fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    /// Reads a finite number of four bytes.
    pub(crate) fn f32(&mut self) -> Option<f64> {
        let number = self.array().map(f32::from_le_bytes)?;
        number.is_finite().then_some(number.into())
    }

    /// Reads a text behind its length.
    pub(crate) fn text(&mut self) -> Option<String> {
        let length = match self.u8()? {
            LONG_TEXT => self.u16()?,
            short => short.into(),
        };
        if length >= OTHER_TEXT {
            return None;
        }
        self.bytes(length.into()).map(windows_1252)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_read_beyond_the_end() {
        let mut reader = ByteReader::new(&[1, 2, 3]);
        assert_eq!(reader.u16(), Some(0x0201));
        assert_eq!(reader.u16(), None);
        assert_eq!(reader.u8(), Some(3));
        assert!(reader.is_at_end());
        assert_eq!(reader.bytes(usize::MAX), None);
    }

    #[test]
    fn a_number_is_finite() {
        assert_eq!(ByteReader::new(&1.5_f32.to_le_bytes()).f32(), Some(1.5));
        assert_eq!(ByteReader::new(&f32::NAN.to_le_bytes()).f32(), None);
    }

    #[test]
    fn a_text_has_its_length_in_one_byte_or_in_two() {
        let long = [[LONG_TEXT, 44, 1].as_slice(), &[b'x'; 300]].concat();
        assert_eq!(ByteReader::new(&long).text(), Some("x".repeat(300)));
        assert_eq!(ByteReader::new(b"\x02ab").text().as_deref(), Some("ab"));
        assert_eq!(ByteReader::new(b"\x03ab").text(), None);
        assert_eq!(ByteReader::new(b"\xff\xfe\xff").text(), None);
    }
}
