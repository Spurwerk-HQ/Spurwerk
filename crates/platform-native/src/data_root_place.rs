// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which folder becomes the data root (04 §8.1, ADR-0015 rules 1 and 4).

use std::env;
use std::fs;
use std::path;
use std::path::Path;
use std::path::PathBuf;

use spwk_ports_platform::api::DataRootPlace;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::LocateError;

use crate::default_folder;

const VARIABLE: &str = "SPWK_DATA_ROOT";
const PORTABLE_MARKER: &str = "spurwerk.portable";
const PORTABLE_FOLDER: &str = "spurwerk-data";

/// Names the data root: the folder `option` of the command line, the variable `SPWK_DATA_ROOT`, the
/// folder beside the portable marker or the platform's default, in this order.
///
/// Reads only the surroundings of the program and creates nothing.
///
/// # Errors
///
/// Returns [`LocateError`] when the given path is unusable or the platform names no folder.
pub fn locate_data_root(option: Option<&Path>) -> Result<DataRootPlace, LocateError> {
    let variable = env::var_os(VARIABLE).filter(|value| !value.is_empty());
    let chosen = option
        .map(Path::to_path_buf)
        .or(variable.map(PathBuf::from));
    let portable = program_folder().and_then(|folder| portable_folder(&folder));
    let installed = portable.map_or_else(default_folder::find, Ok);
    choose(chosen, installed)
}

/// Prefers the folder the user chose to that of the installation.
fn choose(
    chosen: Option<PathBuf>,
    installed: Result<PathBuf, LocateError>,
) -> Result<DataRootPlace, LocateError> {
    let Some(chosen) = chosen else {
        return Ok(DataRootPlace {
            folder: FileLocation::new(installed?),
            replaced: None,
        });
    };
    let Ok(chosen) = path::absolute(chosen) else {
        return Err(LocateError::InvalidPath);
    };
    Ok(DataRootPlace {
        folder: FileLocation::new(chosen),
        replaced: installed.ok().map(FileLocation::new),
    })
}

/// The data folder beside the marker of the portable version, if there is one.
fn portable_folder(program_folder: &Path) -> Option<PathBuf> {
    let is_portable = program_folder.join(PORTABLE_MARKER).is_file();
    is_portable.then(|| program_folder.join(PORTABLE_FOLDER))
}

/// The folder in which a portable version has its marker; macOS has no portable version.
fn program_folder() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return None;
    }
    let program = env::current_exe().ok()?;
    let image = env::var_os("APPIMAGE").map(PathBuf::from);
    let mounted = env::var_os("APPDIR").and_then(|folder| fs::canonicalize(folder).ok());
    let file = match (image, mounted) {
        (Some(image), Some(mounted)) if cfg!(target_os = "linux") => {
            file_beside_marker(program, image, &mounted)
        }
        _ => program,
    };
    file.parent().map(Path::to_path_buf)
}

/// The file `image`, but only for a program that runs from inside it: other programs inherit the
/// variables when an `AppImage` starts them.
fn file_beside_marker(program: PathBuf, image: PathBuf, mounted: &Path) -> PathBuf {
    if program.starts_with(mounted) {
        image
    } else {
        program
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn absolute(name: &str) -> PathBuf {
        path::absolute(name).unwrap()
    }

    #[test]
    fn the_folder_of_the_user_beats_that_of_the_installation() {
        let place = choose(Some(absolute("chosen")), Ok(absolute("installed"))).unwrap();
        assert_eq!(place.folder, FileLocation::new(absolute("chosen")));
        assert_eq!(
            place.replaced,
            Some(FileLocation::new(absolute("installed")))
        );
    }

    #[test]
    fn a_relative_folder_is_completed() {
        let place = choose(Some("chosen".into()), Err(LocateError::NoDefault)).unwrap();
        assert_eq!(place.folder, FileLocation::new(absolute("chosen")));
        assert_eq!(place.replaced, None);
    }

    #[test]
    fn an_empty_path_is_refused() {
        let place = choose(Some(PathBuf::new()), Ok(absolute("installed")));
        assert_eq!(place, Err(LocateError::InvalidPath));
    }

    #[test]
    fn without_a_choice_the_installation_decides() {
        let place = choose(None, Ok(absolute("installed"))).unwrap();
        assert_eq!(place.folder, FileLocation::new(absolute("installed")));
        assert_eq!(place.replaced, None);
        assert_eq!(
            choose(None, Err(LocateError::NoDefault)),
            Err(LocateError::NoDefault)
        );
    }

    #[test]
    fn only_the_marker_makes_a_version_portable() {
        let folder = TestFolder::new();
        let program_folder = folder.path();
        assert_eq!(portable_folder(program_folder), None);
        fs::write(program_folder.join("spurwerk.portable"), "ignored").unwrap();
        let expected = program_folder.join("spurwerk-data");
        assert_eq!(portable_folder(program_folder), Some(expected));
    }

    #[test]
    fn an_appimage_counts_only_for_the_program_inside_it() {
        let image = PathBuf::from("/media/Spurwerk.AppImage");
        let mounted = Path::new("/tmp/.mount_Spurwerk");
        let inside = mounted.join("usr/bin/spurwerk");
        let outside = PathBuf::from("/usr/bin/spurwerk");
        assert_eq!(file_beside_marker(inside, image.clone(), mounted), image);
        assert_eq!(file_beside_marker(outside.clone(), image, mounted), outside);
    }
}
