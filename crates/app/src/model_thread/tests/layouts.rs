// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening layouts of other programs as Projects.

use spwk_ui::api::ImportFailure;
use spwk_ui::api::LayoutPreview;

use super::*;

const LAYOUT: &[u8] = include_bytes!("../../../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");

/// Asks for the preview of a file with this name and content.
fn read(desk: &mut ModelThread, name: &str, content: &[u8]) -> Option<ProjectMessage> {
    let folder = TestFolder::new();
    let file = folder.location(name);
    fs::write(file.as_path(), content).unwrap();
    ask(desk, ProjectRequest::ReadLayout(file));
    desk.take_message()
}

fn preview(desk: &mut ModelThread) -> Arc<LayoutPreview> {
    match read(desk, "Harbour.XTC", LAYOUT) {
        Some(ProjectMessage::Layout(preview)) => preview,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_layout_becomes_an_unsaved_project_with_the_name_of_its_file() {
    let folder = TestFolder::new();
    with_desk(|desk| {
        let before = settled(desk);
        let preview = preview(desk);
        assert_eq!(settled(desk).opening, before.opening);

        let opened = ask(desk, ProjectRequest::OpenLayout(preview));
        assert_eq!(opened.name.as_deref(), Some("Harbour"));
        assert_eq!((opened.changes, &opened.file), (Changes::Unsaved, &None));
        assert_eq!(opened.project.track().pieces().len(), 5);
        assert_eq!(opened.project.track().connections().count(), 3);

        let file = folder.location("Harbour.spwk");
        ask(desk, ProjectRequest::SaveAs(file.clone()));
        ask(desk, ProjectRequest::Close);
        let again = ask(desk, ProjectRequest::Open(file.clone()));
        assert_eq!(again.project.track().connections().count(), 3);
        let first = fs::read(file.as_path()).unwrap();
        ask(desk, ProjectRequest::Save);
        assert_eq!(fs::read(file.as_path()).unwrap(), first);
    });
}

#[test]
fn a_file_that_is_no_layout_is_refused() {
    with_desk(|desk| {
        for (name, content) in [("Plan.txt", LAYOUT), ("Plan.xtc", b"no layout")] {
            let expected =
                ProjectNotice::LayoutNotImported(name.to_owned(), ImportFailure::OtherKind);
            assert_eq!(read(desk, name, content), Some(expected.into()), "{name}");
        }
    });
}
