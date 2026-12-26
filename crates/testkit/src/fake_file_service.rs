// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Files in memory, for tests of code that uses the file service.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::MutexGuard;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::WriteContent;

/// One folder whose files exist only in memory.
#[derive(Debug, Default)]
pub struct FakeFileService {
    files: Mutex<BTreeMap<FileLocation, Vec<u8>>>,
}

impl FakeFileService {
    /// The place of `name` in the folder.
    #[must_use]
    pub fn location(name: &str) -> FileLocation {
        FileLocation::new(PathBuf::from(name))
    }

    /// How many files the folder holds.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.files().len()
    }

    #[expect(
        clippy::expect_used,
        reason = "a folder that broke has to fail the test"
    )]
    fn files(&self) -> MutexGuard<'_, BTreeMap<FileLocation, Vec<u8>>> {
        self.files.lock().expect("no thread panics with it")
    }
}

impl FileService for FakeFileService {
    fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
        let files = self.files();
        let content = files.get(file).ok_or(FileError::NotFound)?;
        if u64::try_from(content.len()).is_ok_and(|length| length <= limit.get()) {
            Ok(content.clone())
        } else {
            Err(FileError::TooLarge)
        }
    }

    fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
        if is_in_a_missing_folder(file) {
            return Err(FileError::NotFound);
        }
        let mut content = Vec::new();
        write(&mut content)?;
        self.files().insert(file.clone(), content);
        Ok(())
    }

    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
        one == other && self.files().contains_key(one)
    }

    fn find(&self, place: &FileLocation) -> Result<Place, FileError> {
        let path = place.as_path();
        if self.files().contains_key(place) {
            Ok(Place::File)
        } else if path.components().next().is_none() {
            Ok(Place::Folder)
        } else if is_in_a_missing_folder(place) {
            Err(FileError::NotFound)
        } else {
            Ok(Place::Free)
        }
    }
}

/// Whether `file` is not in the one folder that there is.
fn is_in_a_missing_folder(file: &FileLocation) -> bool {
    let folder = file.as_path().parent();
    folder.is_none_or(|folder| folder.components().next().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_service_contract::FileServiceFixture;
    use crate::file_service_contract::check_file_service;

    impl FileServiceFixture for FakeFileService {
        fn service(&self) -> &dyn FileService {
            self
        }

        fn location(&self, name: &str) -> FileLocation {
            Self::location(name)
        }

        fn file_count(&self) -> usize {
            self.file_count()
        }
    }

    #[test]
    fn meets_the_contract_of_the_file_service() {
        assert_eq!(check_file_service(FakeFileService::default), Ok(()));
    }

    /// Writes in place, as a naive implementation does.
    #[derive(Default)]
    struct Careless(FakeFileService);

    impl FileService for Careless {
        fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
            self.0.read(file, limit)
        }

        fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
            let mut content = Vec::new();
            let result = write(&mut content);
            self.0.files().insert(file.clone(), content);
            Ok(result?)
        }

        fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
            self.0.is_same_file(one, other)
        }

        fn find(&self, place: &FileLocation) -> Result<Place, FileError> {
            self.0.find(place)
        }
    }

    impl FileServiceFixture for Careless {
        fn service(&self) -> &dyn FileService {
            self
        }

        fn location(&self, name: &str) -> FileLocation {
            FakeFileService::location(name)
        }

        fn file_count(&self) -> usize {
            self.0.file_count()
        }
    }

    #[test]
    fn the_contract_finds_a_service_that_damages_the_old_file() {
        let violation = check_file_service(Careless::default).unwrap_err();
        assert_eq!(
            violation.rule,
            "an interrupted save leaves the previous file intact"
        );
    }
}
