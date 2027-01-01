// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::io::Cursor;
use std::io::Write;

use spwk_testkit::api::TestFolder;
use zip::CompressionMethod;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;
use crate::manifest::FORMAT;
use crate::manifest::Part;
use crate::manifest::Project;
use crate::untrusted;

const KNOWN: [KnownPart; 1] = [KnownPart {
    id: "settings",
    schema_version: 1,
}];

fn manifest() -> Manifest {
    Manifest {
        format: FORMAT.to_owned(),
        schema_version: 1,
        application_version: "0.1.0".to_owned(),
        created: 0,
        parts: vec![Part {
            id: "settings".to_owned(),
            schema_version: 1,
            files: vec![manifest::File {
                path: "settings.toml".to_owned(),
                content: Content::of(b"schema = 1\n"),
            }],
        }],
        projects: vec![Project {
            name: "Layout.spwk".to_owned(),
            folder: "/home".to_owned(),
            content: Content::of(b"layout"),
        }],
    }
}

const FILES: [(&str, &[u8]); 2] = [
    ("parts/settings/settings.toml", b"schema = 1\n"),
    ("projects/Layout.spwk", b"layout"),
];

fn archive(manifest: &Manifest, files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let json = serde_json::to_vec(manifest).unwrap();
    for (name, content) in files.iter().copied().chain([(MANIFEST, &json[..])]) {
        writer.start_file(name, options).unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// Reads a backup whose manifest `change` altered.
fn read_changed(change: impl FnOnce(&mut Manifest)) -> Result<(), BackupError> {
    let mut manifest = manifest();
    change(&mut manifest);
    let file = archive(&manifest, &FILES);
    assert!(untrusted::is_safe(&file));
    Backup::read(Cursor::new(file), &KNOWN, &Progress::default()).map(|_| ())
}

#[test]
fn a_whole_backup_is_opened() {
    assert_eq!(read_changed(|_| ()), Ok(()));
}

#[test]
fn a_damaged_or_missing_file_is_named() {
    let settings = "parts/settings/settings.toml";
    let layout = "projects/Layout.spwk";
    for (files, damaged) in [
        (&[(settings, &b"schema = 2\n"[..]), FILES[1]][..], settings),
        (&[(settings, b"schema = 1\n\n"), FILES[1]], settings),
        (&FILES[..1], layout),
    ] {
        let file = archive(&manifest(), files);
        let error = Backup::read(Cursor::new(file), &KNOWN, &Progress::default()).unwrap_err();
        assert_eq!(error, BackupError::Damaged(vec![damaged.to_owned()]));
    }
}

#[test]
fn a_newer_backup_or_part_is_refused_as_such() {
    let newer = Err(BackupError::Newer);
    assert_eq!(read_changed(|one| one.schema_version = 2), newer);
    let raise = |one: &mut Manifest| one.parts[0].schema_version = 2;
    assert_eq!(read_changed(raise), newer);
}

#[test]
fn a_part_that_the_program_does_not_know_is_passed_over() {
    let file = archive(&manifest(), &FILES);
    let backup = Backup::read(Cursor::new(file), &[], &Progress::default()).unwrap();
    assert_eq!(backup.parts(), []);
    assert_eq!(backup.projects().len(), 1);
}

#[test]
fn a_name_that_leaves_its_folder_is_refused() {
    let refused = Err(BackupError::NoBackup);
    for name in ["../settings.toml", "/etc/passwd", "a\\b", "C:x", "", "nul"] {
        let path = |one: &mut Manifest| name.clone_into(&mut one.parts[0].files[0].path);
        assert_eq!(read_changed(path), refused, "{name}");
        let id = |one: &mut Manifest| name.clone_into(&mut one.parts[0].id);
        assert_eq!(read_changed(id), refused, "{name}");
        let project = |one: &mut Manifest| name.clone_into(&mut one.projects[0].name);
        assert_eq!(read_changed(project), refused, "{name}");
    }
    let nested = |one: &mut Manifest| "a/b.spwk".clone_into(&mut one.projects[0].name);
    assert_eq!(read_changed(nested), refused);
}

/// A restored file lies in a folder of the user, so it cannot be of a kind that a system runs.
#[test]
fn only_the_file_of_a_project_is_one() {
    for name in [
        "run.bat",
        ".bash_profile",
        ".spwk",
        "Attic.spwk.lnk",
        "spwk",
        "Attic\u{202e}.spwk",
    ] {
        let project = |one: &mut Manifest| name.clone_into(&mut one.projects[0].name);
        assert_eq!(read_changed(project), Err(BackupError::NoBackup), "{name}");
    }
}

/// The program shows both in sentences of its own.
#[test]
fn texts_that_say_more_than_they_show_are_refused() {
    let long = "1".repeat(65);
    for text in ["1\n2", "a\u{202e}b", &long] {
        let version = |one: &mut Manifest| text.clone_into(&mut one.application_version);
        assert_eq!(read_changed(version), Err(BackupError::NoBackup), "{text}");
    }
    let long = "a".repeat(4097);
    for text in ["1\n2", "a\u{202e}b", &long] {
        let folder = |one: &mut Manifest| text.clone_into(&mut one.projects[0].folder);
        assert_eq!(read_changed(folder), Err(BackupError::NoBackup), "{text}");
    }
}

#[test]
fn a_file_that_the_manifest_does_not_name_is_refused() {
    let files = [FILES[0], FILES[1], ("projects/run.bat", b"echo")];
    let file = archive(&manifest(), &files);
    let refused = Backup::read(Cursor::new(file), &KNOWN, &Progress::default());
    assert_eq!(refused.unwrap_err(), BackupError::NoBackup);
}

#[test]
fn one_file_cannot_be_named_twice() {
    let twice = |one: &mut Manifest| {
        let mut file = one.parts[0].files[0].clone();
        file.path = file.path.to_uppercase();
        one.parts[0].files.push(file);
    };
    assert_eq!(read_changed(twice), Err(BackupError::NoBackup));
}

#[test]
fn the_files_of_a_part_have_names_that_show_what_they_are() {
    for name in ["a\u{202e}lmot.ftl", "a\u{2028}b.ftl", "a\u{61c}.ftl"] {
        let disguised = |one: &mut Manifest| name.clone_into(&mut one.parts[0].files[0].path);
        assert_eq!(
            read_changed(disguised),
            Err(BackupError::NoBackup),
            "{}",
            name.escape_debug()
        );
    }
}

#[test]
fn a_size_beyond_the_limits_is_refused() {
    let large = |one: &mut Manifest| one.projects[0].content.size = u64::MAX;
    assert_eq!(read_changed(large), Err(BackupError::TooLarge));
}

#[test]
fn other_files_are_no_backup() {
    let no_backup = |file: Vec<u8>| {
        let error = Backup::read(Cursor::new(file), &KNOWN, &Progress::default()).unwrap_err();
        assert_eq!(error, BackupError::NoBackup);
    };
    no_backup(Vec::new());
    no_backup(b"Dear reader".to_vec());
    let mut cut = archive(&manifest(), &FILES);
    cut.truncate(cut.len() / 2);
    no_backup(cut);
    let mut other = manifest();
    other.format = "org.example".to_owned();
    no_backup(archive(&other, &FILES));
}

#[test]
fn a_backup_that_changes_while_it_is_open_is_noticed() {
    let folder = TestFolder::new();
    let place = folder.location("all.zip");
    fs::write(place.as_path(), archive(&manifest(), &FILES)).unwrap();
    let mut backup = Backup::open(&place, &KNOWN, &Progress::default()).unwrap();
    let mut bytes = fs::read(place.as_path()).unwrap();
    let mut places = bytes.windows(6);
    let start = places.position(|part| part == b"layout").unwrap();
    bytes[start] = b'L';
    fs::write(place.as_path(), bytes).unwrap();
    let damaged = BackupError::Damaged(vec!["projects/Layout.spwk".to_owned()]);
    assert_eq!(backup.project("Layout.spwk"), Err(damaged));
}
