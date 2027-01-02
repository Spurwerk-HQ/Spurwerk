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

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Catalogue;
use spwk_document::api::Alternative;
use spwk_document::api::Block;
use spwk_document::api::DataFile;
use spwk_document::api::Date;
use spwk_document::api::Document;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_document::api::Picture;
use spwk_document::api::Section;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::listed_parts;
use spwk_document_builder::api::parts_comparison;
use spwk_document_builder::api::parts_list;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_export_print::api::PdfExporter;
use spwk_export_print::api::SvgExporter;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::DocumentExporter as _;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceList;
use spwk_project::api::ListedPart;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ArticleKey;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::check_document_exporter;
use spwk_testkit::api::sample_drawings;
use spwk_testkit::api::sample_jpeg;
use spwk_testkit::api::sample_layers;
use spwk_testkit::api::sample_photos;
use spwk_testkit::api::sample_project;
use spwk_track::api::Alternative as Said;

const SAMPLE_FOLDER: &str = "SPWK_PDF_SAMPLES";
/// The files that hold another one claim a profile of their own and lie in a folder of their own.
const FOLDER_WITH_DATA: &str = "with-data";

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
    plan_of(&sample_project(), request, notes)
}

fn plan_of(project: &Project, request: &DocumentRequest, notes: PlanNotes) -> Document {
    let style = PlanStyle {
        notes,
        ..PlanStyle::default()
    };
    let scales = plan_scales(project, request.page, style);
    let scale = scales.iter().find(|one| one.pages == 1).unwrap().scale;
    track_plan(project, request, PlanOptions { scale, style }).unwrap()
}

/// A plan with two layers, a missing article and the marks of another tool, on several sheets.
fn plan_in_parts() -> Document {
    let request = request("en-GB", Paper::A4);
    let options = PlanOptions {
        scale: Scale::FULL_SIZE,
        style: PlanStyle::default(),
    };
    track_plan(&sample_layers(), &request, options).unwrap()
}

/// A plan with lines of every type and a filled area.
fn drawings() -> Document {
    let request = request("en-GB", Paper::A4);
    plan_of(&sample_drawings(), &request, PlanNotes::LeftOut)
}

/// A plan with a photo, a decorative image and one that is partly transparent.
fn photos() -> Document {
    let said = [Said::Text("A depot".to_owned()), Said::Decorative];
    let request = request("en-GB", Paper::A4);
    let mut document = plan_of(&sample_photos(said), &request, PlanNotes::WithPictures);
    let picture = Picture::fitting(transparent(), request.page.content_size()).unwrap();
    document.blocks.push(Block::Figure(Figure {
        content: FigureContent::Picture(picture),
        caption: None,
        alternative: Alternative::Text(Text::Plain("Red that fades".to_owned())),
    }));
    document
}

fn transparent() -> Attachment {
    const SIDE: u8 = 16;
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, SIDE.into(), SIDE.into());
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    let pixels = (0..SIDE).flat_map(|_| (0..SIDE).flat_map(|x| [200, 0, 0, x * SIDE]));
    writer
        .write_image_data(&pixels.collect::<Vec<_>>())
        .unwrap();
    writer.finish().unwrap();
    Attachment::new(&file, "").unwrap()
}
/// Every block that a document can hold, over several pages.
fn long_document() -> Document {
    let plain = |text: &str| Text::Plain(text.to_owned());
    let mut document = parts_list(
        &sample_project(),
        (&Catalogue::default(), &PriceList::default()),
        &request("en-GB", Paper::A4),
    );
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

/// Prices in two currencies for all parts but the last.
fn prices(project: &Project) -> PriceList {
    let mut parts = project.parts(&Catalogue::default(), |_| true);
    parts.pop();
    let entries = parts.iter().zip(["EUR", "CHF"].into_iter().cycle());
    let entries = entries.filter_map(|(part, currency)| {
        let names = part.kind.names();
        let (brand, number) = names.first()?;
        let price = Price {
            amount: Amount::from_decimal("1234.5").unwrap(),
            currency: currency.parse().unwrap(),
        };
        PriceEntry::new(brand, number, price).ok()
    });
    PriceList::default().with(entries).unwrap()
}

fn documents() -> [(&'static str, Document); 11] {
    let project = sample_project();
    let german = request("de-DE", Paper::A3);
    [
        (
            "parts-list",
            parts_list(
                &project,
                (&Catalogue::default(), &PriceList::default()),
                &request("en-GB", Paper::A4),
            ),
        ),
        (
            "parts-list-de",
            parts_list(
                &project,
                (&Catalogue::default(), &PriceList::default()),
                &german,
            ),
        ),
        (
            "parts-list-with-prices",
            parts_list(
                &project,
                (&Catalogue::default(), &prices(&project)),
                &german,
            ),
        ),
        (
            "listed-parts",
            listed_parts(&project, &listed(), &request("en-GB", Paper::A4)),
        ),
        (
            "parts-comparison",
            parts_comparison(&project, (&Catalogue::default(), &listed()), &german),
        ),
        (
            "track-plan",
            plan(&request("en-GB", Paper::A4), PlanNotes::Listed),
        ),
        ("track-plan-de", plan(&german, PlanNotes::Listed)),
        ("track-plan-in-parts", plan_in_parts()),
        ("every-block", long_document()),
        ("photos", photos()),
        ("drawings", drawings()),
    ]
}

/// A list from a file with an article of the sample Project and another one.
fn listed() -> ListedParts {
    let parts = [("G1", "", Some(3)), ("X7", "Station", None)];
    let parts = parts.map(|(number, name, quantity)| ListedPart {
        brand: "Example".to_owned(),
        number: number.to_owned(),
        name: name.to_owned(),
        quantity,
        keys: vec![ArticleKey::new("Example", number)],
        article: None,
    });
    ListedParts {
        file: "own.csv".to_owned(),
        parts: parts.into(),
    }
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

/// The straight lines on the pages of `file`, with their widths and their lengths in millimetres.
fn straight_lines(file: &[u8]) -> Vec<(f64, f64)> {
    const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;
    const START: &[u8] = b"stream\n";
    let starts = file.windows(START.len()).enumerate();
    let starts = starts.filter(|(_, bytes)| *bytes == START);
    let streams = starts.filter_map(|(place, _)| {
        let bytes = file.get(place + START.len()..)?;
        let content = miniz_oxide::inflate::decompress_to_vec_zlib(bytes).ok()?;
        String::from_utf8(content).ok()
    });
    let mut found = Vec::new();
    for content in streams {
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
    let request = request("en-GB", Paper::A4);
    // The straight of the first Project is 230 mm long, those of the second 200 mm.
    for (project, length) in [(sample_project(), 230.0), (sample_layers(), 200.0)] {
        for ratio in [1.0, 5.0, 10.0] {
            let options = PlanOptions {
                scale: Scale::new(ratio).unwrap(),
                style: PlanStyle::default(),
            };
            let file = exporter
                .export(&track_plan(&project, &request, options).unwrap())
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
fn an_svg_holds_no_plan_in_parts() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    assert!(exporter.export(&plan_in_parts()).is_err());
}

#[test]
fn a_list_holds_its_data_as_a_file() {
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let mut document = parts_list(
        &sample_project(),
        (&Catalogue::default(), &PriceList::default()),
        &request("de-DE", Paper::A4),
    );
    let content = b"kind,quantity\nstraight,1\n".repeat(9);
    document.data = Some(DataFile {
        name: "parts-list.csv".to_owned(),
        media_type: "text/csv",
        description: MessageId::new("export-csv-name"),
        content: content.clone(),
    });
    let file = exporter.export(&document).unwrap();
    let text = String::from_utf8_lossy(&file);
    for part in [
        "/AFRelationship /Data",
        "/F (parts-list.csv)",
        "/Subtype /text#2Fcsv",
        "<pdfaid:conformance>F</pdfaid:conformance>",
    ] {
        assert!(text.contains(part), "{part} is missing");
    }
    let place = |from: usize, part: &[u8]| {
        let found = file[from..].windows(part.len()).position(|one| one == part);
        from + found.unwrap() + part.len()
    };
    let start = place(place(0, b"/Type /EmbeddedFile"), b"stream\n");
    let embedded = miniz_oxide::inflate::decompress_to_vec_zlib(&file[start..]).unwrap();
    assert_eq!(embedded, content);
    if let Some(folder) = std::env::var_os(SAMPLE_FOLDER) {
        let folder = Path::new(&folder).join(FOLDER_WITH_DATA);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("parts-list.pdf"), file).unwrap();
    }
}

#[test]
fn a_language_that_nobody_installed_is_refused() {
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let project = sample_project();
    let document = parts_list(
        &project,
        (&Catalogue::default(), &PriceList::default()),
        &request("tlh", Paper::A4),
    );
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
fn an_svg_keeps_the_look_of_drawings() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    let file = String::from_utf8(exporter.export(&drawings()).unwrap()).unwrap();
    let count = |part: &str| file.matches(part).count();
    assert_eq!(count("stroke-dasharray=\"0.25,0.75\""), 1, "{file}");
    // Heavy lines have the width of track.
    assert_eq!(count("stroke-dasharray=\"7,1.5,2,1.5,2,1.5\""), 1, "{file}");
    // Three tenths of the colour of the platform on white, closed and without a line of its own.
    assert_eq!(count("Z\" fill=\"#e7e3cf\"/>"), 1, "{file}");
    assert_eq!(count("fill=\"#0040c8\""), 1, "{file}");
}

/// The elements that the writer needs, all of SVG 1.1, and none that loads something.
#[test]
fn an_svg_uses_only_elements_of_its_edition() {
    const KNOWN: [&str; 9] = [
        "svg", "title", "desc", "defs", "g", "path", "rect", "text", "tspan",
    ];
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    let document = drawings();
    let file = String::from_utf8(exporter.export(&document).unwrap()).unwrap();
    let elements = file.split('<').skip(1);
    let elements = elements.filter(|tag| !tag.starts_with(['/', '?', '!']));
    for element in elements {
        let name = element.split(['>', ' ', '/']).next().unwrap();
        assert!(KNOWN.contains(&name), "{name}");
    }
    assert!(!file.contains("href") && !file.contains("url("));
}

#[test]
fn an_svg_holds_no_document_of_several_pages() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    assert!(exporter.export(&long_document()).is_err());
}

#[test]
fn a_photo_is_embedded_once_and_a_jpeg_as_it_is() {
    let exporter = PdfExporter::new(Languages::bundled().unwrap());
    let mut document = photos();
    let figures: Vec<_> = document.figures().cloned().collect();
    document
        .blocks
        .extend(figures.into_iter().map(Block::Figure));
    let file = exporter.export(&document).unwrap();
    let count = |part: &[u8]| file.windows(part.len()).filter(|one| *one == part).count();
    // Three images, and the opacity of one of them.
    assert_eq!(count(b"/Subtype /Image"), 4);
    assert_eq!(count(&sample_jpeg()), 1);
}

#[test]
fn an_svg_holds_no_image_of_the_user() {
    let exporter = SvgExporter::new(Languages::bundled().unwrap());
    let mut document = photos();
    document.blocks.truncate(1);
    document.blocks.extend(photos().blocks.pop());
    assert!(exporter.export(&document).is_err());
}
