// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of data roots the user chose instead of the installation's (ADR-0015 rule 1).

use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::layout;
use crate::program_version::ProgramVersion;
use crate::toml_file;

const FILE: &str = "overrides.toml";
const LIMIT: ByteLimit = ByteLimit::new(1024 * 1024);
const SCHEMA: u32 = 1;

/// The content of the list.
#[derive(Deserialize, Serialize)]
struct OverrideList {
    schema: u32,
    folders: Vec<PathBuf>,
}

/// Adds `chosen` to the list in the installation's data root `replaced`, so that a removal can offer
/// it, and drops the folders that are gone. Does nothing when `replaced` has never been used.
///
/// # Errors
///
/// Returns [`DataRootError`] when the list cannot be read or written; a damaged list stays as it is.
pub fn record_override(
    files: &dyn FileService,
    replaced: &FileLocation,
    chosen: &FileLocation,
    version: ProgramVersion,
) -> Result<(), DataRootError> {
    let home = layout::folder_of(replaced, version);
    if !layout::has_version_file(&home) {
        return Ok(());
    }
    let file = home.join(FILE);
    let fail = |problem| DataRootError::new(&home, problem);
    let old = read(files, &home)?;

    let chosen = chosen.as_path();
    let is_kept = |folder: &PathBuf| folder != chosen && folder.is_dir();
    let mut folders: Vec<PathBuf> = old
        .iter()
        .filter(|folder| is_kept(folder))
        .cloned()
        .collect();
    folders.push(chosen.to_path_buf());
    if folders == old {
        return Ok(());
    }
    let list = OverrideList {
        schema: SCHEMA,
        folders,
    };
    // TOML is UTF-8, so a path that is not cannot be listed.
    let Ok(text) = toml::to_string(&list) else {
        return Err(fail(Problem::File(FileError::Platform(
            std::io::ErrorKind::InvalidFilename,
        ))));
    };
    files
        .save(&file, &mut |out| out.write_all(text.as_bytes()))
        .map_err(|error| fail(error.into()))
}

/// The folders that the list in `home` names, among them those that are gone.
pub(crate) fn read(
    files: &dyn FileService,
    home: &FileLocation,
) -> Result<Vec<PathBuf>, DataRootError> {
    let fail = |problem| DataRootError::new(home, problem);
    match files.read(&home.join(FILE), LIMIT) {
        Ok(content) => parse(&content).map_err(fail),
        Err(FileError::NotFound) => Ok(Vec::new()),
        Err(error) => Err(fail(error.into())),
    }
}

fn parse(content: &[u8]) -> Result<Vec<PathBuf>, Problem> {
    let list: OverrideList = toml_file::parse(content)?;
    if list.schema > SCHEMA {
        return Err(Problem::Newer);
    }
    Ok(list.folders)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use crate::data_root::DataRoot;

    use super::*;

    const RELEASE: ProgramVersion = ProgramVersion::new("1.0.0");

    fn record(folder: &TestFolder, chosen: &str) -> Result<(), DataRootError> {
        let chosen = folder.location(chosen);
        fs::create_dir_all(chosen.as_path()).unwrap();
        record_override(&DiskFileService, &folder.location("home"), &chosen, RELEASE)
    }

    fn listed(folder: &TestFolder) -> Vec<PathBuf> {
        let content = fs::read(folder.location("home/overrides.toml").as_path());
        parse(&content.unwrap()).unwrap()
    }

    #[test]
    fn the_list_holds_each_existing_folder_once() {
        let folder = TestFolder::new();
        drop(DataRoot::open(&DiskFileService, &folder.location("home"), RELEASE).unwrap());
        for chosen in ["a", "b", "a"] {
            record(&folder, chosen).unwrap();
        }
        let expected = ["b", "a"].map(|name| folder.path().join(name));
        assert_eq!(listed(&folder), expected);
        fs::remove_dir(folder.path().join("b")).unwrap();
        record(&folder, "a").unwrap();
        assert_eq!(listed(&folder), [folder.path().join("a")]);
    }

    #[test]
    fn an_unused_installation_gets_no_data_root() {
        let folder = TestFolder::new();
        record(&folder, "a").unwrap();
        assert_eq!(folder.names().unwrap(), ["a"]);
    }

    #[test]
    fn a_damaged_list_stays_as_it_is() {
        let folder = TestFolder::new();
        drop(DataRoot::open(&DiskFileService, &folder.location("home"), RELEASE).unwrap());
        let file = folder.location("home/overrides.toml");
        fs::write(file.as_path(), "folders = 1").unwrap();
        assert_eq!(record(&folder, "a").unwrap_err().problem, Problem::Damaged);
        assert_eq!(fs::read_to_string(file.as_path()).unwrap(), "folders = 1");
    }

    #[test]
    fn a_list_beyond_its_limits_is_not_read() {
        let folder = TestFolder::new();
        drop(DataRoot::open(&DiskFileService, &folder.location("home"), RELEASE).unwrap());
        let file = folder.location("home/overrides.toml");
        let list = "schema = 1\nfolders = []\n";
        let largest = usize::try_from(LIMIT.get()).unwrap();
        let padding = |size: usize| format!("{list}#{}", "x".repeat(size - list.len() - 1));
        let nested =
            |depth: usize| format!("{list}more = {}{}", "[".repeat(depth), "]".repeat(depth));
        for (text, expected) in [
            (padding(largest), None),
            (padding(largest + 1), Some(FileError::TooLarge.into())),
            (nested(MAX_TOML_DEPTH), None),
            (nested(MAX_TOML_DEPTH + 1), Some(Problem::Damaged)),
        ] {
            fs::write(file.as_path(), text).unwrap();
            assert_eq!(
                record(&folder, "a").err().map(|error| error.problem),
                expected
            );
        }
    }
}
