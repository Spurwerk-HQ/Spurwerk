// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a Collection that anyone could have written and saves what it holds.
//!
//! An input that starts like an archive is the file. Any other holds the JSON of the manifest and of
//! the vehicles, separated by [`SEPARATOR`].

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_ports_storage::api::Storage;
use spwk_store_collection::api::CollectionFile;
use spwk_store_collection::api::file_of;

const ARCHIVE: &[u8] = b"PK";
const SEPARATOR: &str = "\n---\n";
/// The version of the program that the samples name.
const VERSION: &str = "1.0.0";

fuzz_target!(|input: &[u8]| {
    if input.starts_with(ARCHIVE) {
        open(input);
    } else if let Some(file) = str::from_utf8(input).ok().and_then(assembled) {
        open(&file);
    }
});

fn assembled(input: &str) -> Option<Vec<u8>> {
    let (manifest, vehicles) = input.split_once(SEPARATOR)?;
    file_of(manifest.as_bytes(), vehicles.as_bytes())
}

fn open(file: &[u8]) {
    let mut storage = CollectionFile::new(VERSION);
    let Ok(opened) = storage.read(file) else {
        return;
    };
    let Ok(saved) = storage.write(&opened.scope) else {
        return;
    };
    let again = CollectionFile::new(VERSION).read(&saved);
    let again = again.expect("a saved file opens").scope;
    assert_eq!(again, opened.scope);
}
