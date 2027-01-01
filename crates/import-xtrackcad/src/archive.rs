// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The archive that holds a layout with its files (`.xtce`).

use std::io::Cursor;

use spwk_ports_interchange::api::ImportError;
use spwk_zip_reader::api::ZipProblem;

/// The most files of an archive.
const MOST_FILES: usize = 1000;
/// The beginning of every ZIP archive with a file in it (APPNOTE 4.3.7).
const MAGIC: &[u8] = b"PK\x03\x04";
const LAYOUT: &str = ".xtc";
/// The file that lists the others.
const CONTENTS: &str = "manifest.json";

pub(crate) fn is_archive(file: &[u8]) -> bool {
    file.starts_with(MAGIC)
}

/// What an archive holds.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unpacked {
    pub(crate) layout: Vec<u8>,
    /// The number of pictures and documents beside the layout.
    pub(crate) attachments: usize,
}

/// The layout in `archive`, whose name is never used as a path.
///
/// # Errors
///
/// The error says that the archive is damaged, holds more than `limit` bytes of layout or does not
/// hold exactly one layout.
pub(crate) fn layout(archive: &[u8], limit: u64) -> Result<Unpacked, ImportError> {
    let damaged = |_error| ImportError::Damaged;
    let mut archive = spwk_zip_reader::api::open(Cursor::new(archive), MOST_FILES)
        .map_err(|error| problem(&error))?;
    let mut layouts = Vec::new();
    let mut attachments = 0;
    for name in archive.file_names() {
        let name = name.map_err(damaged)?;
        if name.to_ascii_lowercase().ends_with(LAYOUT) {
            layouts.push(name.into_owned());
        } else if name != CONTENTS && !name.ends_with('/') {
            attachments += 1;
        }
    }
    let [name] = layouts.as_slice() else {
        return Err(ImportError::OtherKind);
    };
    let file = archive.by_name(name).map_err(damaged)?;
    let layout = spwk_zip_reader::api::content(file, limit).map_err(|error| problem(&error))?;
    Ok(Unpacked {
        layout,
        attachments,
    })
}

fn problem(problem: &ZipProblem) -> ImportError {
    match problem {
        ZipProblem::TooManyFiles | ZipProblem::TooLarge => ImportError::TooLarge,
        ZipProblem::Io(_) | ZipProblem::Damaged | ZipProblem::SameName => ImportError::Damaged,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    fn packed(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            let options = SimpleFileOptions::default();
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn an_archive_holds_one_layout() {
        let archive = packed(&[
            ("../plan.XTC", b"VERSION 12"),
            ("manifest.json", b"{}"),
            ("images/a.png", b"x"),
        ]);
        assert!(is_archive(&archive));
        let expected = Unpacked {
            layout: b"VERSION 12".to_vec(),
            attachments: 1,
        };
        assert_eq!(layout(&archive, 10), Ok(expected));
        assert_eq!(layout(&archive, 9), Err(ImportError::TooLarge));
        for other in [
            packed(&[("readme.txt", b"x")]),
            packed(&[("a.xtc", b"x"), ("b.xtc", b"x")]),
        ] {
            assert_eq!(layout(&other, 10), Err(ImportError::OtherKind));
        }
    }

    #[test]
    fn a_layout_has_a_limit_of_unpacked_bytes() {
        let archive = packed(&[("plan.xtc", &vec![b' '; 1_000_000])]);
        assert!(archive.len() < 5_000);
        assert_eq!(layout(&archive, 1_000_000).unwrap().layout.len(), 1_000_000);
        assert_eq!(layout(&archive, 999_999), Err(ImportError::TooLarge));
    }

    #[test]
    fn an_archive_has_a_limit_of_files() {
        let attachments = |count: usize| {
            let names: Vec<_> = (0..count).map(|number| format!("{number}.png")).collect();
            let images = names.iter().map(|name| (name.as_str(), b"".as_slice()));
            let plan = ("plan.xtc", b"".as_slice());
            let archive = packed(&images.chain([plan]).collect::<Vec<_>>());
            layout(&archive, 10).map(|unpacked| unpacked.attachments)
        };
        assert_eq!(attachments(999), Ok(999));
        assert_eq!(attachments(1_000), Err(ImportError::TooLarge));
    }

    #[test]
    fn a_damaged_archive_is_refused() {
        let archive = packed(&[("plan.xtc", b"VERSION 12")]);
        assert_eq!(layout(&archive[..20], 10), Err(ImportError::Damaged));
    }
}
