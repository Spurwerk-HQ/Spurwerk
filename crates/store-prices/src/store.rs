// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file with the prices in its folder.

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_prices::api::PriceList;

use crate::price_file::PriceFile;
use crate::price_file::SIZE_LIMIT;

const FILE: &str = "prices.json";
/// Where the content of a file goes that could not be used, before a save replaces it.
const UNUSED_FILE: &str = "prices.unused.json";
const LIMIT: ByteLimit = ByteLimit::new(SIZE_LIMIT);

/// Why the prices were not read; the text names no path (R-NF-22).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PriceProblem {
    /// The platform cannot read the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The file cannot be used.
    #[error(transparent)]
    Content(#[from] ReadError),
}

/// Why the prices were not kept; the text names no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PriceStoreError {
    /// The platform cannot write the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The file would break its format.
    #[error(transparent)]
    Content(#[from] WriteError),
    /// The present file must stay, because a newer version wrote it or it could not be read.
    #[error("the present file must not be replaced")]
    Protected,
}

/// Where the prices of the user are kept.
#[derive(Debug)]
pub struct PriceStore {
    folder: FileLocation,
    present: Present,
}

/// What a save has to do with the file it replaces.
#[derive(Debug)]
enum Present {
    Replaceable,
    /// The content was not understood and is kept beside the new file.
    Unused(Vec<u8>),
    Protected,
}

impl PriceStore {
    /// Reads the prices in `folder` without changing anything; a missing file has none.
    ///
    /// Also returns the problem of a file that cannot be used.
    pub fn open(
        files: &dyn FileService,
        folder: FileLocation,
    ) -> (Self, PriceList, Option<PriceProblem>) {
        let (present, prices, problem) = match files.read(&folder.join(FILE), LIMIT) {
            Ok(content) => match PriceFile.read(&content) {
                Ok(opened) => (Present::Replaceable, opened.scope, None),
                Err(problem) => {
                    let present = if problem == ReadError::Newer {
                        Present::Protected
                    } else {
                        Present::Unused(content)
                    };
                    (present, PriceList::default(), Some(problem.into()))
                }
            },
            Err(FileError::NotFound) => (Present::Replaceable, PriceList::default(), None),
            Err(problem) => (
                Present::Protected,
                PriceList::default(),
                Some(problem.into()),
            ),
        };
        (Self { folder, present }, prices, problem)
    }

    /// Keeps exactly `prices`.
    ///
    /// # Errors
    ///
    /// Returns an error, and changes nothing that was understood, if the file must not or cannot be
    /// replaced.
    pub fn save(
        &mut self,
        files: &dyn FileService,
        prices: &PriceList,
    ) -> Result<(), PriceStoreError> {
        let json = PriceFile.write(prices)?;
        match &self.present {
            Present::Replaceable => {}
            Present::Unused(content) => {
                let unused = self.folder.join(UNUSED_FILE);
                files.save(&unused, &mut |out| out.write_all(content))?;
            }
            Present::Protected => return Err(PriceStoreError::Protected),
        }
        let file = self.folder.join(FILE);
        files.save(&file, &mut |out| out.write_all(&json))?;
        self.present = Present::Replaceable;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use spwk_prices::api::Amount;
    use spwk_prices::api::Price;
    use spwk_prices::api::PriceEntry;
    use spwk_testkit::api::FakeFileService;

    use super::*;

    fn folder() -> FileLocation {
        FakeFileService::location("")
    }

    fn write(files: &FakeFileService, content: &[u8]) {
        let file = folder().join(FILE);
        files
            .save(&file, &mut |out| out.write_all(content))
            .unwrap();
    }

    fn prices() -> PriceList {
        let price = Price {
            amount: Amount::from_decimal("3.95").unwrap(),
            currency: "EUR".parse().unwrap(),
        };
        let entry = PriceEntry::new("Example", "G1", price).unwrap();
        PriceList::default().with([entry]).unwrap()
    }

    #[test]
    fn saved_prices_return() {
        let files = FakeFileService::default();
        let (mut store, none, problem) = PriceStore::open(&files, folder());
        assert_eq!((none, problem), (PriceList::default(), None));
        store.save(&files, &prices()).unwrap();
        let (_, read, problem) = PriceStore::open(&files, folder());
        assert_eq!((read, problem), (prices(), None));
    }

    #[test]
    fn a_damaged_file_is_told_and_kept_beside_the_new_one() {
        let files = FakeFileService::default();
        write(&files, b"{");
        let (mut store, _, problem) = PriceStore::open(&files, folder());
        assert_eq!(problem, Some(ReadError::NotThisKind.into()));
        store.save(&files, &prices()).unwrap();
        let unused = files.read(&folder().join(UNUSED_FILE), LIMIT);
        assert_eq!(unused.as_deref(), Ok(b"{".as_slice()));
    }

    #[test]
    fn a_newer_file_is_never_replaced() {
        let files = FakeFileService::default();
        write(
            &files,
            br#"{"format":"org.spurwerk.prices","schemaVersion":2}"#,
        );
        let (mut store, _, problem) = PriceStore::open(&files, folder());
        assert_eq!(problem, Some(ReadError::Newer.into()));
        let refused = store.save(&files, &prices());
        assert_eq!(refused, Err(PriceStoreError::Protected));
    }
}
