// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading packs from folders.

use std::fs;
use std::io;
use std::path::Path;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::PackError;
use crate::error::PackProblem;
use crate::library;
use crate::pack::PackContent;
use crate::pack::PackFile;
use crate::pack::PackShape;
use crate::pack::is_file_name;

/// The largest number of packs that are read from one folder.
pub(crate) const MAX_PACKS: usize = 256;

/// Reads the packs in `folder` in the order of their names, and behind them those whose replacement
/// was interrupted and cannot be undone. Links, hidden folders and files beside the packs are left
/// alone.
///
/// # Errors
///
/// Returns [`FileError`] when `folder` itself cannot be read. A pack with a problem is an error of
/// its own in the list and keeps no other pack from being read.
pub fn read_packs(
    files: &dyn FileService,
    folder: &FileLocation,
    shape: &PackShape,
) -> Result<Vec<Result<PackContent, PackError>>, FileError> {
    let stuck = library::recover(folder)?;
    let mut names = entries(folder.as_path(), Kind::Folder)?;
    // The first pack too many stands for all that follow.
    names.truncate(MAX_PACKS + 1);
    let read = |(index, name): (usize, String)| {
        let read = if index < MAX_PACKS {
            read_folder(files, &folder.join(&name), shape)
        } else {
            Err(PackProblem::TooManyPacks)
        };
        read.map_err(|problem| PackError { name, problem })
    };
    let packs = names.into_iter().enumerate().map(read);
    Ok(packs.chain(stuck.into_iter().map(Err)).collect())
}

/// Reads the pack in `folder`, which may lack its manifest.
///
/// # Errors
///
/// Returns [`PackProblem`] when a file cannot be read or a limit of `shape` is broken.
pub fn read_folder(
    files: &dyn FileService,
    folder: &FileLocation,
    shape: &PackShape,
) -> Result<PackContent, PackProblem> {
    let names = entries(folder.as_path(), Kind::File)?.into_iter();
    let known = names.filter_map(|name| Some((shape.size_of(&name)?, name)));
    let known: Vec<_> = known.collect();
    if known.len() > shape.files {
        return Err(PackProblem::TooManyFiles);
    }
    let mut left = shape.size.get();
    let read = |(size, name): (ByteLimit, String)| {
        if !is_file_name(&name) {
            return Err(PackProblem::ForbiddenName);
        }
        let size = ByteLimit::new(size.get().min(left));
        let content = files.read(&folder.join(&name), size)?;
        left = left.saturating_sub(content.len() as u64);
        Ok(PackFile { name, content })
    };
    let files: Result<_, PackProblem> = known.into_iter().map(read).collect();
    Ok(PackContent {
        name: folder.name(),
        files: files?,
    })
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
        manifest: "a.toml",
        endings: &[("toml", ByteLimit::new(8)), ("ftl", ByteLimit::new(8))],
        files: 2,
        size: ByteLimit::new(12),
    };

    fn write(folder: &TestFolder, path: &str, content: &[u8]) {
        let place = folder.location(path);
        fs::create_dir_all(place.as_path().parent().unwrap()).unwrap();
        fs::write(place.as_path(), content).unwrap();
    }

    fn read(folder: &TestFolder) -> Vec<Result<PackContent, PackError>> {
        read_packs(&DiskFileService, &folder.location(""), &SHAPE).unwrap()
    }

    #[test]
    fn a_folder_keeps_the_template_licences() {
        const PROFILE: &str = "profile.theme.toml";
        const SHAPE_WITH_LICENCES: PackShape = PackShape {
            manifest: PROFILE,
            endings: &[("toml", ByteLimit::new(8)), ("txt", ByteLimit::new(8))],
            files: 3,
            size: ByteLimit::new(12),
        };
        let folder = TestFolder::new();
        write(&folder, PROFILE, b"id");
        write(&folder, "LICENSE-MIT", b"MIT");
        write(&folder, "LICENSE-APACHE", b"Apache");
        write(&folder, "LICENSE-other", b"ignored");
        let pack = read_folder(&DiskFileService, &folder.location(""), &SHAPE_WITH_LICENCES)
            .expect("the template fits the three-file limit");
        let files: Vec<_> = pack
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.text().expect("text file")))
            .collect();
        assert_eq!(
            files,
            [
                ("LICENSE-APACHE", "Apache"),
                ("LICENSE-MIT", "MIT"),
                (PROFILE, "id"),
            ]
        );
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
            content: text.as_bytes().to_vec(),
        };
        let expected = [
            ("a", vec![file("a.toml", "")]),
            ("b", vec![file("a.toml", "a"), file("z.ftl", "z")]),
        ];
        let expected = expected.map(|(name, files)| {
            Ok(PackContent {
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
        write(&folder, "much/a.ftl", b"1234567");
        write(&folder, "much/b.ftl", b"1234567");
        write(&folder, "name/a\u{202e}.ftl", b"");
        write(&folder, "whole/a.ftl", b"");
        let problems: Vec<_> = read(&folder)
            .into_iter()
            .map(|pack| pack.err().map(|error| error.problem))
            .collect();
        let expected = [
            Some(PackProblem::File(FileError::TooLarge)),
            Some(PackProblem::TooManyFiles),
            Some(PackProblem::File(FileError::TooLarge)),
            Some(PackProblem::ForbiddenName),
            None,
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
        let expected = PackError {
            name: "256".to_owned(),
            problem: PackProblem::TooManyPacks,
        };
        assert_eq!(packs.last(), Some(&Err(expected)));
    }
}
