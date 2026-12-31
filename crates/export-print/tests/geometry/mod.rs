// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PDF geometry and palette agreement across vector formats.

use std::path::Path;

use spwk_document::api::Edition;
use spwk_document::api::Paper;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_export_print::api::PdfExporter;
use spwk_export_print::api::SvgExporter;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::DocumentExporter as _;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api as testkit;
use spwk_theme::api::PrintMode;
use spwk_theme::api::PrintPalette;

fn streams(file: &[u8]) -> impl Iterator<Item = String> {
    const START: &[u8] = b"stream\n";
    let starts = file.windows(START.len()).enumerate();
    let starts = starts.filter(|(_, bytes)| *bytes == START);
    starts.filter_map(|(place, _)| {
        let bytes = file.get(place + START.len()..)?;
        let content = miniz_oxide::inflate::decompress_to_vec_zlib(bytes).ok()?;
        String::from_utf8(content).ok()
    })
}

/// The straight lines on the pages of `file`, with their widths and their lengths in millimetres.
fn straight_lines(file: &[u8]) -> Vec<(f64, f64)> {
    const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;
    let mut found = Vec::new();
    for content in streams(file) {
        let (mut width, mut at) = (0.0, None);
        for line in content.lines() {
            let mut words: Vec<_> = line.split_whitespace().collect();
            let operator = words.pop();
            let numbers: Vec<f64> = words.iter().filter_map(|word| word.parse().ok()).collect();
            match (operator, numbers.as_slice()) {
                (Some("w"), [points]) => width = points * MILLIMETRES_PER_POINT,
                (Some("m"), [x, y]) => at = Some((*x, *y)),
                (Some("l"), [x, y]) => {
                    if let Some((from_x, from_y)) = at {
                        let length = f64::hypot(x - from_x, y - from_y);
                        found.push((width, length * MILLIMETRES_PER_POINT));
                    }
                    at = Some((*x, *y));
                }
                _ => {}
            }
        }
    }
    found
}

/// A length measured with a ruler on the paper is right to within a tenth of a millimetre.
#[test]
fn a_length_on_paper_is_that_of_the_plan() {
    const TOLERANCE: f64 = 0.1;
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let request = super::request("en-GB", Paper::A4);
    // The straight of the first Project is 230 mm long, those of the second 200 mm.
    for (project, length) in [
        (testkit::sample_project(), 230.0),
        (testkit::sample_layers(), 200.0),
    ] {
        for ratio in [1.0, 5.0, 10.0] {
            let options = PlanOptions {
                scale: Scale::new(ratio).unwrap(),
                style: PlanStyle::default(),
            };
            let file = exporter
                .export(&spwk_document_builder::api::track_plan(
                    &project, &request, options,
                ))
                .unwrap();
            let lines = straight_lines(&file);
            let is_right = |(width, found): &(f64, f64)| {
                *width > 0.4 && (found - length / ratio).abs() < TOLERANCE
            };
            assert!(lines.iter().any(is_right), "1:{ratio}: {lines:?}");
        }
    }
}

#[test]
fn pdf_and_svg_preserve_scale_and_set_the_selected_page_colour() {
    let pdf = PdfExporter::new(Languages::bundled().unwrap());
    let svg = SvgExporter::new(Languages::bundled().unwrap());
    let mut document = super::plan(&super::request("en-GB", Paper::A4), PlanNotes::LeftOut);
    let lines = straight_lines(&pdf.export(&document).unwrap());
    assert_ne!(lines, []);
    for (edition, mode) in Edition::ALL.into_iter().zip(PrintMode::ALL) {
        document.edition = edition;
        let palette = PrintPalette::new(mode);
        let file = String::from_utf8(svg.export(&document).unwrap()).unwrap();
        let colours = [palette.paper, palette.ink, palette.secondary];
        for ink in colours {
            let code = ink.to_string().to_ascii_lowercase();
            assert!(
                file.contains(&format!("fill=\"{code}\"")),
                "{edition:?} lacks {code}"
            );
        }
        let file = pdf.export(&document).unwrap();
        assert_eq!(straight_lines(&file), lines, "{edition:?}");
        if let Some(folder) = std::env::var_os(super::SAMPLE_FOLDER) {
            let name = format!("edition-{}.pdf", mode.token_name());
            std::fs::write(Path::new(&folder).join(name), &file).unwrap();
        }
        let page = streams(&file)
            .find(|stream| stream.contains("/Artifact"))
            .unwrap();
        let first = page.lines().find(|line| line.ends_with(" rg")).unwrap();
        let rgb = first
            .split_whitespace()
            .filter_map(|s| s.parse::<f64>().ok());
        let background = palette.paper;
        let expected = [background.red, background.green, background.blue];
        let mut rgb = rgb.map(|channel| (channel * 255.0).round());
        for channel in expected {
            assert_eq!(rgb.next(), Some(f64::from(channel)), "{edition:?}");
        }
    }
}
