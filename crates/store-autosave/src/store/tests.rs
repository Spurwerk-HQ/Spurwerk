// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Duration;

use spwk_ports_platform::api::FileError;
use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::TestFolder;

use super::*;

const FILES: DiskFileService = DiskFileService;
const LIMIT: ByteLimit = ByteLimit::new(1024);

fn open(folder: &TestFolder) -> AutosaveStore {
    AutosaveStore::open(&FILES, folder.location("")).unwrap()
}

fn at(minutes: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_mins(minutes)
}

/// The contents of all versions, the newest first, with whether they are unsaved.
fn contents(store: &AutosaveStore) -> Vec<(String, bool)> {
    let versions = store.versions().into_iter();
    let read = versions.map(|version| {
        let content = store.read(&FILES, version.id, LIMIT).unwrap();
        (String::from_utf8(content).unwrap(), version.is_unsaved)
    });
    read.collect()
}

fn expected(versions: &[(&str, bool)]) -> Vec<(String, bool)> {
    let versions = versions.iter();
    versions
        .map(|(text, is_unsaved)| ((*text).to_owned(), *is_unsaved))
        .collect()
}

#[test]
fn a_crash_leaves_the_newest_versions_with_what_is_unsaved() {
    let folder = TestFolder::new();
    let file = folder.location("Harbour.spwk");
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Harbour", Some(&file)).unwrap();
    for (minute, text) in [(1, "a"), (2, "b"), (3, "c"), (4, "d")] {
        let place = (at(minute), 3);
        store
            .keep(&FILES, ring, text.as_bytes(), Reason::Unsaved, place)
            .unwrap();
    }
    drop(store);
    let store = open(&folder);
    let kept = expected(&[("d", true), ("c", true), ("b", true)]);
    assert_eq!(contents(&store), kept);
    assert_eq!(store.ring_of(&FILES, &file), Some(ring));
    let newest = &store.versions()[0];
    assert_eq!((newest.name.as_str(), newest.time), ("Harbour", at(4)));
}

#[test]
fn a_save_settles_the_changes_and_keeps_what_it_replaced() {
    let folder = TestFolder::new();
    let file = folder.location("Harbour.spwk");
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Harbour", Some(&file)).unwrap();
    let mut keep = |text: &str, reason, minute| {
        let place = (at(minute), 5);
        store
            .keep(&FILES, ring, text.as_bytes(), reason, place)
            .unwrap();
        store.is_unsaved(ring)
    };
    assert!(keep("changed", Reason::Unsaved, 1));
    assert!(!keep("before", Reason::Replaced, 2));
    assert!(keep("changed again", Reason::Unsaved, 3));
    store.settle(&FILES, ring).unwrap();
    let kept = expected(&[
        ("changed again", false),
        ("before", false),
        ("changed", false),
    ]);
    assert_eq!(contents(&open(&folder)), kept);
}

#[test]
fn a_project_without_a_file_goes_once_it_is_given_up() {
    let folder = TestFolder::new();
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Untitled", None).unwrap();
    store
        .keep(&FILES, ring, b"a", Reason::Unsaved, (at(1), 5))
        .unwrap();
    assert!(!store.has_file(ring));
    store.settle(&FILES, ring).unwrap();
    assert_eq!(folder.names().unwrap(), Vec::<String>::new());
    assert_eq!(store.settle(&FILES, ring), Err(AutosaveError::Unknown));
}

#[test]
fn a_project_that_gets_a_file_keeps_its_versions() {
    let folder = TestFolder::new();
    let file = folder.location("Harbour.spwk");
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Untitled", None).unwrap();
    store
        .keep(&FILES, ring, b"a", Reason::Unsaved, (at(1), 5))
        .unwrap();
    store.assign(&FILES, ring, "Harbour", &file).unwrap();
    store.settle(&FILES, ring).unwrap();
    let store = open(&folder);
    assert_eq!(store.ring_of(&FILES, &file), Some(ring));
    assert_eq!(store.versions()[0].name, "Harbour");
    assert_eq!(contents(&store), expected(&[("a", false)]));
}

#[test]
fn a_ring_of_a_newer_version_stays_and_its_number_is_not_used_again() {
    let folder = TestFolder::new();
    fs::create_dir(folder.location("7").as_path()).unwrap();
    let newer = folder.location("7/ring.toml");
    fs::write(newer.as_path(), "schema = 2\n").unwrap();
    fs::write(folder.location("9").as_path(), "a file").unwrap();
    let mut store = open(&folder);
    assert_eq!(store.versions(), []);
    let ring = store.begin(&FILES, "Harbour", None).unwrap();
    assert_eq!(ring, RingId(8));
    store.shorten(0).unwrap();
    assert_eq!(fs::read(newer.as_path()).unwrap(), b"schema = 2\n");
}

#[test]
fn a_smaller_ring_drops_the_oldest_versions() {
    let folder = TestFolder::new();
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Harbour", None).unwrap();
    for (minute, text) in [(1, "a"), (2, "b"), (3, "c")] {
        let place = (at(minute), 5);
        store
            .keep(&FILES, ring, text.as_bytes(), Reason::Unsaved, place)
            .unwrap();
    }
    store.shorten(1).unwrap();
    assert_eq!(contents(&open(&folder)), expected(&[("c", true)]));
}

#[test]
fn a_version_too_large_or_gone_is_an_error() {
    let folder = TestFolder::new();
    let mut store = open(&folder);
    let ring = store.begin(&FILES, "Harbour", None).unwrap();
    store
        .keep(&FILES, ring, b"abc", Reason::Unsaved, (at(1), 5))
        .unwrap();
    let version = store.versions()[0].id;
    let read = |version, limit| store.read(&FILES, version, ByteLimit::new(limit));
    let too_large = AutosaveError::File(FileError::TooLarge);
    assert_eq!(read(version, 2), Err(too_large));
    let other = VersionId {
        number: 9,
        ..version
    };
    assert_eq!(read(other, 9), Err(AutosaveError::Unknown));
}
