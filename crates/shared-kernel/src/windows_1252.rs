// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Text in the Windows code page 1252.

/// The first byte whose character differs between Windows-1252 and Unicode.
const FIRST: u8 = 0x80;
/// The characters of the bytes from [`FIRST`]; the five bytes without one stand for themselves.
const SPECIAL: [char; 32] = [
    '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}', '\u{178}',
];

/// The text that `bytes` stand for in Windows-1252, which every sequence of bytes does.
#[must_use]
pub fn windows_1252(bytes: &[u8]) -> String {
    let character = |byte: &u8| {
        let place = byte.checked_sub(FIRST).map(usize::from);
        let special = place.and_then(|place| SPECIAL.get(place));
        special.copied().unwrap_or_else(|| char::from(*byte))
    };
    bytes.iter().map(character).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlauts_and_typographic_signs_are_read() {
        assert_eq!(windows_1252(b"\xe4 \x80 \x96 \x81"), "ä € – \u{81}");
    }
}
