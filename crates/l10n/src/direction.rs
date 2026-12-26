// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finding text that runs from right to left.

use std::ops::RangeInclusive;

/// The blocks of the scripts that run from right to left: the default values of `Bidi_Class` in
/// `DerivedBidiClass.txt` of Unicode 18.0.0.
const RIGHT_TO_LEFT: [RangeInclusive<char>; 5] = [
    '\u{590}'..='\u{8ff}',
    '\u{fb1d}'..='\u{fdff}',
    '\u{fe70}'..='\u{feff}',
    '\u{10800}'..='\u{10fff}',
    '\u{1e800}'..='\u{1efff}',
];

pub(crate) fn has_right_to_left(text: &str) -> bool {
    let runs_left = |c: char| RIGHT_TO_LEFT.iter().any(|block| block.contains(&c));
    !text.is_ascii() && text.chars().any(runs_left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_hebrew_and_arabic_only() {
        for text in ["a \u{5d0}", "\u{645}", "\u{fefb}", "\u{1e900}"] {
            assert!(has_right_to_left(text), "{text}");
        }
        for text in ["Gleis – Größe", "Путь", "線路", "\u{1f682}"] {
            assert!(!has_right_to_left(text), "{text}");
        }
    }
}
