// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks and maintenance commands of the Spurwerk repository.

mod changelog;
mod changelog_fragment;
mod check;
mod code;
mod comparison;
mod contribution;
mod date;
mod finding;
mod folder;
mod fuzz;
mod guide;
mod markdown;
mod package;
mod release_notes;
mod release_tag;
mod release_version;
mod repository;
mod site;
mod verdict;
mod workspace;
mod yaml;

use std::env;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use crate::changelog::ChangelogError;
use crate::comparison::ComparisonError;
use crate::contribution::ContributionError;
use crate::fuzz::FuzzError;
use crate::guide::GuideError;
use crate::package::PackageError;
use crate::release_notes::NotesError;
use crate::repository::Repository;
use crate::site::SiteError;
use crate::verdict::Verdict;

/// Why a command could not do its work.
#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Changelog(#[from] ChangelogError),
    #[error(transparent)]
    Comparison(#[from] ComparisonError),
    #[error(transparent)]
    Contribution(#[from] ContributionError),
    #[error(transparent)]
    Fuzz(#[from] FuzzError),
    #[error(transparent)]
    Guide(#[from] GuideError),
    #[error(transparent)]
    Notes(#[from] NotesError),
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Site(#[from] SiteError),
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

const USAGE: &str = "usage: cargo xtask <command>

  changelog <version>    fold the fragments of changelog.d into CHANGELOG.md for a release
  check                  run every check of the repository
  compare <first> <second>
                         compare the packages of two builds, each in a folder, and name what
                         differs
  contributions <range>  check the DCO sign-off and the CLA signature of every commit in the
                         range, such as origin/main..HEAD
  fuzz list [range]      name the fuzz targets, or those that the commits of the range, such as
                         origin/main...HEAD, can break
  fuzz run <target> <seconds>
                         run a fuzz target; needs Linux on x86-64 and cargo-fuzz
  guide build            build the user guide in every language and check it; needs mdbook and
                         mdbook-i18n-helpers
  guide check <axe-core> <browser>
                         check the built guide with the given script of axe-core in a Chromium
  guide update           bring the texts in the German PO file in line with the pages
  package appimage       build what the AppImage holds, for `appimagetool`; needs what
                         `package deb` needs
  package deb            build what the DEB package holds, for `dpkg-deb`; needs Linux, readelf,
                         gzip and what `guide build` needs
  package flatpak        build what the Flatpak holds, for `flatpak-builder`; needs what
                         `package deb` needs
  package macos-app      build the app for macOS; needs macOS on Apple Silicon and what
                         `guide build` needs
  package msi <folder>   build the installer for the architecture of this computer and two more for
                         the checks; needs Windows, WiX with its UI extension, the folder with the
                         WiX files of msi-path-guard and what `guide build` needs
  package portable       build the portable version for the architecture of this computer; needs
                         Windows and what `guide build` needs
  package rpm            build what the RPM package holds, for `rpmbuild`; needs what
                         `package deb` needs
  package seal-flatpak <file>
                         give the bundle of the Flatpak the time of the source
  package try-msi <foreign>
                         install, update and remove the built installers; runs only on GitHub's own
                         runners; <foreign> is the installer for the other architecture
  package try <file>     unpack a portable version, start its programs and check what they write
  release-notes <folder> [scan]
                         print the release notes for the packages in the folder, with the results
                         of the virus scan
  release-tag <tag>      check that the tag matches the version of the workspace
  sbom <folder>          write the list of parts of every package in the folder beside it; needs
                         cargo-cyclonedx
  site build <folder>    build the website from the parts of all releases in the folder and check
                         it; SPWK_SITE_PUBLISHER holds the name and the address for its legal notice
  site check <axe-core> <browser>
                         check the built website as `guide check` checks the guide
  site part              pack what this version publishes on the website; needs what `guide build`
                         needs";

fn main() -> io::Result<ExitCode> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments, &mut io::stdout()) {
        Ok(Verdict::Passed) => Ok(ExitCode::SUCCESS),
        Ok(Verdict::Failed) => Ok(ExitCode::FAILURE),
        Err(error) => {
            writeln!(io::stderr(), "{error}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

fn run(arguments: &[&str], out: &mut impl Write) -> Result<Verdict, CommandError> {
    let repository = Repository::of_this_crate();
    match arguments {
        ["changelog", version] => Ok(changelog::run(&repository, version, out)?),
        ["check"] => Ok(check::run(&repository, out)?),
        ["compare", first, second] => Ok(comparison::run(first, second, out)?),
        ["contributions", range] => Ok(contribution::run(&repository, range, out)?),
        ["fuzz", "list"] => Ok(fuzz::list(&repository, None, out)?),
        ["fuzz", "list", range] => Ok(fuzz::list(&repository, Some(range), out)?),
        ["fuzz", "run", target, seconds] => Ok(fuzz::run(&repository, target, seconds)?),
        ["guide", "build"] => Ok(guide::build(&repository, out)?),
        ["guide", "check", axe, browser] => {
            let built = (&repository, guide::GUIDE_FOLDER);
            Ok(guide::check_accessibility(built, axe, browser, out)?)
        }
        ["guide", "update"] => Ok(guide::update(&repository)?),
        ["package", "appimage"] => Ok(package::build_appimage(&repository, out)?),
        ["package", "deb"] => Ok(package::build_deb(&repository, out)?),
        ["package", "macos-app"] => Ok(package::build_macos_app(&repository, out)?),
        ["package", "flatpak"] => Ok(package::build_flatpak(&repository, out)?),
        ["package", "seal-flatpak", file] => {
            Ok(package::seal_flatpak(&repository, Path::new(file))?)
        }
        ["package", "msi", folder] => Ok(package::build_msi(&repository, Path::new(folder), out)?),
        ["package", "portable"] => Ok(package::build_portable(&repository, out)?),
        ["package", "rpm"] => Ok(package::build_rpm(&repository, out)?),
        ["package", "try-msi", foreign] => {
            Ok(package::try_msi(&repository, Path::new(foreign), out)?)
        }
        ["package", "try", file] => Ok(package::try_portable(file, out)?),
        ["sbom", folder] => Ok(package::write_sboms(&repository, Path::new(folder), out)?),
        ["release-notes", folder] => Ok(release_notes::run(
            &repository,
            Path::new(folder),
            None,
            out,
        )?),
        ["release-notes", folder, scan] => {
            let scan = Some(Path::new(scan));
            Ok(release_notes::run(
                &repository,
                Path::new(folder),
                scan,
                out,
            )?)
        }
        ["release-tag", tag] => Ok(release_tag::check(tag, out)?),
        ["site", "build", parts] => Ok(site::build(&repository, Path::new(parts), out)?),
        ["site", "check", axe, browser] => {
            Ok(site::check_accessibility(&repository, axe, browser, out)?)
        }
        ["site", "part"] => Ok(site::build_part(&repository, out)?),
        _ => {
            writeln!(out, "{USAGE}")?;
            Ok(Verdict::Failed)
        }
    }
}
