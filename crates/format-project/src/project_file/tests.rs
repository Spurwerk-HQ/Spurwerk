// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::env;

use glam::DVec2;
use proptest::prelude::*;
use spwk_attachment::api::Attachment;
use spwk_format_container::api::Entry;
use spwk_format_container::api::History;
use spwk_format_container::api::LARGEST_PARTS;
use spwk_format_container::api::MigrationFailed;
use spwk_format_container::api::Owner;
use spwk_format_container::api::Part;
use spwk_format_container::api::compress;
use spwk_format_container::api::decompress;
use spwk_format_container::api::read_archive;
use spwk_format_container::api::write_archive;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_project::api::ArticleUse;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::check_storage;
use spwk_testkit::api::sample_photo;
use spwk_track::api::Alternative;
use spwk_track::api::DrawingShape;
use spwk_track::api::Note;
use spwk_track::api::NoteFile;

use super::*;
use crate::parts::ATTACHMENTS;
use crate::parts::PROJECT;
use crate::parts::TRACK;
use crate::sample;

const VERSION: &str = "0.1.0";

fn storage() -> ProjectFile {
    ProjectFile::new(VERSION)
}

fn sample_file() -> Vec<u8> {
    let [_, (_, project)] = sample::all();
    storage().write(&project).unwrap()
}

/// The fuzzer starts from these, so they have to lead past the first check.
#[test]
fn the_samples_of_the_fuzz_target_are_whole_files() {
    for sample in [
        include_str!("../../../../fuzz/corpus/project/empty.txt"),
        include_str!("../../../../fuzz/corpus/project/small-layout.txt"),
    ] {
        let entries: Vec<_> = sample.split("\n---\n").map(str::as_bytes).collect();
        let [manifest, project, articles, track, files @ ..] = entries.as_slice() else {
            panic!("an entry is missing");
        };
        let file = file_of(manifest, [project, articles, track], files).unwrap();
        // The version that the samples and the fuzz target name.
        let opened = ProjectFile::new("1.0.0").read(&file).unwrap();
        assert_eq!(opened.access, Access::Editable);
    }
}

/// The entries of a file with their names, for a test to change.
type Entries = Vec<(String, Vec<u8>)>;

fn entries(file: &[u8]) -> Entries {
    let entries = read_archive(file).unwrap().into_iter();
    entries
        .map(|entry| (entry.name.to_owned(), entry.content.to_vec()))
        .collect()
}

fn archived(entries: &Entries) -> Vec<u8> {
    let entries: Vec<_> = entries
        .iter()
        .map(|(name, content)| Entry::new(name, content))
        .collect();
    write_archive(&entries).unwrap()
}

/// The sample file after `change` was made to its entries.
fn changed(change: impl FnOnce(&mut Entries)) -> Vec<u8> {
    let mut entries = entries(&sample_file());
    change(&mut entries);
    archived(&entries)
}

fn edit_manifest(entries: &mut Entries, change: impl FnOnce(&mut Manifest)) {
    let mut manifest: Manifest = serde_json::from_slice(&entries[0].1).unwrap();
    change(&mut manifest);
    entries[0].1 = serde_json::to_vec(&manifest).unwrap();
}

fn read(file: &[u8]) -> Result<Opened<Project>, ReadError> {
    storage().read(file)
}

#[test]
fn keeps_the_rules_of_the_storage_port() {
    check_storage(storage, &sample::all().map(|(_, project)| project)).unwrap();
}

#[test]
fn a_platform_finds_the_format_at_a_fixed_place() {
    let file = sample_file();
    assert_eq!(&file[30..43], b"manifest.json");
    assert!(file[43..].starts_with(br#"{"format":"org.spurwerk.project""#));
}

#[test]
fn a_damaged_part_leaves_the_others() {
    let [_, (_, project)] = sample::all();
    for (place, name) in CORE.into_iter().enumerate() {
        let mut file = sample_file();
        let content = entries(&file).swap_remove(place + 1).1;
        let at = file
            .windows(content.len())
            .position(|bytes| bytes == content)
            .unwrap();
        file[at + content.len() - 1] ^= 1;
        let opened = read(&file).unwrap();
        let report = PartReport {
            part: name,
            problem: PartProblem::Damaged,
        };
        assert_eq!(opened.access, Access::ReadOnly(vec![report]));
        let kept = &opened.scope;
        let has_settings = kept.settings() == project.settings();
        assert_eq!(has_settings, name != PROJECT);
        let count = if name == TRACK { 0 } else { 10 };
        assert_eq!(kept.track().pieces().len(), count);

        let copy = storage().write(kept).unwrap();
        let reopened = read(&copy).unwrap();
        assert_eq!(reopened.access, Access::Editable);
    }
}

#[test]
fn articles_of_a_damaged_part_are_lost_but_their_pieces_stay() {
    let file = changed(|entries| entries[2].1 = compress(b"{}").unwrap());
    let opened = read(&file).unwrap();
    let mut used = opened.scope.used_articles();
    assert!(used.all(|article| matches!(article, ArticleUse::Lost(_))));
    let with_shape = opened.scope.track().pieces();
    assert_eq!(
        with_shape.filter(|piece| piece.geometry.is_some()).count(),
        5
    );
}

#[test]
fn an_imported_turnout_keeps_its_ways_and_its_origin() {
    let [_, (_, written)] = sample::all();
    let read = read(&sample_file()).unwrap().scope;
    let imported = |project: &Project| {
        let pieces = project.track().pieces();
        pieces
            .filter(|piece| piece.imported_as.is_some())
            .cloned()
            .collect::<Vec<_>>()
    };
    let kept = imported(&read);
    assert_eq!(kept, imported(&written));
    let geometry = kept[0].geometry.as_deref().unwrap();
    let positions: Vec<_> = geometry
        .positions()
        .iter()
        .map(|position| position.name.as_str())
        .collect();
    assert_eq!(positions, ["Normal", "Reverse"]);
}

#[test]
fn a_newer_part_is_read_as_far_as_it_is_known() {
    let newer = |entries: &mut Entries| {
        edit_manifest(entries, |manifest| manifest.parts[2].schema_version = 2);
    };
    let known = read(&changed(newer)).unwrap();
    assert_eq!(known.access, Access::ReadOnly(Vec::new()));
    assert_eq!(known.scope.track().pieces().len(), 10);

    let unknown = read(&changed(|entries| {
        newer(entries);
        entries[3].1 = compress(br#"{"tunnels":[]}"#).unwrap();
    }));
    let report = PartReport {
        part: TRACK,
        problem: PartProblem::Newer,
    };
    assert_eq!(unknown.unwrap().access, Access::ReadOnly(vec![report]));
}

/// A schema of the settings that called the title otherwise in its first version.
const RENAMED_TITLE: Histories = [
    History::new(&[|mut part| {
        let part_members = part.as_object_mut().ok_or(MigrationFailed)?;
        let title = part_members.remove("name").ok_or(MigrationFailed)?;
        part_members.insert("title".to_owned(), title);
        Ok(part)
    }]),
    History::new(&[]),
    History::new(&[]),
];

#[test]
fn an_earlier_part_is_carried_over_and_saved_in_the_present_version() {
    let sample = sample_file();
    let expected = read(&sample).unwrap().scope;
    let earlier = changed(|entries| {
        let json = decompress(&entries[1].1).unwrap();
        let json = String::from_utf8(json)
            .unwrap()
            .replace("\"title\"", "\"name\"");
        entries[1].1 = compress(json.as_bytes()).unwrap();
    });
    let mut storage = ProjectFile::with_histories(VERSION, RENAMED_TITLE);
    let opened = storage.read(&earlier).unwrap();
    assert_eq!(opened.access, Access::Editable);
    assert_eq!(opened.scope.settings(), expected.settings());

    let mut saved = entries(&storage.write(&opened.scope).unwrap());
    let manifest: Manifest = serde_json::from_slice(&saved[0].1).unwrap();
    let versions = manifest.parts.iter().map(|part| part.schema_version);
    assert_eq!(versions.collect::<Vec<_>>(), [2, 1, 1]);
    saved.remove(0);
    let mut unchanged = entries(&sample);
    unchanged.remove(0);
    assert_eq!(saved, unchanged);
}

#[test]
fn a_part_that_cannot_be_carried_over_is_reported_and_the_file_not_replaced() {
    let mut storage = ProjectFile::with_histories(VERSION, RENAMED_TITLE);
    let opened = storage.read(&sample_file()).unwrap();
    let report = PartReport {
        part: PROJECT,
        problem: PartProblem::NotMigrated,
    };
    assert_eq!(opened.access, Access::ReadOnly(vec![report]));
    assert_eq!(opened.scope.track().pieces().len(), 10);
}

#[test]
fn parts_of_extensions_stay_as_they_are() {
    let frame = compress(b"anything").unwrap();
    let file = changed(|entries| {
        let part = Part {
            name: "ext/org.example.trees".to_owned(),
            schema_version: 7,
            owner: Owner::Extension {
                package: "org.example.trees".to_owned(),
                version: "2.1.0".to_owned(),
            },
        };
        entries.insert(4, (part.entry_name(), frame.clone()));
        edit_manifest(entries, |manifest| manifest.parts.push(part));
    });
    let mut storage = storage();
    let opened = storage.read(&file).unwrap();
    assert_eq!(opened.access, Access::Editable);
    assert_eq!(storage.write(&opened.scope), Ok(file));
}

#[test]
fn refuses_files_that_break_the_format() {
    let unnamed = changed(|entries| entries.push(("notes.txt".to_owned(), Vec::new())));
    let missing = changed(|entries| {
        entries.pop();
        edit_manifest(entries, |manifest| {
            manifest.parts.pop();
        });
    });
    let twice = changed(|entries| {
        let part = entries[1].clone();
        entries.push(part);
        edit_manifest(entries, |manifest| {
            manifest.parts.push(manifest.parts[0].clone());
        });
    });
    let unpacked = changed(|entries| entries[1].1 = br#"{"title":""}"#.to_vec());
    let stolen = changed(|entries| {
        edit_manifest(entries, |manifest| {
            manifest.parts[0].owner = Owner::Extension {
                package: "project".to_owned(),
                version: "1".to_owned(),
            };
        });
    });
    for file in [unnamed, missing, twice, unpacked, stolen] {
        assert!(matches!(read(&file), Err(ReadError::Refused(_))));
    }
    let other = changed(|entries| entries.remove(0).0.clear());
    assert_eq!(read(&other), Err(ReadError::NotThisKind));
    assert_eq!(read(b"PK"), Err(ReadError::NotThisKind));
}

#[test]
fn a_file_of_another_pre_release_is_refused() {
    let refused = ProjectFile::new("0.2.0").read(&sample_file());
    assert_eq!(refused, Err(ReadError::OtherPreRelease(VERSION.to_owned())));
}

#[test]
fn contents_beyond_the_limits_are_refused_before_they_are_unpacked() {
    let half = vec![b' '; LARGEST_PARTS / 2];
    let frame = compress(&half).unwrap();
    let file = changed(|entries| {
        for (_, content) in entries.iter_mut().skip(1) {
            content.clone_from(&frame);
        }
    });
    assert_eq!(read(&file), Err(ReadError::TooLarge));
}

#[test]
fn references_that_lead_nowhere_are_damage() {
    let plan = |json: &str| {
        let json = json.to_owned().into_bytes();
        changed(|entries| entries[3].1 = compress(&json).unwrap())
    };
    let layer = r#"{"id":1,"name":"","visible":true,"locked":false,"module":false}"#;
    let piece = r#"{"id":ID,"layer":LAYER,"article":"00000000-0000-4000-8000-000000000000","placement":{"atMm":[0,0],"rotationDeg":0,"mirrored":false},"locked":false}"#;
    let with = |id: &str, on: &str| {
        let piece = piece.replace("ID", id).replace("LAYER", on);
        format!(r#"{{"layers":[{layer}],"pieces":[{piece}],"connections":[],"drawings":[]}}"#)
    };
    let no_layer = r#"{"layers":[],"pieces":[],"connections":[],"drawings":[]}"#.to_owned();
    let twice =
        format!(r#"{{"layers":[{layer},{layer}],"pieces":[],"connections":[],"drawings":[]}}"#);
    let note = r#"{"layers":[LAYER],"pieces":[],"connections":[],"drawings":[{"id":2,"layer":1,"locked":false,"shape":{"kind":"note","atMm":[0,0],"text":"","link":"file:///plan"}}]}"#;
    let note = note.replace("LAYER", layer);
    assert_eq!(
        read(&plan(&note.replace(",\"link\":\"file:///plan\"", "")))
            .unwrap()
            .access,
        Access::Editable
    );
    for json in [
        note,
        with("2", "1"),
        with("1", "1"),
        with("2", "3"),
        with("0", "1"),
        no_layer,
        twice,
    ] {
        let opened = read(&plan(&json)).unwrap();
        assert!(matches!(opened.access, Access::ReadOnly(_)), "{json}");
    }
}

/// An empty Project with a photo that names someone.
fn with_photo(alternative: Alternative) -> Project {
    let photo = Attachment::new(&sample_photo(AUTHOR), "PNG").unwrap();
    let mut editor = Editor::new(Project::default());
    let mut note = Note {
        at: DVec2::ZERO,
        text: String::new(),
        link: None,
        files: Vec::new(),
    };
    let shape = DrawingShape::Note(note.clone());
    let layer = ObjectId::FIRST;
    let added = editor.execute(Command::Annotate { shape, layer }).unwrap();
    let object = added.new_objects().next().unwrap();
    note.files = vec![NoteFile {
        alternative,
        ..NoteFile::new(photo.hash())
    }];
    let attachment = photo;
    let attach = Command::Attach {
        note: object,
        attachment,
    };
    editor.execute(attach).unwrap();
    let shape = DrawingShape::Note(note);
    editor.execute(Command::Redraw { object, shape }).unwrap();
    editor.project().clone()
}

const AUTHOR: &str = "Mira Beispiel";

#[test]
fn a_photo_and_its_description_are_read_again() {
    for alternative in [
        Alternative::Missing,
        Alternative::Decorative,
        Alternative::Text("The harbour".to_owned()),
    ] {
        let project = with_photo(alternative);
        let file = storage().write(&project).unwrap();
        let opened = read(&file).unwrap();
        assert_eq!(opened.access, Access::Editable);
        assert_eq!(opened.scope.track(), project.track());
        let photos: Vec<_> = opened.scope.used_attachments().cloned().collect();
        assert_eq!(
            photos,
            project.used_attachments().cloned().collect::<Vec<_>>()
        );
        assert_eq!(photos.len(), 1);
    }
}

#[test]
fn a_file_tells_nothing_about_its_writer() {
    let mut texts = vec![AUTHOR.to_owned()];
    texts.push(env!("CARGO_MANIFEST_DIR").to_owned());
    let names = [
        "USERNAME",
        "USER",
        "COMPUTERNAME",
        "HOSTNAME",
        "HOME",
        "USERPROFILE",
    ];
    // A shorter name could be part of any word.
    let is_telling = |name: &String| name.len() > 3 && name != "root";
    texts.extend(names.into_iter().filter_map(|name| env::var(name).ok()));
    texts.retain(is_telling);
    let [_, (_, layout)] = sample::all();
    for project in [layout, with_photo(Alternative::Missing)] {
        let file = storage().write(&project).unwrap();
        for (name, content) in entries(&file) {
            let content = decompress(&content).unwrap_or(content);
            for text in &texts {
                let has_text = content
                    .windows(text.len())
                    .any(|part| part == text.as_bytes());
                assert!(!has_text && !name.contains(text), "{name} holds {text}");
            }
        }
    }
}

#[test]
fn what_no_note_names_is_not_saved() {
    let project = with_photo(Alternative::Missing);
    let object = project.track().drawings().next().unwrap().id;
    let mut editor = Editor::new(project);
    editor.execute(Command::Remove([object].into())).unwrap();
    let count = |editor: &Editor| entries(&storage().write(editor.project()).unwrap()).len();
    assert_eq!(count(&editor), 4);
    editor.undo();
    assert_eq!(count(&editor), 5);
}

#[test]
fn a_damaged_attachment_leaves_the_rest() {
    let mut file = sample_file();
    let content = sample::attachment().content().to_vec();
    let mut places = file.windows(content.len());
    let at = places.position(|bytes| bytes == content).unwrap();
    file[at] ^= 1;
    let opened = read(&file).unwrap();
    let report = PartReport {
        part: ATTACHMENTS,
        problem: PartProblem::Damaged,
    };
    assert_eq!(opened.access, Access::ReadOnly(vec![report]));
    assert_eq!(opened.scope.track().files().count(), 0);
    assert_eq!(opened.scope.track().drawings().len(), 10);
    let copy = storage().write(&opened.scope).unwrap();
    assert_eq!(read(&copy).unwrap().access, Access::Editable);
}

/// A Project of another program that left the metadata of a photo in it.
#[test]
fn an_image_with_metadata_counts_as_damaged() {
    let written = storage().write(&with_photo(Alternative::Missing)).unwrap();
    let mut entries = entries(&written);
    let photo = sample_photo(AUTHOR);
    let [old, new] = [&entries[4].1, &photo].map(|content| ContentHash::of(content).to_string());
    let track = String::from_utf8(decompress(&entries[3].1).unwrap()).unwrap();
    entries[3].1 = compress(track.replace(&old, &new).as_bytes()).unwrap();
    let name = entries[4].0.replace(&old, &new);
    let manifest = String::from_utf8(entries[0].1.clone()).unwrap();
    let old_size = format!("\"size\":{}", entries[4].1.len());
    let new_size = format!("\"size\":{}", photo.len());
    let manifest = manifest.replace(&old, &new).replace(&old_size, &new_size);
    entries[0].1 = manifest.into_bytes();
    entries[4] = (name, photo);

    let opened = read(&archived(&entries)).unwrap();
    let report = PartReport {
        part: ATTACHMENTS,
        problem: PartProblem::Damaged,
    };
    assert_eq!(opened.access, Access::ReadOnly(vec![report]));
    assert_eq!(opened.scope.used_attachments().count(), 0);
    assert_eq!(opened.scope.track().drawings().len(), 1);
}

#[test]
fn an_attachment_is_named_by_what_it_holds() {
    let other = changed(|entries| entries[4].1[0] ^= 1);
    let opened = read(&other).unwrap();
    assert!(matches!(opened.access, Access::ReadOnly(_)));

    let missing = changed(|entries| {
        entries.pop();
        edit_manifest(entries, |manifest| manifest.attachments.clear());
    });
    let report = PartReport {
        part: TRACK,
        problem: PartProblem::Damaged,
    };
    let opened = read(&missing).unwrap();
    assert_eq!(opened.access, Access::ReadOnly(vec![report]));

    let longer = changed(|entries| entries[4].1.push(0));
    let renamed = changed(|entries| {
        let name = entries[4].0.replace("txt", "exe");
        entries[4].0.clone_from(&name);
        edit_manifest(entries, |manifest| manifest.attachments[0].name = name);
    });
    for file in [longer, renamed] {
        assert!(matches!(read(&file), Err(ReadError::Refused(_))));
    }
}

proptest! {
    /// Changed bytes give an error or a Project, and what is opened can be written.
    #[test]
    fn a_changed_file_never_panics(
        changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4),
        part in 0_usize..4,
    ) {
        let mut entries = entries(&sample_file());
        let mut json = if part == 0 {
            entries[0].1.clone()
        } else {
            decompress(&entries[part].1).unwrap()
        };
        for (place, byte) in changes {
            let place = place.index(json.len());
            json[place] = byte;
        }
        entries[part].1 = if part == 0 { json } else { compress(&json).unwrap() };
        if let Ok(opened) = read(&archived(&entries)) {
            let written = storage().write(&opened.scope).unwrap();
            let again = read(&written).unwrap().scope;
            prop_assert_eq!(again.settings(), opened.scope.settings());
            prop_assert_eq!(again.track(), opened.scope.track());
            prop_assert!(again.used_articles().eq(opened.scope.used_articles()));
        }
    }
}
