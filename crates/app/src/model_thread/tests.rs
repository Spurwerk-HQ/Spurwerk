// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;

use spwk_format_project::api::ProjectFile;
use spwk_l10n::api::Languages;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileLocation;
use spwk_project::api::Command;
use spwk_testkit::api::TestFolder;
use spwk_ui::api::Autosave;
use spwk_ui::api::Changes;
use spwk_ui::api::OpenFailure;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::ProjectNotice;
use spwk_ui::api::SaveProblem;

use super::*;

mod attachments;
mod catalogue;
mod checks;
mod collection;
mod exports;
mod layouts;
mod lost_files;
mod prices;
mod several;
mod vehicles;
mod versions;

const VERSION: &str = "1.0.0";

/// Runs `test` with a desk, and ends once its threads have.
fn with_desk(test: impl FnOnce(&mut ModelThread)) {
    with_folders(Folders::default(), test);
}

/// Runs `test` with a desk that keeps earlier versions in `folder`.
fn with_versions(versions: Option<FileLocation>, test: impl FnOnce(&mut ModelThread)) {
    let folders = Folders {
        versions,
        ..Folders::default()
    };
    with_folders(folders, test);
}

/// Runs `test` with a desk that keeps its files in `folders`.
fn with_folders(folders: Folders, test: impl FnOnce(&mut ModelThread)) {
    with_storage(Box::new(ProjectFile::new(VERSION)), folders, test);
}

/// Runs `test` with a desk that reads and writes Projects with `storage`.
fn with_storage(
    storage: Box<dyn Storage<Scope = Project>>,
    folders: Folders,
    test: impl FnOnce(&mut ModelThread),
) {
    let log = Logger::silent();
    thread::scope(|scope| {
        let formats = Formats {
            storage,
            exporters: Exporters::built_in(&Languages::bundled().unwrap()),
            importers: Importers::built_in(),
            lists: ListImporters::built_in(),
            vehicles: VehicleImporters::built_in(),
        };
        let files = &NativeFileService;
        let mut desk = ModelThread::start(scope, files, formats, folders, &log).unwrap();
        ask(&mut desk, ProjectRequest::Autosave(Autosave::default()));
        test(&mut desk);
    });
}

/// Asks for `request` and waits until it is done.
fn ask(desk: &mut ModelThread, request: ProjectRequest) -> ProjectState {
    desk.ask(request);
    settled(desk)
}

fn settled(desk: &mut ModelThread) -> ProjectState {
    while desk.state().work == Work::Busy {
        thread::yield_now();
    }
    desk.state().clone()
}

fn add_layer(name: &str) -> ProjectRequest {
    ProjectRequest::Edit(Command::AddLayer(name.to_owned()))
}

fn layers(state: &ProjectState) -> usize {
    state.project.track().layers().len()
}

/// Saves a Project with one more layer.
fn saved(folder: &TestFolder, name: &str, layer: &str) -> FileLocation {
    let file = folder.location(name);
    with_desk(|desk| {
        ask(desk, add_layer(layer));
        ask(desk, ProjectRequest::SaveAs(file.clone()));
    });
    file
}

#[test]
fn a_saved_project_opens_again_unchanged() {
    let folder = TestFolder::new();
    let file = folder.location("Layout.spwk");
    with_desk(|desk| {
        assert_eq!(settled(desk).changes, Changes::None);
        let changed = ask(desk, add_layer("Upper level"));
        assert_eq!((changed.changes, changed.file), (Changes::Unsaved, None));
        assert!(changed.undo.is_some() && changed.redo.is_none());

        let saved = ask(desk, ProjectRequest::SaveAs(file.clone()));
        assert_eq!(saved.changes, Changes::None);
        assert_eq!(saved.file.as_ref(), Some(&file));
        let first = fs::read(file.as_path()).unwrap();
        ask(desk, ProjectRequest::Save);
        assert_eq!(fs::read(file.as_path()).unwrap(), first);

        let empty = ask(desk, ProjectRequest::Close);
        assert_eq!((layers(&empty), empty.file), (1, None));
        let opened = ask(desk, ProjectRequest::Open(file.clone()));
        assert_eq!(opened.project.track(), saved.project.track());
        assert_eq!(opened.changes, Changes::None);
        assert_eq!(desk.take_message(), None);
    });
}

#[test]
fn an_edit_during_a_save_stays_unsaved() {
    let folder = TestFolder::new();
    let file = folder.location("Layout.spwk");
    with_desk(|desk| {
        desk.ask(add_layer("one"));
        desk.ask(ProjectRequest::SaveAs(file.clone()));
        let state = ask(desk, add_layer("two"));
        assert_eq!((layers(&state), state.changes), (3, Changes::Unsaved));
        let state = ask(desk, ProjectRequest::Undo);
        assert_eq!((layers(&state), state.changes), (2, Changes::None));
    });
}

#[test]
fn what_was_asked_for_is_written_before_the_program_ends() {
    let folder = TestFolder::new();
    let file = folder.location("Layout.spwk");
    with_desk(|desk| {
        desk.ask(add_layer("one"));
        desk.ask(ProjectRequest::SaveAs(file.clone()));
    });
    with_desk(|desk| {
        let state = ask(desk, ProjectRequest::Open(file.clone()));
        assert_eq!(layers(&state), 2);
    });
}

#[test]
fn a_file_that_is_no_project_leaves_the_open_one() {
    let folder = TestFolder::new();
    let file = folder.location("Notes.spwk");
    fs::write(file.as_path(), "no Project").unwrap();
    with_desk(|desk| {
        ask(desk, add_layer("kept"));
        for (file, failure) in [
            (file, OpenFailure::NoProject),
            (folder.location("Missing.spwk"), OpenFailure::Missing),
        ] {
            let state = ask(desk, ProjectRequest::Open(file.clone()));
            assert_eq!((layers(&state), state.changes), (2, Changes::Unsaved));
            let message = ProjectNotice::NotOpened(file.name(), failure).into();
            assert_eq!(desk.take_message(), Some(message));
        }
    });
}

#[test]
fn a_failed_save_leaves_the_project_unsaved() {
    let folder = TestFolder::new();
    with_desk(|desk| {
        ask(desk, add_layer("one"));
        let file = folder.location("missing").join("Layout.spwk");
        let state = ask(desk, ProjectRequest::SaveAs(file));
        assert_eq!((state.changes, state.file), (Changes::Unsaved, None));
        let message =
            ProjectNotice::NotSaved("Layout.spwk".to_owned(), SaveProblem::NoFolder).into();
        assert_eq!(desk.take_message(), Some(message));
    });
}

/// Flips a bit in the last part, whose frame ends right before the central directory.
fn damage(file: &FileLocation) {
    let mut content = fs::read(file.as_path()).unwrap();
    let directory = content.windows(4).position(|bytes| bytes == b"PK\x01\x02");
    content[directory.unwrap() - 8] ^= 1;
    fs::write(file.as_path(), content).unwrap();
}

#[test]
fn a_damaged_file_is_only_copied() {
    let folder = TestFolder::new();
    let file = saved(&folder, "Layout.spwk", "one");
    damage(&file);
    let damaged = fs::read(file.as_path()).unwrap();
    let copy = folder.location("Copy.spwk");
    with_desk(|desk| {
        let state = ask(desk, ProjectRequest::Open(file.clone()));
        assert!(
            matches!(state.access, ProjectAccess::ReadOnly(_)),
            "{state:?}"
        );
        assert_eq!(
            desk.take_message(),
            Some(ProjectNotice::OpenedReadOnly.into())
        );
        let before = layers(&state);
        assert_eq!(layers(&ask(desk, add_layer("two"))), before);

        ask(desk, ProjectRequest::Save);
        ask(desk, ProjectRequest::SaveAs(file.clone()));
        let problem = SaveProblem::OwnFile;
        let message = ProjectNotice::NotSaved("Layout.spwk".to_owned(), problem).into();
        assert_eq!(desk.take_message(), Some(message));
        assert_eq!(fs::read(file.as_path()).unwrap(), damaged);

        let state = ask(desk, ProjectRequest::SaveAs(copy.clone()));
        assert_eq!(state.access, ProjectAccess::Editable);
        assert_eq!(state.file, Some(copy));
    });
}

#[test]
fn an_edit_that_the_project_refuses_is_told_with_its_reason() {
    with_desk(|desk| {
        let last_layer = settled(desk).project.track().layers()[0].id;
        let state = ask(desk, ProjectRequest::Edit(Command::RemoveLayer(last_layer)));
        assert_eq!((layers(&state), state.changes), (1, Changes::None));
        let Some(ProjectMessage::Refused(reason)) = desk.take_message() else {
            panic!("no reason is told");
        };
        assert_eq!(reason.to_string(), "the layer is in use");
    });
}
