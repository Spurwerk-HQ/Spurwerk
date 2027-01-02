// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

use super::*;
use crate::api::Ending;
use crate::backup_desk::BackupAnswer;
use crate::backup_desk::BackupFailure;
use crate::backup_desk::BackupRequest;
use crate::preferences::PreReleaseQuestion;
use crate::project_desk::Changes;
use crate::recent_projects::RecentProjects;
use crate::removal_desk::RemovableFolder;
use crate::removal_desk::RemovableKind;
use crate::removal_desk::RemovalAnswer;
use crate::removal_desk::RemovalDesk;
use crate::removal_desk::RemovalObstacle;
use crate::removal_desk::RemovalRequest;
use crate::removal_desk::RemovedFolder;
use crate::removal_window::RemovalSetup;
use crate::removal_window::RemovalWindow;

/// A desk that notes what it is asked and answers what the test tells it; at first it finds
/// nothing.
#[derive(Clone, Debug)]
pub(super) struct Removals(Rc<RefCell<Content>>);

#[derive(Debug)]
struct Content {
    requests: Vec<RemovalRequest>,
    answer: Option<RemovalAnswer>,
}

impl Default for Removals {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Content {
            requests: Vec::new(),
            answer: Some(found(Vec::new())),
        })))
    }
}

impl Removals {
    pub(super) fn desk(&self) -> Box<dyn RemovalDesk> {
        Box::new(self.clone())
    }

    fn answer(&self, answer: RemovalAnswer) {
        self.0.borrow_mut().answer = Some(answer);
    }

    fn last_request(&self) -> Option<RemovalRequest> {
        self.0.borrow().requests.last().cloned()
    }
}

impl RemovalDesk for Removals {
    fn ask(&mut self, request: RemovalRequest) {
        self.0.borrow_mut().requests.push(request);
    }

    fn take_answer(&mut self) -> Option<RemovalAnswer> {
        self.0.borrow_mut().answer.take()
    }
}

const fn found(folders: Vec<RemovableFolder>) -> RemovalAnswer {
    RemovalAnswer::Found {
        folders,
        may_miss_some: false,
    }
}

fn place(path: &str) -> FileLocation {
    FileLocation::new(PathBuf::from(path))
}

fn folder(path: &str, kind: RemovableKind) -> RemovableFolder {
    RemovableFolder {
        folder: place(path),
        kind,
        bytes: 2_000_000,
        obstacle: None,
    }
}

const OLD: &str = "/data/pre-releases/0.2.0";
const OLDER: &str = "/data/pre-releases/0.1.0";

/// A workbench whose start found the data of two other pre-releases.
fn with_pre_releases() -> Window {
    let mut window = Start::default().open();
    let folders = [OLDER, OLD].map(|path| folder(path, RemovableKind::PreRelease));
    window.removals.answer(found(folders.into()));
    let flow = &mut window.harness.state_mut().removal;
    flow.begin(RemovalPurpose::PreReleases);
    window.harness.run_steps(4);
    window
}

fn has_button(window: &Window, id: &'static str) -> bool {
    let label = window.text(id);
    let button = window.harness.query_by_role_and_label(Role::Button, &label);
    button.is_some()
}

#[test]
fn a_start_offers_the_data_of_other_pre_releases_and_chooses_none() {
    let mut window = with_pre_releases();
    let requests = window.removals.0.borrow().requests.clone();
    assert_eq!(requests, [const { RemovalRequest::FindPreReleases }; 2]);
    assert!(window.has_dialog());
    assert!(!has_button(&window, "removal-delete"));
    assert!(!has_button(&window, "removal-back-up"));
    window.switch("Version 0.2.0, 2.0 MB");
    window.activate_button("removal-delete");
    let remove = RemovalRequest::Remove(vec![place(OLD)]);
    assert_eq!(window.removals.last_request(), Some(remove));
    window
        .removals
        .answer(RemovalAnswer::Removed(vec![RemovedFolder {
            folder: place(OLD),
            obstacle: Some(RemovalObstacle::InUse),
        }]));
    window.harness.run_steps(4);
    assert!(window.tells("another program uses it"));
    window.activate_button("dialog-close");
    assert!(!window.has_dialog());
    assert!(window.saved.borrow().is_empty());
}

#[test]
fn the_user_can_turn_the_question_off_and_on_again() {
    let mut window = with_pre_releases();
    let again = window.text("removal-ask-again");
    window.switch(&again);
    window.activate_button("removal-keep-all");
    assert!(!window.has_dialog());
    let removals = window.removals.0.borrow().requests.clone();
    assert!(
        !removals
            .iter()
            .any(|one| matches!(one, RemovalRequest::Remove(_)))
    );
    let preferences = window.harness.state().preferences.clone();
    assert_eq!(
        preferences.pre_release_question,
        PreReleaseQuestion::Unwanted
    );

    let mut window = Start {
        platform: Platform::Linux,
        preferences,
        ..Start::default()
    }
    .open();
    assert_eq!(window.removals.last_request(), None);
    window.open_settings("settings-general");
    let question = window.text("settings-pre-releases");
    window.switch(&question);
    let saved = window.saved.borrow();
    let question = saved.last().map(|saved| saved.pre_release_question);
    assert_eq!(question, Some(PreReleaseQuestion::Wanted));
}

#[test]
fn a_backup_that_fails_leads_back_to_the_question() {
    let mut window = with_pre_releases();
    window.switch("Version 0.1.0, 2.0 MB");
    window.switch("Version 0.2.0, 2.0 MB");
    window.activate_button("removal-back-up");
    for (index, source) in [OLDER, OLD].into_iter().enumerate() {
        window.answer(BackupAnswer::Found(Vec::new()));
        assert!(window.tells(source), "{source}");
        window.activate_button("backup-save");
        window.choose_place("/backups/new.zip");
        let Some(BackupRequest::Save(job)) = window.backups.last_request() else {
            panic!("{source} is not backed up");
        };
        assert_eq!(job.source, Some(place(source)));
        window.answer(if index == 0 {
            BackupAnswer::Saved {
                file: "first.zip".to_owned(),
                left_out: Vec::new(),
            }
        } else {
            BackupAnswer::Failed(BackupFailure::NoSpace)
        });
    }
    window.activate_button("dialog-close");
    window.activate_button("dialog-cancel");
    assert!(window.tells("first.zip"));
    assert!(has_button(&window, "removal-delete"));
    assert_eq!(
        window.removals.last_request(),
        Some(RemovalRequest::FindPreReleases)
    );
}

#[test]
fn the_question_waits_until_no_other_dialog_is_open() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-general");
    let folders = vec![folder(OLD, RemovableKind::PreRelease)];
    window.removals.answer(found(folders));
    let flow = &mut window.harness.state_mut().removal;
    flow.begin(RemovalPurpose::PreReleases);
    window.harness.run_steps(4);
    assert!(!has_button(&window, "removal-keep-all"));
    window.press(Modifiers::NONE, Key::Escape);
    window.harness.run_steps(4);
    assert!(has_button(&window, "removal-keep-all"));
}

#[test]
fn the_question_about_the_collection_does_not_forget_the_removal() {
    let mut project = ProjectState::default();
    project.collection.changes = Changes::Unsaved;
    let mut window = Start {
        project,
        ..Start::default()
    }
    .open();
    window.start_command("command-remove-data");
    window.harness.run_steps(3);
    assert!(window.is_asking());
    window.activate_button("project-unsaved-discard");
    assert_eq!(window.harness.state().project.ending(), Ending::RemoveData);
}

#[test]
fn removing_all_data_ends_the_program_first() {
    for changes in [Changes::None, Changes::Unsaved] {
        let project = ProjectState {
            changes,
            ..ProjectState::default()
        };
        let mut window = Start {
            project,
            ..Start::default()
        }
        .open();
        window.start_command("command-remove-data");
        window.harness.run_steps(3);
        if changes == Changes::Unsaved {
            assert_eq!(window.harness.state().project.ending(), Ending::Closed);
            window.activate_button("dialog-cancel");
            assert!(!window.has_dialog());
            assert_eq!(window.harness.state().project.ending(), Ending::Closed);
        } else {
            assert_eq!(window.harness.state().project.ending(), Ending::RemoveData);
        }
    }
}

/// The window that only asks what is deleted.
struct Question {
    harness: Harness<'static, RemovalWindow>,
    removals: Removals,
    backups: backups::Backups,
}

fn question(language: &str, size: Vec2, folders: Vec<RemovableFolder>) -> Question {
    let files = project::Files::new(ProjectState::default());
    let removals = Removals::default();
    removals.answer(found(folders));
    let backups = backups::Backups::default();
    let dark = spwk_theme::api::default_theme().unwrap();
    let setup = RemovalSetup {
        languages: Languages::bundled().unwrap(),
        themes: (dark, Vec::new()),
        preferences: Preferences {
            recent_projects: RecentProjects::new([place("/layouts/harbour.spwk")]),
            ..in_language(language)
        },
        removal: removals.desk(),
        backups: backups.desk(),
        chooser: files.chooser(),
        places: files.places(),
        today: exports::today,
        looks: Box::new(FakeLooks::default()),
    };
    let window = RemovalWindow::new(setup, Platform::Windows).unwrap();
    let kit = window.kit().clone();
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(move |context| kit.install(context, &[]))
        .build_ui_state(
            |ui, window: &mut RemovalWindow| {
                CentralPanel::default().show(ui, |ui| window.show(ui));
            },
            window,
        );
    harness.run_steps(4);
    Question {
        harness,
        removals,
        backups,
    }
}

fn everything() -> Vec<RemovableFolder> {
    let versions = vec!["0.1.0".to_owned(), "0.2.0".to_owned()];
    vec![
        folder("/data", RemovableKind::Own(versions)),
        folder("/elsewhere/spurwerk-data", RemovableKind::Chosen),
        RemovableFolder {
            obstacle: Some(RemovalObstacle::Foreign),
            ..folder("/music", RemovableKind::Chosen)
        },
    ]
}

#[test]
fn the_window_chooses_the_own_data_and_deletes_it_last() {
    let mut window = question("en-GB", smallest(1.0), everything());
    let request = window.removals.last_request();
    assert_eq!(request, Some(RemovalRequest::FindAll));
    let harness = &mut window.harness;
    let marks: Vec<_> = harness
        .query_all_by_role(Role::CheckBox)
        .map(|check| check.accesskit_node().toggled())
        .collect();
    assert_eq!(marks, [Some(Toggled::True), Some(Toggled::False)]);
    let label = "Chosen data folder, 2.0 MB";
    let other = harness.get_by_role_and_label(Role::CheckBox, label);
    other.click_accesskit();
    harness.run_steps(3);
    let delete = harness.get_by_role_and_label(Role::Button, "Delete");
    delete.click_accesskit();
    harness.run_steps(3);
    let folders = ["/elsewhere/spurwerk-data", "/data"].map(place);
    let request = window.removals.last_request();
    assert_eq!(request, Some(RemovalRequest::Remove(folders.into())));
}

#[test]
fn the_window_backs_up_the_own_data_with_the_recent_projects() {
    let mut window = question("en-GB", smallest(1.0), everything());
    let harness = &mut window.harness;
    let label = "Back up the chosen data first…";
    let back_up = harness.get_by_role_and_label(Role::Button, label);
    back_up.click_accesskit();
    harness.run_steps(3);
    let find = BackupRequest::FindProjects(vec![place("/layouts/harbour.spwk")]);
    assert_eq!(window.backups.last_request(), Some(find));
}

#[test]
fn the_question_fits_the_smallest_window_in_both_languages() {
    for (language, delete) in [("en-GB", "Delete"), ("de-DE", "Löschen")] {
        for scale in [1.0, 2.0] {
            let size = smallest(scale);
            let window = question(language, size, everything());
            let button = window.harness.get_by_role_and_label(Role::Button, delete);
            let bounds = button.rect();
            assert!(
                bounds.max.x <= size.x && bounds.max.y <= size.y,
                "{language} at {scale}: {bounds:?}"
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn the_question_at_the_start_looks_as_designed() {
    let mut window = with_pre_releases();
    window.switch("Version 0.2.0, 2.0 MB");
    draw_alone(|| window.harness.snapshot("removal-pre-releases"));
}

#[cfg(windows)]
#[test]
fn the_window_looks_as_designed() {
    let mut window = question("de-DE", smallest(1.0), everything());
    draw_alone(|| window.harness.snapshot("removal-everything"));
}
