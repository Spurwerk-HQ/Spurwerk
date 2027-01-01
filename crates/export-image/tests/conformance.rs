// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes plans as pictures and reads the files again.

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use std::io::Cursor;

use png::Decoder;
use png::Info;
use spwk_catalogue::api::Catalogue;
use spwk_document::api::Date;
use spwk_document::api::Document;
use spwk_document::api::Edition;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_document::api::PixelDensity;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::parts_list;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_export_image::api::PngExporter;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::DocumentExporter as _;
use spwk_prices::api::PriceList;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_testkit::api::check_document_exporter;
use spwk_testkit::api::sample_drawings;
use spwk_testkit::api::sample_project;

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

fn plan(request: &DocumentRequest) -> Document {
    plan_of(&sample_project(), request)
}

fn plan_of(project: &Project, request: &DocumentRequest) -> Document {
    let style = PlanStyle {
        notes: PlanNotes::LeftOut,
        ..PlanStyle::default()
    };
    let scales = plan_scales(project, request.page, style);
    let scale = scales.iter().find(|one| one.pages == 1).unwrap().scale;
    track_plan(project, request, PlanOptions { scale, style }).unwrap()
}

/// What the file of `document` says about itself, with its pixels.
fn read(document: &Document) -> (Info<'static>, Vec<u8>) {
    let exporter = PngExporter::new(Languages::bundled().unwrap());
    let file = Cursor::new(exporter.export(document).unwrap());
    let mut reader = Decoder::new(file).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    reader.finish().unwrap();
    (reader.info().clone(), pixels)
}

#[test]
fn a_plan_becomes_a_png_with_title_and_alternative_in_its_language() {
    let exporter = PngExporter::new(Languages::bundled().unwrap());
    let german = plan(&request("de-DE", Paper::A4));
    let plans = [plan(&request("en-GB", Paper::A4)), german.clone()];
    check_document_exporter(&exporter, &plans).unwrap();
    let (info, _) = read(&german);
    let texts: Vec<_> = info
        .utf8_text
        .iter()
        .map(|chunk| {
            (
                chunk.keyword.as_str(),
                chunk.language_tag.as_str(),
                chunk.get_text().unwrap(),
            )
        })
        .collect();
    let alternative = "Gleisplan, 800\u{a0}mm mal 800\u{a0}mm, mit 3 Gleisstücken. Texte im Plan: Siding for two wagons";
    assert_eq!(
        texts,
        [
            ("Title", "de-DE", "Harbour – Gleisplan".to_owned()),
            ("Description", "de-DE", alternative.to_owned()),
        ]
    );
    assert_eq!(info.uncompressed_latin1_text.len(), 0);
}

#[test]
fn a_picture_has_the_size_of_its_paper() {
    let mut document = plan(&request("en-GB", Paper::A4));
    document.edition = Edition::PAPER;
    let (info, pixels) = read(&document);
    assert_eq!((info.width, info.height), (3_508, 2_480));
    let density = info.pixel_dims.unwrap();
    assert_eq!((density.xppu, density.yppu), (11_811, 11_811));
    let inked = pixels.iter().filter(|channel| **channel < 128).count();
    assert!((pixels.len() / 1_000..pixels.len() / 10).contains(&inked));
}

#[test]
fn an_area_is_filled_with_a_tint_below_the_track() {
    let (_, pixels) = read(&plan_of(&sample_drawings(), &request("en-GB", Paper::A4)));
    let count = |colour: [u8; 3]| {
        let pixels = pixels.chunks_exact(colour.len());
        pixels.filter(|pixel| *pixel == colour).count()
    };
    let area = count([0xE7, 0xE3, 0xCF]);
    assert!(area > 100_000, "{area} pixels");
    let words = count([0x00, 0x40, 0xC8]);
    assert!(words > 100, "{words} pixels");
}

#[test]
fn the_png_has_the_selected_background_and_a_white_technical_plate() {
    use spwk_theme::api::PrintMode;
    use spwk_theme::api::PrintPalette;

    let mut document = plan(&request("en-GB", Paper::A4));
    document.density = PixelDensity::Screen;
    for (edition, mode) in Edition::ALL.into_iter().zip(PrintMode::ALL) {
        document.edition = edition;
        let (_, pixels) = read(&document);
        let paper = PrintPalette::new(mode).paper;
        let (colours, remainder) = pixels.as_chunks::<3>();
        assert_eq!(remainder, [0_u8; 0]);
        assert_eq!(
            colours.first(),
            Some(&[paper.red, paper.green, paper.blue]),
            "{edition:?}"
        );
        assert!(colours.contains(&[255; 3]), "{edition:?}");
    }
}

#[test]
fn a_picture_has_the_chosen_size() {
    let mut document = plan(&request("en-GB", Paper::A4));
    document.density = PixelDensity::Screen;
    let (info, _) = read(&document);
    assert_eq!(
        [info.width, info.height],
        PixelDensity::Screen.size(document.page)
    );
    assert_eq!(info.pixel_dims.unwrap().xppu, 3_780);
}

#[test]
fn a_png_holds_no_document_of_several_pages() {
    let exporter = PngExporter::new(Languages::bundled().unwrap());
    let prices = PriceList::default();
    let mut list = parts_list(
        &sample_project(),
        (&Catalogue::default(), &prices),
        &request("en-GB", Paper::A4),
    );
    let blocks = list.blocks.clone();
    list.blocks.extend((0..20).flat_map(|_| blocks.clone()));
    assert!(exporter.export(&list).is_err());
}
