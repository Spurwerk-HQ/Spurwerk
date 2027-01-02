// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the Project for other programs.

use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Edition;
use spwk_document::api::PageFormat;
use spwk_document::api::PixelDensity;
use spwk_document::api::Text;
use spwk_ports_component::api::ComponentId;
use spwk_shared_kernel::api::LengthUnit;
use spwk_ui::api::ExportJob;
use spwk_ui::api::ProjectNotice;

use super::*;

const PARTS_CSV: ComponentId = ComponentId::new("export-parts-csv");

fn export(exporter: ComponentId, file: &FileLocation) -> ProjectRequest {
    let language = "en-GB".to_owned();
    ProjectRequest::Export(
        file.clone(),
        ExportJob::Project {
            exporter,
            language,
            listed: Arc::default(),
        },
    )
}

#[test]
fn an_export_writes_its_file_and_leaves_the_project_as_it_is() {
    let folder = TestFolder::new();
    let file = folder.location("Parts.csv");
    with_desk(|desk| {
        let before = ask(desk, add_layer("one"));
        let after = ask(desk, export(PARTS_CSV, &file));
        assert_eq!((after.file, after.changes), (before.file, before.changes));
        let message = ProjectMessage::Exported("Parts.csv".to_owned());
        assert_eq!(desk.take_message(), Some(message));
    });
    let written = fs::read_to_string(file.as_path()).unwrap();
    assert!(written.starts_with("kind,quantity,"), "{written}");
}

#[test]
fn a_document_is_written_as_the_user_saw_it() {
    let folder = TestFolder::new();
    let file = folder.location("Parts.pdf");
    let document = Document {
        sheet_title: None,
        title: "Harbour".to_owned(),
        kind: Text::Plain("Parts list".to_owned()),
        language: Some("en-GB".to_owned()),
        date: None,
        scale: None,
        lengths: LengthUnit::Millimetres,
        page: PageFormat::default(),
        edition: Edition::default(),
        density: PixelDensity::default(),
        blocks: vec![Block::Paragraph(Text::Plain("No parts".to_owned()))],
        data: None,
    };
    let job = ExportJob::Document {
        exporter: ComponentId::new("export-pdf"),
        document: Arc::new(document),
        data: Some(PARTS_CSV),
        listed: Arc::default(),
    };
    with_desk(|desk| {
        ask(desk, ProjectRequest::Export(file.clone(), job));
        let message = ProjectMessage::Exported("Parts.pdf".to_owned());
        assert_eq!(desk.take_message(), Some(message));
    });
    let written = fs::read(file.as_path()).unwrap();
    assert!(written.starts_with(b"%PDF-2.0"));
    let written = String::from_utf8_lossy(&written);
    assert!(written.contains("(parts-list.csv)"), "the data are missing");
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
            let message = ProjectNotice::NotExported("Parts.csv".to_owned(), problem).into();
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
        let message = ProjectNotice::NotExported("Layout.spwk".to_owned(), problem).into();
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
