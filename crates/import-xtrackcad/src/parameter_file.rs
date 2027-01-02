// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The objects of a parameter file, line by line.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportError;

use crate::decoding;
use crate::entry::Entry;
use crate::format_version::FormatVersion;
use crate::format_version::shown;
use crate::scales::OwnScale;
use crate::words::Words;

/// The largest file is ten times as large as the largest that XTrackCAD brings.
pub(crate) const MOST_BYTES: u64 = 4 * 1024 * 1024;
/// The most track entries of a file.
pub(crate) const MOST_ENTRIES: usize = 20_000;

/// The keyword of the title.
const TITLE: &str = "CONTENTS";
/// The keyword of the version, of which the oldest files say nothing.
const VERSION: &str = "PARAM";
/// The keyword of another parameter file that belongs to this one.
const INCLUDED: &str = "INCLUDE";
const SCALE: &str = "SCALE";
const TRACK: &str = "TURNOUT";
/// The keywords of lines that say nothing about track.
const REMARKS: [&str; 3] = ["SUBCONTENTS", "CHECKSUM", "SCALEFIT"];
/// The keywords of objects that are no track.
const OTHERS: [&str; 3] = ["STRUCTURE", "CARPROTO", "CARPART"];
/// The lines that end an object; older files write the first.
const ENDS: [&str; 2] = ["END", "END$SEGS"];
const COMMENT: char = '#';

/// The objects of a file.
#[derive(Debug, Default)]
pub(crate) struct ParameterFile {
    /// The title, or an empty text.
    pub(crate) title: String,
    pub(crate) entries: Vec<Entry>,
    /// The scales that the file describes itself, by their names.
    pub(crate) scales: BTreeMap<String, OwnScale>,
    /// The other files that belong to this one, each with its line.
    pub(crate) included: Vec<(usize, String)>,
    /// The number of objects that are no track.
    pub(crate) other_entries: usize,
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
        let text = decoding::text(file);
        let lines = text.lines().zip(1..);
        let lines = lines.filter(|(line, _)| {
            let line = line.trim_start();
            !line.is_empty() && !line.starts_with(COMMENT)
        });
        let mut lines = lines.peekable();
        if !lines.peek().is_some_and(|(line, _)| begins_file(line)) {
            return Err(ImportError::OtherKind);
        }
        let mut read = Self::default();
        let mut open: Option<Entry> = None;
        for (line, number) in lines {
            let is_other = OTHERS.iter().any(|keyword| after(line, keyword).is_some());
            if begins_object(line) || ENDS.contains(&line.trim()) {
                read.entries.extend(open.take());
                read.other_entries += usize::from(is_other);
            } else if let Some(entry) = &mut open {
                entry.add(line);
            }
            if let Some(head) = after(line, TRACK) {
                if read.entries.len() == MOST_ENTRIES {
                    return Err(ImportError::TooLarge);
                }
                open = Some(Entry::new(Words::new(head), number));
            } else {
                read.add_line(line, number)?;
            }
        }
        read.entries.extend(open);
        Ok(read)
    }

    /// Adds what a line says about the whole file.
    fn add_line(&mut self, line: &str, number: usize) -> Result<(), ImportError> {
        if let Some(title) = after(line, TITLE) {
            // Only the first title counts.
            if self.title.is_empty() {
                title.trim().clone_into(&mut self.title);
            }
        } else if let Some(version) = after(line, VERSION) {
            let version = version.trim();
            let known = Words::new(version).index().and_then(FormatVersion::new);
            known.ok_or_else(|| ImportError::OtherVersion(shown(version)))?;
        } else if let Some(scale) = after(line, SCALE) {
            if let Some((name, scale)) = OwnScale::read(scale) {
                self.scales.entry(name).or_insert(scale);
            }
        } else if let Some(name) = after(line, INCLUDED) {
            self.included.push((number, name.trim().to_owned()));
        }
        Ok(())
    }
}

/// Whether a parameter file may begin with `line`.
fn begins_file(line: &str) -> bool {
    match after(line, SCALE) {
        Some(scale) => OwnScale::read(scale).is_some(),
        None => begins_object(line),
    }
}

/// Whether `line` begins with a keyword, so that the object before it has ended.
fn begins_object(line: &str) -> bool {
    let single = [TITLE, VERSION, INCLUDED, SCALE, TRACK];
    let mut keywords = single.iter().chain(&OTHERS).chain(&REMARKS);
    keywords.any(|keyword| after(line, keyword).is_some())
}
/// What follows `keyword` at the beginning of `line`.
fn after<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(keyword)?;
    rest.starts_with(char::is_whitespace).then_some(rest)
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Scale;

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
            .map(|entry| (entry.line, entry.title.description.as_str()))
            .collect();
        assert_eq!(entries, [(5, "One"), (11, "Two"), (13, "Three")]);
    }

    #[test]
    fn a_file_may_begin_with_any_keyword() {
        for (file, title) in [
            (
                "TURNOUT N \"One\"\nCONTENTS First\nCONTENTS Second",
                "First",
            ),
            ("PARAM 13 5.4.0\nCHECKSUM 5\nTURNOUT N \"One\"", ""),
            (
                "SCALE Own, 50, 0.5\n 1,2,3\n 1,2,3\n 1,2,3\nTURNOUT Own \"One\"",
                "",
            ),
        ] {
            let read = ParameterFile::read(file.as_bytes()).unwrap();
            assert_eq!(read.title, title, "{file}");
            assert_eq!(read.entries.len(), 1, "{file}");
            assert!(read.entries[0].is_readable, "{file}");
        }
    }

    #[test]
    fn a_file_names_its_scales_and_other_files() {
        let read = ParameterFile::read(b"INCLUDE more.xtp\nSCALE Own, 50, 0.5\n").unwrap();
        assert_eq!(read.included, [(1, "more.xtp".to_owned())]);
        assert_eq!(read.scales.len(), 1);
    }

    #[test]
    fn the_first_scale_with_a_name_counts() {
        let read = ParameterFile::read(b"SCALE Own, 50, 0.5\nSCALE Own, 60, 0.5\n").unwrap();
        assert_eq!(read.scales.len(), 1);
        assert_eq!(read.scales["Own"].scale, Scale::new(50.0).unwrap());
    }

    #[test]
    fn a_newer_version_is_told() {
        let refused = ParameterFile::read(b"PARAM 14 6.0\nCONTENTS x").unwrap_err();
        assert_eq!(refused, ImportError::OtherVersion("14 6.0".to_owned()));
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
        let read = ParameterFile::read(b"CONTENTS B\xf6gen").unwrap();
        assert_eq!(read.title, "B\u{f6}gen");
    }
}
