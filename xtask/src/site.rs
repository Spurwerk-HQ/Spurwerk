// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask site`: the website at `https://spurwerk.org/` (ADR-0016 rule 4, ADR-0017 rule 5).

mod merge;
mod own_page;
mod specification;

use std::env;
use std::fs::File;
use std::io;
use std::io::Read as _;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use zip::ZipArchive;
use zip::result::ZipError;

use crate::folder;
use crate::folder::FolderError;
use crate::guide;
use crate::guide::GuideError;
use crate::guide::page;
use crate::package::Archive;
use crate::package::ArchiveError;
use crate::release_version::ReleaseVersion;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::site::merge::ChangedSchema;
use crate::site::merge::SiteFiles;
use crate::site::merge::merge;
use crate::site::own_page::Publisher;
use crate::verdict::Verdict;

/// Where the built site lies; Git ignores it.
const SITE_FOLDER: &str = "out/site";
/// Where the part of a release lies; Git ignores it.
const PART_FOLDER: &str = "out/site-part";
const ASSET_FOLDER: &str = "assets";
/// The folder in the archive of a release.
const ARCHIVE_FOLDER: &str = "website";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The variable with the name and the postal address for the legal notice.
const PUBLISHER: &str = "SPWK_SITE_PUBLISHER";
/// The files of the repository that the site shows as they are, and their names there.
const ASSETS: [(&str, &str); 3] = [
    ("docs/site/site.css", "assets/site.css"),
    ("branding/spurwerk-logo-on-light.svg", "assets/logo.svg"),
    ("branding/spurwerk-app-icon.svg", "assets/icon.svg"),
];

/// Why the site could not be built.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SiteError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error(transparent)]
    Guide(#[from] GuideError),
    #[error(transparent)]
    Archive(#[from] ArchiveError),
    #[error(transparent)]
    ChangedSchema(#[from] ChangedSchema),
    #[error("{path} could not be read: {source}")]
    File { path: PathBuf, source: io::Error },
    #[error("{path} could not be unpacked: {source}")]
    Unpack { path: PathBuf, source: ZipError },
    #[error("{path} holds {name}, which does not belong there")]
    Stray { path: PathBuf, name: String },
    #[error("{name} is not JSON: {source}")]
    Json {
        name: String,
        source: serde_json::Error,
    },
    #[error("{0} is not the name of the website part of a release")]
    PartName(String),
    #[error(
        "{PUBLISHER} has to hold the name and the postal address of the publisher, a line each"
    )]
    Publisher,
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

/// Packs what this version publishes: its guide, the specifications and the schemas.
pub(crate) fn build_part(
    repository: &Repository,
    out: &mut impl Write,
) -> Result<Verdict, SiteError> {
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let mut files = specification::files(repository)?;
    for (name, path) in folder::files(&repository.root().join(guide::GUIDE_FOLDER))? {
        files.insert(format!("guide/{VERSION}/{name}"), read(&path)?);
    }
    let mut archive = Archive::new(ARCHIVE_FOLDER);
    for (name, content) in files {
        archive.add(name, content);
    }
    let folder = repository.root().join(PART_FOLDER);
    guide::empty(&folder)?;
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(part_name(VERSION));
    archive.write(&path)?;
    writeln!(out, "{}", path.display())?;
    Ok(Verdict::Passed)
}

/// Builds the whole site from the parts of all releases in the folder `parts` and checks it.
pub(crate) fn build(
    repository: &Repository,
    parts: &Path,
    out: &mut impl Write,
) -> Result<Verdict, SiteError> {
    let publisher = env::var(PUBLISHER).unwrap_or_default();
    let publisher = Publisher::parse(&publisher).ok_or(SiteError::Publisher)?;
    let parts = folder::files(parts)?;
    let parts: Vec<_> = parts
        .iter()
        .map(|(name, path)| Ok((part_version(name)?, unpacked(path)?)))
        .collect::<Result<_, SiteError>>()?;
    let releases: Vec<_> = parts.iter().map(|(version, _)| *version).collect();

    let mut site = merge(parts)?;
    site.extend(own_page::files(repository, publisher, &releases)?);
    for (source, name) in ASSETS {
        site.insert(name.to_owned(), read(&repository.root().join(source))?);
    }
    let target = repository.root().join(SITE_FOLDER);
    guide::empty(&target)?;
    guide::write_assets(repository, &target.join(ASSET_FOLDER))?;
    for (name, content) in &site {
        guide::write(&target.join(name), content)?;
    }

    let (texts, binaries) = guide::read_guide(&target)?;
    let problems = page::problems(&texts, &binaries);
    for problem in &problems {
        writeln!(out, "{problem}")?;
    }
    if !problems.is_empty() {
        return Ok(Verdict::Failed);
    }
    writeln!(out, "{}", target.display())?;
    Ok(Verdict::Passed)
}

/// Checks every page of the built site as [`guide::check_accessibility`] does.
pub(crate) fn check_accessibility(
    repository: &Repository,
    axe: &str,
    browser: &str,
    out: &mut impl Write,
) -> Result<Verdict, SiteError> {
    let site = (repository, SITE_FOLDER);
    Ok(guide::check_accessibility(site, axe, browser, out)?)
}

fn part_name(version: &str) -> String {
    format!("Spurwerk-{version}-website.zip")
}

fn part_version(name: &str) -> Result<ReleaseVersion, SiteError> {
    let version = name
        .strip_prefix("Spurwerk-")
        .and_then(|rest| rest.strip_suffix("-website.zip"));
    let version = version.and_then(ReleaseVersion::parse);
    version.ok_or_else(|| SiteError::PartName(name.to_owned()))
}

/// The files in the archive at `path`.
fn unpacked(path: &Path) -> Result<SiteFiles, SiteError> {
    let at = |source| SiteError::File {
        path: path.to_path_buf(),
        source,
    };
    let in_archive = |source| SiteError::Unpack {
        path: path.to_path_buf(),
        source,
    };
    let mut archive = ZipArchive::new(File::open(path).map_err(at)?).map_err(in_archive)?;
    let mut files = SiteFiles::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).map_err(in_archive)?;
        let name = file.enclosed_name();
        let name = name.map(|name| name.to_string_lossy().replace('\\', "/"));
        let inside = name.as_deref().and_then(|name| {
            let (folder, rest) = name.split_once('/')?;
            (folder == ARCHIVE_FOLDER && is_of_a_release(rest)).then(|| rest.to_owned())
        });
        let inside = inside.ok_or_else(|| SiteError::Stray {
            path: path.to_path_buf(),
            name: name.unwrap_or_default(),
        })?;
        let mut content = Vec::new();
        file.read_to_end(&mut content).map_err(at)?;
        files.insert(inside, content);
    }
    Ok(files)
}

/// Whether a release may publish under the address; the rest belongs to the site itself.
fn is_of_a_release(path: &str) -> bool {
    ["guide/", "schemas/", "spec/"]
        .iter()
        .any(|folder| path.starts_with(folder))
}

fn read(path: &Path) -> Result<Vec<u8>, SiteError> {
    std::fs::read(path).map_err(|source| SiteError::File {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn packed(name: &str) -> Result<SiteFiles, SiteError> {
        let folder = TestFolder::new();
        let path = folder.location("part.zip");
        let mut archive = Archive::new(ARCHIVE_FOLDER);
        archive.add(name, b"text".to_vec());
        archive.write(path.as_path()).unwrap();
        unpacked(path.as_path())
    }

    #[test]
    fn the_name_of_a_part_tells_its_version() {
        let version = part_version(&part_name("1.0.0-alpha.1")).unwrap();
        assert_eq!(version.to_string(), "1.0.0-alpha.1");
        for name in [
            "Spurwerk-1.0.0-x86_64-portable.zip",
            "Spurwerk-x-website.zip",
        ] {
            assert!(part_version(name).is_err(), "{name}");
        }
    }

    #[test]
    fn a_part_holds_only_what_a_release_publishes() {
        let files = packed("spec/index.html").unwrap();
        assert_eq!(files["spec/index.html"], b"text");
        for name in ["index.html", "assets/site.css", "../spec/a.html"] {
            assert!(
                matches!(packed(name), Err(SiteError::Stray { .. })),
                "{name}"
            );
        }
    }
}
