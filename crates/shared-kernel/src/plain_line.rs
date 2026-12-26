// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Short texts from files of others, which the program shows in one line.

/// The longest foreign text that a message quotes, in characters.
const MAX_QUOTED_CHARS: usize = 64;

/// Whether `text` has at most `longest` characters and is shown as it is written: without control
/// characters, breaks of lines and marks that change the direction of the text around them.
#[must_use]
pub fn is_plain_line(text: &str, longest: usize) -> bool {
    text.chars().nth(longest).is_none() && !text.contains(is_disguising)
}

/// `text` for a message: cut to a length that fits and with an escape for every character that
/// [`is_plain_line`] refuses.
#[must_use]
pub fn quoted(text: &str) -> String {
    let mut quoted = String::new();
    let mut letters = text.chars();
    for letter in letters.by_ref().take(MAX_QUOTED_CHARS) {
        if is_disguising(letter) {
            quoted.extend(letter.escape_unicode());
        } else {
            quoted.push(letter);
        }
    }
    if letters.next().is_some() {
        quoted.push('…');
    }
    quoted
}

/// Whether `letter` changes how the text around it is shown instead of being shown itself.
fn is_disguising(letter: char) -> bool {
    let is_line_break = matches!(letter, '\u{2028}' | '\u{2029}');
    // The characters of Unicode with the property Bidi_Control.
    let is_direction = matches!(
        letter,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    );
    letter.is_control() || is_line_break || is_direction
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_line_shows_what_it_holds() {
        for text in ["", "Größe", "日本語", "עברית", "👩\u{200d}🚒"] {
            assert!(is_plain_line(text, 5), "{text}");
        }
        assert!(!is_plain_line("Größen", 5));
        for hidden in [
            '\0', '\n', '\t', '\u{7f}', '\u{85}', '\u{61c}', '\u{200e}', '\u{200f}', '\u{2028}',
            '\u{2029}', '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}',
        ] {
            let text = format!("a{hidden}b");
            assert!(!is_plain_line(&text, 5), "{}", text.escape_unicode());
        }
    }

    #[test]
    fn a_quoted_text_hides_nothing_and_stays_short() {
        assert_eq!(quoted("surface.windöw"), "surface.windöw");
        assert_eq!(quoted("a\n\u{202e}b"), "a\\u{a}\\u{202e}b");
        let longest = "ä".repeat(MAX_QUOTED_CHARS);
        assert_eq!(quoted(&longest), longest);
        assert_eq!(quoted(&format!("{longest}b")), format!("{longest}…"));
    }
}
