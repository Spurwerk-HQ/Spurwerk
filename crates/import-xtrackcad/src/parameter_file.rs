// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The objects of a parameter file, line by line.

use std::borrow::Cow;

use spwk_ports_interchange::api::ImportError;

use crate::entry::Entry;
use crate::words::Words;

/// The largest file is ten times as large as the largest that XTrackCAD brings.
pub(crate) const MOST_BYTES: u64 = 4 * 1024 * 1024;
/// The most track entries of a file.
pub(crate) const MOST_ENTRIES: usize = 20_000;

/// The keyword of the title, with which every parameter file begins.
const TITLE: &str = "CONTENTS";
const TRACK: &str = "TURNOUT";
/// The keywords of objects that are no track.
const OTHERS: [&str; 3] = ["STRUCTURE", "CARPROTO", "CARPART"];
/// The lines that end an object; older files write the first.
const ENDS: [&str; 2] = ["END", "END$SEGS"];
const COMMENT: char = '#';

/// The objects of a file.
#[derive(Debug, Default)]
pub(crate) struct ParameterFile {
    pub(crate) title: String,
    pub(crate) entries: Vec<Entry>,
    /// The number of objects that are no track.
    pub(crate) other_entries: usize,
}

/// The text of a file; files before UTF-8 are read as Latin-1.
fn text(file: &[u8]) -> Cow<'_, str> {
    std::str::from_utf8(file).map_or_else(
        |_| {
            let letters: String = file.iter().map(|byte| char::from(*byte)).collect();
            letters.into()
        },
        Cow::from,
    )
}

impl ParameterFile {
    /// Reads the objects of `file`.
    ///
    /// # Errors
    ///
    /// The error says that the file is no parameter file or too large.
    pub(crate) fn read(file: &[u8]) -> Result<Self, ImportError> {
        if u64::try_from(file.len()).map_or(true, |size| size > MOST_BYTES) {
            return Err(ImportError::TooLarge);
        }
        let text = text(file);
        let lines = text.lines().zip(1..);
        let mut lines = lines.filter(|(line, _)| {
            let line = line.trim_start();
            !line.is_empty() && !line.starts_with(COMMENT)
        });
        let title = lines.next().and_then(|(line, _)| after(line, TITLE));
        let mut read = Self {
            title: title.ok_or(ImportError::OtherKind)?.trim().to_owned(),
            ..Self::default()
        };

        let mut open: Option<Entry> = None;
        for (line, number) in lines {
            let head = after(line, TRACK);
            let is_other = OTHERS.iter().any(|keyword| after(line, keyword).is_some());
            if head.is_some() || is_other || ENDS.contains(&line.trim()) {
                read.entries.extend(open.take());
                read.other_entries += usize::from(is_other);
            } else if let Some(entry) = &mut open {
                entry.add(line);
            }
            if let Some(head) = head {
                if read.entries.len() == MOST_ENTRIES {
                    return Err(ImportError::TooLarge);
                }
                open = Some(Entry::new(Words::new(head), number));
            }
        }
        read.entries.extend(open);
        Ok(read)
    }
}

/// What follows `keyword` at the beginning of `line`.
fn after<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(keyword)?;
    rest.starts_with(char::is_whitespace).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_end_at_their_end_or_at_the_next_one() {
        let file = "# of 2020\n\nCONTENTS Example track \r\nSUBCONTENTS Turnouts\n\
            TURNOUT N \"One\"\r\n\tE 0 0 270\r\n\tEND\r\n\
            STRUCTURE N \"House\"\n\tL3 0 0 0 0 0 1 1 0\n\tEND$SEGS\n\
            TURNOUT N \"Two\"\nCARPART N \"Car\" 1 2 3\nTURNOUT N \"Three\"\n";
        let read = ParameterFile::read(file.as_bytes()).unwrap();
        assert_eq!(read.title, "Example track");
        assert_eq!(read.other_entries, 2);
        let entries = read.entries.iter();
        let entries: Vec<_> = entries
            .map(|entry| (entry.line, entry.description.as_str()))
            .collect();
        assert_eq!(entries, [(5, "One"), (11, "Two"), (13, "Three")]);
    }

    #[test]
    fn other_files_are_refused() {
        for file in ["", "PK\u{3}\u{4}", "SCALE N", "CONTENTSX y"] {
            let refused = ParameterFile::read(file.as_bytes()).unwrap_err();
            assert_eq!(refused, ImportError::OtherKind, "{file:?}");
        }
        let large = vec![b'#'; usize::try_from(MOST_BYTES).unwrap() + 1];
        assert_eq!(
            ParameterFile::read(&large).unwrap_err(),
            ImportError::TooLarge
        );
        let many = format!("CONTENTS x\n{}", "TURNOUT\n\n".repeat(3));
        assert_eq!(
            ParameterFile::read(many.as_bytes()).unwrap().entries.len(),
            0
        );
    }

    #[test]
    fn a_file_from_before_utf_8_is_read() {
        let read = ParameterFile::read(b"CONTENTS M\xe4rklin").unwrap();
        assert_eq!(read.title, "M\u{e4}rklin");
    }
}
