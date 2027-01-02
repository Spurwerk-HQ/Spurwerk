// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a data root whose files anyone could have written, and adds a folder to its list.
//!
//! The input is the content of every file that the program reads there: the version file and the list
//! of the folders that the user chose.

#![no_main]

mod small_stack;

use std::hint;
use std::sync::Mutex;

use libfuzzer_sys::fuzz_target;
use spwk_data_root::api::DataRoot;
use spwk_data_root::api::ProgramVersion;
use spwk_data_root::api::record_override;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::WriteContent;
use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::TestFolder;

const VERSION: ProgramVersion = ProgramVersion::new("1.0.0");

/// Files that all have the same content. A save stays in memory.
struct SameContent<'a> {
    content: &'a [u8],
    saved: Mutex<Option<Vec<u8>>>,
}

impl<'a> SameContent<'a> {
    fn new(content: &'a [u8]) -> Self {
        Self {
            content,
            saved: Mutex::new(None),
        }
    }

    fn into_saved(self) -> Option<Vec<u8>> {
        self.saved.into_inner().expect("no save panics")
    }
}

impl FileService for SameContent<'_> {
    fn read(&self, _file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
        if u64::try_from(self.content.len()).is_ok_and(|length| length <= limit.get()) {
            Ok(self.content.to_vec())
        } else {
            Err(FileError::TooLarge)
        }
    }

    fn save(&self, _file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
        let mut content = Vec::new();
        write(&mut content)?;
        *self.saved.lock().expect("no save panics") = Some(content);
        Ok(())
    }

    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
        one == other
    }

    fn find(&self, _place: &FileLocation) -> Result<Place, FileError> {
        Ok(Place::File)
    }
}

fuzz_target!(|input: &[u8]| small_stack::run(|| open(input)));

fn open(input: &[u8]) {
    let folder = TestFolder::new();
    let root = folder.location("root");
    let new = DataRoot::open(&DiskFileService, &root, VERSION);
    drop(new.expect("a new folder becomes a data root"));

    let files = SameContent::new(input);
    if let Err(error) = DataRoot::open(&files, &root, VERSION) {
        hint::black_box(error.to_string());
    }
    if let Err(error) = record_override(&files, &root, &root, VERSION) {
        hint::black_box(error.to_string());
    }
    if let Some(list) = files.into_saved() {
        let files = SameContent::new(&list);
        let again = record_override(&files, &root, &root, VERSION);
        again.expect("a saved list can be read");
        assert_eq!(files.into_saved(), None, "a folder was added twice");
    }
}
