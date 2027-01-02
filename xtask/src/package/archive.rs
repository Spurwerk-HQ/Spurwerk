// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A ZIP archive whose bytes depend only on its content.

use std::fs::File;
use std::io;
use std::io::Write as _;
use std::path::Path;

use zip::CompressionMethod;
use zip::DateTime;
use zip::System;
use zip::ZipWriter;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;

const PROGRAM_MODE: u32 = 0o755;
const DATA_MODE: u32 = 0o644;

/// Why an archive could not be written.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ArchiveError {
    #[error("the archive could not be written: {0}")]
    Write(#[from] io::Error),
    #[error("the archive could not be packed: {0}")]
    Pack(#[from] ZipError),
}

/// Files that are packed into one folder.
#[derive(Debug)]
pub(crate) struct Archive {
    folder: &'static str,
    files: Vec<PackedFile>,
}

#[derive(Debug)]
struct PackedFile {
    name: String,
    content: Vec<u8>,
    /// The permissions on systems that know them.
    mode: u32,
}

impl Archive {
    pub(crate) const fn new(folder: &'static str) -> Self {
        Self {
            folder,
            files: Vec::new(),
        }
    }

    /// Adds a file under `name`, with `/` between folders.
    pub(crate) fn add(&mut self, name: impl Into<String>, content: Vec<u8>) {
        self.push(name.into(), content, DATA_MODE);
    }

    /// Adds a file as [`add`](Self::add) does, which may be run once it is unpacked.
    pub(crate) fn add_program(&mut self, name: impl Into<String>, content: Vec<u8>) {
        self.push(name.into(), content, PROGRAM_MODE);
    }

    fn push(&mut self, name: String, content: Vec<u8>, mode: u32) {
        self.files.push(PackedFile {
            name,
            content,
            mode,
        });
    }

    /// Writes the archive to `path`, with the same time for every file and none of this computer.
    pub(crate) fn write(&self, path: &Path) -> Result<(), ArchiveError> {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(DateTime::default())
            // Permissions exist for this system only.
            .system(System::Unix);
        let mut writer = ZipWriter::new(File::create(path)?);
        for file in &self.files {
            let name = format!("{}/{}", self.folder, file.name);
            writer.start_file(name, options.unix_permissions(file.mode))?;
            writer.write_all(&file.content)?;
        }
        writer.finish()?.sync_all()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Read as _;

    use spwk_testkit::api::TestFolder;
    use zip::ZipArchive;

    use super::*;

    #[test]
    fn the_same_content_gives_the_same_bytes() {
        let folder = TestFolder::new();
        let [first, second] = ["a.zip", "b.zip"].map(|name| folder.location(name));
        let mut archive = Archive::new("Program");
        archive.add("licences/one.txt", b"text".to_vec());
        archive.add_program("start", Vec::new());
        archive.write(first.as_path()).unwrap();
        archive.write(second.as_path()).unwrap();
        let bytes = fs::read(first.as_path()).unwrap();
        assert_eq!(bytes, fs::read(second.as_path()).unwrap());

        let mut packed = ZipArchive::new(File::open(first.as_path()).unwrap()).unwrap();
        let names: Vec<_> = packed
            .file_names()
            .map(|name| name.unwrap().into_owned())
            .collect();
        assert_eq!(names, ["Program/licences/one.txt", "Program/start"]);
        let mut text = String::new();
        let mut file = packed.by_index(0).unwrap();
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "text");
        drop(file);
        let modes = [0, 1].map(|index| packed.by_index(index).unwrap().unix_mode());
        assert_eq!(modes, [Some(0o100_644), Some(0o100_755)]);
    }
}
