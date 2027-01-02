// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask compare`: whether two builds of a release gave the same bytes (R-SEC-12).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::io::Cursor;
use std::io::Read as _;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use zip::ZipArchive;
use zip::result::ZipError;

use crate::folder;
use crate::folder::FolderError;
use crate::verdict::Verdict;

/// Files by their name, with `/` between folders.
type Contents = BTreeMap<String, Vec<u8>>;

/// Why two builds could not be compared.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ComparisonError {
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error("{path} could not be read: {source}")]
    File { path: PathBuf, source: io::Error },
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

/// Compares every file below the folders `first` and `second` and names those that differ.
pub(crate) fn run(
    first: &str,
    second: &str,
    out: &mut impl Write,
) -> Result<Verdict, ComparisonError> {
    let first = contents(Path::new(first))?;
    let problems = problems(&first, &contents(Path::new(second))?);
    for problem in &problems {
        writeln!(out, "{problem}")?;
    }
    if !problems.is_empty() {
        return Ok(Verdict::Failed);
    }
    for name in first.keys() {
        writeln!(out, "{name}: identical")?;
    }
    Ok(Verdict::Passed)
}

fn contents(folder: &Path) -> Result<Contents, ComparisonError> {
    folder::files(folder)?
        .into_iter()
        .map(|(name, path)| match fs::read(&path) {
            Ok(content) => Ok((name, content)),
            Err(source) => Err(ComparisonError::File { path, source }),
        })
        .collect()
}

/// An empty build proves nothing and is a problem too.
fn problems(first: &Contents, second: &Contents) -> Vec<String> {
    if first.is_empty() && second.is_empty() {
        return vec!["there is no file to compare".to_owned()];
    }
    differences(first, second)
        .into_iter()
        .flat_map(|difference| match difference {
            Difference::Missing { name, build } => {
                vec![format!("{name}: missing in the {build} build")]
            }
            Difference::Content { name, builds } => {
                let inside = inside(builds);
                if inside.is_empty() {
                    vec![format!("{name}: the builds differ")]
                } else {
                    let inside = inside.iter();
                    inside
                        .map(|file| format!("{name}: the builds differ in {file}"))
                        .collect()
                }
            }
        })
        .collect()
}

#[derive(Debug)]
enum Difference<'files> {
    Missing {
        name: &'files str,
        build: &'static str,
    },
    Content {
        name: &'files str,
        builds: [&'files [u8]; 2],
    },
}

impl<'files> Difference<'files> {
    const fn name(&self) -> &'files str {
        match self {
            Self::Missing { name, .. } | Self::Content { name, .. } => name,
        }
    }
}

fn differences<'files>(
    first: &'files Contents,
    second: &'files Contents,
) -> Vec<Difference<'files>> {
    let names: BTreeSet<&String> = first.keys().chain(second.keys()).collect();
    names
        .into_iter()
        .filter_map(|name| match (first.get(name), second.get(name)) {
            (Some(first), Some(second)) if first == second => None,
            (Some(first), Some(second)) => Some(Difference::Content {
                name,
                builds: [first, second],
            }),
            (first, _) => Some(Difference::Missing {
                name,
                build: if first.is_none() { "first" } else { "second" },
            }),
        })
        .collect()
}

/// The names of the packed files that differ; none when a build is no ZIP archive or only the way
/// of packing differs.
fn inside(builds: [&[u8]; 2]) -> Vec<String> {
    let [Ok(first), Ok(second)] = builds.map(unpacked) else {
        return Vec::new();
    };
    differences(&first, &second)
        .iter()
        .map(|difference| difference.name().to_owned())
        .collect()
}

fn unpacked(archive: &[u8]) -> Result<Contents, ZipError> {
    let mut archive = ZipArchive::new(Cursor::new(archive))?;
    let mut contents = Contents::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let mut content = Vec::new();
        file.read_to_end(&mut content)?;
        contents.insert(file.name()?.into_owned(), content);
    }
    Ok(contents)
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use crate::package::Archive;

    use super::*;

    fn build(files: &[(&str, &[u8])]) -> Contents {
        let files = files.iter();
        files
            .map(|(name, content)| ((*name).to_owned(), content.to_vec()))
            .collect()
    }

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let folder = TestFolder::new();
        let path = folder.location("a.zip");
        let mut archive = Archive::new("Program");
        for (name, content) in files {
            archive.add(*name, content.to_vec());
        }
        archive.write(path.as_path()).unwrap();
        fs::read(path.as_path()).unwrap()
    }

    #[test]
    fn the_same_files_have_no_problem() {
        let files = build(&[("a.zip", b"1"), ("sbom/a.json", b"2")]);
        assert_eq!(problems(&files, &files), Vec::<String>::new());
    }

    #[test]
    fn names_what_differs_and_what_is_missing() {
        let first = build(&[("a", b"1"), ("b", b"1"), ("c", b"1")]);
        let second = build(&[("b", b"2"), ("c", b"1"), ("d", b"1")]);
        assert_eq!(
            problems(&first, &second),
            [
                "a: missing in the second build",
                "b: the builds differ",
                "d: missing in the first build",
            ]
        );
    }

    #[test]
    fn names_the_file_in_an_archive() {
        let first = zip(&[("guide/a.html", b"1"), ("program.exe", b"1")]);
        let second = zip(&[("guide/a.html", b"1"), ("program.exe", b"2")]);
        assert_eq!(
            problems(&build(&[("p.zip", &first)]), &build(&[("p.zip", &second)])),
            ["p.zip: the builds differ in Program/program.exe"]
        );
    }

    #[test]
    fn names_an_archive_that_is_only_packed_otherwise() {
        let first = zip(&[("a", b"1"), ("b", b"1")]);
        let second = zip(&[("b", b"1"), ("a", b"1")]);
        assert_eq!(
            problems(&build(&[("p.zip", &first)]), &build(&[("p.zip", &second)])),
            ["p.zip: the builds differ"]
        );
    }

    #[test]
    fn nothing_to_compare_is_a_problem() {
        assert_eq!(
            problems(&Contents::new(), &Contents::new()),
            ["there is no file to compare"]
        );
    }
}
