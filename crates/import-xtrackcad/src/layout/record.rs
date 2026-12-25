// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The records of a layout file with the lines that belong to them.

use std::iter::Peekable;
use std::ops::RangeFrom;
use std::str::Lines;

use super::car;
use crate::format_version::FormatVersion;
use crate::track_body;
use crate::words::Words;

/// The most lines of a record.
const MOST_LINES: usize = 100_000;

const COMMENT: char = '#';
/// The beginning of an end that names what it closes.
const NAMED_END: &str = "END$";
const END_OF_FILE: &str = "END$TRACKS";
const NOTE: &str = "NOTE";
const VEHICLE: &str = "CAR";

/// A line that is not indented, with the lines that belong to it.
#[derive(Clone, Debug)]
pub(super) struct Record<'a> {
    /// The version of the file.
    pub(super) version: FormatVersion,
    /// The number of its first line, from 1.
    pub(super) line: usize,
    pub(super) keyword: &'a str,
    /// What follows the keyword.
    pub(super) head: Words<'a>,
    /// The text in unquoted lines, which only old files have.
    pub(super) text: Vec<&'a str>,
    /// The other lines.
    pub(super) body: Vec<&'a str>,
    /// Whether all lines were read.
    pub(super) is_whole: bool,
}

/// The records of a file.
#[derive(Debug)]
pub(super) struct Records<'a> {
    lines: Peekable<std::iter::Zip<Lines<'a>, RangeFrom<usize>>>,
    version: FormatVersion,
}

impl<'a> Records<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            lines: text.lines().zip(1..).peekable(),
            version: FormatVersion::NEWEST,
        }
    }

    /// Tells the version, on which the form of the records depends.
    pub(super) const fn set_version(&mut self, version: FormatVersion) {
        self.version = version;
    }

    /// The lines up to an indented end, whatever they look like.
    fn free_text(&mut self, record: &mut Record<'a>) {
        for (line, _) in self.lines.by_ref() {
            if is_indented(line) && is_end(line) {
                return;
            }
            add(&mut record.text, line, &mut record.is_whole);
        }
    }

    /// The lines up to an end or to the next record.
    fn parts(&mut self, record: &mut Record<'a>) {
        while let Some((line, _)) = self
            .lines
            .next_if(|(line, _)| is_part(line) || is_passed_over(line) || is_end_of_part(line))
        {
            if is_end(line) {
                return;
            }
            if !is_passed_over(line) {
                add(&mut record.body, line, &mut record.is_whole);
            }
        }
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Record<'a>;

    fn next(&mut self) -> Option<Record<'a>> {
        let (line, number) = self.lines.find(|(line, _)| !is_passed_over(line))?;
        let line = line.trim();
        let (keyword, head) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let mut record = Record {
            version: self.version,
            line: number,
            keyword,
            head: Words::new(head),
            text: Vec::new(),
            body: Vec::new(),
            is_whole: true,
        };
        if is_end(line) {
            return Some(record);
        }
        let has_loose_notes = !self.version.has_quoted_notes();
        if has_loose_notes && keyword == NOTE {
            self.free_text(&mut record);
        } else {
            if has_loose_notes && keyword == VEHICLE && car::has_note(record.head) {
                self.free_text(&mut record);
            }
            self.parts(&mut record);
        }
        Some(record)
    }
}

impl Record<'_> {
    /// Whether the record closes the file.
    pub(super) fn is_end(&self) -> bool {
        is_end(self.keyword)
    }
}

/// Adds `line` to `lines` unless there are too many.
fn add<'a>(lines: &mut Vec<&'a str>, line: &'a str, is_whole: &mut bool) {
    if lines.len() < MOST_LINES {
        lines.push(line);
    } else {
        *is_whole = false;
    }
}

fn is_passed_over(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty() || line.starts_with(COMMENT)
}

fn is_indented(line: &str) -> bool {
    line.starts_with(char::is_whitespace)
}

/// Whether a line can only belong to the record before it: it is indented, a segment such as `L3 …`
/// or the corner of a polygon.
fn is_part(line: &str) -> bool {
    let is_segment = |line: &str| {
        let word = Words::new(line).word().unwrap_or_default();
        let version = word.strip_prefix(|letter: char| letter.is_ascii_uppercase());
        version.is_some_and(|version| version.bytes().all(|digit| digit.is_ascii_digit()))
    };
    is_indented(line) || track_body::is_corner(line) || is_segment(line)
}

/// Whether a line closes a record even without an indentation. A bare `END` there closes the file.
fn is_end_of_part(line: &str) -> bool {
    let line = line.trim();
    line.starts_with(NAMED_END) && line != END_OF_FILE
}

/// Whether a line closes a record or the file: `END`, or `END$…` since version 12.
fn is_end(line: &str) -> bool {
    let line = line.trim();
    line == "END" || line.starts_with(NAMED_END)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line, the keyword and the number of the other lines of each record.
    fn records(text: &str, version: u32) -> Vec<(usize, &str, usize)> {
        let mut records = Records::new(text);
        records.set_version(FormatVersion::new(version).unwrap());
        records
            .map(|record| {
                let lines = record.text.len() + record.body.len();
                (record.line, record.keyword, lines)
            })
            .collect()
    }

    #[test]
    fn a_record_ends_at_its_end_or_at_the_next_one() {
        let text = "# x\nDRAW 1\n\tL 1\n\n\tL 2\n\tEND\nTEXT 2\nDRAW 3\n\tL 1\nEND\n";
        let expected = [
            (2, "DRAW", 2),
            (7, "TEXT", 0),
            (8, "DRAW", 1),
            (10, "END", 0),
        ];
        assert_eq!(records(text, 12), expected);
    }

    #[test]
    fn a_note_of_an_old_file_may_look_like_a_record() {
        let text = "NOTE 1 0\nSTRAIGHT on\nEND\n    END\nTEXT 2\n";
        assert_eq!(records(text, 10), [(1, "NOTE", 2), (5, "TEXT", 0)]);
    }

    #[test]
    fn a_vehicle_of_an_old_file_may_have_a_note() {
        let text = "CAR 1 HO \"\" 768\nWell used\nSTRAIGHT\n  END\n\tE 1\n\tEND\nCAR 2 HO \"\" 0\n\
            CAR 3 HO \"\" 512\n\tE 1\n\tEND\n";
        let expected = [(1, "CAR", 3), (7, "CAR", 0), (8, "CAR", 1)];
        assert_eq!(records(text, 10), expected);
    }

    #[test]
    fn a_record_has_a_limit() {
        let text = format!("DRAW 1\n{}", "\tL\n".repeat(MOST_LINES + 1));
        let record = Records::new(&text).next().unwrap();
        assert!(!record.is_whole);
        assert_eq!(record.body.len(), MOST_LINES);
    }
}
