// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_testkit::api::FakeFileService;

use super::*;
use crate::collection_file::file_of;
use crate::sample;

const VERSION: &str = "1.0.0";
const NEWER: &str = r#"{"format":"org.spurwerk.collection","containerVersion":1,"appVersion":"2.0.0","parts":[{"name":"vehicles","schemaVersion":2,"owner":{"kind":"core"}}]}"#;

fn open(files: &FakeFileService) -> OpenedCollection {
    CollectionStore::open(files, &FakeFileService::location(""), VERSION)
}

fn several() -> Collection {
    let [_, (_, collection)] = sample::all();
    collection
}

fn write(files: &FakeFileService, content: &[u8]) {
    let file = FakeFileService::location(FILE);
    files
        .save(&file, &mut |out| out.write_all(content))
        .unwrap();
}

fn present(files: &FakeFileService) -> Vec<u8> {
    content_of(files, FILE)
}

fn content_of(files: &FakeFileService, name: &str) -> Vec<u8> {
    let limit = ByteLimit::new(u64::MAX);
    files.read(&FakeFileService::location(name), limit).unwrap()
}

#[test]
fn a_saved_collection_returns() {
    let files = FakeFileService::default();
    let mut opened = open(&files);
    assert_eq!(opened.collection, Collection::default());
    assert_eq!(opened.problem, None);
    assert_eq!(opened.store.save(&files, &several()), Ok(None));
    let again = open(&files);
    assert_eq!((again.collection, again.problem), (several(), None));
}

#[test]
fn a_save_gives_back_what_it_replaced() {
    let files = FakeFileService::default();
    let mut store = open(&files).store;
    store.save(&files, &Collection::default()).unwrap();
    let before = present(&files);
    let replaced = store.save(&files, &several()).unwrap().unwrap();
    assert_eq!(replaced, before);
    assert_eq!(store.read_version(&replaced), Ok(Collection::default()));
    assert_eq!(store.save(&files, &several()), Ok(None));
}

#[test]
fn a_damaged_file_is_never_replaced() {
    let files = FakeFileService::default();
    let manifest = NEWER.replace(r#""schemaVersion":2"#, r#""schemaVersion":1"#);
    let manifest = manifest.replace("2.0.0", VERSION);
    let damaged_part = file_of(manifest.as_bytes(), b"{").unwrap();
    for content in [b"PK".to_vec(), damaged_part] {
        write(&files, &content);
        let mut opened = open(&files);
        assert_eq!(opened.problem, Some(CollectionProblem::Damaged));
        let refused = opened.store.save(&files, &several());
        assert_eq!(refused, Err(CollectionStoreError::Protected));
        assert_eq!(present(&files), content);
    }
}

#[test]
fn a_damaged_file_stays_beside_the_collection_that_takes_its_place() {
    let files = FakeFileService::default();
    // The second round finds the first damaged file, and the third one brings it again.
    for (content, unused, count) in [
        (b"one", "collection.unused.zip", 2),
        (b"two", "collection.unused-2.zip", 3),
        (b"one", "collection.unused.zip", 3),
    ] {
        write(&files, content);
        let mut store = open(&files).store;
        assert_eq!(store.replace_damaged(&files, &several()), Ok(()));
        assert_eq!(content_of(&files, unused), content);
        assert_eq!(files.file_count(), count);
        let mut again = open(&files);
        assert_eq!((&again.collection, again.problem), (&several(), None));
        let saved = store.save(&files, &Collection::default());
        assert_eq!(
            saved,
            again
                .store
                .version(&several())
                .map(Some)
                .map_err(Into::into)
        );
    }
}

#[test]
fn a_damaged_file_that_is_gone_leaves_nothing_beside_the_new_one() {
    let files = FakeFileService::default();
    write(&files, b"damaged");
    let mut store = open(&files).store;
    let files = FakeFileService::default();
    assert_eq!(store.replace_damaged(&files, &several()), Ok(()));
    assert_eq!(files.file_count(), 1);
}

#[test]
fn only_a_damaged_file_is_replaced_like_that() {
    let files = FakeFileService::default();
    let protected = Err(CollectionStoreError::Protected);
    let mut whole = open(&files).store;
    assert_eq!(whole.replace_damaged(&files, &several()), protected);
    let newer = file_of(NEWER.as_bytes(), br#"{"lastId":0,"vehicles":[]}"#).unwrap();
    write(&files, &newer);
    let mut store = open(&files).store;
    assert_eq!(store.replace_damaged(&files, &several()), protected);
    assert_eq!((present(&files), files.file_count()), (newer, 1));
}

#[test]
fn a_newer_file_is_shown_and_never_replaced() {
    let files = FakeFileService::default();
    let vehicles = br#"{"lastId":1,"vehicles":[{"id":1,"name":"Shunter"}]}"#;
    let newer = file_of(NEWER.as_bytes(), vehicles).unwrap();
    write(&files, &newer);
    let mut opened = open(&files);
    assert_eq!(opened.problem, Some(CollectionProblem::OtherVersion));
    assert_eq!(opened.collection.vehicles().len(), 1);
    let refused = opened.store.save(&files, &opened.collection);
    assert_eq!(refused, Err(CollectionStoreError::Protected));
    assert_eq!(present(&files), newer);
}

#[test]
fn a_file_that_cannot_be_reached_is_never_replaced() {
    /// A platform that refuses to read.
    struct Locked(FakeFileService);

    impl FileService for Locked {
        fn read(&self, _: &FileLocation, _: ByteLimit) -> Result<Vec<u8>, FileError> {
            Err(FileError::Denied)
        }

        fn save(
            &self,
            file: &FileLocation,
            write: &mut spwk_ports_platform::api::WriteContent<'_>,
        ) -> Result<(), FileError> {
            self.0.save(file, write)
        }

        fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
            self.0.is_same_file(one, other)
        }

        fn find(&self, place: &FileLocation) -> Result<spwk_ports_platform::api::Place, FileError> {
            self.0.find(place)
        }
    }

    let files = Locked(FakeFileService::default());
    let mut opened = CollectionStore::open(&files, &FakeFileService::location(""), VERSION);
    let problem = CollectionProblem::File(FileError::Denied);
    assert_eq!(opened.problem, Some(problem));
    let refused = opened.store.save(&files, &several());
    assert_eq!(refused, Err(CollectionStoreError::Protected));
    assert_eq!(files.0.file_count(), 0);
}

#[test]
fn a_version_is_read_only_if_it_is_whole() {
    let files = FakeFileService::default();
    let mut store = open(&files).store;
    let version = store.version(&several()).unwrap();
    assert_eq!(store.read_version(&version), Ok(several()));
    let cut_off = store.read_version(&version[..version.len() - 1]);
    assert_eq!(cut_off, Err(CollectionProblem::Damaged));
}
