// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use serde::Deserialize;
use serde::Serialize;

use super::*;

const VERSION: &str = "1.0.0";
const THINGS: PartKind = PartKind {
    name: PartName::new("things"),
    history: History::new(&[]),
};

/// The manifest of a format with one part and with files behind it.
#[derive(Debug, Serialize, Deserialize)]
struct Sample {
    format: String,
    #[serde(rename = "containerVersion")]
    container_version: u32,
    #[serde(rename = "appVersion")]
    app_version: String,
    parts: Vec<Part>,
    files: Vec<String>,
}

impl Manifest for Sample {
    const FORMAT: &'static str = "org.example.things";
    const CONTAINER_VERSION: u32 = 1;

    fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn other_entries(&self) -> impl Iterator<Item = String> {
        self.files.iter().cloned()
    }
}

fn container() -> Container {
    Container::new(VERSION, vec![THINGS])
}

fn manifest(container: &Container, files: &[&str]) -> Sample {
    Sample {
        format: Sample::FORMAT.to_owned(),
        container_version: Sample::CONTAINER_VERSION,
        app_version: container.app_version().to_owned(),
        parts: container.parts(),
        files: files.iter().map(|name| (*name).to_owned()).collect(),
    }
}

fn written(container: &mut Container, json: &[u8]) -> Vec<u8> {
    container.store(vec![json.to_vec()]).unwrap();
    let manifest = manifest(container, &["note.txt"]);
    let note = Entry::new("note.txt", b"note");
    container.write(&manifest, &[note]).unwrap()
}

#[test]
fn a_file_gives_back_its_parts_and_the_entries_behind_them() {
    let file = written(&mut container(), b"[1]");
    let opened = container().open::<Sample>(&file).unwrap();
    let mut reports = Vec::new();
    let json = opened
        .contents
        .read_part(THINGS.name, &mut reports, |json| Ok::<_, ()>(json.to_vec()));
    assert_eq!(json.unwrap(), b"[1]");
    assert_eq!(opened.others, [Entry::new("note.txt", b"note")]);
    assert_eq!(opened.access(reports), Access::Editable);
}

#[test]
fn an_unchanged_part_keeps_the_frame_that_another_program_made() {
    let mut first = container();
    written(&mut first, b"[1]");
    let mut compressor = zstd::bulk::Compressor::new(19).unwrap();
    let checksum = zstd::zstd_safe::CParameter::ChecksumFlag(true);
    compressor.set_parameter(checksum).unwrap();
    let json = br#"["a","a","a","a","a","a","a","a","a","a","a","a","a","a","a"]"#;
    let frame = compressor.compress(json).unwrap();
    let manifest = manifest(&first, &[]);
    let manifest = serde_json::to_vec(&manifest).unwrap();
    let entries = [
        Entry::new(manifest::NAME, &manifest),
        Entry::new("things.json.zst", &frame),
    ];
    let file = archive::write(&entries).unwrap();
    let mut opened = container().open::<Sample>(&file).unwrap();
    opened.container.store(vec![json.to_vec()]).unwrap();
    let again = opened.container.write(&opened.manifest, &[]).unwrap();
    assert_eq!(again, file);
}

#[test]
fn a_part_that_cannot_be_read_is_reported() {
    let file = written(&mut container(), b"[1]");
    let opened = container().open::<Sample>(&file).unwrap();
    let mut reports = Vec::new();
    let nothing = opened
        .contents
        .read_part(THINGS.name, &mut reports, |_| Err::<(), _>(()));
    assert_eq!(nothing, None);
    let report = PartReport {
        part: THINGS.name,
        problem: PartProblem::Damaged,
    };
    assert_eq!(opened.access(reports), Access::ReadOnly(vec![report]));
}

#[test]
fn a_part_beyond_the_limit_is_not_stored() {
    let large = vec![b' '; limits::PART + 1];
    assert_eq!(container().store(vec![large]), Err(WriteError::TooLarge));
}
