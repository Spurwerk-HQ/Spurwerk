// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening the data root at the start of the program.

use std::fs::DirBuilder;
use std::io;
use std::path::Path;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::exchange;
use crate::exchange::Exchanged;
use crate::exchange::Exchanges;
use crate::kept_data::KeptData;
use crate::layout;
use crate::layout::Content;
use crate::layout::Section;
use crate::lock::Lock;
use crate::program_version::ProgramVersion;

/// The folder this process keeps the user's data in; no other process can open it meanwhile.
#[derive(Debug)]
pub struct DataRoot {
    folder: FileLocation,
    /// The folder with the data of all versions.
    root: FileLocation,
    version: ProgramVersion,
    exchanged: Exchanged,
    _lock: Lock,
}

impl DataRoot {
    /// Opens the part of `root` that belongs to `version`, creating it when it is missing.
    ///
    /// A pre-release uses `pre-releases/<version>/` below `root`, a release `root` itself.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the folder holds other files, is in use, comes from a newer
    /// version or cannot be written, or when an exchange of its data has to be finished first.
    /// Nothing is written into a folder with other files.
    pub fn open(
        files: &dyn FileService,
        root: &FileLocation,
        version: ProgramVersion,
    ) -> Result<Self, DataRootError> {
        let folder = layout::folder_of(root, version);
        for place in [root, &folder] {
            if layout::inspect(place)? == Content::Foreign {
                return Err(DataRootError::new(place, Problem::Foreign));
            }
        }
        create(folder.as_path()).map_err(|error| DataRootError::new(root, error))?;
        let lock = Lock::acquire(&folder)?;
        if layout::has_version_file(&folder) {
            layout::check_schema(files, &folder)?;
        } else {
            layout::write_schema(files, &folder)?;
        }
        let exchanged = exchange::complete(files, &folder)?;
        Ok(Self {
            folder,
            root: root.clone(),
            version,
            exchanged,
            _lock: lock,
        })
    }

    /// What became of an exchange that was due at this start.
    #[must_use]
    pub const fn exchanged(&self) -> Exchanged {
        self.exchanged
    }

    /// What a removal can delete, seen from here.
    #[must_use]
    pub fn kept_data(&self) -> KeptData {
        KeptData::new(&self.root, self.version)
    }

    /// Exchanges whole sections for others at the next start.
    #[must_use]
    pub fn exchanges(&self) -> Exchanges {
        Exchanges::new(self.folder.clone())
    }

    /// The folder for the data of `section`, created when it is missing.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the folder cannot be created.
    pub fn section(&self, section: Section) -> Result<FileLocation, DataRootError> {
        let folder = self.folder.join(section.folder_name());
        create(folder.as_path()).map_err(|error| DataRootError::new(&folder, error))?;
        Ok(folder)
    }
}

/// Creates the folder with its parents, open to the user alone where the platform knows modes.
pub(crate) fn create(folder: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::process;
    use std::process::Command;

    use spwk_ports_platform::api::FileError;
    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;

    const RELEASE: ProgramVersion = ProgramVersion::new("1.2.0");
    const PRE_RELEASE: ProgramVersion = ProgramVersion::new("0.3.0");
    const NEXT_PRE_RELEASE: ProgramVersion = ProgramVersion::new("0.4.0");

    fn open(root: &FileLocation, version: ProgramVersion) -> Result<DataRoot, DataRootError> {
        DataRoot::open(&DiskFileService, root, version)
    }

    fn problem(root: &FileLocation, version: ProgramVersion) -> Problem {
        open(root, version).unwrap_err().problem
    }

    #[test]
    fn a_missing_folder_becomes_a_data_root_with_a_schema_version() {
        let folder = TestFolder::new();
        let root = folder.location("new/Spurwerk");
        drop(open(&root, RELEASE).unwrap());
        let version = fs::read_to_string(root.join("data-root.toml").as_path()).unwrap();
        assert_eq!(version, "schema = 1\n");
        let again = open(&root, RELEASE).unwrap();
        assert_eq!(again.section(Section::Logs), Ok(root.join("logs")));
    }

    #[test]
    fn a_folder_with_other_files_is_refused_and_left_as_it_is() {
        for version in [RELEASE, PRE_RELEASE] {
            let folder = TestFolder::new();
            fs::write(folder.location("letter.txt").as_path(), "Dear …").unwrap();
            let error = open(&folder.location(""), version).unwrap_err();
            assert_eq!(error.problem, Problem::Foreign);
            assert_eq!(error.folder, folder.location(""));
            assert_eq!(folder.names().unwrap(), ["letter.txt"]);
        }
    }

    #[test]
    fn a_file_in_place_of_the_folder_is_refused() {
        let folder = TestFolder::new();
        fs::write(folder.location("Spurwerk").as_path(), "").unwrap();
        assert_eq!(
            problem(&folder.location("Spurwerk"), RELEASE),
            Problem::Foreign
        );
    }

    #[test]
    fn a_folder_with_foreign_pre_releases_is_refused() {
        let folder = TestFolder::new();
        fs::create_dir_all(folder.location("pre-releases/album").as_path()).unwrap();
        fs::write(folder.location("pre-releases/album/1.flac").as_path(), "").unwrap();
        assert_eq!(problem(&folder.location(""), PRE_RELEASE), Problem::Foreign);
    }

    #[test]
    fn every_pre_release_has_its_own_folder() {
        let folder = TestFolder::new();
        let root = folder.location("");
        let first = open(&root, PRE_RELEASE).unwrap();
        let settings = first.section(Section::Settings).unwrap();
        assert_eq!(
            settings,
            root.join("pre-releases").join("0.3.0").join("settings")
        );
        fs::write(settings.join("a").as_path(), "first").unwrap();
        let next = open(&root, NEXT_PRE_RELEASE).unwrap();
        let next = next.section(Section::Settings).unwrap();
        assert!(!next.join("a").as_path().exists());
        let release = open(&root, RELEASE).unwrap();
        let release = release.section(Section::Settings).unwrap();
        assert!(!release.join("a").as_path().exists());
        assert_eq!(fs::read(settings.join("a").as_path()).unwrap(), b"first");
    }

    #[test]
    fn a_second_start_finds_the_folder_in_use() {
        let folder = TestFolder::new();
        let first = open(&folder.location("one"), RELEASE).unwrap();
        assert_eq!(problem(&folder.location("one"), RELEASE), Problem::InUse);
        open(&folder.location("two"), RELEASE).unwrap();
        drop(first);
        open(&folder.location("one"), RELEASE).unwrap();
    }

    #[test]
    fn a_crash_releases_the_lock() {
        const CRASH_ROOT: &str = "SPWK_TEST_CRASH_ROOT";
        if let Some(root) = env::var_os(CRASH_ROOT) {
            let _open = open(&FileLocation::new(root.into()), RELEASE).unwrap();
            process::abort();
        }
        let folder = TestFolder::new();
        let status = Command::new(env::current_exe().unwrap())
            .arg("a_crash_releases_the_lock")
            .env(CRASH_ROOT, folder.path())
            .status()
            .unwrap();
        assert!(!status.success(), "the child process has to crash");
        assert_eq!(
            folder.names().unwrap(),
            ["data-root.lock", "data-root.toml"]
        );
        open(&folder.location(""), RELEASE).unwrap();
    }

    #[test]
    fn a_layout_of_a_newer_version_is_not_touched() {
        let folder = TestFolder::new();
        let file = folder.location("data-root.toml");
        fs::write(file.as_path(), "schema = 2\nnew = true\n").unwrap();
        assert_eq!(problem(&folder.location(""), RELEASE), Problem::Newer);
        fs::write(file.as_path(), "schema").unwrap();
        assert_eq!(problem(&folder.location(""), RELEASE), Problem::Damaged);
    }

    #[test]
    fn a_version_file_beyond_its_limits_is_not_read() {
        /// The largest version file in bytes.
        const LARGEST: usize = 4096;
        let folder = TestFolder::new();
        let too_deep = "[".repeat(MAX_TOML_DEPTH + 1);
        let too_large = "x".repeat(LARGEST);
        for (more, expected) in [
            (
                format!("more = {too_deep}{}", too_deep.replace('[', "]")),
                Problem::Damaged,
            ),
            (format!("#{too_large}"), FileError::TooLarge.into()),
        ] {
            let text = format!("schema = 1\n{more}\n");
            fs::write(folder.location("data-root.toml").as_path(), text).unwrap();
            assert_eq!(problem(&folder.location(""), RELEASE), expected);
        }
    }

    #[test]
    fn a_first_start_that_crashed_does_not_block_the_next() {
        let folder = TestFolder::new();
        fs::write(folder.location("data-root.lock").as_path(), "").unwrap();
        fs::write(folder.location("data-root.toml.7-0.tmp").as_path(), "sch").unwrap();
        open(&folder.location(""), RELEASE).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_created_is_reported() {
        let folder = TestFolder::new();
        fs::write(folder.location("file").as_path(), "").unwrap();
        let error = open(&folder.location("file/Spurwerk"), RELEASE).unwrap_err();
        assert!(matches!(error.problem, Problem::File(_)));
    }
}
