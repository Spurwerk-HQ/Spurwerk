// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;

use spwk_testkit::api::DiskFileService;
use spwk_testkit::api::Specification;
use spwk_testkit::api::TestFolder;

use super::*;
use crate::reader::Backup;
use crate::reader::KnownPart;

const KNOWN: [KnownPart; 2] = [
    KnownPart {
        id: "settings",
        schema_version: 1,
    },
    KnownPart {
        id: "themes",
        schema_version: 1,
    },
];

fn put(folder: &TestFolder, name: &str, content: &str) -> FileLocation {
    let place = folder.location(name);
    fs::create_dir_all(place.as_path().parent().unwrap()).unwrap();
    fs::write(place.as_path(), content).unwrap();
    place
}

fn parts(folder: &TestFolder) -> [StoredPart; 2] {
    KNOWN.map(|part| StoredPart {
        id: part.id,
        schema_version: part.schema_version,
        folder: folder.location("root").join(part.id),
    })
}

fn save(
    folder: &TestFolder,
    projects: &[FileLocation],
) -> Result<(FileLocation, Vec<String>), BackupError> {
    let target = folder.location("all.zip");
    let plan = BackupPlan {
        parts: &parts(folder),
        projects,
        application_version: "0.1.0",
        created: 1_798_200_000,
        progress: &Progress::default(),
    };
    let left_out = write(&DiskFileService, &target, &plan)?;
    assert!(plan.projects.is_empty() || plan.progress.percent() == 100);
    Ok((target, left_out))
}

#[test]
fn every_part_and_project_returns_as_it_was() {
    let folder = TestFolder::new();
    put(&folder, "root/settings/settings.toml", "schema = 1\n");
    put(
        &folder,
        "root/themes/night/profile.theme.toml",
        "id = \"night\"\n",
    );
    put(&folder, "root/themes/night/colours.toml", "");
    let one = put(&folder, "one/Layout.spwk", "first");
    let other = put(&folder, "other/layout.spwk", "second");
    let (file, left_out) = save(&folder, &[one, other]).unwrap();
    assert_eq!(left_out, [""; 0]);

    let mut backup = Backup::open(&file, &KNOWN, &Progress::default()).unwrap();
    assert_eq!(backup.created(), 1_798_200_000);
    assert_eq!(backup.application_version(), "0.1.0");
    let files: Vec<_> = backup.parts().iter().map(|part| part.files).collect();
    assert_eq!(files, [1, 2]);
    let projects = backup.projects();
    let names: Vec<_> = projects.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["Layout.spwk", "layout 2.spwk"]);
    assert!(projects.iter().any(|one| one.folder.ends_with("other")));

    let target = folder.location("restored");
    fs::create_dir(target.as_path()).unwrap();
    backup
        .unpack_part(&DiskFileService, "themes", &target, &Progress::default())
        .unwrap();
    let theme = fs::read_to_string(target.join("night").join("profile.theme.toml").as_path());
    assert_eq!(theme.unwrap(), "id = \"night\"\n");
    assert_eq!(backup.project("layout 2.spwk").unwrap(), b"second");
}

#[test]
fn a_file_that_is_no_project_is_left_out_and_told() {
    let folder = TestFolder::new();
    let places = ["notes.txt", ".spwk", "Attic.SPWK"].map(|name| put(&folder, name, "x"));
    let (file, left_out) = save(&folder, &places).unwrap();
    assert_eq!(left_out, ["notes.txt", ".spwk"]);
    let backup = Backup::open(&file, &KNOWN, &Progress::default()).unwrap();
    assert_eq!(backup.projects()[0].name, "Attic.SPWK");
}

#[test]
fn a_part_without_a_folder_is_empty() {
    let folder = TestFolder::new();
    let (file, _) = save(&folder, &[]).unwrap();
    let backup = Backup::open(&file, &KNOWN, &Progress::default()).unwrap();
    assert!(backup.parts().iter().all(|part| part.files == 0));
}

#[test]
fn a_backup_that_fails_leaves_what_was_there() {
    let folder = TestFolder::new();
    put(&folder, "root/settings/settings.toml", "schema = 1\n");
    let missing = folder.location("gone.spwk");
    let failed = save(&folder, std::slice::from_ref(&missing));
    assert_eq!(failed.unwrap_err(), BackupError::File(FileError::NotFound));
    assert_eq!(folder.names().unwrap(), ["root"]);
    let before = put(&folder, "all.zip", "an older backup");
    save(&folder, &[missing]).unwrap_err();
    let kept = fs::read_to_string(before.as_path()).unwrap();
    assert_eq!(kept, "an older backup");
}

#[test]
fn what_lies_too_deep_is_left_out_and_told() {
    let folder = TestFolder::new();
    put(&folder, "root/themes/1/2/3/4/profile.theme.toml", "");
    put(&folder, "root/themes/1/2/3/4/5/profile.theme.toml", "");
    let (_, left_out) = save(&folder, &[]).unwrap();
    assert_eq!(left_out, ["1/2/3/4/5"]);
}

#[test]
fn the_published_schema_and_example_are_what_is_written() {
    let folder = TestFolder::new();
    put(&folder, "root/settings/settings.toml", "schema = 1\n");
    let project = put(&folder, "Layout.spwk", "an example");
    let (file, _) = save(&folder, &[project]).unwrap();
    let backup = Backup::open(&file, &KNOWN, &Progress::default()).unwrap();
    let mut manifest = backup.manifest().clone();
    for project in &mut manifest.projects {
        "C:\\Users\\someone\\Documents".clone_into(&mut project.folder);
    }
    let specification = Specification::new("backup");
    let schema = specification.schema::<Manifest>("1/schemas/manifest-1.json");
    specification
        .check_json("1/schemas/manifest-1.json", &schema)
        .unwrap();
    let example = serde_json::to_value(&manifest).unwrap();
    specification
        .check_json("1/examples/manifest.json", &example)
        .unwrap();
}

#[test]
fn a_cancelled_backup_leaves_no_file() {
    let folder = TestFolder::new();
    put(&folder, "root/settings/settings.toml", "schema = 1\n");
    let progress = Progress::default();
    progress.cancel();
    let plan = BackupPlan {
        parts: &parts(&folder),
        projects: &[],
        application_version: "0.1.0",
        created: 0,
        progress: &progress,
    };
    let cancelled = write(&DiskFileService, &folder.location("all.zip"), &plan);
    assert_eq!(cancelled, Err(BackupError::Cancelled));
    assert_eq!(folder.names().unwrap(), ["root"]);
}
