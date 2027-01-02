// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading the packs of the user, each a folder with a few text files.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::str::Utf8Error;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::DataRootError;

/// The largest number of packs that are read from one folder.
const MAX_PACKS: usize = 256;

/// Which files of a pack are read.
#[derive(Clone, Copy, Debug)]
pub struct PackShape {
    /// The endings of the files that belong to a pack, without the dot; others are left alone.
    pub endings: &'static [&'static str],
    /// The largest number of such files.
    pub files: usize,
    /// The largest number of bytes in one of them.
    pub file_size: ByteLimit,
    /// The largest number of bytes that are read from all packs in the folder together.
    pub total_size: ByteLimit,
}

/// The text files of a pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFolder {
    /// The name of the folder.
    pub name: String,
    /// The files in the order of their names.
    pub files: Vec<PackFile>,
}

/// One text file of a pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// The name of the file.
    pub name: String,
    /// What it holds.
    pub text: String,
}

/// A pack that cannot be read; the text names no folder of the user's (R-NF-22).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a pack cannot be read: {problem}")]
pub struct PackFolderError {
    /// The name of the folder.
    pub name: String,
    /// What is wrong with it.
    #[source]
    pub problem: PackFolderProblem,
}

/// What is wrong with the folder of a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PackFolderProblem {
    /// The pack holds more files than allowed.
    #[error("it has too many files")]
    TooManyFiles,
    /// A file holds something else than text in UTF-8.
    #[error("one of its files is no text in UTF-8")]
    NoText(#[source] Utf8Error),
    /// The files of the packs before it leave too little of what may be read.
    #[error("the packs hold too much together")]
    TooLarge,
    /// The folder comes after the largest number of packs.
    #[error("there are more than {MAX_PACKS} packs")]
    TooManyPacks,
    /// The folder or a file cannot be read or is too large.
    #[error(transparent)]
    File(#[from] FileError),
}

impl From<io::Error> for PackFolderProblem {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}

/// Reads the packs in `folder` in the order of their names. Links, hidden folders and files beside
/// the packs are left alone.
///
/// # Errors
///
/// Returns [`DataRootError`] when `folder` itself cannot be read. A pack with a problem is an error of
/// its own in the list and keeps no other pack from being read.
pub fn read_packs(
    files: &dyn FileService,
    folder: &FileLocation,
    shape: &PackShape,
) -> Result<Vec<Result<PackFolder, PackFolderError>>, DataRootError> {
    let names = entries(folder.as_path(), Kind::Folder);
    let mut names = names.map_err(|error| DataRootError::new(folder, error))?;
    // The first pack too many stands for all that follow.
    names.truncate(MAX_PACKS + 1);
    let mut left = shape.total_size.get();
    let read = |(index, name): (usize, String)| {
        let read = if index < MAX_PACKS {
            read_pack(files, &folder.join(&name), shape, &mut left)
        } else {
            Err(PackFolderProblem::TooManyPacks)
        };
        match read {
            Ok(files) => Ok(PackFolder { name, files }),
            Err(problem) => Err(PackFolderError { name, problem }),
        }
    };
    Ok(names.into_iter().enumerate().map(read).collect())
}

/// Reads the files of a pack and takes their bytes from those that are `left`.
fn read_pack(
    files: &dyn FileService,
    folder: &FileLocation,
    shape: &PackShape,
    left: &mut u64,
) -> Result<Vec<PackFile>, PackFolderProblem> {
    let mut names = entries(folder.as_path(), Kind::File)?;
    names.retain(|name| {
        let ending = Path::new(name).extension().and_then(OsStr::to_str);
        ending.is_some_and(|ending| shape.endings.contains(&ending))
    });
    if names.len() > shape.files {
        return Err(PackFolderProblem::TooManyFiles);
    }
    let read = |name: String| {
        let is_last = *left < shape.file_size.get();
        let limit = ByteLimit::new(shape.file_size.get().min(*left));
        let content = match files.read(&folder.join(&name), limit) {
            Err(FileError::TooLarge) if is_last => return Err(PackFolderProblem::TooLarge),
            read => read?,
        };
        *left = left.saturating_sub(content.len() as u64);
        let text = String::from_utf8(content)
            .map_err(|error| PackFolderProblem::NoText(error.utf8_error()))?;
        Ok(PackFile { name, text })
    };
    names.into_iter().map(read).collect()
}

/// What an entry of a folder is, without following a link.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Folder,
}

/// The sorted names of what is `wanted` in `folder`, without hidden entries and without names that
/// are no Unicode.
fn entries(folder: &Path, wanted: Kind) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let is_wanted = match wanted {
            Kind::File => kind.is_file(),
            Kind::Folder => kind.is_dir(),
        };
        if let Ok(name) = entry.file_name().into_string()
            && is_wanted
            && !name.starts_with('.')
        {
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;

    const SHAPE: PackShape = PackShape {
        endings: &["toml", "ftl"],
        files: 2,
        file_size: ByteLimit::new(8),
        total_size: ByteLimit::new(20),
    };

    fn write(folder: &TestFolder, path: &str, content: &[u8]) {
        let place = folder.location(path);
        fs::create_dir_all(place.as_path().parent().unwrap()).unwrap();
        fs::write(place.as_path(), content).unwrap();
    }

    fn read(folder: &TestFolder) -> Vec<Result<PackFolder, PackFolderError>> {
        read_packs(&DiskFileService, &folder.location(""), &SHAPE).unwrap()
    }

    #[test]
    fn reads_the_files_of_each_pack_in_order() {
        let folder = TestFolder::new();
        write(&folder, "b/z.ftl", b"z");
        write(&folder, "b/a.toml", b"a");
        write(&folder, "b/LICENSE.txt", b"much too long");
        write(&folder, "b/deeper/x.ftl", b"x");
        write(&folder, "a/a.toml", b"");
        write(&folder, ".git/a.toml", b"");
        write(&folder, "beside.toml", b"");
        let file = |name: &str, text: &str| PackFile {
            name: name.to_owned(),
            text: text.to_owned(),
        };
        let expected = [
            ("a", vec![file("a.toml", "")]),
            ("b", vec![file("a.toml", "a"), file("z.ftl", "z")]),
        ];
        let expected = expected.map(|(name, files)| {
            Ok(PackFolder {
                name: name.to_owned(),
                files,
            })
        });
        assert_eq!(read(&folder), expected);
    }

    #[test]
    fn a_pack_with_a_problem_does_not_hide_the_others() {
        let folder = TestFolder::new();
        write(&folder, "large/a.ftl", b"123456789");
        write(&folder, "many/a.ftl", b"");
        write(&folder, "many/b.ftl", b"");
        write(&folder, "many/c.ftl", b"");
        write(&folder, "noise/a.ftl", b"\xff");
        write(&folder, "whole/a.ftl", b"");
        let problems: Vec<_> = read(&folder)
            .into_iter()
            .map(|pack| pack.err().map(|error| error.problem))
            .collect();
        let no_text = String::from_utf8(vec![0xff]).unwrap_err().utf8_error();
        let expected = [
            Some(PackFolderProblem::File(FileError::TooLarge)),
            Some(PackFolderProblem::TooManyFiles),
            Some(PackFolderProblem::NoText(no_text)),
            None,
        ];
        assert_eq!(problems, expected);
    }

    /// A refused pack counts too, because its files were read.
    #[test]
    fn all_packs_together_have_a_largest_size() {
        let folder = TestFolder::new();
        write(&folder, "a/a.ftl", b"12345678");
        write(&folder, "b/a.ftl", b"12345678");
        write(&folder, "b/b.ftl", b"12345");
        write(&folder, "c/a.ftl", b"12345");
        write(&folder, "d/a.ftl", b"1234");
        write(&folder, "e/a.ftl", b"");
        write(&folder, "f/a.ftl", b"1");
        let problems = read(&folder).into_iter();
        let problems: Vec<_> = problems.map(Result::err).collect();
        let too_large = |name: &str| {
            Some(PackFolderError {
                name: name.to_owned(),
                problem: PackFolderProblem::TooLarge,
            })
        };
        let expected = [
            None,
            too_large("b"),
            too_large("c"),
            None,
            None,
            too_large("f"),
        ];
        assert_eq!(problems, expected);
    }

    #[test]
    fn the_first_pack_too_many_is_named() {
        let folder = TestFolder::new();
        for index in 0..=MAX_PACKS + 1 {
            fs::create_dir(folder.location(&format!("{index:03}")).as_path()).unwrap();
        }
        let packs = read(&folder);
        assert_eq!(packs.len(), MAX_PACKS + 1);
        let expected = PackFolderError {
            name: "256".to_owned(),
            problem: PackFolderProblem::TooManyPacks,
        };
        assert_eq!(packs.last(), Some(&Err(expected)));
    }
}
