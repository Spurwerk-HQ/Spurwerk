// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Text in the Windows code page 1252.

/// The characters of the bytes 0x80 to 0x9f; five of them have none and keep their control code.
const FROM_0X80: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

/// The text that `bytes` stand for, which every sequence of bytes does.
pub(crate) fn text(bytes: &[u8]) -> String {
    let letter = |byte: &u8| {
        let place = byte.checked_sub(0x80).map(usize::from);
        let special = place.and_then(|place| FROM_0X80.get(place));
        special.copied().unwrap_or(char::from(*byte))
    };
    bytes.iter().map(letter).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlauts_and_typographic_signs_are_read() {
        assert_eq!(text(b"Geb\xe4ude \x80 \x96 \x9f"), "Gebäude € – Ÿ");
    }
}
