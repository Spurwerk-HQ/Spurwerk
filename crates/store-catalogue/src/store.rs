// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files of the data sets.

use std::fs;
use std::io;
use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::data_set;
use crate::data_set::Refusal;

/// Many times the largest data set that an import of XTrackCAD's own files gives.
const LIMIT: ByteLimit = ByteLimit::new(64 << 20);
const EXTENSION: &str = "json";

/// Why a change of the Catalogue was not kept; the text names no path (R-NF-22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CatalogueError {
    /// The folder of the data sets or a file in it cannot be read or written.
    #[error(transparent)]
    File(#[from] FileError),
    /// The data set exceeds a limit of the format.
    #[error("the data set is larger than the format allows")]
    TooLarge,
}

impl From<io::Error> for CatalogueError {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}

/// A file in the folder that was left as it is, because it could not be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnreadSet {
    /// A newer version of the program wrote it.
    Newer,
    /// It breaks the format.
    Damaged,
    /// The platform cannot read it.
    Unreadable(FileError),
}

#[derive(Debug)]
struct Stored {
    /// Later imports have greater numbers.
    order: u32,
    import: Arc<ImportedSet>,
}

/// Everything that the user imported into the Catalogue of a data root.
#[derive(Debug)]
pub struct CatalogueStore {
    folder: FileLocation,
    /// In the order of the imports.
    sets: Vec<Stored>,
}

impl CatalogueStore {
    /// Reads the data sets in `folder` and tells which files it could not use.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogueError`] when the folder cannot be read.
    pub fn open(
        files: &dyn FileService,
        folder: FileLocation,
    ) -> Result<(Self, Vec<UnreadSet>), CatalogueError> {
        let mut sets = Vec::new();
        let mut unread = Vec::new();
        for entry in fs::read_dir(folder.as_path())? {
            let path = entry?.path();
            if path.extension().is_none_or(|end| end != EXTENSION) {
                continue;
            }
            match read(files, &FileLocation::new(path)) {
                Ok(set) => sets.push(set),
                Err(problem) => unread.push(problem),
            }
        }
        sets.sort_by_key(|set| (set.order, set.import.id()));
        Ok((Self { folder, sets }, unread))
    }

    /// The Catalogue of all data sets.
    #[must_use]
    pub fn catalogue(&self) -> Catalogue {
        let sets = self.sets.iter();
        Catalogue::of(sets.map(|set| Arc::clone(&set.import)).collect())
    }

    /// Adds `import` as the latest one. Importing the same file again makes it the latest.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogueError`] when the disk does not take it; the Catalogue then stays as it
    /// was.
    pub fn add(
        &mut self,
        files: &dyn FileService,
        import: ImportedSet,
    ) -> Result<(), CatalogueError> {
        let last = self.sets.last().map_or(0, |set| set.order);
        let order = last.saturating_add(1);
        let json = data_set::write(&import, order).or(Err(CatalogueError::TooLarge))?;
        if json.len() as u64 > LIMIT.get() {
            return Err(CatalogueError::TooLarge);
        }
        let id = import.id();
        files.save(&self.file(id), &mut |out| out.write_all(&json))?;
        self.sets.retain(|set| set.import.id() != id);
        self.sets.push(Stored {
            order,
            import: Arc::new(import),
        });
        Ok(())
    }

    /// Removes an import. Projects that use it show its pieces as placeholders afterwards.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogueError`] when the disk keeps the file; the import then stays.
    pub fn remove(&mut self, id: DataSetId) -> Result<(), CatalogueError> {
        fs::remove_file(self.file(id).as_path())?;
        self.sets.retain(|set| set.import.id() != id);
        Ok(())
    }

    fn file(&self, id: DataSetId) -> FileLocation {
        self.folder.join(&format!("{id}.{EXTENSION}"))
    }
}

fn read(files: &dyn FileService, file: &FileLocation) -> Result<Stored, UnreadSet> {
    let json = files.read(file, LIMIT).map_err(UnreadSet::Unreadable)?;
    let (import, order) = data_set::read(&json).map_err(|refusal| match refusal {
        Refusal::Newer => UnreadSet::Newer,
        Refusal::Damaged => UnreadSet::Damaged,
    })?;
    Ok(Stored {
        order,
        import: Arc::new(import),
    })
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;
    use crate::sample;

    fn open(folder: &TestFolder) -> (CatalogueStore, Vec<UnreadSet>) {
        CatalogueStore::open(&DiskFileService, folder.location("")).unwrap()
    }

    #[test]
    fn imports_return_in_their_order() {
        let folder = TestFolder::new();
        let (mut store, unread) = open(&folder);
        assert_eq!(unread, []);
        for version in ['a', 'b', 'a'] {
            store
                .add(&DiskFileService, sample::import(version))
                .unwrap();
        }
        let expected = ['b', 'a'].map(|version| Arc::new(sample::import(version)));
        assert_eq!(store.catalogue().imports(), expected);
        let (again, unread) = open(&folder);
        assert_eq!(unread, []);
        assert_eq!(again.catalogue().imports(), expected);
    }

    #[test]
    fn a_removed_import_is_gone() {
        let folder = TestFolder::new();
        let (mut store, _) = open(&folder);
        let import = sample::import('a');
        let id = import.id();
        store.add(&DiskFileService, import).unwrap();
        store.remove(id).unwrap();
        assert_eq!(store.catalogue().imports().len(), 0);
        assert_eq!(folder.names().unwrap().len(), 0);
        let missing = CatalogueError::File(FileError::NotFound);
        assert_eq!(store.remove(id), Err(missing));
    }

    #[test]
    fn files_that_cannot_be_used_stay_and_are_told() {
        let folder = TestFolder::new();
        let json = data_set::write(&sample::import('a'), 1).unwrap();
        let json = String::from_utf8(json).unwrap();
        let other_id = json.replace(&"a".repeat(64), &"b".repeat(64));
        for (name, content) in [
            ("damaged.json", "{"),
            ("other-id.json", &other_id),
            ("notes.txt", "not ours"),
        ] {
            fs::write(folder.location(name).as_path(), content).unwrap();
        }
        assert_eq!(open(&folder).1, [UnreadSet::Damaged; 2]);
        let newer = json.replace("\"schemaVersion\":1", "\"schemaVersion\":2");
        let newer = newer.replace("\"articles\"", "\"entries\"");
        fs::write(folder.location("damaged.json").as_path(), newer).unwrap();
        fs::remove_file(folder.location("other-id.json").as_path()).unwrap();
        let (store, unread) = open(&folder);
        assert_eq!(unread, [UnreadSet::Newer]);
        assert_eq!(store.catalogue().articles().count(), 0);
        assert_eq!(folder.names().unwrap().len(), 2);
    }
}
