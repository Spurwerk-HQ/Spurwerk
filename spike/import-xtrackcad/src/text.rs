// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::borrow::Cow;

use crate::error::{RecordError, RecordProblem};

/// The characters of Windows-1252 for the bytes 0x80 to 0x9F; undefined bytes are U+FFFD.
const WINDOWS_1252_HIGH: [char; 32] = [
    '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}', 'Ž',
    '\u{fffd}', '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{fffd}',
    'ž', 'Ÿ',
];
/// The largest magnitude accepted for a number: far beyond any layout, and safe to compute with.
const LARGEST_NUMBER: f64 = 1e9;

/// Decodes one line as UTF-8 or, where it is none, as Windows-1252.
pub(crate) fn decode_line(bytes: &[u8]) -> Cow<'_, str> {
    match str::from_utf8(bytes) {
        Ok(line) => Cow::Borrowed(line),
        Err(_) => Cow::Owned(bytes.iter().map(|&byte| windows_1252(byte)).collect()),
    }
}

fn windows_1252(byte: u8) -> char {
    byte.checked_sub(0x80)
        .and_then(|offset| WINDOWS_1252_HIGH.get(usize::from(offset)))
        .copied()
        .unwrap_or(char::from(byte))
}

/// The fields of one record, read from left to right.
#[derive(Clone, Debug)]
pub(crate) struct Fields {
    line: usize,
    fields: std::vec::IntoIter<String>,
}

impl Fields {
    /// Splits a line at white space, keeping quoted texts whole.
    pub(crate) fn split(text: &str, line: usize) -> Result<Self, RecordError> {
        let mut fields = Vec::new();
        let mut rest = text.trim_start();
        while let Some(first) = rest.chars().next() {
            let (field, tail) = if first == '"' {
                let (field, tail) =
                    quoted(rest).ok_or(RecordError { line, problem: RecordProblem::Quote })?;
                (field, tail)
            } else {
                let (field, tail) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                (field.to_owned(), tail)
            };
            fields.push(field);
            rest = tail.trim_start();
        }
        Ok(Self { line, fields: fields.into_iter() })
    }

    /// The line these fields come from, counted from 1.
    pub(crate) fn line(&self) -> usize {
        self.line
    }

    /// How many fields are left.
    pub(crate) fn remaining(&self) -> usize {
        self.fields.len()
    }

    pub(crate) fn skip(&mut self, count: usize) {
        self.fields.by_ref().take(count).for_each(drop);
    }

    pub(crate) fn text(&mut self, name: &'static str) -> Result<String, RecordError> {
        self.fields.next().ok_or(self.error(RecordProblem::Missing(name)))
    }

    pub(crate) fn number(&mut self, name: &'static str) -> Result<f64, RecordError> {
        self.text(name)?
            .parse()
            .ok()
            .filter(|number: &f64| number.abs() <= LARGEST_NUMBER)
            .ok_or(self.error(RecordProblem::Number(name)))
    }

    pub(crate) fn whole(&mut self, name: &'static str) -> Result<i64, RecordError> {
        let text = self.text(name)?;
        text.parse().ok().ok_or(self.error(RecordProblem::Number(name)))
    }

    /// Reads a whole number that names or counts something.
    pub(crate) fn index(&mut self, name: &'static str) -> Result<u32, RecordError> {
        let number = self.whole(name)?;
        u32::try_from(number).ok().ok_or(self.error(RecordProblem::Number(name)))
    }

    pub(crate) fn error(&self, problem: RecordProblem) -> RecordError {
        RecordError { line: self.line, problem }
    }
}

/// Reads a quoted text at the start of `text`.
///
/// A doubled quote stands for one quote, and `\n`, `\t`, `\\` and `\"` for one character. A
/// backslash before any other character stands for itself. Returns `None` where the text is not
/// closed or other text follows its closing quote directly.
fn quoted(text: &str) -> Option<(String, &str)> {
    let mut content = String::new();
    let mut chars = text.strip_prefix('"')?.chars();
    while let Some(character) = chars.next() {
        match character {
            '"' => {
                let rest = chars.as_str();
                let Some(rest) = rest.strip_prefix('"') else {
                    let is_closed = rest.is_empty() || rest.starts_with(char::is_whitespace);
                    return is_closed.then_some((content, rest));
                };
                content.push('"');
                chars = rest.chars();
            }
            '\\' => match chars.next()? {
                'n' => content.push('\n'),
                't' => content.push('\t'),
                escaped @ ('\\' | '"') => content.push(escaped),
                other => content.extend(['\\', other]),
            },
            other => content.push(other),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(line: &str) -> Vec<String> {
        Fields::split(line, 1).unwrap().fields.collect()
    }

    #[test]
    fn splits_words_and_quoted_texts() {
        assert_eq!(
            texts("\tTURNOUT  7 \"Maker\tLeft 9\"\"\t12\" 0"),
            ["TURNOUT", "7", "Maker\tLeft 9\"\t12", "0"]
        );
    }

    #[test]
    fn reads_escapes_and_keeps_other_backslashes() {
        assert_eq!(texts(r#""a\nb\\c\d""#), ["a\nb\\c\\d"]);
    }

    #[test]
    fn refuses_an_open_quote_and_numbers_out_of_range() {
        assert_eq!(
            Fields::split("\"abc", 4).unwrap_err(),
            RecordError { line: 4, problem: RecordProblem::Quote }
        );
        for text in ["NaN", "inf", "1e300", "x"] {
            let mut fields = Fields::split(text, 1).unwrap();
            assert_eq!(fields.number("x").unwrap_err().problem, RecordProblem::Number("x"));
        }
    }

    #[test]
    fn decodes_windows_1252_where_a_line_is_not_utf_8() {
        assert_eq!(decode_line("30°".as_bytes()), "30°");
        assert_eq!(decode_line(b"30\xb0 \x80"), "30° €");
    }
}
