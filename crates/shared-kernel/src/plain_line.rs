// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts from files of others and from the clipboard that show everything they hold.

use std::borrow::Cow;

/// The breaks of lines and tabs that a text of several lines may hold.
const BREAKS: [char; 3] = ['\n', '\r', '\t'];

/// Whether `text` has at most `longest` characters and is shown as it is written: without control
/// characters, breaks of lines and marks that change the direction of the text around them.
#[must_use]
pub fn is_plain_line(text: &str, longest: usize) -> bool {
    text.chars().nth(longest).is_none() && !text.contains(is_disguising)
}

/// Whether `text` has at most `longest` characters and is shown as it is written, as
/// [`is_plain_line`] says, except that it may have several lines and tabs.
#[must_use]
pub fn is_plain_text(text: &str, longest: usize) -> bool {
    text.chars().nth(longest).is_none() && !text.contains(is_disguising_in_text)
}

/// `text` as one line that is shown as it is written, with a blank for each break of lines and tab.
#[must_use]
pub fn plain_line(text: &str) -> Cow<'_, str> {
    if !text.contains(is_disguising) {
        return Cow::Borrowed(text);
    }
    let letters = text.chars().filter_map(|letter| {
        let is_break = BREAKS.contains(&letter);
        (is_break || !is_disguising(letter)).then_some(if is_break { ' ' } else { letter })
    });
    Cow::Owned(letters.collect())
}

/// `text` without the characters that [`is_plain_text`] refuses.
#[must_use]
pub fn plain_text(text: &str) -> Cow<'_, str> {
    if text.contains(is_disguising_in_text) {
        Cow::Owned(text.replace(is_disguising_in_text, ""))
    } else {
        Cow::Borrowed(text)
    }
}

/// Whether `text` shows nothing: it is empty or holds only blanks, control characters and characters
/// that no font draws.
#[must_use]
pub fn is_blank(text: &str) -> bool {
    text.chars().all(is_invisible)
}

/// `text` for a message: cut to `longest` characters and [`escaped`].
#[must_use]
pub fn quoted(text: &str, longest: usize) -> String {
    let cut = text.char_indices().nth(longest).map(|(place, _)| place);
    let Some((start, _)) = cut.and_then(|place| text.split_at_checked(place)) else {
        return escaped(text);
    };
    let mut quoted = escaped(start);
    quoted.push('…');
    quoted
}

/// `text` in one line, with an escape for every character that [`is_plain_line`] refuses.
#[must_use]
pub fn escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for letter in text.chars() {
        if is_disguising(letter) {
            escaped.extend(letter.escape_unicode());
        } else {
            escaped.push(letter);
        }
    }
    escaped
}

fn is_disguising_in_text(letter: char) -> bool {
    is_disguising(letter) && !BREAKS.contains(&letter)
}

/// Whether `letter` changes how the text around it is shown instead of being shown itself: a control
/// character, a break of lines or a mark for the direction of the text.
#[must_use]
pub fn is_disguising(letter: char) -> bool {
    let is_line_break = matches!(letter, '\u{2028}' | '\u{2029}');
    // The characters of Unicode with the property Bidi_Control.
    let is_direction = matches!(
        letter,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    );
    letter.is_control() || is_line_break || is_direction
}

fn is_invisible(letter: char) -> bool {
    const BRAILLE_BLANK: char = '\u{2800}';
    letter.is_whitespace()
        || letter.is_control()
        || letter == BRAILLE_BLANK
        || is_default_ignorable(letter)
}

/// Whether `letter` has the property `Default_Ignorable_Code_Point` of Unicode 18.0.0 (UAX #44,
/// table 9).
const fn is_default_ignorable(letter: char) -> bool {
    matches!(
        letter,
        '\u{AD}'
            | '\u{34F}'
            | '\u{61C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFF8}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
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
    fn a_plain_text_may_have_several_lines() {
        assert!(is_plain_text("a\r\n\tb", 5));
        assert!(!is_plain_text("a\r\n\tb", 4));
        for hidden in ['\0', '\u{1b}', '\u{85}', '\u{2028}', '\u{202e}'] {
            let text = format!("a{hidden}b");
            assert!(!is_plain_text(&text, 5), "{}", text.escape_unicode());
        }
    }

    #[test]
    fn a_text_loses_only_what_disguises_it() {
        let text = "a\u{202e}b\u{7}\n\tc\u{2029}d";
        assert_eq!(plain_line(text), "ab  cd");
        assert_eq!(plain_text(text), "ab\n\tcd");
        assert!(matches!(plain_line("Größe 1"), Cow::Borrowed("Größe 1")));
        assert!(matches!(plain_text("a\nb"), Cow::Borrowed("a\nb")));
    }

    #[test]
    fn a_blank_text_shows_nothing() {
        for text in [
            "",
            " \t",
            "\u{200b}\u{2060}",
            "\u{2800}",
            "\u{3164}",
            "\u{a0}\u{feff}",
        ] {
            assert!(is_blank(text), "{}", text.escape_unicode());
        }
        for text in ["a", " . ", "\u{200b}…", "🚒", "ה"] {
            assert!(!is_blank(text), "{text}");
        }
    }

    #[test]
    fn a_quoted_text_hides_nothing_and_stays_short() {
        assert_eq!(quoted("Größe", 5), "Größe");
        assert_eq!(quoted("Größen", 5), "Größe…");
        assert_eq!(quoted("a\n\u{202e}b", 5), "a\\u{a}\\u{202e}b");
        assert_eq!(quoted("a\nb", 2), "a\\u{a}…");
        assert_eq!(escaped("Größe\u{1b}"), "Größe\\u{1b}");
    }
}
