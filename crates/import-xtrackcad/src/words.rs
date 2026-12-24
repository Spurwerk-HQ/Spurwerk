// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The words, numbers and quoted texts of a line.

use std::borrow::Cow;

/// No number of a parameter file is larger, as no layout is.
const LARGEST: f64 = 1_000_000.0;

/// The rest of a line that is read from its beginning.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Words<'a>(&'a str);

impl<'a> Words<'a> {
    pub(crate) const fn new(line: &'a str) -> Self {
        Self(line)
    }

    /// The next word, which ends at white space.
    pub(crate) fn word(&mut self) -> Option<&'a str> {
        let line = self.0.trim_start();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        self.0 = rest;
        (!word.is_empty()).then_some(word)
    }

    /// The next word as a number.
    pub(crate) fn number(&mut self) -> Option<f64> {
        let number: f64 = self.word()?.parse().ok()?;
        (number.abs() <= LARGEST).then_some(number)
    }

    /// The next `COUNT` words as numbers.
    pub(crate) fn numbers<const COUNT: usize>(&mut self) -> Option<[f64; COUNT]> {
        let mut numbers = [0.0; COUNT];
        for number in &mut numbers {
            *number = self.number()?;
        }
        Some(numbers)
    }

    /// The next text in quotation marks. A doubled mark stands for one, and a text without its
    /// closing mark ends with the line.
    pub(crate) fn quoted(&mut self) -> Option<Cow<'a, str>> {
        let (_, text) = self.0.split_once('"')?;
        let mut end = text.len();
        let mut marks = text.match_indices('"').peekable();
        while let Some((place, _)) = marks.next() {
            if marks.next_if(|(next, _)| *next == place + 1).is_none() {
                end = place;
                break;
            }
        }
        let (text, rest) = text.split_at(end);
        self.0 = rest.strip_prefix('"').unwrap_or(rest);
        Some(if text.contains('"') {
            text.replace("\"\"", "\"").into()
        } else {
            text.into()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_word_by_word() {
        let mut words = Words::new("  S 0\t1.5 -2 x");
        assert_eq!(words.word(), Some("S"));
        assert_eq!(words.numbers(), Some([0.0, 1.5, -2.0]));
        assert_eq!(words.number(), None);
        assert_eq!(words.word(), None);
    }

    #[test]
    fn numbers_without_a_place_on_a_layout_are_refused() {
        for text in ["inf", "NaN", "1e30", "-1000001"] {
            assert_eq!(Words::new(text).number(), None, "{text}");
        }
    }

    #[test]
    fn a_doubled_mark_stands_for_one() {
        for (line, text, rest) in [
            (r#""a b" 512"#, "a b", Some("512")),
            (r#""9"" straight" 0"#, "9\" straight", Some("0")),
            (r#""ends in """ 1"#, "ends in \"", Some("1")),
            (r#""open"#, "open", None),
            (r#""""#, "", None),
        ] {
            let mut words = Words::new(line);
            assert_eq!(words.quoted().as_deref(), Some(text), "{line}");
            assert_eq!(words.word(), rest, "{line}");
        }
        assert_eq!(Words::new("no marks").quoted(), None);
    }
}
