// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text of a file whose lines come from different times.

use std::borrow::Cow;

/// The first byte whose character differs between Windows-1252 and Unicode.
const FIRST: u8 = 0x80;
/// The characters of the bytes from [`FIRST`] in Windows-1252; the five bytes without one stand for
/// themselves.
const SPECIAL: [char; 32] = [
    '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}', '\u{178}',
];

/// The text of `file`, whose lines are UTF-8 or, where they are not, Windows-1252.
pub(crate) fn text(file: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = std::str::from_utf8(file) {
        return text.into();
    }
    let lines = file.split_inclusive(|byte| *byte == b'\n');
    let lines = lines.map(|line| {
        std::str::from_utf8(line).map_or_else(
            |_| line.iter().map(|byte| character(*byte)).collect(),
            Cow::from,
        )
    });
    lines.collect::<String>().into()
}

fn character(byte: u8) -> char {
    let place = byte.checked_sub(FIRST).map(usize::from);
    let special = place.and_then(|place| SPECIAL.get(place));
    special.copied().unwrap_or_else(|| char::from(byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_read_in_its_own_encoding() {
        let file = b"A \xe4 \x96 \x81\r\nB \xc3\xa4\nC \x80";
        let expected = "A \u{e4} \u{2013} \u{81}\r\nB \u{e4}\nC \u{20ac}";
        assert_eq!(text(file), expected);
        assert_eq!(text("ä\n€".as_bytes()), "ä\n€");
    }
}
