// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening layouts of other programs as Projects.

use spwk_layout_import::api::Suggestions;
use spwk_ui::api::ImportFailure;
use spwk_ui::api::LayoutPreview;

use super::*;

const LAYOUT: &[u8] = include_bytes!("../../../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");

const PLAN: &[u8] = include_bytes!("../../../../../fuzz/corpus/wintrack/station.tra");

const ANYRAIL_PLAN: &[u8] = include_bytes!("../../../../../fuzz/corpus/anyrail/station.any");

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
        let vehicles = preview.vehicles.as_ref().unwrap();
        assert_eq!(vehicles.name, "Harbour");
        assert_eq!(vehicles.read.vehicles.len(), 2);

        let opened = ask(
            desk,
            ProjectRequest::OpenLayout(preview, Suggestions::Unconfirmed),
        );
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
fn a_layout_with_texts_that_are_too_long_can_be_saved() {
    let folder = TestFolder::new();
    let layout = str::from_utf8(LAYOUT).unwrap();
    let long = "x".repeat(10_001);
    for (name, from, to) in [
        ("Layer", "\"Main\"", format!("\"{long}\"")),
        ("Article", "\tT-1\"", format!("\t{long}\"")),
    ] {
        assert!(layout.contains(from), "{from}");
        let layout = layout.replace(from, &to);
        with_desk(|desk| {
            settled(desk);
            let Some(ProjectMessage::Layout(preview)) = read(desk, "Long.xtc", layout.as_bytes())
            else {
                panic!("no preview");
            };
            ask(
                desk,
                ProjectRequest::OpenLayout(preview, Suggestions::Unconfirmed),
            );
            let file = folder.location(&format!("{name}.spwk"));
            let saved = ask(desk, ProjectRequest::SaveAs(file.clone()));
            assert_eq!(saved.changes, Changes::None, "{name}");
            assert!(file.as_path().exists(), "{name}");
        });
    }
}

#[test]
fn a_plan_of_wintrack_opens_with_the_origin_that_the_user_chose() {
    for (suggestions, brand) in [
        (Suggestions::Unconfirmed, ""),
        (Suggestions::Confirmed, "Tillig"),
    ] {
        with_desk(|desk| {
            settled(desk);
            let Some(ProjectMessage::Layout(preview)) = read(desk, "Station.tra", PLAN) else {
                panic!("no preview");
            };
            let opened = ask(desk, ProjectRequest::OpenLayout(preview, suggestions));
            let track = opened.project.track();
            assert_eq!((track.pieces().len(), track.connections().count()), (5, 4));
            for piece in track.pieces() {
                assert_eq!(piece.imported_as.as_ref().unwrap().brand, brand);
            }
        });
    }
}

#[test]
fn a_plan_of_anyrail_opens_with_its_joints_and_scale() {
    with_desk(|desk| {
        settled(desk);
        let Some(ProjectMessage::Layout(preview)) = read(desk, "Station.any", ANYRAIL_PLAN) else {
            panic!("no preview");
        };
        let opened = ask(
            desk,
            ProjectRequest::OpenLayout(preview, Suggestions::Unconfirmed),
        );
        let track = opened.project.track();
        assert_eq!((track.pieces().len(), track.connections().count()), (4, 3));
        for piece in track.pieces() {
            assert_eq!(piece.imported_as.as_ref().unwrap().tool, "AnyRail");
        }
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
