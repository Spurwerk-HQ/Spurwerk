// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files of the data sets.

use std::fs;
use std::io;
use std::sync::Arc;

use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;

use crate::import_file::ImportFile;
use crate::import_file::SIZE_LIMIT;
use crate::import_file::Stored;

/// The most bytes that the file of a data set may have.
pub const DATA_SET_LIMIT: ByteLimit = ByteLimit::new(SIZE_LIMIT);
pub(crate) const EXTENSION: &str = "json";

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
    /// It breaks the format, or its name is not that of its data set.
    Damaged,
    /// The platform cannot read it.
    Unreadable(FileError),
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

    /// The data sets, the latest last.
    #[must_use]
    pub fn imports(&self) -> Vec<Arc<ImportedSet>> {
        let sets = self.sets.iter();
        sets.map(|set| Arc::clone(&set.import)).collect()
    }

    /// Keeps exactly `imports`, the latest last. Only files that change are written.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogueError`] when the disk does not take a change. The changes before it stay,
    /// and the next call makes up for the others.
    pub fn keep(
        &mut self,
        files: &dyn FileService,
        imports: &[Arc<ImportedSet>],
    ) -> Result<(), CatalogueError> {
        let mut last = 0;
        for import in imports {
            let known = self.sets.iter().find(|set| set.import.id() == import.id());
            let known = known.map(|set| set.order);
            last = known
                .filter(|order| *order > last)
                .unwrap_or_else(|| last.saturating_add(1));
            if known != Some(last) {
                let import = Arc::clone(import);
                self.write(
                    files,
                    Stored {
                        order: last,
                        import,
                    },
                )?;
            }
        }
        let is_kept = |id| imports.iter().any(|import| import.id() == id);
        let sets = self.sets.iter().map(|set| set.import.id());
        let gone: Vec<_> = sets.filter(|id| !is_kept(*id)).collect();
        for id in gone {
            fs::remove_file(self.file(id).as_path())?;
            self.sets.retain(|set| set.import.id() != id);
        }
        Ok(())
    }

    fn write(&mut self, files: &dyn FileService, stored: Stored) -> Result<(), CatalogueError> {
        let id = stored.import.id();
        let json = ImportFile.write(&stored);
        let json = json.or(Err(CatalogueError::TooLarge))?;
        files.save(&self.file(id), &mut |out| out.write_all(&json))?;
        self.sets.retain(|set| set.import.id() != id);
        self.sets.push(stored);
        self.sets.sort_by_key(|set| (set.order, set.import.id()));
        Ok(())
    }

    fn file(&self, id: DataSetId) -> FileLocation {
        self.folder.join(&file_name(id))
    }
}

/// The name of the file for this data set.
fn file_name(id: DataSetId) -> String {
    format!("{id}.{EXTENSION}")
}

fn read(files: &dyn FileService, file: &FileLocation) -> Result<Stored, UnreadSet> {
    let json = files
        .read(file, DATA_SET_LIMIT)
        .map_err(UnreadSet::Unreadable)?;
    match ImportFile.read(&json) {
        Ok(opened) => {
            let name = file_name(opened.scope.import.id());
            let is_its_file = file.name() == name;
            is_its_file
                .then_some(opened.scope)
                .ok_or(UnreadSet::Damaged)
        }
        Err(ReadError::Newer) => Err(UnreadSet::Newer),
        Err(_) => Err(UnreadSet::Damaged),
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;
    use crate::import;
    use crate::sample;

    fn open(folder: &TestFolder) -> (CatalogueStore, Vec<UnreadSet>) {
        CatalogueStore::open(&DiskFileService, folder.location("")).unwrap()
    }

    fn imports(versions: &str) -> Vec<Arc<ImportedSet>> {
        let versions = versions.chars();
        versions
            .map(|version| Arc::new(sample::import(version)))
            .collect()
    }

    #[test]
    fn imports_return_in_their_order() {
        let folder = TestFolder::new();
        let (mut store, unread) = open(&folder);
        assert_eq!(unread, []);
        for versions in ["ab", "abc", "ac", "abc", "bca", "abc", "", "b"] {
            let expected = imports(versions);
            store.keep(&DiskFileService, &expected).unwrap();
            assert_eq!(store.imports(), expected, "{versions}");
            let (again, unread) = open(&folder);
            assert_eq!(unread, []);
            assert_eq!(again.imports(), expected, "{versions}");
            assert_eq!(folder.names().unwrap().len(), expected.len());
        }
    }

    #[test]
    fn a_file_that_is_gone_from_the_disk_is_told() {
        let folder = TestFolder::new();
        let (mut store, _) = open(&folder);
        let [import] = imports("a").try_into().unwrap();
        store
            .keep(&DiskFileService, &[Arc::clone(&import)])
            .unwrap();
        fs::remove_file(store.file(import.id()).as_path()).unwrap();
        let missing = CatalogueError::File(FileError::NotFound);
        assert_eq!(store.keep(&DiskFileService, &[]), Err(missing));
    }

    #[test]
    fn a_file_with_the_name_of_no_data_set_is_not_used() {
        let folder = TestFolder::new();
        let (mut store, _) = open(&folder);
        let kept = imports("a");
        store.keep(&DiskFileService, &kept).unwrap();
        let copy = folder.location("copy.json");
        fs::copy(store.file(kept[0].id()).as_path(), copy.as_path()).unwrap();
        let (mut store, unread) = open(&folder);
        assert_eq!(unread, [UnreadSet::Damaged]);
        assert_eq!(store.imports(), kept);
        store.keep(&DiskFileService, &[]).unwrap();
        assert_eq!(folder.names().unwrap(), ["copy.json"]);
    }

    #[test]
    fn files_that_cannot_be_used_stay_and_are_told() {
        let folder = TestFolder::new();
        let json = import::write(&sample::import('a'), 1).unwrap();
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
        assert_eq!(store.imports(), []);
        assert_eq!(folder.names().unwrap().len(), 2);
    }
}
