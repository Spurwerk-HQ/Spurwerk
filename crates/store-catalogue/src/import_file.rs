// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file of one import behind the storage port.

use std::sync::Arc;

use spwk_catalogue::api::ImportedSet;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;

use crate::data_set::DataSetError;
use crate::import;

/// Many times the largest data set that an import of XTrackCAD's own files gives.
pub(crate) const SIZE_LIMIT: u64 = 64 << 20;

/// An import and its place among the others.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stored {
    /// Later imports have greater numbers.
    pub(crate) order: u32,
    pub(crate) import: Arc<ImportedSet>,
}

/// Reads and writes the file of an import.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportFile;

impl Storage for ImportFile {
    type Scope = Stored;

    fn size_limit(&self) -> u64 {
        SIZE_LIMIT
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<Stored>, ReadError> {
        if file.len() as u64 > SIZE_LIMIT {
            return Err(ReadError::TooLarge);
        }
        let (import, order) = import::read(file).map_err(|refusal| match refusal {
            DataSetError::Newer => ReadError::Newer,
            DataSetError::Foreign => ReadError::NotThisKind,
            DataSetError::Schema(_) => ReadError::Refused("it does not match the schema"),
            DataSetError::Origin => ReadError::Refused("it is no import"),
            DataSetError::Entry(_) | DataSetError::NotDerivable { .. } | DataSetError::Fault(_) => {
                ReadError::Refused("an article is wrong")
            }
        })?;
        let import = Arc::new(import);
        Ok(Opened {
            scope: Stored { order, import },
            access: Access::Editable,
        })
    }

    fn write(&mut self, scope: &Stored) -> Result<Vec<u8>, WriteError> {
        let json = import::write(&scope.import, scope.order).or(Err(WriteError::Unwritable))?;
        if json.len() as u64 > SIZE_LIMIT {
            return Err(WriteError::TooLarge);
        }
        Ok(json)
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::check_storage;

    use super::*;
    use crate::sample;

    #[test]
    fn it_keeps_the_rules_of_the_port() {
        let stored = |(order, version)| Stored {
            order,
            import: Arc::new(sample::import(version)),
        };
        let scopes = [(1, 'a'), (u32::MAX, 'b')].map(stored);
        assert_eq!(check_storage(|| ImportFile, &scopes), Ok(()));
    }
}
