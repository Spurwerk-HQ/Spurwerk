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
use crate::project_desk::ProjectNotice;
use crate::project_desk::SaveProblem;
use crate::project_desk::VersionKey;

/// What the desk notes about a request.
pub(super) fn request(request: &CollectionRequest) -> String {
    let command = match request {
        CollectionRequest::Undo => return "undo in the Collection".to_owned(),
        CollectionRequest::Redo => return "redo in the Collection".to_owned(),
        CollectionRequest::Save => return "save the Collection".to_owned(),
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
    fn start_command(&mut self, menu: &'static str, command: &str) {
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
    window.start_command("menu-edit", "Undo deletion of vehicles");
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
    window.start_command("menu-file", &command);
    let command = window.text("command-collection-versions");
    window.start_command("menu-file", &command);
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
    window.start_command("menu-file", &command);
    assert_eq!(window.files.requests(), Vec::<String>::new());
}

/// Compares the dialogs with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn collection_dialogs_look() {
    let mut window = open("de-DE", after_a_crash());
    draw_alone(|| window.harness.snapshot("collection-recovery"));
    window.press(Modifiers::NONE, Key::Escape);
    let command = window.text("command-collection-versions");
    window.start_command("menu-file", &command);
    draw_alone(|| window.harness.snapshot("collection-versions"));
}
