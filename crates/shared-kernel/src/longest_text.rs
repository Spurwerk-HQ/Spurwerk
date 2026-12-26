// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How long the texts of a Project and of a data set of articles may be.

/// The most characters of a text that a Project or a data set of articles stores.
pub const LONGEST_TEXT: usize = 10_000;

/// Whether `text` has at most [`LONGEST_TEXT`] characters.
#[must_use]
pub fn is_storable_text(text: &str) -> bool {
    shortened(text, LONGEST_TEXT).len() == text.len()
}

/// The first `longest` characters of `text`, or all of a shorter one.
#[must_use]
pub fn shortened(text: &str, longest: usize) -> &str {
    let end = text.char_indices().nth(longest);
    let kept = end.and_then(|(end, _)| text.get(..end));
    kept.unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_measured_in_characters() {
        assert!(is_storable_text(&"ä".repeat(LONGEST_TEXT)));
        assert!(!is_storable_text(&"ä".repeat(LONGEST_TEXT + 1)));
    }

    #[test]
    fn a_long_text_ends_after_a_whole_character() {
        assert_eq!(shortened("Größe", 3), "Grö");
        assert_eq!(shortened("Größe", 5), "Größe");
        assert_eq!(shortened("", 0), "");
    }
}
