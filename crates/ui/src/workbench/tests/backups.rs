// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::path::PathBuf;

use spwk_document::api::Date;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;

use super::*;
use crate::backup_desk::BackupAnswer;
use crate::backup_desk::BackupContents;
use crate::backup_desk::BackupDesk;
use crate::backup_desk::BackupFailure;
use crate::backup_desk::BackupJob;
use crate::backup_desk::BackupRequest;
use crate::backup_desk::DataPart;
use crate::backup_desk::DataRestore;
use crate::backup_desk::ExistingProjects;
use crate::backup_desk::ProjectRestore;
use crate::backup_desk::RestoreJob;
use crate::backup_desk::RestoreState;
use crate::backup_desk::SavedProject;
use crate::recent_projects::RecentProjects;

/// A desk that notes what it is asked and answers what the test tells it.
#[derive(Clone, Debug, Default)]
pub(super) struct Backups(Rc<RefCell<Content>>);

#[derive(Debug, Default)]
struct Content {
    requests: Vec<BackupRequest>,
    answer: Option<BackupAnswer>,
    percent: u8,
    is_cancelled: bool,
}

impl Backups {
    pub(super) fn desk(&self) -> Box<dyn BackupDesk> {
        Box::new(self.clone())
    }

    fn answer(&self, answer: BackupAnswer) {
        self.0.borrow_mut().answer = Some(answer);
    }

    pub(super) fn last_request(&self) -> Option<BackupRequest> {
        self.0.borrow().requests.last().cloned()
    }
}

impl BackupDesk for Backups {
    fn ask(&mut self, request: BackupRequest) {
        self.0.borrow_mut().requests.push(request);
    }

    fn take_answer(&mut self) -> Option<BackupAnswer> {
        self.0.borrow_mut().answer.take()
    }

    fn percent(&self) -> u8 {
        self.0.borrow().percent
    }

    fn cancel(&mut self) {
        self.0.borrow_mut().is_cancelled = true;
    }
}

fn file(path: &str) -> FileLocation {
    FileLocation::new(PathBuf::from(path))
}

fn contents() -> BackupContents {
    let project = |name: &str| SavedProject {
        name: name.to_owned(),
        folder: "/layouts".to_owned(),
    };
    BackupContents {
        date: Some(Date {
            year: 2026,
            month: 12,
            day: 24,
        }),
        version: "1.2.0".to_owned(),
        parts: DataPart::ALL.into_iter().zip([1, 1, 0, 1, 12, 3]).collect(),
        projects: vec![project("harbour.spwk"), project("yard.spwk")],
    }
}

impl Window {
    pub(super) fn start_command(&mut self, id: &'static str) {
        let (menu, command) = (self.text("menu-file"), self.text(id));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
    }

    /// Answers the desk's last request.
    pub(super) fn answer(&mut self, answer: BackupAnswer) {
        self.backups.answer(answer);
        self.harness.run_steps(4);
    }

    pub(super) fn choose_place(&mut self, path: &str) {
        let place = file(path);
        self.files
            .change(|content| content.answer = FileAnswer::Chosen(place));
        self.harness.run_steps(4);
        self.files
            .change(|content| content.answer = FileAnswer::Waiting);
    }

    /// Goes to the choice of what is saved, with the Project "harbour" to choose from.
    fn choose_for_backup(&mut self) {
        self.start_command("command-back-up");
        self.answer(BackupAnswer::Found(vec![file("/layouts/harbour.spwk")]));
        assert!(self.has_dialog());
    }

    /// Goes to the choice of what comes back.
    fn choose_for_restore(&mut self) {
        self.start_command("command-restore");
        self.answer(BackupAnswer::State(RestoreState::default()));
        self.choose_place("/backups/old.zip");
        let open = BackupRequest::Open(file("/backups/old.zip"));
        assert_eq!(self.backups.last_request(), Some(open));
        self.answer(BackupAnswer::Opened(contents()));
    }

    pub(super) fn switch(&mut self, label: &str) {
        self.tab_to(label);
        self.press(Modifiers::NONE, Key::Space);
    }

    pub(super) fn activate_button(&mut self, id: &'static str) {
        let label = self.text(id);
        self.tab_to(&label);
        self.press(Modifiers::NONE, Key::Enter);
        self.harness.run_steps(3);
    }

    pub(super) fn tells(&self, text: &str) -> bool {
        self.harness.query_all_by_label_contains(text).count() > 0
            || self
                .harness
                .query_all(egui_kittest::kittest::By::new().predicate(move |node| {
                    let value = node.value();
                    value.is_some_and(|value| value.contains(text))
                }))
                .count()
                > 0
    }
}

#[test]
fn the_keyboard_alone_saves_chosen_parts_and_projects() {
    let mut window = Start {
        preferences: Preferences {
            recent_projects: RecentProjects::new([file("/layouts/harbour.spwk")]),
            ..Preferences::default()
        },
        ..Start::default()
    }
    .open();
    window.start_command("command-back-up");
    let find = BackupRequest::FindProjects(vec![file("/layouts/harbour.spwk")]);
    assert_eq!(window.backups.last_request(), Some(find));
    window.answer(BackupAnswer::Found(vec![file("/layouts/harbour.spwk")]));
    assert!(window.tells("never passwords"));

    let prices = window.text("data-prices");
    window.switch(&prices);
    window.activate_button("backup-add-folder");
    window.choose_place("/more");
    let find = BackupRequest::FindProjects(vec![file("/more")]);
    assert_eq!(window.backups.last_request(), Some(find));
    let more = ["/more/yard.spwk", "/layouts/harbour.spwk"].map(file);
    window.answer(BackupAnswer::Found(more.into()));

    window.activate_button("backup-save");
    window.choose_place("/backups/new.zip");
    let job = BackupJob {
        source: None,
        target: file("/backups/new.zip"),
        parts: vec![
            DataPart::Settings,
            DataPart::Collection,
            DataPart::Catalogue,
            DataPart::Languages,
            DataPart::Themes,
        ],
        projects: ["/layouts/harbour.spwk", "/more/yard.spwk"]
            .map(file)
            .into(),
    };
    assert_eq!(
        window.backups.last_request(),
        Some(BackupRequest::Save(job))
    );
    window.answer(BackupAnswer::Saved {
        file: "new.zip".to_owned(),
        left_out: vec!["themes/con/profile.theme.toml".to_owned()],
    });
    assert!(!window.has_dialog());
    assert!(window.tells("new.zip"));
    assert!(window.tells("themes/con/profile.theme.toml"));
}

#[test]
fn a_long_save_shows_how_far_it_is_and_can_be_cancelled() {
    let mut window = Start::default().open();
    window.choose_for_backup();
    window.activate_button("backup-save");
    window.backups.0.borrow_mut().percent = 40;
    window.choose_place("/backups/new.zip");
    let bars = window.harness.query_all_by_role(Role::ProgressIndicator);
    let values: Vec<_> = bars
        .map(|bar| bar.accesskit_node().numeric_value())
        .collect();
    assert_eq!(values, [Some(40.0)]);
    window.activate_button("dialog-cancel");
    assert!(window.backups.0.borrow().is_cancelled);
    window.answer(BackupAnswer::Cancelled);
    assert!(window.tells("never passwords"));
}

#[test]
fn a_refused_place_says_why_and_leads_back_to_the_choice() {
    let mut window = Start::default().open();
    window.choose_for_backup();
    window.activate_button("backup-save");
    window.choose_place("/data/new.zip");
    window.answer(BackupAnswer::Failed(BackupFailure::InsideData));
    let reason = window.text("backup-inside-data");
    assert!(window.tells(&reason));
    window.activate_button("dialog-close");
    assert!(window.tells("never passwords"));
}

#[test]
fn a_restore_shows_the_contents_first_and_leaves_empty_parts_out() {
    let mut window = Start::default().open();
    window.choose_for_restore();
    assert!(window.tells("1.2.0"));
    assert!(window.tells("24"));
    window.switch("yard.spwk");
    window.activate_button("restore-start");
    window.choose_place("/layouts");
    let job = |existing| {
        BackupRequest::Restore(RestoreJob {
            parts: vec![
                DataPart::Settings,
                DataPart::Collection,
                DataPart::Prices,
                DataPart::Languages,
                DataPart::Themes,
            ],
            projects: Some(ProjectRestore {
                names: vec!["harbour.spwk".to_owned()],
                folder: file("/layouts"),
                existing,
            }),
        })
    };
    assert_eq!(window.backups.last_request(), Some(job(None)));
    window.answer(BackupAnswer::Taken(vec!["harbour.spwk".to_owned()]));
    assert!(window.tells("already has: harbour.spwk."));
    window.activate_button("restore-taken-rename");
    let rename = Some(ExistingProjects::Rename);
    assert_eq!(window.backups.last_request(), Some(job(rename)));
    window.answer(BackupAnswer::Restored {
        projects: 1,
        data: DataRestore::AtNextStart,
    });
    let when = window.text("restore-data-done");
    assert!(window.tells(&when));
    window.activate_button("restore-later");
    assert!(!window.has_dialog());
}

#[test]
fn a_damaged_backup_names_what_is_damaged() {
    let mut window = Start::default().open();
    window.start_command("command-restore");
    window.answer(BackupAnswer::State(RestoreState::default()));
    window.choose_place("/backups/old.zip");
    let names = (1..=7).map(|number| format!("themes/{number}"));
    let failure = BackupFailure::Damaged(names.collect());
    window.answer(BackupAnswer::Failed(failure));
    assert!(window.tells("themes/5 and 2 more files"));
    window.activate_button("dialog-close");
    assert!(!window.has_dialog());
}

#[test]
fn an_earlier_restore_can_be_undone_or_called_off() {
    let state = RestoreState {
        is_due: true,
        can_undo: true,
    };
    for (button, request, answer) in [
        (
            "restore-undo",
            BackupRequest::Undo,
            BackupAnswer::Restored {
                projects: 0,
                data: DataRestore::AtNextStart,
            },
        ),
        (
            "restore-call-off",
            BackupRequest::CallOff,
            BackupAnswer::CalledOff,
        ),
    ] {
        let mut window = Start::default().open();
        window.start_command("command-restore");
        window.answer(BackupAnswer::State(state));
        window.activate_button(button);
        assert_eq!(window.backups.last_request(), Some(request));
        window.answer(answer);
        let is_told = window.has_dialog() || {
            let text = window.text("restore-called-off");
            window.tells(&text)
        };
        assert!(is_told, "{button}");
    }
}

#[test]
fn an_opened_project_is_kept_among_the_recent_ones() {
    let project = ProjectState {
        file: Some(file("/layouts/harbour.spwk")),
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        ..Start::default()
    }
    .open();
    window.harness.run_steps(4);
    let recent = &window.harness.state().preferences.recent_projects;
    assert_eq!(recent.files(), [file("/layouts/harbour.spwk")]);
}

#[test]
fn the_dialogs_fit_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let start = || Start {
            preferences: Preferences {
                scale: UiScale::from_percent(200).unwrap(),
                ..in_language(language)
            },
            size: smallest(2.0),
            ..Start::default()
        };
        let mut window = start().open();
        window.choose_for_backup();
        assert_fits(&window, &format!("{language}, saving"));
        let mut window = start().open();
        window.choose_for_restore();
        assert_fits(&window, &format!("{language}, restoring"));
        window.activate_button("restore-start");
        window.choose_place("/layouts");
        window.answer(BackupAnswer::Taken(vec!["harbour.spwk".to_owned()]));
        assert_fits(&window, &format!("{language}, asking"));
        window.activate_button("restore-taken-keep");
        window.answer(BackupAnswer::Restored {
            projects: 1,
            data: DataRestore::AtNextStart,
        });
        assert_fits(&window, &format!("{language}, restored"));
        let mut window = start().open();
        window.start_command("command-restore");
        window.answer(BackupAnswer::State(RestoreState {
            is_due: true,
            can_undo: true,
        }));
        assert_fits(&window, &format!("{language}, undoing"));
    }
}

#[cfg(windows)]
#[test]
fn the_choice_of_what_is_saved_looks_as_designed() {
    let mut window = Start {
        size: Vec2::new(1100.0, 760.0),
        ..Start::default()
    }
    .open();
    window.choose_for_backup();
    draw_alone(|| window.harness.snapshot("backup"));
}

#[cfg(windows)]
#[test]
fn the_choice_of_what_is_restored_looks_as_designed() {
    let mut window = Start {
        size: Vec2::new(1100.0, 760.0),
        preferences: in_language("de-DE"),
        ..Start::default()
    }
    .open();
    window.choose_for_restore();
    draw_alone(|| window.harness.snapshot("restore"));
}
