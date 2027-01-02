// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The records of a file (RFC 4180 §2).

use spwk_ports_interchange::api::ImportedRecord;
use spwk_shared_kernel::api::plain_line;

const QUOTE: char = '"';
/// The most fields of a record.
const MOST_FIELDS: usize = 200;
/// The most bytes of a record; an open quotation mark reaches no further.
const MOST_BYTES: usize = 64 * 1024;

/// The record that begins on this line cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unreadable(pub(crate) usize);

/// Goes through the records that hold something. After one that cannot be read, it goes on with the
/// next line.
#[derive(Clone, Debug)]
pub(crate) struct Records<'a> {
    rest: &'a str,
    separator: char,
    line: usize,
}

/// A record and what follows it.
struct Taken<'a> {
    fields: Vec<String>,
    rest: &'a str,
}

/// What ends a field.
enum End {
    Field,
    Record,
}

impl<'a> Records<'a> {
    /// The records of `text`, which begins on `line`.
    pub(crate) const fn new(text: &'a str, separator: char, line: usize) -> Self {
        Self {
            rest: text,
            separator,
            line,
        }
    }

    fn first(&self) -> Option<Taken<'a>> {
        let mut rest = self.rest;
        let mut fields = Vec::new();
        loop {
            let (field, after) = self.field(rest)?;
            fields.push(field);
            let is_too_long = self.rest.len() - after.len() > MOST_BYTES;
            if fields.len() > MOST_FIELDS || is_too_long {
                return None;
            }
            let (end, after) = self.end(after)?;
            rest = after;
            match end {
                End::Field => {}
                End::Record => return Some(Taken { fields, rest }),
            }
        }
    }

    /// The first field of `text` and what follows it.
    fn field<'b>(&self, text: &'b str) -> Option<(String, &'b str)> {
        let inner = text.trim_start_matches(|sign| sign == ' ' && sign != self.separator);
        if let Some(mut inner) = inner.strip_prefix(QUOTE) {
            let mut field = String::new();
            loop {
                let (part, after) = inner.split_once(QUOTE)?;
                field.push_str(part);
                if field.len() > MOST_BYTES {
                    return None;
                }
                let Some(next) = after.strip_prefix(QUOTE) else {
                    let after = after.trim_start_matches(' ');
                    return Some((plain(&field), after));
                };
                field.push(QUOTE);
                inner = next;
            }
        }
        let is_end = |sign: char| sign == self.separator || matches!(sign, '\r' | '\n');
        let end = text.find(is_end).unwrap_or(text.len());
        let (field, after) = text.split_at_checked(end)?;
        Some((plain(field), after))
    }

    /// What ends the field in front of `text`, and what follows that.
    fn end<'b>(&self, text: &'b str) -> Option<(End, &'b str)> {
        if let Some(rest) = text.strip_prefix(self.separator) {
            return Some((End::Field, rest));
        }
        if text.is_empty() {
            return Some((End::Record, text));
        }
        after_line_end(text).map(|rest| (End::Record, rest))
    }

    /// Goes on at `rest`, which the present rest ends with.
    fn go_on(&mut self, rest: &'a str) {
        let taken = self.rest.len().saturating_sub(rest.len());
        let taken = self.rest.get(..taken).unwrap_or(self.rest);
        self.line += line_ends(taken);
        self.rest = rest;
    }
}

/// The text of a field as one line that is shown as it is written.
fn plain(field: &str) -> String {
    plain_line(field).trim().to_owned()
}

fn after_line_end(text: &str) -> Option<&str> {
    let ends = ["\r\n", "\n", "\r"];
    ends.into_iter().find_map(|end| text.strip_prefix(end))
}

fn line_ends(text: &str) -> usize {
    let single = text.matches(['\r', '\n']).count();
    single - text.matches("\r\n").count()
}

impl Iterator for Records<'_> {
    type Item = Result<ImportedRecord, Unreadable>;

    fn next(&mut self) -> Option<Self::Item> {
        while !self.rest.is_empty() {
            if let Some(rest) = after_line_end(self.rest) {
                self.go_on(rest);
                continue;
            }
            let line = self.line;
            let Some(Taken { fields, rest }) = self.first() else {
                let end = self.rest.find(['\r', '\n']);
                let next = end.and_then(|end| after_line_end(self.rest.get(end..)?));
                self.go_on(next.unwrap_or_default());
                return Some(Err(Unreadable(line)));
            };
            self.go_on(rest);
            if fields.iter().any(|field| !field.is_empty()) {
                return Some(Ok(ImportedRecord { line, fields }));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn read(text: &str) -> Vec<Result<ImportedRecord, Unreadable>> {
        Records::new(text, ';', 1).collect()
    }

    fn record(line: usize, fields: &[&str]) -> ImportedRecord {
        let fields = fields.iter().map(|field| (*field).to_owned()).collect();
        ImportedRecord { line, fields }
    }

    #[test]
    fn quoted_fields_hold_every_sign_that_is_shown() {
        let text = "a; \"b;\"\"c\"\"\nd\" ;\u{202e}e\u{7}\r\n\r\n;;\r\n1/2\";f";
        let expected = [
            Ok(record(1, &["a", "b;\"c\" d", "e"])),
            Ok(record(5, &["1/2\"", "f"])),
        ];
        assert_eq!(read(text), expected);
    }

    #[test]
    fn a_broken_record_costs_only_its_own_line() {
        let text = "a;\"b\"x;c\rd;e\n\"open;f\ng;h";
        let expected = [
            Err(Unreadable(1)),
            Ok(record(2, &["d", "e"])),
            Err(Unreadable(3)),
            Ok(record(4, &["g", "h"])),
        ];
        assert_eq!(read(text), expected);
    }

    #[test]
    fn many_records_and_blank_lines_are_passed_in_one_go() {
        let text = format!("a{}b{}", "\n".repeat(1_000_000), "\n;".repeat(100_000));
        assert_eq!(
            read(&text),
            [Ok(record(1, &["a"])), Ok(record(1_000_001, &["b"]))]
        );
    }

    #[test]
    fn a_record_has_limits() {
        let fields = |count: usize| read(&vec!["a"; count].join(";"));
        assert_eq!(fields(MOST_FIELDS), [Ok(record(1, &["a"; MOST_FIELDS]))]);
        assert_eq!(fields(MOST_FIELDS + 1), [Err(Unreadable(1))]);

        let bare = |bytes: usize| "x".repeat(bytes);
        let quoted = |bytes: usize| format!("\"{}\"", bare(bytes - 2));
        for text in [bare(MOST_BYTES), quoted(MOST_BYTES)] {
            assert!(matches!(read(&text)[..], [Ok(_)]));
        }
        for text in [bare(MOST_BYTES + 1), quoted(MOST_BYTES + 1)] {
            assert_eq!(read(&text), [Err(Unreadable(1))]);
        }
    }

    proptest! {
        #[test]
        fn what_is_written_by_the_rules_is_read_again(
            records in prop::collection::vec(prop::collection::vec("[a-c\";,\r\n]{0,5}x", 1..5), 0..8),
        ) {
            let line = |fields: &Vec<String>| {
                let fields = fields.iter();
                let fields: Vec<_> = fields
                    .map(|field| format!("\"{}\"", field.replace('"', "\"\"")))
                    .collect();
                fields.join(";") + "\r\n"
            };
            let text: String = records.iter().map(line).collect();
            let found: Vec<_> = read(&text).into_iter().map(|one| one.unwrap().fields).collect();
            let trimmed = |field: &String| field.replace(['\r', '\n'], " ").trim().to_owned();
            let expected: Vec<Vec<_>> = records
                .iter()
                .map(|fields| fields.iter().map(trimmed).collect())
                .collect();
            prop_assert_eq!(found, expected);
        }

        #[test]
        fn every_text_comes_to_an_end(text in "[a\";\r\n ]{0,40}") {
            let lines: Vec<_> = read(&text)
                .into_iter()
                .map(|one| one.map_or_else(|Unreadable(line)| line, |record| record.line))
                .collect();
            prop_assert!(lines.is_sorted_by(|one, other| one < other));
            prop_assert!(lines.last().is_none_or(|line| *line <= line_ends(&text) + 1));
        }
    }
}
