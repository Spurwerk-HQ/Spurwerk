// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening an archive and reading the files in it.

use std::io::Read;
use std::io::Seek;

use zip::CompressionMethod;
use zip::ZipArchive;
use zip::read::ZipFile;

use crate::directory_end;
use crate::zip_problem::ZipProblem;

/// The most bytes that the directory has for each file that is allowed, with its name.
const MOST_ENTRY_BYTES: u64 = 4096;

/// Opens the archive in `source` if it holds at most `most_files` files and folders.
///
/// # Errors
///
/// Returns [`ZipProblem`] when `source` cannot be read, is no whole archive, holds more files or
/// has two with the same name.
pub fn open<R: Read + Seek>(mut source: R, most_files: usize) -> Result<ZipArchive<R>, ZipProblem> {
    // `ZipArchive` keeps the whole directory in memory, so its size is asked for before.
    let directory = directory_end::read(&mut source)?;
    if directory.files > most_files {
        return Err(ZipProblem::TooManyFiles);
    }
    if directory.size > MOST_ENTRY_BYTES.saturating_mul(most_files as u64) {
        return Err(ZipProblem::TooLarge);
    }
    let archive = ZipArchive::new(source)?;
    if archive.has_duplicate_names() {
        return Err(ZipProblem::SameName);
    }
    Ok(archive)
}

/// What `file` holds if that is no more than `limit` bytes, whatever the archive says about it.
///
/// # Errors
///
/// Returns [`ZipProblem`] when the file is larger, damaged, encrypted, or compressed with anything
/// but Deflate.
pub fn content(file: ZipFile<'_, impl Read>, limit: u64) -> Result<Vec<u8>, ZipProblem> {
    let method = file.compression();
    let is_readable = matches!(
        method,
        CompressionMethod::Stored | CompressionMethod::Deflated
    );
    if file.encrypted() || !is_readable {
        return Err(ZipProblem::Damaged);
    }
    let mut content = Vec::new();
    let mut file = file.take(limit.saturating_add(1));
    file.read_to_end(&mut content)
        .or(Err(ZipProblem::Damaged))?;
    if content.len() as u64 <= limit {
        Ok(content)
    } else {
        Err(ZipProblem::TooLarge)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::io::Write;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    fn archive(names: &[&str], content: &[u8]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for name in names {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn opened(archive: &[u8], most_files: usize) -> Result<usize, ZipProblem> {
        open(Cursor::new(archive), most_files).map(|archive| archive.len())
    }

    #[test]
    fn the_number_of_files_has_a_limit() {
        let archive = archive(&["a", "b", "c"], b"");
        assert!(matches!(opened(&archive, 3), Ok(3)));
        assert!(matches!(opened(&archive, 2), Err(ZipProblem::TooManyFiles)));
    }

    /// Comments and further fields can make the directory much larger than its files need.
    #[test]
    fn the_directory_has_a_limit_for_each_file() {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for name in ["a", "b"] {
            let comment = "c".repeat(5000).into_boxed_str();
            let options = SimpleFileOptions::default().into_full_options();
            let options = options.with_file_comment(comment);
            writer.start_file(name, options).unwrap();
        }
        let archive = writer.finish().unwrap().into_inner();
        assert!(matches!(opened(&archive, 2), Err(ZipProblem::TooLarge)));
        assert!(matches!(opened(&archive, 3), Ok(2)));
    }

    /// A second end of the directory, which names a single file, does not hide the others.
    #[test]
    fn an_archive_with_two_directories_is_refused() {
        let archive = archive(&["a", "b", "c"], b"");
        // The header of a file whose name is longer than the archive.
        let mut header = b"PK\x01\x02".to_vec();
        header.extend([0; 24]);
        header.extend([0xff, 0xff]);
        header.extend([0; 30]);
        let start = u32::try_from(archive.len()).unwrap();
        for size in [50, 60_u32] {
            let mut end = b"PK\x05\x06\0\0\0\0\x01\0\x01\0".to_vec();
            end.extend(size.to_le_bytes());
            end.extend(start.to_le_bytes());
            end.extend([0, 0]);
            let archive = [&archive[..], &header, &end].concat();
            assert!(matches!(opened(&archive, 2), Err(ZipProblem::Damaged)));
        }
    }

    /// A last end that `zip` passes over would leave the directory of an earlier one unchecked.
    #[test]
    fn a_last_end_that_names_no_directory_is_refused() {
        let archive = archive(&["a", "b", "c"], b"");
        let start = u32::try_from(archive.len()).unwrap();
        let mut header = b"PK\x01\x02".to_vec();
        header.resize(46, 0);
        let end = |disks: [u8; 4], files: [u8; 4], size: usize| {
            let size = u32::try_from(size).unwrap().to_le_bytes();
            [
                &b"PK\x05\x06"[..],
                &disks,
                &files,
                &size,
                &start.to_le_bytes(),
                &[0; 2],
            ]
            .concat()
        };
        for (directory, disks, files) in [
            (&header[..], [1, 0, 0, 0], [1, 0, 1, 0]),
            (&header, [0, 0, 1, 0], [1, 0, 1, 0]),
            (&header, [0; 4], [0, 0, 1, 0]),
            (&header, [0; 4], [2, 0, 2, 0]),
            (&[], [0; 4], [1, 0, 1, 0]),
            (&[0; 46], [0; 4], [1, 0, 1, 0]),
        ] {
            let archive = [&archive[..], directory, &end(disks, files, directory.len())].concat();
            let opened = opened(&archive, 2);
            let is_refused = matches!(opened, Err(ZipProblem::Damaged));
            assert!(
                is_refused,
                "{disks:?} {files:?} {}: {opened:?}",
                directory.len()
            );
        }
    }
    #[test]
    fn two_files_with_one_name_are_refused() {
        let mut archive = archive(&["one", "two"], b"");
        while let Some(place) = archive.windows(3).position(|name| name == b"two") {
            archive[place..place + 3].copy_from_slice(b"one");
        }
        assert!(matches!(opened(&archive, 2), Err(ZipProblem::SameName)));
    }

    #[test]
    fn something_else_is_no_archive() {
        for file in [&b""[..], b"no archive", &archive(&["a"], b"text")[..30]] {
            assert!(matches!(opened(file, 1), Err(ZipProblem::Damaged)));
        }
    }

    /// The size that an archive states is not trusted, since the content is counted.
    #[test]
    fn a_file_has_a_limit_for_what_comes_out() {
        let archive = archive(&["a"], &[b' '; 1000]);
        let mut archive = open(Cursor::new(archive), 1).unwrap();
        let mut read = |limit| content(archive.by_index(0).unwrap(), limit);
        assert_eq!(read(1000).unwrap().len(), 1000);
        assert!(matches!(read(999), Err(ZipProblem::TooLarge)));
    }
}
