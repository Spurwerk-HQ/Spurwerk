// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Text inside XML.

use std::borrow::Cow;

/// `text` as character data or as the value of an attribute, with a space for each character that
/// XML 1.0 (§2.2) does not allow.
pub(crate) fn escaped(text: &str) -> String {
    let escape = |character| match character {
        '&' => Cow::Borrowed("&amp;"),
        '<' => Cow::Borrowed("&lt;"),
        '>' => Cow::Borrowed("&gt;"),
        '"' => Cow::Borrowed("&quot;"),
        '\u{fffe}' | '\u{ffff}' => Cow::Borrowed(" "),
        control if control.is_control() => Cow::Borrowed(" "),
        plain => Cow::Owned(plain.to_string()),
    };
    text.chars().map(escape).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_and_control_characters_do_no_harm() {
        assert_eq!(
            escaped("<a href=\"b\">&\u{1}ü"),
            "&lt;a href=&quot;b&quot;&gt;&amp; ü"
        );
    }
}
