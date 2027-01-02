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
use crate::pack::ending;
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
    let mut allowance = Allowance::new(shape);
    let read = |(index, name): (usize, String)| {
        let read = if index < MAX_PACKS {
            read_within(files, &folder.join(&name), shape, &mut allowance)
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
    read_within(files, folder, shape, &mut Allowance::new(shape))
}

/// What may still be read of each group of files that [`PackShape::sums`] limits.
struct Allowance(Vec<(&'static [&'static str], u64)>);

impl Allowance {
    fn new(shape: &PackShape) -> Self {
        let sums = shape.sums.iter();
        Self(sums.map(|(endings, size)| (*endings, size.get())).collect())
    }

    /// What is left for the file called `name`, or `None` if no group holds it.
    fn left_for(&mut self, name: &str) -> Option<&mut u64> {
        let ending = ending(name)?;
        let group = self.0.iter_mut().find(|(group, _)| group.contains(&ending));
        group.map(|(_, left)| left)
    }
}

/// Reads the pack in `folder` and takes the size of its files from `allowance`.
fn read_within(
    files: &dyn FileService,
    folder: &FileLocation,
    shape: &PackShape,
    allowance: &mut Allowance,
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
        let size = size.get().min(left);
        let mut unlimited = u64::MAX;
        let left_for_all = allowance.left_for(&name).unwrap_or(&mut unlimited);
        let limit = ByteLimit::new(size.min(*left_for_all));
        let content = match files.read(&folder.join(&name), limit) {
            Err(FileError::TooLarge) if *left_for_all < size => {
                return Err(PackProblem::TooMuchTogether);
            }
            read => read?,
        };
        let length = content.len() as u64;
        left = left.saturating_sub(length);
        *left_for_all = left_for_all.saturating_sub(length);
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
        sums: &[
            (&["toml"], ByteLimit::new(9)),
            (&["ftl"], ByteLimit::new(20)),
        ],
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
            sums: &[],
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

    /// A refused pack counts too, because its files were read.
    #[test]
    fn the_files_of_a_group_have_a_largest_size_in_all_packs() {
        let folder = TestFolder::new();
        write(&folder, "a/a.ftl", b"12345678");
        write(&folder, "b/a.ftl", b"1234567");
        write(&folder, "b/b.ftl", b"12345");
        write(&folder, "c/a.ftl", b"1");
        write(&folder, "d/a.toml", b"12345678");
        write(&folder, "e/a.ftl", b"");
        write(&folder, "e/a.toml", b"1");
        write(&folder, "f/a.toml", b"1");
        write(&folder, "g/a.ftl", b"123456789");
        let problems = read(&folder).into_iter();
        let problems: Vec<_> = problems
            .map(|pack| pack.err().map(|error| error.problem))
            .collect();
        let expected = [
            None,
            None,
            Some(PackProblem::TooMuchTogether),
            None,
            None,
            Some(PackProblem::TooMuchTogether),
            Some(PackProblem::TooMuchTogether),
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
