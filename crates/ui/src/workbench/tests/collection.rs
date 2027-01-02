// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection: saving it, its earlier versions and the question before the program ends.

use std::sync::Arc;
use std::time::Duration;
use std::time::SystemTime;

use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionEdit;

use super::*;
use crate::browser::GuideTopic;
use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionFault;
use crate::collection_desk::CollectionNotice;
use crate::collection_desk::CollectionRequest;
use crate::collection_desk::CollectionState;
use crate::project_desk::Changes;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::SaveProblem;
use crate::project_desk::VersionKey;

/// What the desk notes about a request.
pub(super) fn request(request: &CollectionRequest) -> String {
    let command = match request {
        CollectionRequest::Undo => return "undo in the Collection".to_owned(),
        CollectionRequest::Redo => return "redo in the Collection".to_owned(),
        CollectionRequest::Save => return "save the Collection".to_owned(),
        CollectionRequest::Recover => return "replace the damaged file".to_owned(),
        CollectionRequest::OpenVersion(key) => {
            return format!("restore version {} of the Collection", key.number);
        }
        CollectionRequest::GiveUp(key) => {
            return format!("give up version {} of the Collection", key.number);
        }
        CollectionRequest::Execute(command) => command,
    };
    match command {
        CollectionCommand::AddVehicles(vehicles) => {
            let names = vehicles.iter().map(|vehicle| vehicle.data().name.as_str());
            format!("add {}", Vec::from_iter(names).join(", "))
        }
        CollectionCommand::ChangeVehicle(vehicle) => {
            format!(
                "change {} to {}",
                vehicle.id().number(),
                vehicle.data().name
            )
        }
        CollectionCommand::RemoveVehicles(ids) => {
            let ids = ids.iter().map(|id| id.number().to_string());
            format!("remove {}", Vec::from_iter(ids).join(", "))
        }
        CollectionCommand::RestoreVersion(_) | _ => format!("{command:?}"),
    }
}

fn unsaved() -> ProjectState {
    ProjectState {
        collection: CollectionState {
            changes: Changes::Unsaved,
            undo: Some(CollectionEdit::RemoveVehicles),
            ..CollectionState::default()
        },
        ..ProjectState::default()
    }
}

fn version(number: u64) -> KeptVersion {
    KeptVersion {
        key: VersionKey { project: 1, number },
        name: None,
        time: SystemTime::now() - Duration::from_mins(5),
        is_unsaved: number == 2,
    }
}

fn after_a_crash() -> ProjectState {
    ProjectState {
        collection: CollectionState {
            versions: Arc::new([version(2), version(1)]),
            left_unsaved: Some(version(2)),
            ..CollectionState::default()
        },
        ..ProjectState::default()
    }
}

fn open(language: &str, project: ProjectState) -> Window {
    Start {
        project,
        preferences: in_language(language),
        ..Start::default()
    }
    .open()
}

impl Window {
    fn start_from(&mut self, menu: &'static str, command: &str) {
        let menu = self.text(menu);
        self.go_to_item(&menu, command);
        self.press(Modifiers::NONE, Key::Enter);
        self.harness.run();
    }
}

#[test]
fn quitting_asks_about_changes_of_the_collection() {
    let mut window = open("en-GB", unsaved());
    let commands = window.close();
    assert!(commands.contains(&ViewportCommand::CancelClose));
    assert!(window.is_asking());
    let text = window.text("collection-unsaved");
    assert!(window.harness.query_by_label(&text).is_some());
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.is_asking());
    assert_eq!(window.files.requests(), Vec::<String>::new());

    window.close();
    window.files.change(|content| {
        content.state.collection.changes = Changes::None;
    });
    window.click("Save");
    let requests = window.files.requests();
    assert_eq!(requests, ["save the Collection", "Close all"]);

    let mut window = open("en-GB", unsaved());
    window.close();
    window.click("Discard changes");
    assert_eq!(window.files.requests(), ["Close all"]);
}

#[test]
fn a_failed_save_keeps_the_window_open() {
    let mut window = open("en-GB", unsaved());
    window.close();
    window.click("Save");
    let notice = CollectionNotice::NotSaved(SaveProblem::NoSpace);
    window.files.change(|content| {
        let notice = ProjectNotice::Collection(notice);
        content.messages.push_back(notice.into());
    });
    window.harness.run();
    assert!(!window.is_asking());
    assert!(window.has_dialog());
    assert_eq!(window.files.requests(), ["save the Collection"]);
}

#[test]
fn the_project_is_asked_about_before_the_collection() {
    let mut window = open(
        "en-GB",
        ProjectState {
            changes: Changes::Unsaved,
            ..unsaved()
        },
    );
    window.close();
    let text = window.text("collection-unsaved");
    assert!(window.is_asking());
    assert!(window.harness.query_by_label(&text).is_none());
    window.click("Discard changes");
    assert!(window.harness.query_by_label(&text).is_some());
    window.click("Discard changes");
    assert_eq!(window.files.requests(), ["Close", "Close all"]);
}

#[test]
fn undo_is_about_the_collection_only_in_its_workspace() {
    let mut window = open("en-GB", unsaved());
    window.press(Modifiers::COMMAND, Key::Z);
    assert_eq!(window.files.requests(), Vec::<String>::new());
    window.press(Modifiers::COMMAND, Key::Num4);
    window.start_from("menu-edit", "Undo deletion of vehicles");
    window.press(Modifiers::COMMAND, Key::Z);
    let undo = "undo in the Collection";
    assert_eq!(window.files.requests(), [undo, undo]);
}

#[test]
fn a_crash_leaves_an_offer_for_the_collection() {
    for (button, request) in [
        ("recovery-open", "restore version 2 of the Collection"),
        (
            "project-unsaved-discard",
            "give up version 2 of the Collection",
        ),
    ] {
        let mut window = open("en-GB", after_a_crash());
        assert!(window.is_asking());
        let button = window.text(button);
        window.click(&button);
        assert!(!window.is_asking());
        assert_eq!(window.files.requests(), [request]);
    }
}

#[test]
fn an_earlier_version_and_saving_are_in_the_menu() {
    let mut project = after_a_crash();
    project.collection.left_unsaved = None;
    let mut window = open("en-GB", project);
    let command = window.text("command-save-collection");
    window.start_from("menu-file", &command);
    let command = window.text("command-collection-versions");
    window.start_from("menu-file", &command);
    assert!(window.has_dialog());
    window.click("Restore");
    let requests = window.files.requests();
    let restored = "restore version 2 of the Collection";
    assert_eq!(requests, ["save the Collection", restored]);
}

#[test]
fn a_collection_that_can_only_be_read_is_not_saved() {
    let fault = CollectionFault::Damaged;
    let mut project = unsaved();
    project.collection.access = CollectionAccess::ReadOnly(fault);
    let mut window = open("en-GB", project);
    window.files.change(|content| {
        let notice = ProjectNotice::Collection(CollectionNotice::ReadOnly(fault));
        content.messages.push_back(notice.into());
    });
    window.harness.run();
    assert!(window.has_dialog());
    window.press(Modifiers::NONE, Key::F1);
    let page = Page::Guide {
        topic: GuideTopic::Collection,
        language: "en-GB".to_owned(),
    };
    assert_eq!(*window.opened.borrow(), [page]);
    window.press(Modifiers::NONE, Key::Escape);
    let command = window.text("command-save-collection");
    window.start_from("menu-file", &command);
    assert_eq!(window.files.requests(), Vec::<String>::new());
}

/// A damaged Collection of which these versions are kept.
fn damaged(versions: &[KeptVersion]) -> ProjectState {
    ProjectState {
        collection: CollectionState {
            access: CollectionAccess::ReadOnly(CollectionFault::Damaged),
            versions: versions.into(),
            ..CollectionState::default()
        },
        ..ProjectState::default()
    }
}

impl Window {
    fn tell_collection(&mut self, notice: CollectionNotice) {
        self.files.change(|content| {
            let notice = ProjectNotice::Collection(notice);
            content.messages.push_back(notice.into());
        });
        self.harness.run();
    }
}

#[test]
fn a_damaged_collection_is_replaced_from_its_dialog_and_its_panel() {
    const REQUEST: &str = "replace the damaged file";
    for (versions, label) in [
        (&[version(2), version(1)][..], "collection-recover"),
        (&[], "collection-recover-empty"),
    ] {
        let mut window = open("en-GB", damaged(versions));
        let label = window.text(label);
        window.tell_collection(CollectionNotice::ReadOnly(CollectionFault::Damaged));
        window.click(&label);
        assert!(!window.has_dialog());
        assert_eq!(window.files.requests(), [REQUEST]);

        let failed = CollectionNotice::NotRecovered(SaveProblem::NoSpace);
        window.tell_collection(failed);
        window.click(&label);
        assert_eq!(window.files.requests(), [REQUEST; 2]);

        window.press(Modifiers::COMMAND, Key::Num4);
        window.click(&label);
        assert_eq!(window.files.requests(), [REQUEST; 3]);
    }
}

#[test]
fn only_a_damaged_collection_offers_to_be_replaced() {
    for fault in [CollectionFault::Unreachable, CollectionFault::OtherVersion] {
        let mut project = damaged(&[version(1)]);
        project.collection.access = CollectionAccess::ReadOnly(fault);
        let mut window = open("en-GB", project);
        let label = window.text("collection-recover");
        window.tell_collection(CollectionNotice::ReadOnly(fault));
        assert!(window.has_dialog());
        assert!(window.harness.query_by_label(&label).is_none());
        window.press(Modifiers::NONE, Key::Escape);
        window.press(Modifiers::COMMAND, Key::Num4);
        assert!(window.harness.query_by_label(&label).is_none());
    }
}

#[test]
fn a_toast_says_what_took_the_place_of_the_damaged_file() {
    for (recovered, text) in [
        (
            Some(version(1)),
            "Restored the version of the Collection kept 5 minutes ago.",
        ),
        (
            None,
            "The Collection is empty now. The damaged file is still in the folder of your data.",
        ),
    ] {
        let mut window = open("en-GB", ProjectState::default());
        window.files.change(|content| {
            let message = ProjectMessage::CollectionRecovered(recovered);
            content.messages.push_back(message);
        });
        window.harness.run_steps(2);
        assert!(window.tells(text), "{text}");
    }
}
/// Compares the dialogs with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn collection_dialogs_look() {
    let mut window = open("de-DE", after_a_crash());
    draw_alone(|| window.harness.snapshot("collection-recovery"));
    window.press(Modifiers::NONE, Key::Escape);
    let command = window.text("command-collection-versions");
    window.start_from("menu-file", &command);
    draw_alone(|| window.harness.snapshot("collection-versions"));
}

/// Compares the panel and the dialog in the smallest window with reference images.
#[cfg(windows)]
#[test]
fn a_damaged_collection_looks() {
    let mut window = Start {
        project: damaged(&[version(2), version(1)]),
        preferences: in_language("de-DE"),
        size: smallest(1.0),
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Num4);
    draw_alone(|| window.harness.snapshot("collection-damaged-panel"));
    window.tell_collection(CollectionNotice::ReadOnly(CollectionFault::Damaged));
    draw_alone(|| window.harness.snapshot("collection-damaged-dialog"));
}
