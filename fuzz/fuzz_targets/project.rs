// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a Project file that anyone could have written and saves what it holds.
//!
//! An input that starts like an archive is the file. Any other holds the JSON of its entries,
//! separated by [`SEPARATOR`], the manifest first.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_format_project::api::ProjectFile;
use spwk_format_project::api::file_of;
use spwk_ports_storage::api::Storage;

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
    let mut entries = input.split(SEPARATOR).map(str::as_bytes);
    let manifest = entries.next()?;
    let parts = [entries.next()?, entries.next()?, entries.next()?];
    let attachments: Vec<_> = entries.collect();
    file_of(manifest, parts, &attachments)
}

fn open(file: &[u8]) {
    let mut storage = ProjectFile::new(VERSION);
    let Ok(opened) = storage.read(file) else {
        return;
    };
    let Ok(saved) = storage.write(&opened.scope) else {
        return;
    };
    let again = ProjectFile::new(VERSION).read(&saved);
    let again = again.expect("a saved file opens").scope;
    assert_eq!(again.settings(), opened.scope.settings());
    assert_eq!(again.track(), opened.scope.track());
}
