// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Earlier versions and what is left after a crash. A desk that is dropped with unsaved changes
//! stands for a window that ended without asking.

use std::collections::BTreeSet;
use std::path::Path;

use spwk_ports_platform::api::FileError;
use spwk_ui::api::AutosaveInterval;
use spwk_ui::api::AutosaveSwitch;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::VersionCount;

use super::*;
use crate::file_problem::FileProblem;
use crate::project_files::FileResult;
use crate::project_files::VersionNote;
use crate::version_keeper::KeptVersions;

const OFF: Autosave = Autosave {
    switch: AutosaveSwitch::Off,
    interval: AutosaveInterval::DEFAULT,
    versions: VersionCount::DEFAULT,
};

/// A data root's folder of versions beside a folder of Projects.
struct Places {
    versions: TestFolder,
    projects: TestFolder,
}

impl Places {
    fn new() -> Self {
        Self {
            versions: TestFolder::new(),
            projects: TestFolder::new(),
        }
    }

    fn run(&self, test: impl FnOnce(&mut ModelThread)) {
        with_versions(Some(self.versions.location("")), test);
    }

    fn file(&self) -> FileLocation {
        self.projects.location("Harbour.spwk")
    }

    /// Saves a Project with one more layer.
    fn save(&self) {
        self.run(|desk| {
            ask(desk, add_layer("one"));
            ask(desk, ProjectRequest::SaveAs(self.file()));
        });
    }

    fn is_empty(&self) -> bool {
        self.versions.names().unwrap().is_empty()
    }
}

fn unsaved(state: &ProjectState) -> Vec<&KeptVersion> {
    let versions = state.versions.iter();
    versions.filter(|version| version.is_unsaved).collect()
}

#[test]
fn a_crash_loses_nothing_that_was_kept() {
    let places = Places::new();
    places.save();
    let saved = fs::read(places.file().as_path()).unwrap();
    places.run(|desk| {
        assert_eq!(settled(desk).left_unsaved, None);
        ask(desk, ProjectRequest::Open(places.file()));
        ask(desk, add_layer("two"));
    });
    assert_eq!(fs::read(places.file().as_path()).unwrap(), saved);

    places.run(|desk| {
        let left = settled(desk).left_unsaved.unwrap();
        assert_eq!(left.name.as_deref(), Some("Harbour"));
        let state = ask(desk, ProjectRequest::OpenVersion(left.key));
        assert_eq!((layers(&state), state.changes), (3, Changes::Unsaved));
        assert_eq!((state.file, state.name.as_deref()), (None, Some("Harbour")));
    });
    places.run(|desk| {
        let left = settled(desk).left_unsaved.expect("still not saved");
        ask(desk, ProjectRequest::OpenVersion(left.key));
        let state = ask(desk, ProjectRequest::SaveAs(places.file()));
        assert_eq!(unsaved(&state), Vec::<&KeptVersion>::new());
    });
    places.run(|desk| {
        assert_eq!(settled(desk).left_unsaved, None);
        let state = ask(desk, ProjectRequest::Open(places.file()));
        assert_eq!(layers(&state), 3);
    });
}

#[test]
fn a_project_without_a_file_is_offered_too_until_it_is_given_up() {
    let places = Places::new();
    places.run(|desk| {
        ask(desk, add_layer("one"));
    });
    places.run(|desk| {
        let left = settled(desk).left_unsaved.unwrap();
        assert_eq!(left.name, None);
        let state = ask(desk, ProjectRequest::GiveUp(left.key));
        assert_eq!(state.versions.len(), 0);
    });
    assert!(places.is_empty());
}

#[test]
fn changes_that_the_user_discards_are_not_offered() {
    let places = Places::new();
    places.save();
    places.run(|desk| {
        ask(desk, ProjectRequest::Open(places.file()));
        ask(desk, add_layer("two"));
        ask(desk, ProjectRequest::CloseAll);
    });
    places.run(|desk| assert_eq!(settled(desk).left_unsaved, None));
}

#[test]
fn a_save_keeps_what_it_replaces() {
    let places = Places::new();
    places.save();
    places.run(|desk| {
        ask(desk, ProjectRequest::Open(places.file()));
        ask(desk, add_layer("two"));
        let state = ask(desk, ProjectRequest::Save);
        let [version] = &*state.versions else {
            panic!("{:?}", state.versions);
        };
        assert!(!version.is_unsaved);
        assert_eq!(ask(desk, ProjectRequest::Save).versions.len(), 1);
        let state = ask(desk, ProjectRequest::OpenVersion(version.key));
        assert_eq!((layers(&state), state.changes), (2, Changes::Unsaved));
        ask(desk, ProjectRequest::CloseAll);
    });
    places.run(|desk| assert_eq!(settled(desk).left_unsaved, None));
}

#[test]
fn without_autosave_nothing_is_written() {
    let places = Places::new();
    places.run(|desk| {
        ask(desk, ProjectRequest::Autosave(OFF));
        ask(desk, add_layer("one"));
        ask(desk, ProjectRequest::SaveAs(places.file()));
        ask(desk, add_layer("two"));
        ask(desk, ProjectRequest::Save);
        ask(desk, add_layer("three"));
    });
    assert!(places.is_empty());
}

#[test]
fn versions_that_cannot_be_kept_are_told_once() {
    let missing = FileLocation::new(Path::new("missing").join("versions"));
    with_versions(Some(missing), |desk| {
        assert_eq!(settled(desk).versions.len(), 0);
    });
    let mut model = Model::default();
    let failure = |model: &mut Model| {
        let Some(FileJob::Keep { opening, state, .. }) = model.autosave().pop() else {
            panic!("nothing to keep");
        };
        let problem = FileProblem::File(FileError::NoSpace);
        let result = FileResult::Kept(opening, state, Err(problem));
        model
            .file_done(result, KeptVersions::default())
            .messages
            .pop()
    };
    assert!(model.autosave().is_empty());
    model.request(add_layer("one"));
    let told = Some(ProjectNotice::NotKept(SaveProblem::NoSpace).into());
    assert_eq!(failure(&mut model), told);
    assert_eq!(failure(&mut model), None);
}

#[test]
fn the_same_state_is_kept_once_and_forgotten_when_undone() {
    let mut model = Model::default();
    model.request(add_layer("one"));
    assert!(matches!(model.autosave()[..], [FileJob::Keep { .. }]));
    assert!(model.autosave().is_empty());
    model.request(ProjectRequest::Undo);
    let undone = model.autosave();
    assert!(matches!(
        undone[..],
        [FileJob::Note(VersionNote::Undone(_))]
    ));
    assert!(model.autosave().is_empty());
}

#[test]
fn a_version_is_due_after_each_interval() {
    let (sender, waiting) = mpsc::channel();
    let mut schedule = Schedule::default();
    schedule.follow(Some(Duration::from_millis(5)));
    let before = Instant::now();
    assert!(matches!(schedule.next(&waiting), Ok(None)));
    assert!(before.elapsed() >= Duration::from_millis(5));
    schedule.follow(Some(Duration::from_hours(1)));
    sender.send(Message::End).unwrap();
    assert!(matches!(schedule.next(&waiting), Ok(Some(Message::End))));
    schedule.follow(None);
    drop(sender);
    assert!(schedule.next(&waiting).is_err());
}

#[test]
fn a_crash_loses_nothing_of_any_open_project() {
    let places = Places::new();
    places.save();
    places.run(|desk| {
        ask(desk, ProjectRequest::Open(places.file()));
        ask(desk, add_layer("two"));
        ask(desk, ProjectRequest::New);
        ask(desk, add_layer("in the other"));
    });
    places.run(|desk| {
        let state = settled(desk);
        let left = unsaved(&state).into_iter();
        let names: BTreeSet<_> = left.map(|version| version.name.as_deref()).collect();
        assert_eq!(names, BTreeSet::from([None, Some("Harbour")]));
    });
}

#[test]
fn discarding_one_project_keeps_the_versions_of_the_other() {
    let places = Places::new();
    places.save();
    places.run(|desk| {
        ask(desk, ProjectRequest::Open(places.file()));
        ask(desk, add_layer("two"));
        ask(desk, ProjectRequest::New);
        ask(desk, add_layer("unwanted"));
        ask(desk, ProjectRequest::Close);
    });
    places.run(|desk| {
        let state = settled(desk);
        let [left] = unsaved(&state)[..] else {
            panic!("{:?}", state.versions);
        };
        assert_eq!(left.name.as_deref(), Some("Harbour"));
    });
}
