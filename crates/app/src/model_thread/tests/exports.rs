// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the Project for other programs.

use spwk_ports_component::api::ComponentId;

use super::*;

const PARTS_CSV: ComponentId = ComponentId::new("export-parts-csv");

fn export(exporter: ComponentId, file: &FileLocation) -> ProjectRequest {
    ProjectRequest::Export {
        exporter,
        file: file.clone(),
        language: "en-GB".to_owned(),
    }
}

#[test]
fn an_export_writes_its_file_and_leaves_the_project_as_it_is() {
    let folder = TestFolder::new();
    let file = folder.location("Parts.csv");
    with_desk(|desk| {
        let before = ask(desk, add_layer("one"));
        let after = ask(desk, export(PARTS_CSV, &file));
        assert_eq!((after.file, after.changes), (before.file, before.changes));
        assert_eq!(desk.take_message(), None);
    });
    let written = fs::read_to_string(file.as_path()).unwrap();
    assert!(written.starts_with("kind,quantity,"), "{written}");
}

#[test]
fn a_failed_export_is_told() {
    let folder = TestFolder::new();
    let missing = folder.location("missing").join("Parts.csv");
    let unknown = ComponentId::new("export-nothing");
    with_desk(|desk| {
        for (request, problem) in [
            (export(PARTS_CSV, &missing), SaveProblem::NoFolder),
            (export(unknown, &missing), SaveProblem::NotWritten),
        ] {
            ask(desk, request);
            let message = ProjectMessage::NotExported("Parts.csv".to_owned(), problem);
            assert_eq!(desk.take_message(), Some(message));
        }
    });
}

#[test]
fn an_export_never_replaces_the_file_of_the_project() {
    let folder = TestFolder::new();
    let file = saved(&folder, "Layout.spwk", "one");
    let content = fs::read(file.as_path()).unwrap();
    with_desk(|desk| {
        ask(desk, ProjectRequest::Open(file.clone()));
        ask(desk, export(PARTS_CSV, &file));
        let problem = SaveProblem::OwnFile;
        let message = ProjectMessage::NotExported("Layout.spwk".to_owned(), problem);
        assert_eq!(desk.take_message(), Some(message));
    });
    assert_eq!(fs::read(file.as_path()).unwrap(), content);
}

#[test]
fn a_project_with_missing_parts_is_not_exported() {
    let folder = TestFolder::new();
    let file = saved(&folder, "Layout.spwk", "one");
    damage(&file);
    let list = folder.location("Parts.csv");
    with_desk(|desk| {
        ask(desk, ProjectRequest::Open(file.clone()));
        ask(desk, export(PARTS_CSV, &list));
    });
    assert!(!list.as_path().exists());
}
