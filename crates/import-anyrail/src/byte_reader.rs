// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the plain values of an archive one after the other. Numbers are little-endian.

use spwk_ports_interchange::api::ImportError;
use spwk_shared_kernel::api::windows_1252;

pub(crate) type Read<T> = Result<T, ImportError>;

/// How many bytes hold a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Word {
    Four,
    Eight,
}

impl Word {
    pub(crate) const fn bytes(self) -> usize {
        match self {
            Self::Four => 4,
            Self::Eight => 8,
        }
    }
}

/// The part of a file that is not read yet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ByteReader<'a> {
    rest: &'a [u8],
    word: Word,
}

impl<'a> ByteReader<'a> {
    pub(crate) const fn new(rest: &'a [u8], word: Word) -> Self {
        Self { rest, word }
    }

    pub(crate) const fn rest(&self) -> &'a [u8] {
        self.rest
    }

    pub(crate) const fn word(&self) -> Word {
        self.word
    }

    pub(crate) fn bytes(&mut self, count: usize) -> Read<&'a [u8]> {
        let split = self.rest.split_at_checked(count);
        let (bytes, rest) = split.ok_or(ImportError::Damaged)?;
        self.rest = rest;
        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> Read<[u8; N]> {
        let split = self.rest.split_first_chunk();
        let (bytes, rest) = split.ok_or(ImportError::Damaged)?;
        self.rest = rest;
        Ok(*bytes)
    }

    pub(crate) fn u8(&mut self) -> Read<u8> {
        self.array().map(u8::from_le_bytes)
    }

    pub(crate) fn i16(&mut self) -> Read<i16> {
        self.array().map(i16::from_le_bytes)
    }

    pub(crate) fn u32(&mut self) -> Read<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn i32(&mut self) -> Read<i32> {
        self.array().map(i32::from_le_bytes)
    }

    /// Reads a finite number.
    pub(crate) fn f64(&mut self) -> Read<f64> {
        let number = self.array().map(f64::from_le_bytes)?;
        number
            .is_finite()
            .then_some(number)
            .ok_or(ImportError::Damaged)
    }

    /// Reads how many things follow. Each of them takes a byte at least.
    pub(crate) fn count(&mut self) -> Read<usize> {
        let count = match self.word {
            Word::Four => self.u32()?.into(),
            Word::Eight => self.array().map(u64::from_le_bytes)?,
        };
        usize::try_from(count)
            .ok()
            .filter(|count| *count <= self.rest.len())
            .ok_or(ImportError::Damaged)
    }

    /// Reads a text of bytes, in UTF-8 or else in Windows-1252.
    pub(crate) fn text(&mut self) -> Read<String> {
        let count = self.count()?;
        let bytes = self.bytes(count)?;
        let text = str::from_utf8(bytes).map(str::to_owned);
        Ok(text.unwrap_or_else(|_other| windows_1252(bytes)))
    }

    /// Reads a text in UTF-16.
    pub(crate) fn wide_text(&mut self) -> Read<String> {
        const LETTER: usize = 2;
        let count = self.count()?.checked_mul(LETTER);
        let bytes = self.bytes(count.ok_or(ImportError::Damaged)?)?;
        let (letters, _) = bytes.as_chunks();
        let letters: Vec<_> = letters.iter().copied().map(u16::from_le_bytes).collect();
        Ok(String::from_utf16_lossy(&letters))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(bytes: &[u8]) -> ByteReader<'_> {
        ByteReader::new(bytes, Word::Four)
    }

    #[test]
    fn nothing_is_read_beyond_the_end() {
        let mut reader = reader(&[1, 2, 3]);
        assert_eq!(reader.i16(), Ok(0x0201));
        assert_eq!(reader.i16(), Err(ImportError::Damaged));
        assert_eq!(reader.u8(), Ok(3));
        assert_eq!(reader.rest(), b"");
        assert_eq!(reader.bytes(usize::MAX), Err(ImportError::Damaged));
    }

    #[test]
    fn a_number_is_finite() {
        assert_eq!(reader(&1.5_f64.to_le_bytes()).f64(), Ok(1.5));
        let endless = f64::INFINITY.to_le_bytes();
        assert_eq!(reader(&endless).f64(), Err(ImportError::Damaged));
    }

    #[test]
    fn a_count_never_exceeds_the_file() {
        assert_eq!(reader(&[1, 0, 0, 0, 9]).count(), Ok(1));
        assert_eq!(reader(&[2, 0, 0, 0, 9]).count(), Err(ImportError::Damaged));
        let mut wide = ByteReader::new(&[1, 0, 0, 0, 0, 0, 0, 0, 9], Word::Eight);
        assert_eq!(wide.count(), Ok(1));
        let mut huge = ByteReader::new(&[0xff; 9], Word::Eight);
        assert_eq!(huge.count(), Err(ImportError::Damaged));
    }

    #[test]
    fn a_text_is_read_in_each_of_its_encodings() {
        assert_eq!(reader(b"\x02\0\0\0\xc3\xa4").text().as_deref(), Ok("ä"));
        assert_eq!(reader(b"\x01\0\0\0\xe4").text().as_deref(), Ok("ä"));
        assert_eq!(reader(b"\x01\0\0\0\xe4\0").wide_text().as_deref(), Ok("ä"));
        let short = reader(b"\x02\0\0\0\xe4\0").wide_text();
        assert_eq!(short, Err(ImportError::Damaged));
    }
}
