// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_format_container::api::MANIFEST_NAME;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_testkit::api::check_storage;

use super::*;
use crate::sample;

const VERSION: &str = "1.0.0";
const MANIFEST: &str = r#"{"format":"org.spurwerk.collection","containerVersion":1,"appVersion":"1.0.0","parts":[{"name":"vehicles","schemaVersion":1,"owner":{"kind":"core"}}]}"#;

fn storage() -> CollectionFile {
    CollectionFile::new(VERSION)
}

fn read(manifest: &str, vehicles: &str) -> Result<Opened<Collection>, ReadError> {
    let file = file_of(manifest.as_bytes(), vehicles.as_bytes()).unwrap();
    storage().read(&file)
}

fn access_with(vehicles: &str) -> Access {
    read(MANIFEST, vehicles).unwrap().access
}

fn reported(problem: PartProblem) -> Access {
    let part = VEHICLES.name;
    Access::ReadOnly(vec![PartReport { part, problem }])
}

#[test]
fn keeps_the_rules_of_the_storage_port() {
    let collections = sample::all().map(|(_, collection)| collection);
    check_storage(storage, &collections).unwrap();
}

/// The fuzzer starts from these, so they have to lead past the first check.
#[test]
fn the_samples_of_the_fuzz_target_are_whole_files() {
    for sample in [
        include_str!("../../../../fuzz/corpus/collection/empty.txt"),
        include_str!("../../../../fuzz/corpus/collection/several-vehicles.txt"),
    ] {
        let (manifest, vehicles) = sample.split_once("\n---\n").unwrap();
        assert_eq!(read(manifest, vehicles).unwrap().access, Access::Editable);
    }
}

#[test]
fn a_platform_finds_the_format_at_a_fixed_place() {
    let file = storage().write(&Collection::default()).unwrap();
    assert_eq!(&file[30..43], MANIFEST_NAME.as_bytes());
    assert!(file[43..].starts_with(br#"{"format":"org.spurwerk.collection""#));
}

#[test]
fn a_project_is_no_collection() {
    let project = MANIFEST.replace("collection", "project");
    let refused = read(&project, r#"{"vehicles":[]}"#);
    assert_eq!(refused.unwrap_err(), ReadError::NotThisKind);
}

#[test]
fn vehicles_that_break_a_rule_are_damage() {
    for vehicles in [
        "",
        "{}",
        r#"{"vehicles":[{"id":1,"name":"Shunter"}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":2,"name":"Shunter"}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":1,"name":"A"},{"id":1,"name":"B"}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":0,"name":"Shunter"}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":1}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":1,"name":"Shunter","widthMm":0}]}"#,
        r#"{"lastId":1,"vehicles":[{"id":1,"name":"Shunter","colour":"red"}]}"#,
    ] {
        let expected = reported(PartProblem::Damaged);
        assert_eq!(access_with(vehicles), expected, "{vehicles}");
    }
}

#[test]
fn a_newer_part_is_read_as_far_as_it_is_known() {
    let newer = MANIFEST.replace(r#""schemaVersion":1"#, r#""schemaVersion":2"#);
    let known = r#"{"lastId":1,"vehicles":[{"id":1,"name":"Shunter"}]}"#;
    let opened = read(&newer, known).unwrap();
    assert_eq!(opened.access, Access::ReadOnly(Vec::new()));
    assert_eq!(opened.scope.vehicles().len(), 1);
    let unknown = known.replace("name", "title");
    let opened = read(&newer, &unknown).unwrap();
    assert_eq!(opened.access, reported(PartProblem::Newer));
}

proptest! {
    #[test]
    fn a_changed_file_never_panics(at in any::<prop::sample::Index>(), byte in any::<u8>()) {
        let [_, (_, collection)] = sample::all();
        let mut file = storage().write(&collection).unwrap();
        let at = at.index(file.len());
        file[at] = byte;
        if let Ok(opened) = storage().read(&file) {
            prop_assert!(storage().write(&opened.scope).is_ok());
        }
    }
}
