// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Several Projects open at once (R-TRK-20).

use super::*;

/// What tells the open Projects apart: whether each is unsaved.
fn changes(state: &ProjectState) -> Vec<Changes> {
    state.open.iter().map(|project| project.changes).collect()
}

#[test]
fn each_project_keeps_its_history_and_its_unsaved_changes() {
    with_desk(|desk| {
        let first = ask(desk, add_layer("one")).opening;
        let state = ask(desk, ProjectRequest::New);
        let second = state.opening;
        assert_eq!((layers(&state), state.undo), (1, None));
        assert_eq!(changes(&state), [Changes::Unsaved, Changes::None]);
        ask(desk, add_layer("a"));
        ask(desk, add_layer("b"));

        let state = ask(desk, ProjectRequest::Show(first));
        assert_eq!((layers(&state), state.changes), (2, Changes::Unsaved));
        let state = ask(desk, ProjectRequest::Undo);
        assert_eq!((layers(&state), state.undo), (1, None));
        assert_eq!(changes(&state), [Changes::None, Changes::Unsaved]);

        let state = ask(desk, ProjectRequest::Show(second));
        assert_eq!((layers(&state), state.redo), (3, None));
        assert_eq!(state.other_unsaved(), None);
    });
}

#[test]
fn a_project_with_which_nothing_was_done_makes_way() {
    with_desk(|desk| {
        assert_eq!(settled(desk).open.len(), 1);
        assert_eq!(ask(desk, ProjectRequest::New).open.len(), 1);
        ask(desk, add_layer("one"));
        assert_eq!(ask(desk, ProjectRequest::Undo).open.len(), 1);
        assert_eq!(ask(desk, ProjectRequest::New).open.len(), 2);
    });
}

#[test]
fn closing_leads_back_to_the_project_shown_before() {
    with_desk(|desk| {
        let first = ask(desk, add_layer("one")).opening;
        ask(desk, ProjectRequest::New);
        let second = ask(desk, add_layer("two")).opening;
        ask(desk, ProjectRequest::New);
        ask(desk, ProjectRequest::Show(first));
        let state = ask(desk, ProjectRequest::Show(second));
        assert_eq!(state.other_unsaved(), Some(first));
        assert_eq!(ask(desk, ProjectRequest::Close).opening, first);
        ask(desk, ProjectRequest::Close);
        let state = ask(desk, ProjectRequest::Close);
        assert_eq!((state.open.len(), layers(&state)), (1, 1));
    });
}

#[test]
fn a_file_is_open_only_once_and_no_other_project_replaces_it() {
    let folder = TestFolder::new();
    let file = saved(&folder, "Layout.spwk", "one");
    with_desk(|desk| {
        let first = ask(desk, ProjectRequest::Open(file.clone())).opening;
        ask(desk, ProjectRequest::New);
        let other = ask(desk, add_layer("two")).opening;
        ask(desk, ProjectRequest::SaveAs(file.clone()));
        let problem = SaveProblem::OtherProject;
        let message = ProjectNotice::NotSaved("Layout.spwk".to_owned(), problem).into();
        assert_eq!(desk.take_message(), Some(message));

        let state = ask(desk, ProjectRequest::Open(file.clone()));
        assert_eq!((state.opening, state.open.len()), (first, 2));
        ask(desk, ProjectRequest::Show(other));
        let copy = folder.location("Copy.spwk");
        let state = ask(desk, ProjectRequest::SaveAs(copy));
        assert_eq!(state.changes, Changes::None);
        let state = ask(desk, ProjectRequest::Show(first));
        assert_eq!(state.file, Some(file));
    });
}

#[test]
fn a_project_is_checked_again_when_it_is_shown_too_early() {
    with_desk(|desk| {
        let first = ask(desk, add_layer("one")).opening;
        desk.ask(add_layer("two"));
        desk.ask(ProjectRequest::New);
        desk.ask(ProjectRequest::Show(first));
        while desk.state().work == Work::Busy || desk.state().checks == Work::Busy {
            thread::yield_now();
        }
        assert_eq!(layers(desk.state()), 3);
    });
}
