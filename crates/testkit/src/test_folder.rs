// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Real files for tests of code that looks into folders itself.

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::WriteContent;

static NEXT_FOLDER: AtomicU32 = AtomicU32::new(0);

/// An empty folder for one test, removed when the test ends.
#[derive(Debug)]
pub struct TestFolder(PathBuf);

impl TestFolder {
    /// Creates the folder among the temporary files.
    ///
    /// # Panics
    ///
    /// Panics when the folder cannot be created, which fails the test.
    #[must_use]
    #[expect(clippy::expect_used, reason = "a test cannot go on without its folder")]
    #[expect(clippy::new_without_default, reason = "every call creates a folder")]
    pub fn new() -> Self {
        let number = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let name = format!("spwk-test-{}-{number}", process::id());
        let folder = env::temp_dir().join(name);
        fs::create_dir(&folder).expect("a test needs a new folder");
        Self(folder)
    }

    /// The path of the folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The place of `name` in the folder.
    #[must_use]
    pub fn location(&self, name: &str) -> FileLocation {
        FileLocation::new(self.0.join(name))
    }

    /// The names of everything in the folder, sorted.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when the folder cannot be read.
    pub fn names(&self) -> std::io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.0)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // What a failed test left behind in use stays among the temporary files.
        let _removed = fs::remove_dir_all(&self.0);
    }
}

/// A plain file service on the disk, without the care for crashes of the real one.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiskFileService;

impl FileService for DiskFileService {
    fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
        let content = fs::read(file.as_path())?;
        if u64::try_from(content.len()).is_ok_and(|length| length <= limit.get()) {
            Ok(content)
        } else {
            Err(FileError::TooLarge)
        }
    }

    fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
        let mut content = Vec::new();
        write(&mut content)?;
        Ok(fs::write(file.as_path(), content)?)
    }

    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
        one == other && one.as_path().is_file()
    }

    fn find(&self, place: &FileLocation) -> Result<Place, FileError> {
        let path = place.as_path();
        if path.is_dir() {
            Ok(Place::Folder)
        } else if path.is_file() {
            Ok(Place::File)
        } else if path.parent().is_some_and(Path::is_dir) {
            Ok(Place::Free)
        } else {
            Err(FileError::NotFound)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_service_contract::FileServiceFixture;
    use crate::file_service_contract::check_file_service;

    impl FileServiceFixture for TestFolder {
        fn service(&self) -> &dyn FileService {
            &DiskFileService
        }

        fn location(&self, name: &str) -> FileLocation {
            self.location(name)
        }

        fn file_count(&self) -> usize {
            self.names().unwrap().len()
        }
    }

    #[test]
    fn meets_the_contract_of_the_file_service() {
        assert_eq!(check_file_service(TestFolder::new), Ok(()));
    }
}
