// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::iter::Peekable;

use crate::error::{ImportError, RecordError};
use crate::limits::Limits;
use crate::text::{self, Fields};

/// Which lines belong to a record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BodyForm {
    /// The indented lines after it.
    Indented,
    /// All lines up to the closing line or the next line that starts with one of these keywords.
    UpTo(&'static [&'static str]),
    /// Free text up to an indented closing line.
    Prose,
}

impl BodyForm {
    fn holds(self, line: &str) -> bool {
        match self {
            Self::Indented => is_indented(line) || is_passed_over(line),
            Self::UpTo(keywords) => !keywords.contains(&keyword(line)),
            Self::Prose => true,
        }
    }

    fn is_closed_by(self, line: &str) -> bool {
        is_end(line) && (self != Self::Prose || is_indented(line))
    }
}

/// One indented line of an object.
#[derive(Clone, Debug)]
pub(crate) struct BodyLine {
    pub(crate) keyword: String,
    pub(crate) fields: Fields,
}

/// One record with the lines that belong to it.
#[derive(Debug)]
pub(crate) struct Record {
    pub(crate) keyword: String,
    pub(crate) fields: Fields,
    pub(crate) body: Vec<BodyLine>,
    /// The free lines of a note, or of the note about a vehicle.
    pub(crate) prose: String,
}

/// Splits a layout file into its numbered, decoded lines.
pub(crate) fn numbered_lines<'a>(
    bytes: &'a [u8],
    limits: &Limits,
) -> Result<Lines<'a>, ImportError> {
    if bytes.len() > limits.layout_bytes {
        return Err(ImportError::LimitExceeded("layout size"));
    }
    if bytes.split(|&byte| byte == b'\n').any(|line| line.len() > limits.line_bytes) {
        return Err(ImportError::LimitExceeded("line length"));
    }
    let lines: Box<dyn Iterator<Item = (usize, String)>> = Box::new(
        bytes
            .split(|&byte| byte == b'\n')
            .enumerate()
            .map(|(index, line)| (index + 1, text::decode_line(line).trim_end().to_owned())),
    );
    Ok(lines.peekable())
}

/// The lines of a file, each with its number counted from 1.
pub(crate) type Lines<'a> = Peekable<Box<dyn Iterator<Item = (usize, String)> + 'a>>;

impl Record {
    /// Reads the record that starts with `line` and takes its body from `lines`.
    ///
    /// The outer result fails on a limit, the inner one on damage to this record alone.
    pub(crate) fn read(
        (number, line): &(usize, String),
        lines: &mut Lines<'_>,
        form: BodyForm,
        limits: &Limits,
    ) -> Result<Result<Self, RecordError>, ImportError> {
        let mut body = Vec::new();
        while let Some(line) = lines.next_if(|(_, line)| form.holds(line)) {
            if form.is_closed_by(&line.1) {
                break;
            }
            if body.len() >= limits.lines_per_object {
                return Err(ImportError::LimitExceeded("lines per object"));
            }
            body.push(line);
        }
        let (keyword, rest) = split_keyword(line);
        Ok(Fields::split(rest, *number).and_then(|fields| {
            let (body, prose) = if form == BodyForm::Prose {
                let prose: Vec<String> = body.into_iter().map(|(_, line)| line).collect();
                (Vec::new(), prose.join("\n"))
            } else {
                (body_lines(body)?, String::new())
            };
            Ok(Self { keyword: keyword.to_owned(), fields, body, prose })
        }))
    }
}

/// Splits a line after its first word.
pub(crate) fn split_keyword(line: &str) -> (&str, &str) {
    line.split_once(char::is_whitespace).unwrap_or((line, ""))
}

/// The first word of a line that is not indented, or an empty text.
pub(crate) fn keyword(line: &str) -> &str {
    split_keyword(line).0
}

/// Takes the note that may stand between a vehicle and its other lines, or an empty text.
///
/// Only its first line tells it from the next record: a keyword is written in capitals.
pub(crate) fn vehicle_note(lines: &mut Lines<'_>) -> String {
    let is_note = |line: &str| {
        !is_passed_over(line)
            && !is_indented(line)
            && keyword(line).contains(|character: char| !character.is_ascii_uppercase())
    };
    if !lines.peek().is_some_and(|(_, line)| is_note(line)) {
        return String::new();
    }
    let note: Vec<String> = lines
        .by_ref()
        .map(|(_, line)| line)
        .take_while(|line| !BodyForm::Prose.is_closed_by(line))
        .collect();
    note.join("\n")
}

/// Whether a line is empty or a comment.
pub(crate) fn is_passed_over(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty() || line.starts_with('#')
}

fn is_indented(line: &str) -> bool {
    line.starts_with(char::is_whitespace)
}

/// Whether a line closes an object or the file: `END`, or `END$…` since format version 12.
pub(crate) fn is_end(line: &str) -> bool {
    let line = line.trim();
    line == "END" || line.starts_with("END$")
}

/// Splits the lines of a body, without the arcs in `SUBSEGS` that only approximate a Bézier curve.
fn body_lines(lines: Vec<(usize, String)>) -> Result<Vec<BodyLine>, RecordError> {
    let mut body = Vec::new();
    let mut in_approximation = false;
    for (number, line) in lines {
        let (keyword, rest) = split_keyword(line.trim());
        match keyword {
            _ if is_passed_over(&line) => {}
            "SUBSEGS" => in_approximation = true,
            "SUBSEND" => in_approximation = false,
            _ if in_approximation => {}
            _ => body.push(BodyLine {
                keyword: keyword.to_owned(),
                fields: Fields::split(rest, number)?,
            }),
        }
    }
    Ok(body)
}
