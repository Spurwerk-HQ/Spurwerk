// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::cp1252;
use crate::error::ParseError;

/// Length byte that announces a 16-bit text length.
const LONG_TEXT: u8 = 0xff;
/// 16-bit text lengths from here on announce wide characters or a 32-bit length.
const FIRST_EXTENDED_LENGTH: u16 = 0xfffe;

/// A bounds-checked cursor over little-endian binary data.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reader<'data> {
    bytes: &'data [u8],
    offset: usize,
}

impl<'data> Reader<'data> {
    pub(crate) fn new(bytes: &'data [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn is_at_end(&self) -> bool {
        self.offset == self.bytes.len()
    }

    pub(crate) fn take(&mut self, length: usize) -> Result<&'data [u8], ParseError> {
        let end = self.offset.checked_add(length);
        let field = end.and_then(|end| self.bytes.get(self.offset..end));
        let field = field.ok_or(ParseError::UnexpectedEnd {
            offset: self.offset,
        })?;
        self.offset += length;
        Ok(field)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let offset = self.offset;
        let field = self.take(N)?;
        field
            .first_chunk()
            .copied()
            .ok_or(ParseError::UnexpectedEnd { offset })
    }

    pub(crate) fn u8(&mut self) -> Result<u8, ParseError> {
        self.array().map(u8::from_le_bytes)
    }

    pub(crate) fn u16(&mut self) -> Result<u16, ParseError> {
        self.array().map(u16::from_le_bytes)
    }

    pub(crate) fn i16(&mut self) -> Result<i16, ParseError> {
        self.array().map(i16::from_le_bytes)
    }

    pub(crate) fn u32(&mut self) -> Result<u32, ParseError> {
        self.array().map(u32::from_le_bytes)
    }

    /// Reads a finite 32-bit floating-point number.
    pub(crate) fn f32(&mut self) -> Result<f32, ParseError> {
        let offset = self.offset;
        let number = self.array().map(f32::from_le_bytes)?;
        if number.is_finite() {
            Ok(number)
        } else {
            Err(ParseError::NonFiniteNumber { offset })
        }
    }

    /// Reads a Windows-1252 text that follows its length.
    pub(crate) fn text(&mut self) -> Result<String, ParseError> {
        let offset = self.offset;
        let length = match self.u8()? {
            LONG_TEXT => self.u16()?,
            short => u16::from(short),
        };
        if length >= FIRST_EXTENDED_LENGTH {
            return Err(ParseError::UnsupportedText { offset });
        }
        self.take(usize::from(length)).map(cp1252::decode)
    }
}
