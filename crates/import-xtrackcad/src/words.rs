// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The words, numbers and quoted texts of a line.

use std::borrow::Cow;

use spwk_shared_kernel::api::plain_text;

/// No number of a parameter file is larger, as no layout is.
const LARGEST: f64 = 1_000_000.0;

/// The rest of a line that is read from its beginning.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Words<'a>(&'a str);

impl<'a> Words<'a> {
    pub(crate) const fn new(line: &'a str) -> Self {
        Self(line)
    }

    /// Everything that is left.
    pub(crate) fn rest(&self) -> &'a str {
        self.0.trim()
    }

    /// The next word, which ends at white space.
    pub(crate) fn word(&mut self) -> Option<&'a str> {
        let line = self.0.trim_start();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        self.0 = rest;
        (!word.is_empty()).then_some(word)
    }

    /// The next character that is not white space.
    pub(crate) fn letter(&mut self) -> Option<char> {
        let mut letters = self.0.trim_start().chars();
        let letter = letters.next()?;
        self.0 = letters.as_str();
        Some(letter)
    }

    /// The next number. It ends where nothing more belongs to it, so `4'` is 4 and `3-2` are two
    /// numbers.
    pub(crate) fn number(&mut self) -> Option<f64> {
        let number: f64 = self.take(decimal_length)?.parse().ok()?;
        (number.abs() <= LARGEST).then_some(number)
    }

    /// The next width of a line in inches. A width without a decimal point counts pixels of the
    /// screen, so it stands for the usual line, as zero does.
    pub(crate) fn width(&mut self) -> Option<f64> {
        let mut ahead = *self;
        let has_point = ahead.word()?.contains('.');
        let width = self.number()?;
        Some(if has_point { width } else { width.min(0.0) })
    }

    /// Whether a digit comes next, without white space before it.
    pub(crate) fn is_at_digit(&self) -> bool {
        self.0.starts_with(|letter: char| letter.is_ascii_digit())
    }

    /// The beginning of the rest that has the length that `length` finds; `None` if it is empty.
    fn take(&mut self, length: impl Fn(&str) -> usize) -> Option<&'a str> {
        let line = self.0.trim_start();
        let (taken, rest) = line.split_at_checked(length(line))?;
        if taken.is_empty() {
            return None;
        }
        self.0 = rest;
        Some(taken)
    }

    /// The next `COUNT` words as numbers.
    pub(crate) fn numbers<const COUNT: usize>(&mut self) -> Option<[f64; COUNT]> {
        let mut numbers = [0.0; COUNT];
        for number in &mut numbers {
            *number = self.number()?;
        }
        Some(numbers)
    }

    /// The next number that counts or names something.
    pub(crate) fn index(&mut self) -> Option<u32> {
        self.take(digits)?.parse().ok()
    }

    /// The next sum of flags, of which only the oldest files write a negative one.
    pub(crate) fn flags(&mut self) -> Option<i64> {
        self.take(whole_length)?.parse().ok()
    }

    /// Whether a text in quotation marks comes next.
    pub(crate) fn is_at_text(&self) -> bool {
        self.0.trim_start().starts_with('"')
    }

    /// The next text in quotation marks of a layout, in which `\n`, `\t`, `\\` and `\"` stand for
    /// one character too, without characters that disguise it; `None` if it is not closed.
    pub(crate) fn escaped_text(&mut self) -> Option<String> {
        let mut content = String::new();
        let mut letters = self.0.trim_start().strip_prefix('"')?.chars();
        loop {
            match letters.next()? {
                '"' => {
                    let rest = letters.as_str();
                    let Some(rest) = rest.strip_prefix('"') else {
                        self.0 = rest;
                        return Some(plain_text(&content).into_owned());
                    };
                    content.push('"');
                    letters = rest.chars();
                }
                '\\' => match letters.next()? {
                    'n' => content.push('\n'),
                    't' => content.push('\t'),
                    escaped @ ('\\' | '"') => content.push(escaped),
                    other => content.extend(['\\', other]),
                },
                other => content.push(other),
            }
        }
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

/// How many digits `text` begins with.
fn digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// The length of the sign that `text` may begin with.
fn sign(text: &str) -> usize {
    usize::from(text.starts_with(['+', '-']))
}

/// The length of the whole number that `text` begins with.
fn whole_length(text: &str) -> usize {
    let sign = sign(text);
    match text.get(sign..).map(digits) {
        Some(digits) if digits > 0 => sign + digits,
        _ => 0,
    }
}

/// The length of the decimal number that `text` begins with.
fn decimal_length(text: &str) -> usize {
    let after = |place: usize| text.get(place..).unwrap_or_default();
    let sign = sign(text);
    let whole = digits(after(sign));
    let mut length = sign + whole;
    let mut fraction = 0;
    if after(length).starts_with('.') {
        fraction = digits(after(length + 1));
        length += 1 + fraction;
    }
    if whole + fraction == 0 {
        return 0;
    }
    if after(length).starts_with(['e', 'E']) {
        match whole_length(after(length + 1)) {
            0 => {}
            exponent => length += 1 + exponent,
        }
    }
    length
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_word_by_word() {
        let mut words = Words::new("  S 0\t1.5 -2 x");
        assert_eq!(words.letter(), Some('S'));
        assert_eq!(words.numbers(), Some([0.0, 1.5, -2.0]));
        assert_eq!(words.number(), None);
        assert_eq!(words.word(), Some("x"));
        assert_eq!(words.word(), None);
    }

    #[test]
    fn a_number_ends_where_nothing_more_belongs_to_it() {
        for (text, number, rest) in [
            ("3.5-2", Some(3.5), "-2"),
            ("0.97e", Some(0.97), "e"),
            ("1e-2x", Some(0.01), "x"),
            ("+.5", Some(0.5), ""),
            ("7. 1", Some(7.0), "1"),
            (".", None, "."),
            ("-x", None, "-x"),
        ] {
            let mut words = Words::new(text);
            assert_eq!(words.number(), number, "{text}");
            assert_eq!(words.rest(), rest, "{text}");
        }
        assert_eq!(Words::new("4`").index(), Some(4));
        assert_eq!(Words::new("-1").index(), None);
        assert_eq!(Words::new("-1").flags(), Some(-1));
        assert_eq!(Words::new("-").flags(), None);
    }

    #[test]
    fn a_width_without_a_point_is_the_usual_one() {
        for (text, width) in [("3", 0.0), ("3.0", 3.0), ("0", 0.0), ("-1", -1.0)] {
            assert_eq!(Words::new(text).width(), Some(width), "{text}");
        }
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

    #[test]
    fn a_text_of_a_layout_has_escapes() {
        for (line, text, rest) in [
            (r#" "a\nb\\c\d" 1"#, Some("a\nb\\c\\d"), Some("1")),
            (r#""9"" \"x\"" 2"#, Some("9\" \"x\""), Some("2")),
            (r#""open"#, None, Some("\"open")),
            ("word", None, Some("word")),
        ] {
            let mut words = Words::new(line);
            assert_eq!(words.is_at_text(), line != "word");
            assert_eq!(words.escaped_text().as_deref(), text, "{line}");
            assert_eq!(words.word(), rest, "{line}");
        }
    }
}
