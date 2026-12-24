// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoding of Windows-1252 text.

/// Characters of the bytes 0x80 to 0x9f; the five unassigned bytes map to their control characters.
const HIGH_CONTROLS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

/// Decodes Windows-1252 bytes; every byte sequence is valid and stays distinguishable.
pub(crate) fn decode(bytes: &[u8]) -> String {
    bytes.iter().copied().map(decode_byte).collect()
}

fn decode_byte(byte: u8) -> char {
    byte.checked_sub(0x80)
        .and_then(|index| HIGH_CONTROLS.get(usize::from(index)).copied())
        .unwrap_or(char::from(byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_umlauts_and_typographic_characters() {
        assert_eq!(decode(b"Geb\xe4ude \x80 \x96 \x9f"), "Gebäude € – Ÿ");
    }
}
