// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask release-notes`: the text of a release (ADR-0035 rule 6).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::changelog;
use crate::folder;
use crate::folder::FolderError;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::verdict::Verdict;

const TEMPLATE: &str = "packaging/release-notes.md";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Files about a package, which are none themselves.
const COMPANIONS: [&str; 4] = [".json", ".txt", ".md", "-website.zip"];
const PRE_RELEASE: &str = "
> This is a pre-release. It keeps its data in a folder of its own, and no other version of Spurwerk
> opens its files.
";

/// Why the release notes could not be written.
#[derive(Debug, thiserror::Error)]
pub(crate) enum NotesError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error("the changelog has no section for {0}")]
    NoSection(&'static str),
    #[error("the folder holds no package")]
    NoPackage,
    #[error("{path} could not be read: {source}")]
    Scan { path: PathBuf, source: io::Error },
    #[error("line {0} of the scan is not a file, the number of reports and that of scanners")]
    ScanLine(usize),
    #[error("the notes could not be written: {0}")]
    Output(#[from] io::Error),
}

/// How many of the scanners report a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scan {
    reports: u32,
    scanners: u32,
}

/// Writes the notes for the packages in `folder`.
///
/// `scan` names the results of the virus scan, one line each with tabs between file, number of
/// reports and number of scanners. A package without a line is shown without a result.
pub(crate) fn run(
    repository: &Repository,
    folder: &Path,
    scan: Option<&Path>,
    out: &mut impl Write,
) -> Result<Verdict, NotesError> {
    let files = folder::files(folder)?.into_iter().map(|(name, _)| name);
    let packages: Vec<_> = files
        .filter(|name| !COMPANIONS.iter().any(|ending| name.ends_with(ending)))
        .collect();
    let scan = scan.map(|path| {
        fs::read_to_string(path).map_err(|source| NotesError::Scan {
            path: path.to_path_buf(),
            source,
        })
    });
    let scans = parse(&scan.transpose()?.unwrap_or_default())?;
    let changelog = repository.read(changelog::CHANGELOG)?;
    let section = changelog::section(&changelog, VERSION).ok_or(NotesError::NoSection(VERSION))?;
    let template = repository.read(TEMPLATE)?;
    let notes = fill(&template, VERSION, section, &packages, &scans)?;
    out.write_all(notes.as_bytes())?;
    Ok(Verdict::Passed)
}

fn fill(
    template: &str,
    version: &str,
    section: &str,
    packages: &[String],
    scans: &BTreeMap<String, Scan>,
) -> Result<String, NotesError> {
    let example = packages.first().ok_or(NotesError::NoPackage)?;
    let is_pre_release = version.contains('-');
    // The changelog comes last, so that nothing in it is taken for a mark of the template.
    Ok(template
        .replace("\r\n", "\n")
        .replace("@VERSION@", version)
        .replace(
            "@PRE_RELEASE@",
            if is_pre_release { PRE_RELEASE } else { "" },
        )
        .replace("@EXAMPLE@", example)
        .replace("@SCAN@", &table(packages, scans))
        .replace("@CHANGELOG@", section.trim()))
}

fn table(packages: &[String], scans: &BTreeMap<String, Scan>) -> String {
    let mut table = "| Package | Result |\n|---|---|".to_owned();
    for package in packages {
        let result = scans.get(package).map_or_else(
            || "No result".to_owned(),
            |Scan { reports, scanners }| format!("Reported by {reports} of {scanners} scanners"),
        );
        let _infallible = write!(table, "\n| `{package}` | {result} |");
    }
    table
}

fn parse(text: &str) -> Result<BTreeMap<String, Scan>, NotesError> {
    let lines = text.lines().zip(1..);
    lines
        .map(|(line, number)| {
            let mut fields = line.split('\t');
            let mut next = || fields.next();
            let (name, reports, scanners) = (next(), next(), next());
            let count = |field: Option<&str>| field.and_then(|field| field.parse().ok());
            let scan = count(reports).zip(count(scanners));
            let scan = scan.map(|(reports, scanners)| Scan { reports, scanners });
            let row = name.map(str::to_owned).zip(scan);
            row.ok_or(NotesError::ScanLine(number))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECTION: &str = "\n### Added\n\n- All of @SCAN@.\n\n";

    fn packages() -> Vec<String> {
        ["Spurwerk-1.0.0-x86_64.msi", "spurwerk_1.0.0_amd64.deb"]
            .map(str::to_owned)
            .to_vec()
    }

    fn notes(version: &str, scan: &str) -> String {
        let template = Repository::of_this_crate().read(TEMPLATE).unwrap();
        fill(
            &template,
            version,
            SECTION,
            &packages(),
            &parse(scan).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn a_missing_result_is_named() {
        let notes = notes("1.0.0", "Spurwerk-1.0.0-x86_64.msi\t1\t72\n");
        assert!(notes.contains("| `Spurwerk-1.0.0-x86_64.msi` | Reported by 1 of 72 scanners |\n"));
        assert!(notes.contains("| `spurwerk_1.0.0_amd64.deb` | No result |\n"));
    }

    #[test]
    fn the_template_is_filled_and_the_changelog_kept() {
        let notes = notes("1.0.0", "");
        assert!(notes.contains("### Added\n\n- All of @SCAN@.\n"));
        assert_eq!(notes.matches('@').count(), 2);
        assert!(notes.contains("Get-FileHash Spurwerk-1.0.0-x86_64.msi\n"));
        assert!(notes.contains("/blob/v1.0.0/LICENSE.md"));
    }

    #[test]
    fn only_a_pre_release_says_that_it_is_one() {
        assert!(notes("1.0.0-beta.1", "").contains("This is a pre-release."));
        assert!(!notes("1.0.0", "").contains("This is a pre-release."));
    }

    #[test]
    fn a_line_without_two_numbers_is_refused() {
        assert!(matches!(
            parse("a\t1\t2\nb\tx\t2"),
            Err(NotesError::ScanLine(2))
        ));
        assert!(matches!(parse("a\t1"), Err(NotesError::ScanLine(1))));
    }
}
