// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file of the Collection in its folder.

use spwk_collection::api::Collection;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;

use crate::collection_file::CollectionFile;

const FILE: &str = "collection.zip";
/// Keeps a damaged file after another one took its place; further ones have a number.
const UNUSED_FILE: &str = "collection.unused.zip";

/// Why the Collection can only be read; the text names no path (R-NF-22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CollectionProblem {
    /// The platform cannot read the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The file is damaged or no Collection.
    #[error("the file of the Collection is damaged")]
    Damaged,
    /// A version of the program wrote the file that this one does not know.
    #[error("another version of the program wrote the file of the Collection")]
    OtherVersion,
}

/// Why the Collection was not saved; the text names no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CollectionStoreError {
    /// The platform cannot write the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The file would break its format.
    #[error(transparent)]
    Content(#[from] WriteError),
    /// The present file must stay, because it was not read completely.
    #[error("the present file must not be replaced")]
    Protected,
}

/// Where the Collection is kept.
#[derive(Debug)]
pub struct CollectionStore {
    folder: FileLocation,
    location: FileLocation,
    file: CollectionFile,
    /// Why the present file was not read completely, so that a save would lose something.
    problem: Option<CollectionProblem>,
}

/// What the program finds when it starts.
#[derive(Debug)]
pub struct OpenedCollection {
    /// Saves the Collection from now on.
    pub store: CollectionStore,
    /// The Collection as far as it can be read.
    pub collection: Collection,
    /// Why it can only be read, or `None` if it can be changed.
    pub problem: Option<CollectionProblem>,
}

impl CollectionStore {
    /// Reads the Collection in `folder` for the program in `app_version` without changing anything;
    /// a missing file is an empty Collection.
    pub fn open(
        files: &dyn FileService,
        folder: &FileLocation,
        app_version: &'static str,
    ) -> OpenedCollection {
        let location = folder.join(FILE);
        let mut file = CollectionFile::new(app_version);
        let limit = ByteLimit::new(file.size_limit());
        let read = match files.read(&location, limit) {
            Ok(content) => file.read(&content).map_err(CollectionProblem::from),
            Err(FileError::NotFound) => Ok(Opened {
                scope: Collection::default(),
                access: Access::Editable,
            }),
            Err(error) => Err(error.into()),
        };
        let (collection, problem) = match read {
            Ok(Opened { scope, access }) => (scope, problem_of(&access)),
            Err(problem) => (Collection::default(), Some(problem)),
        };
        OpenedCollection {
            store: Self {
                folder: folder.clone(),
                location,
                file,
                problem,
            },
            collection,
            problem,
        }
    }

    /// The file, whether it exists or not.
    #[must_use]
    pub const fn location(&self) -> &FileLocation {
        &self.location
    }

    /// Saves `collection`; returns what the file held before if that was something else.
    ///
    /// # Errors
    ///
    /// Returns an error, and leaves the file as it is, if the file must not or cannot be replaced.
    pub fn save(
        &mut self,
        files: &dyn FileService,
        collection: &Collection,
    ) -> Result<Option<Vec<u8>>, CollectionStoreError> {
        if self.problem.is_some() {
            return Err(CollectionStoreError::Protected);
        }
        let content = self.file.write(collection)?;
        // A file that cannot be read is no reason not to save.
        let replaced = files.read(&self.location, self.limit()).ok();
        files.save(&self.location, &mut |out| out.write_all(&content))?;
        Ok(replaced.filter(|replaced| *replaced != content))
    }

    /// Puts `collection` in the place of the damaged file, which stays beside it under another name.
    ///
    /// # Errors
    ///
    /// Returns an error, and leaves the damaged file in its place, if the file is not damaged, no
    /// copy of it can be kept or it cannot be replaced.
    pub fn replace_damaged(
        &mut self,
        files: &dyn FileService,
        collection: &Collection,
    ) -> Result<(), CollectionStoreError> {
        if self.problem != Some(CollectionProblem::Damaged) {
            return Err(CollectionStoreError::Protected);
        }
        match files.read(&self.location, self.limit()) {
            Ok(damaged) => self.keep_unused(files, &damaged)?,
            Err(FileError::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
        // Nothing of the damaged file goes into the new one.
        let mut file = CollectionFile::new(self.file.app_version());
        let content = file.write(collection)?;
        files.save(&self.location, &mut |out| out.write_all(&content))?;
        self.file = file;
        self.problem = None;
        Ok(())
    }

    /// Keeps `content` under the first name that is free or already holds the same.
    fn keep_unused(&self, files: &dyn FileService, content: &[u8]) -> Result<(), FileError> {
        let mut place = self.folder.join(UNUSED_FILE);
        let mut number = 1_u32;
        loop {
            match files.read(&place, self.limit()) {
                Ok(kept) if kept == content => return Ok(()),
                Err(FileError::NotFound) => {
                    return files.save(&place, &mut |out| out.write_all(content));
                }
                Ok(_) | Err(FileError::TooLarge) => {}
                Err(error) => return Err(error),
            }
            number = number.saturating_add(1);
            place = self.folder.join(&format!("collection.unused-{number}.zip"));
        }
    }

    /// The content of a version of `collection` that is kept beside the file.
    ///
    /// # Errors
    ///
    /// Returns an error if a file would break its format.
    pub fn version(&mut self, collection: &Collection) -> Result<Vec<u8>, WriteError> {
        self.file.write(collection)
    }

    /// The Collection of a version whose content was kept.
    ///
    /// # Errors
    ///
    /// Returns an error if the version cannot be read completely.
    pub fn read_version(&self, content: &[u8]) -> Result<Collection, CollectionProblem> {
        let opened = CollectionFile::new(self.file.app_version()).read(content)?;
        match problem_of(&opened.access) {
            None => Ok(opened.scope),
            Some(problem) => Err(problem),
        }
    }

    /// The largest file of a Collection.
    #[must_use]
    pub fn limit(&self) -> ByteLimit {
        ByteLimit::new(self.file.size_limit())
    }
}

impl From<ReadError> for CollectionProblem {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::Newer | ReadError::OtherPreRelease(_) => Self::OtherVersion,
            ReadError::NotThisKind | ReadError::Refused(_) | ReadError::TooLarge | _ => {
                Self::Damaged
            }
        }
    }
}

fn problem_of(access: &Access) -> Option<CollectionProblem> {
    let Access::ReadOnly(reports) = access else {
        return None;
    };
    let mut problems = reports.iter().map(|report| report.problem);
    if problems.all(|problem| problem == PartProblem::Newer) {
        Some(CollectionProblem::OtherVersion)
    } else {
        Some(CollectionProblem::Damaged)
    }
}

#[cfg(test)]
mod tests;
