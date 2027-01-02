// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text of a file whose encoding nobody tells.

use std::borrow::Cow;

use spwk_shared_kernel::api::windows_1252;

const UTF_8_MARK: &[u8] = &[0xef, 0xbb, 0xbf];
const UTF_16_LITTLE_ENDIAN_MARK: &[u8] = &[0xff, 0xfe];
const UTF_16_BIG_ENDIAN_MARK: &[u8] = &[0xfe, 0xff];

/// The text of `file`: UTF-16 with a byte order mark, UTF-8, or else Windows-1252. `None` if it is
/// no text.
pub(crate) fn text(file: &[u8]) -> Option<Cow<'_, str>> {
    let text = if let Some(units) = file.strip_prefix(UTF_16_LITTLE_ENDIAN_MARK) {
        utf_16(units, u16::from_le_bytes)?.into()
    } else if let Some(units) = file.strip_prefix(UTF_16_BIG_ENDIAN_MARK) {
        utf_16(units, u16::from_be_bytes)?.into()
    } else {
        let bytes = file.strip_prefix(UTF_8_MARK).unwrap_or(file);
        str::from_utf8(bytes).map_or_else(|_| windows_1252(bytes).into(), Cow::from)
    };
    (!text.contains('\0')).then_some(text)
}

fn utf_16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, rest) = bytes.as_chunks::<2>();
    let units: Vec<_> = pairs.iter().map(|pair| unit(*pair)).collect();
    rest.is_empty().then(|| String::from_utf16(&units).ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_encoding_is_recognised() {
        for file in [
            "Weiß €".as_bytes(),
            b"\xef\xbb\xbfWei\xc3\x9f \xe2\x82\xac",
            b"Wei\xdf \x80",
            b"\xff\xfeW\0e\0i\0\xdf\0 \0\xac\x20",
            b"\xfe\xff\0W\0e\0i\0\xdf\0 \x20\xac",
        ] {
            assert_eq!(text(file).as_deref(), Some("Weiß €"), "{file:?}");
        }
    }

    #[test]
    fn what_is_no_text_is_refused() {
        for file in [
            b"PK\x03\x04\0\0".as_slice(),
            b"\xff\xfeW",
            b"\xff\xfe\0\xd8",
        ] {
            assert_eq!(text(file), None, "{file:?}");
        }
    }
}
