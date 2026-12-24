// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes a document of every kind and checks the rules of the port.
//!
//! With `SPWK_PDF_SAMPLES` set to a folder the files are left there, where `cargo xtask check` has
//! veraPDF look at them (ADR-0034 rule 4).

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use std::path::Path;

use spwk_document::api::Block;
use spwk_document::api::Date;
use spwk_document::api::Document;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_document::api::Section;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::parts_list;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_export_print::api::PdfExporter;
use spwk_export_print::api::SvgExporter;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::DocumentExporter as _;
use spwk_shared_kernel::api::LengthUnit;
use spwk_testkit::api::check_document_exporter;
use spwk_testkit::api::sample_project;

const SAMPLE_FOLDER: &str = "SPWK_PDF_SAMPLES";

fn request(language: &str, paper: Paper) -> DocumentRequest {
    DocumentRequest {
        language: language.to_owned(),
        lengths: LengthUnit::Millimetres,
        date: Some(Date {
            year: 2026,
            month: 12,
            day: 24,
        }),
        page: PageFormat {
            paper,
            orientation: Orientation::Landscape,
        },
    }
}

fn plan(request: &DocumentRequest, notes: PlanNotes) -> Document {
    let project = sample_project();
    let style = PlanStyle {
        notes,
        ..PlanStyle::default()
    };
    let scale = *plan_scales(&project, request.page, style).first().unwrap();
    track_plan(&project, request, PlanOptions { scale, style })
}

/// Every block that a document can hold, over several pages.
fn long_document() -> Document {
    let plain = |text: &str| Text::Plain(text.to_owned());
    let mut document = parts_list(&sample_project(), &request("en-GB", Paper::A4));
    let columns = vec![
        TableColumn::Number(plain("Number")),
        TableColumn::Text(plain("Name")),
    ];
    let row = |number: usize| vec![plain(&number.to_string()), plain(&"wide track ".repeat(9))];
    let list = |kind| {
        let items = vec![plain("First of the items"), plain("Second")];
        Block::List(List { kind, items })
    };
    document.blocks.push(Block::Section(Section {
        heading: plain("Everything & <more>"),
        blocks: vec![
            Block::Paragraph(plain(&"Words that need several lines. ".repeat(20))),
            list(ListKind::Numbered),
            list(ListKind::Marked),
            Block::Table(Table::new(columns, (1..90).map(row).collect())),
        ],
    }));
    document
}

fn documents() -> [(&'static str, Document); 5] {
    let project = sample_project();
    let german = request("de-DE", Paper::A3);
    [
        (
            "parts-list",
            parts_list(&project, &request("en-GB", Paper::A4)),
        ),
        ("parts-list-de", parts_list(&project, &german)),
        (
            "track-plan",
            plan(&request("en-GB", Paper::A4), PlanNotes::Listed),
        ),
        ("track-plan-de", plan(&german, PlanNotes::Listed)),
        ("every-block", long_document()),
    ]
}

#[test]
fn every_kind_of_document_becomes_a_pdf() {
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let documents = documents();
    let all: Vec<Document> = documents.iter().map(|(_, one)| one.clone()).collect();
    check_document_exporter(&exporter, &all).unwrap();
    let Some(folder) = std::env::var_os(SAMPLE_FOLDER) else {
        return;
    };
    for (name, document) in &documents {
        let file = Path::new(&folder).join(name).with_extension("pdf");
        std::fs::write(file, exporter.export(document).unwrap()).unwrap();
    }
}

#[test]
fn a_language_that_nobody_installed_is_refused() {
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let project = sample_project();
    let document = parts_list(&project, &request("tlh", Paper::A4));
    assert!(exporter.export(&document).is_err());
}

#[test]
fn a_plan_becomes_an_svg_with_title_language_and_alternative() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    let german = plan(&request("de-DE", Paper::A3), PlanNotes::LeftOut);
    let plans = [
        plan(&request("en-GB", Paper::A4), PlanNotes::LeftOut),
        german.clone(),
    ];
    check_document_exporter(&exporter, &plans).unwrap();
    let file = String::from_utf8(exporter.export(&german).unwrap()).unwrap();
    for part in [
        r#" width="420mm" height="297mm" viewBox="0 0 420 297" xml:lang="de-DE">"#,
        "<title>Harbour – Gleisplan</title>",
        "<desc>Gleisplan, 800\u{a0}mm mal 800\u{a0}mm, mit 3 Gleisstücken. Texte im Plan: Siding for two wagons</desc>",
        ">Maßstab 1:5</text>",
        ">two wagons</text>",
        " transform=\"rotate(15 ",
    ] {
        assert!(file.contains(part), "{part} is not in {file}");
    }
    if let Some(folder) = std::env::var_os(SAMPLE_FOLDER) {
        std::fs::write(Path::new(&folder).join("track-plan-de.svg"), file).unwrap();
    }
}

#[test]
fn an_svg_holds_no_document_of_several_pages() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    assert!(exporter.export(&long_document()).is_err());
}
