// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Files that belong to notes, from the disk to the disk.

use glam::DVec2;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::sample_photo;
use spwk_track::api::DrawingShape;
use spwk_track::api::Note;
use spwk_ui::api::AttachFailure;
use spwk_ui::api::ExportJob;

use super::*;

/// Adds a note and tells which it is.
fn add_note(desk: &mut ModelThread) -> ObjectId {
    let note = Note {
        at: DVec2::ZERO,
        text: "Signal".to_owned(),
        link: None,
        files: Vec::new(),
    };
    let shape = DrawingShape::Note(note);
    let layer = ObjectId::FIRST;
    let state = ask(
        desk,
        ProjectRequest::Edit(Command::Annotate { shape, layer }),
    );
    state.project.last_id()
}

#[test]
fn a_photo_goes_into_the_project_and_out_again() {
    let folder = TestFolder::new();
    let (photo, copy) = (
        folder.location("me at home.png"),
        folder.location("Copy.png"),
    );
    fs::write(photo.as_path(), sample_photo("Mira Beispiel")).unwrap();
    let layout = folder.location("Layout.spwk");
    with_desk(|desk| {
        let note = add_note(desk);
        ask(desk, ProjectRequest::Attach(note, photo));
        assert_eq!(desk.take_message(), Some(ProjectMessage::Attached(note)));
        ask(desk, ProjectRequest::SaveAs(layout.clone()));
    });
    with_desk(|desk| {
        let opened = ask(desk, ProjectRequest::Open(layout.clone()));
        let attachment = opened.project.used_attachments().next().cloned().unwrap();
        let job = ExportJob::Attachment(Box::new(attachment.clone()));
        ask(desk, ProjectRequest::Export(copy.clone(), job));
        let message = ProjectMessage::Exported("Copy.png".to_owned());
        assert_eq!(desk.take_message(), Some(message));
        assert_eq!(
            fs::read(copy.as_path()).unwrap(),
            attachment.content().as_ref()
        );
    });
}

#[test]
fn a_file_that_is_not_attached_leaves_the_project_as_it_is() {
    let folder = TestFolder::new();
    let written = |name: &str, content: &[u8]| {
        let file = folder.location(name);
        fs::write(file.as_path(), content).unwrap();
        file
    };
    let half = sample_photo("");
    with_desk(|desk| {
        let note = add_note(desk);
        let before = desk.state().undo;
        for (file, failure) in [
            (folder.location("gone.png"), AttachFailure::Missing),
            (written("empty.txt", b""), AttachFailure::Empty),
            (
                written("half.png", &half[..half.len() / 2]),
                AttachFailure::Image,
            ),
        ] {
            let name = file.name();
            let state = ask(desk, ProjectRequest::Attach(note, file));
            assert_eq!(state.undo, before);
            let message = ProjectNotice::NotAttached(name, failure).into();
            assert_eq!(desk.take_message(), Some(message));
        }
        let missing = ObjectId::FIRST;
        let file = written("plan.txt", b"plan");
        ask(desk, ProjectRequest::Attach(missing, file));
        let message = desk.take_message();
        assert!(matches!(message, Some(ProjectMessage::Refused(_))));
    });
}
