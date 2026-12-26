// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection with its file, its earlier versions and what is left after a crash.

use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionEdit;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_ui::api::CollectionAccess;
use spwk_ui::api::CollectionFault;
use spwk_ui::api::CollectionNotice;
use spwk_ui::api::CollectionRequest;
use spwk_ui::api::CollectionState;

use super::*;
use crate::collection_keeper::CollectionFolders;

const FILE: &str = "collection.zip";

/// The folders of a data root for the Collection, and one for Projects.
struct Places {
    collection: TestFolder,
    versions: TestFolder,
    projects: TestFolder,
}

impl Places {
    fn new() -> Self {
        Self {
            collection: TestFolder::new(),
            versions: TestFolder::new(),
            projects: TestFolder::new(),
        }
    }

    fn run(&self, test: impl FnOnce(&mut ModelThread)) {
        let folders = Folders {
            collection: CollectionFolders {
                file: Some(self.collection.location("")),
                versions: Some(self.versions.location("")),
            },
            ..Folders::default()
        };
        with_folders(folders, test);
    }

    fn file(&self) -> FileLocation {
        self.collection.location(FILE)
    }

    /// Saves a Collection with these vehicles.
    fn save(&self, names: &[&str]) {
        self.run(|desk| {
            change(desk, add(names));
            change(desk, CollectionRequest::Save);
        });
    }
}

fn add(names: &[&str]) -> CollectionRequest {
    let vehicles = names.iter().map(|name| {
        NewVehicle::new(VehicleData {
            name: (*name).to_owned(),
            ..VehicleData::default()
        })
        .unwrap()
    });
    CollectionRequest::Execute(CollectionCommand::AddVehicles(vehicles.collect()))
}

/// Asks for `request` and waits until it is done.
fn change(desk: &mut ModelThread, request: CollectionRequest) -> CollectionState {
    ask(desk, ProjectRequest::Collection(request)).collection
}

fn names(state: &CollectionState) -> Vec<&str> {
    let vehicles = state.collection.vehicles();
    vehicles
        .map(|vehicle| vehicle.data().name.as_str())
        .collect()
}

fn told(desk: &mut ModelThread) -> Option<CollectionNotice> {
    let message = desk.take_message()?;
    let ProjectMessage::Notice(ProjectNotice::Collection(notice)) = message else {
        panic!("{message:?}");
    };
    Some(notice)
}

#[test]
fn vehicles_are_added_as_one_step_and_saved_on_command() {
    let places = Places::new();
    places.run(|desk| {
        assert_eq!(names(&settled(desk).collection), Vec::<&str>::new());
        let state = change(desk, add(&["Shunter", "Tank wagon"]));
        assert_eq!(names(&state), ["Shunter", "Tank wagon"]);
        assert_eq!(state.changes, Changes::Unsaved);
        assert_eq!(state.undo, Some(CollectionEdit::AddVehicles));
        assert_eq!(names(&change(desk, CollectionRequest::Undo)).len(), 0);
        change(desk, CollectionRequest::Redo);
        assert!(!places.file().as_path().exists());
        let state = change(desk, CollectionRequest::Save);
        assert_eq!(state.changes, Changes::None);
        assert_eq!(desk.state().changes, Changes::None);
    });
    places.run(|desk| {
        let state = settled(desk).collection;
        assert_eq!(names(&state), ["Shunter", "Tank wagon"]);
        assert_eq!((state.changes, state.undo), (Changes::None, None));
    });
}

#[test]
fn saving_a_project_saves_the_changes_of_the_collection_too() {
    let places = Places::new();
    let project = places.projects.location("Harbour.spwk");
    places.run(|desk| {
        ask(desk, ProjectRequest::SaveAs(project));
        assert!(!places.file().as_path().exists());
        change(desk, add(&["Shunter"]));
        let state = ask(desk, ProjectRequest::Save);
        assert_eq!(state.collection.changes, Changes::None);
    });
    assert!(places.file().as_path().exists());
}

#[test]
fn a_failed_save_leaves_the_changes_unsaved() {
    let places = Places::new();
    places.run(|desk| {
        settled(desk);
        // A folder in its place keeps the file from being written.
        fs::create_dir(places.file().as_path()).unwrap();
        let state = change(desk, add(&["Shunter"]));
        assert_eq!(state.changes, Changes::Unsaved);
        let state = change(desk, CollectionRequest::Save);
        assert_eq!(state.changes, Changes::Unsaved);
        assert!(matches!(told(desk), Some(CollectionNotice::NotSaved(_))));
    });
}

#[test]
fn a_damaged_file_stays_and_a_version_can_take_its_place_once_it_is_gone() {
    let places = Places::new();
    places.save(&["Shunter"]);
    places.save(&["Tank wagon"]);
    damage(&places.file());
    let damaged = fs::read(places.file().as_path()).unwrap();
    places.run(|desk| {
        let state = settled(desk).collection;
        let fault = CollectionFault::Damaged;
        assert_eq!(state.access, CollectionAccess::ReadOnly(fault));
        assert_eq!(told(desk), Some(CollectionNotice::ReadOnly(fault)));
        let state = change(desk, add(&["Refused"]));
        assert_eq!(names(&state), Vec::<&str>::new());
        change(desk, CollectionRequest::Save);
        ask(
            desk,
            ProjectRequest::SaveAs(places.projects.location("a.spwk")),
        );
    });
    assert_eq!(fs::read(places.file().as_path()).unwrap(), damaged);

    fs::remove_file(places.file().as_path()).unwrap();
    places.run(|desk| {
        let state = settled(desk).collection;
        let version = state.versions.first().expect("a version is kept").key;
        let state = change(desk, CollectionRequest::OpenVersion(version));
        assert_eq!(names(&state), ["Shunter"]);
    });
}

#[test]
fn the_newest_readable_version_takes_the_place_of_a_damaged_file() {
    let places = Places::new();
    places.save(&["Shunter"]);
    places.save(&["Tank wagon"]);
    places.save(&["Railcar"]);
    damage(&places.file());
    let damaged = fs::read(places.file().as_path()).unwrap();
    places.run(|desk| {
        let newest = settled(desk).collection.versions.first().unwrap().clone();
        told(desk);
        let state = change(desk, CollectionRequest::Recover);
        assert_eq!(names(&state), ["Shunter", "Tank wagon"]);
        assert_eq!(state.access, CollectionAccess::Editable);
        assert_eq!((state.changes, state.undo), (Changes::None, None));
        let recovered = ProjectMessage::CollectionRecovered(Some(newest));
        assert_eq!(desk.take_message(), Some(recovered));
        let kept = state.versions.len();
        change(desk, add(&["Crane"]));
        let state = change(desk, CollectionRequest::Save);
        assert_eq!(state.versions.len(), kept + 1);
    });
    let unused = places.collection.location("collection.unused.zip");
    assert_eq!(fs::read(unused.as_path()).unwrap(), damaged);
    places.run(|desk| {
        let state = settled(desk).collection;
        assert_eq!(names(&state), ["Shunter", "Tank wagon", "Crane"]);
        assert_eq!(desk.take_message(), None);
    });
}

#[test]
fn a_damaged_file_without_a_version_gives_way_to_an_empty_collection() {
    let places = Places::new();
    places.save(&["Shunter"]);
    damage(&places.file());
    places.run(|desk| {
        settled(desk);
        told(desk);
        let state = change(desk, CollectionRequest::Recover);
        assert_eq!(names(&state), Vec::<&str>::new());
        assert_eq!(state.access, CollectionAccess::Editable);
        let recovered = ProjectMessage::CollectionRecovered(None);
        assert_eq!(desk.take_message(), Some(recovered));
    });
}

#[test]
fn a_damaged_file_stays_if_no_copy_of_it_can_be_kept() {
    let places = Places::new();
    places.save(&["Shunter"]);
    damage(&places.file());
    let damaged = fs::read(places.file().as_path()).unwrap();
    // A folder under the name of the copy keeps it from being written.
    let unused = places.collection.location("collection.unused.zip");
    fs::create_dir(unused.as_path()).unwrap();
    places.run(|desk| {
        settled(desk);
        told(desk);
        let state = change(desk, CollectionRequest::Recover);
        let fault = CollectionFault::Damaged;
        assert_eq!(state.access, CollectionAccess::ReadOnly(fault));
        let notice = told(desk);
        assert!(
            matches!(notice, Some(CollectionNotice::NotRecovered(_))),
            "{notice:?}"
        );
    });
    assert_eq!(fs::read(places.file().as_path()).unwrap(), damaged);
}

#[test]
fn a_crash_loses_nothing_that_was_kept() {
    let places = Places::new();
    places.save(&["Shunter"]);
    let saved = fs::read(places.file().as_path()).unwrap();
    places.run(|desk| {
        change(desk, add(&["Tank wagon"]));
    });
    assert_eq!(fs::read(places.file().as_path()).unwrap(), saved);

    for _ in 0..2 {
        places.run(|desk| {
            let state = settled(desk).collection;
            assert_eq!(names(&state), ["Shunter"]);
            let left = state.left_unsaved.expect("still not saved");
            let state = change(desk, CollectionRequest::OpenVersion(left.key));
            assert_eq!(names(&state), ["Shunter", "Tank wagon"]);
            assert_eq!(state.changes, Changes::Unsaved);
            assert_eq!(state.undo, Some(CollectionEdit::RestoreVersion));
        });
    }
    places.run(|desk| {
        let left = settled(desk).collection.left_unsaved.unwrap();
        change(desk, CollectionRequest::OpenVersion(left.key));
        let state = change(desk, CollectionRequest::Save);
        assert!(!state.versions.iter().any(|version| version.is_unsaved));
    });
    places.run(|desk| {
        let state = settled(desk).collection;
        assert_eq!(state.left_unsaved, None);
        assert_eq!(names(&state), ["Shunter", "Tank wagon"]);
    });
}

#[test]
fn changes_that_the_user_does_not_want_are_not_offered() {
    let places = Places::new();
    let crash = || {
        places.run(|desk| {
            change(desk, add(&["Shunter"]));
        });
    };
    crash();
    places.run(|desk| {
        let left = settled(desk).collection.left_unsaved.unwrap();
        change(desk, CollectionRequest::GiveUp(left.key));
    });
    places.run(|desk| assert_eq!(settled(desk).collection.left_unsaved, None));

    crash();
    places.run(|desk| {
        let left = settled(desk).collection.left_unsaved.unwrap();
        change(desk, CollectionRequest::OpenVersion(left.key));
        ask(desk, ProjectRequest::CloseAll);
    });
    places.run(|desk| {
        let state = settled(desk).collection;
        assert_eq!(
            (state.left_unsaved, state.collection.vehicles().len()),
            (None, 0)
        );
    });
}

#[test]
fn every_open_project_shows_the_same_collection() {
    let places = Places::new();
    places.run(|desk| {
        change(desk, add(&["Shunter"]));
        let state = ask(desk, ProjectRequest::New);
        assert_eq!(names(&state.collection), ["Shunter"]);
        let state = ask(desk, ProjectRequest::Undo);
        assert_eq!(names(&state.collection), ["Shunter"]);
    });
}
