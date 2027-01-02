// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values of attributes, with their references to characters replaced.

use std::borrow::Cow;

/// The longest reference between `&` and `;`.
const LONGEST: usize = 10;
/// The names that HTML gives to the characters from U+00A0 to U+00FF, in their order.
#[rustfmt::skip]
const LATIN: [&str; 96] = [
    "nbsp", "iexcl", "cent", "pound", "curren", "yen", "brvbar", "sect", "uml", "copy", "ordf",
    "laquo", "not", "shy", "reg", "macr", "deg", "plusmn", "sup2", "sup3", "acute", "micro", "para",
    "middot", "cedil", "sup1", "ordm", "raquo", "frac14", "frac12", "frac34", "iquest", "Agrave",
    "Aacute", "Acirc", "Atilde", "Auml", "Aring", "AElig", "Ccedil", "Egrave", "Eacute", "Ecirc",
    "Euml", "Igrave", "Iacute", "Icirc", "Iuml", "ETH", "Ntilde", "Ograve", "Oacute", "Ocirc",
    "Otilde", "Ouml", "times", "Oslash", "Ugrave", "Uacute", "Ucirc", "Uuml", "Yacute", "THORN",
    "szlig", "agrave", "aacute", "acirc", "atilde", "auml", "aring", "aelig", "ccedil", "egrave",
    "eacute", "ecirc", "euml", "igrave", "iacute", "icirc", "iuml", "eth", "ntilde", "ograve",
    "oacute", "ocirc", "otilde", "ouml", "divide", "oslash", "ugrave", "uacute", "ucirc", "uuml",
    "yacute", "thorn", "yuml",
];

/// `text` with its references replaced. An `&` that begins none stands for itself.
pub(crate) fn decoded(text: &str) -> Cow<'_, str> {
    let Some((before, mut rest)) = text.split_once('&') else {
        return Cow::Borrowed(text);
    };
    let mut result = String::with_capacity(text.len());
    result.push_str(before);
    loop {
        if let Some((character, after)) = reference(rest) {
            result.push(character);
            rest = after;
        } else {
            result.push('&');
        }
        let Some((before, after)) = rest.split_once('&') else {
            result.push_str(rest);
            return Cow::Owned(result);
        };
        result.push_str(before);
        rest = after;
    }
}

/// The character that the reference at the beginning of `text` stands for, and what follows it.
fn reference(text: &str) -> Option<(char, &str)> {
    let mut near = text.bytes().take(LONGEST + 1);
    let (name, after) = text.split_at_checked(near.position(|letter| letter == b';')?)?;
    Some((character(name)?, after.strip_prefix(';')?))
}

/// The character with this name or number.
fn character(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let hexadecimal = number.strip_prefix(['x', 'X']);
        let code = match hexadecimal {
            Some(digits) => u32::from_str_radix(digits, 16),
            None => number.parse(),
        };
        return code.ok().and_then(char::from_u32);
    }
    match name {
        "lt" => Some('<'),
        "gt" => Some('>'),
        "amp" => Some('&'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "euro" => Some('€'),
        "nbsp" => Some(' '),
        _ => {
            let place = LATIN.iter().position(|latin| *latin == name)?;
            u8::try_from(0xA0 + place).ok().map(char::from)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_become_characters() {
        assert_eq!(decoded("&lt;&gt;&amp;&quot;&apos;"), "<>&\"'");
        assert_eq!(decoded("M&uuml;ller &szlig; &euro; &yuml;"), "Müller ß € ÿ");
        assert_eq!(decoded("&#228;&#xE4;&#10;a&nbsp;b"), "ää\na b");
    }

    #[test]
    fn what_is_no_reference_stays() {
        assert_eq!(
            decoded("Krauss & Co; &; &unknown; &"),
            "Krauss & Co; &; &unknown; &"
        );
        assert_eq!(decoded("&#xD800; &#99999999;"), "&#xD800; &#99999999;");
        assert!(matches!(decoded("plain"), Cow::Borrowed("plain")));
    }

    #[test]
    fn a_reference_has_a_limit_of_characters() {
        assert_eq!(decoded("&#000000228;"), "ä");
        assert_eq!(decoded("&#0000000228;"), "&#0000000228;");
        // The end is only looked for within that limit, however many there are.
        let many = "&".repeat(1_000_000);
        assert_eq!(decoded(&many), many);
    }

    #[test]
    fn a_replaced_character_begins_no_other_reference() {
        assert_eq!(decoded("&amp;lt;"), "&lt;");
    }
}
