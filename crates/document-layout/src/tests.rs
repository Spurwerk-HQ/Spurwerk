// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of whole documents.

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_document::api::Alternative;
use spwk_document::api::Anchor;
use spwk_document::api::Block;
use spwk_document::api::Cutout;
use spwk_document::api::Date;
use spwk_document::api::Document;
use spwk_document::api::Drawing;
use spwk_document::api::Edition;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::Ink;
use spwk_document::api::LABEL_SIZE;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::Label;
use spwk_document::api::LegendEntry;
use spwk_document::api::LegendWidth;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::PageFormat;
use spwk_document::api::Picture;
use spwk_document::api::PixelDensity;
use spwk_document::api::Section;
use spwk_document::api::Shape;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::sample_photo;
use spwk_theme::api::PrintText;

use crate::element::Role;
use crate::layout::Artifact;
use crate::layout::Item;
use crate::layout::Layout;
use crate::layout::LayoutError;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::lay_out;

mod edition;
mod sheet;

fn plain(text: &str) -> Text {
    Text::Plain(text.to_owned())
}

fn document(blocks: Vec<Block>) -> Document {
    Document {
        sheet_title: None,
        title: "Harbour".to_owned(),
        kind: plain("Parts list"),
        language: Some("en-GB".to_owned()),
        date: None,
        scale: None,
        lengths: LengthUnit::Millimetres,
        page: PageFormat::default(),
        edition: Edition::default(),
        density: PixelDensity::default(),
        blocks,
        data: None,
    }
}

fn set(document: &Document) -> Result<Layout, LayoutError> {
    let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
    lay_out(document, &translator)
}

fn table(rows: usize) -> Block {
    let columns = vec![
        TableColumn::Text(plain("Part")),
        TableColumn::Number(plain("Quantity")),
    ];
    let rows = (0..rows).map(|row| vec![plain("Straight"), plain(&row.to_string())]);
    Block::Table(Table::new(columns, rows.collect()))
}

fn text(item: &Item) -> Option<&str> {
    match &item.mark {
        Mark::Text(run) => Some(&run.text),
        Mark::Line(_) | Mark::Area(_) | Mark::Picture(_) => None,
    }
}

fn texts(layout: &Layout, owner: impl Fn(Owner) -> bool) -> Vec<&str> {
    let items = layout.pages.iter().flat_map(|page| &page.items);
    items
        .filter(|item| owner(item.owner))
        .filter_map(text)
        .collect()
}

#[test]
fn the_structure_names_every_part() {
    let list = Block::List(List {
        kind: ListKind::Numbered,
        items: vec![plain("Lay"), plain("Wire")],
    });
    let section = Block::Section(Section {
        heading: plain("Steps"),
        blocks: vec![list, table(1)],
    });
    let layout = set(&document(vec![Block::Paragraph(plain("Read me")), section])).unwrap();
    let roles: Vec<_> = layout
        .elements
        .iter()
        .map(|element| &element.role)
        .collect();
    let item = [&Role::ListItem, &Role::ListLabel, &Role::ListBody];
    let mut expected = vec![
        &Role::Document,
        &Role::Heading(1),
        &Role::Paragraph,
        &Role::Heading(2),
        &Role::List(ListKind::Numbered),
    ];
    expected.extend(item.iter().chain(&item));
    expected.extend([&Role::Table, &Role::TableRow, &Role::TableHeading]);
    expected.extend([&Role::TableHeading, &Role::TableRow]);
    expected.extend([&Role::TableCell, &Role::TableCell]);
    assert_eq!(roles, expected);
    let content = texts(&layout, |owner| matches!(owner, Owner::Element(_)));
    let expected = [
        "Harbour – Parts list",
        "Read me",
        "Steps",
        "1.",
        "Lay",
        "2.",
        "Wire",
        "Part",
        "Quantity",
        "Straight",
        "0",
    ];
    assert_eq!(content, expected);
}

#[test]
fn a_long_table_repeats_its_header_row_outside_the_structure() {
    let layout = set(&document(vec![table(200)])).unwrap();
    assert!(layout.pages.len() > 2);
    let is_heading = |element: &&crate::element::Element| element.role == Role::TableHeading;
    assert_eq!(layout.elements.iter().filter(is_heading).count(), 2);
    for page in layout.pages.iter().skip(1) {
        let first = page.items.iter().find(|item| text(item).is_some()).unwrap();
        assert_eq!(first.owner, Owner::Artifact(Artifact::Pagination));
        assert_eq!(text(first), Some("Part"));
    }
    let cells = texts(&layout, |owner| matches!(owner, Owner::Element(_)));
    assert!(cells.contains(&"199"));
}

#[test]
fn every_page_keeps_its_edition_without_reflow() {
    let mut list = document(vec![table(120)]);
    let reference = set(&list).unwrap();
    assert!(reference.pages.len() > 1);
    for edition in Edition::ALL {
        list.edition = edition;
        let layout = set(&list).unwrap();
        assert_eq!(layout.elements, reference.elements);
        assert_eq!(layout.pages.len(), reference.pages.len());
        let palette = layout.pages.first().unwrap().palette;
        for page in &layout.pages {
            assert_eq!(page.palette, palette);
            for item in &page.items {
                if let Mark::Text(run) = &item.mark {
                    match run.style {
                        PrintText::Title | PrintText::Heading => {
                            assert_eq!(run.colour, palette.heading);
                        }
                        PrintText::TableHeading => {
                            assert_eq!(run.colour, page.palette.table_heading);
                        }
                        PrintText::Body | PrintText::Number | PrintText::Label => {
                            assert!([palette.ink, palette.secondary].contains(&run.colour));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn everything_stays_between_the_margins() {
    let long = "A very long text about track ".repeat(300);
    let blocks = vec![Block::Paragraph(plain(&long)), table(90)];
    let document = document(blocks);
    let layout = set(&document).unwrap();
    let margin = document.margin().millimetres();
    let content_end = margin + document.content_size().y;
    for item in layout.pages.iter().flat_map(|page| &page.items) {
        if let Mark::Text(run) = &item.mark {
            assert!(run.at.x >= margin && run.at.y >= margin, "{run:?}");
            if matches!(item.owner, Owner::Element(_)) {
                assert!(run.at.y <= content_end, "{run:?}");
            }
        }
    }
}

#[test]
fn every_page_has_its_title_block() {
    let mut document = document(vec![table(100)]);
    document.scale = Scale::new(22.5);
    document.date = Some(Date {
        year: 2026,
        month: 12,
        day: 24,
    });
    let layout = set(&document).unwrap();
    let count = layout.pages.len();
    for (index, page) in layout.pages.iter().enumerate() {
        let is_block = |item: &&Item| item.owner == Owner::Artifact(Artifact::Pagination);
        let block: Vec<_> = page
            .items
            .iter()
            .filter(is_block)
            .filter_map(text)
            .collect();
        let number = format!("Page {} of {count}", index + 1);
        let day = block.last().unwrap();
        assert!(block.contains(&"Harbour – Parts list"), "{block:?}");
        assert!(block.contains(&number.as_str()), "{block:?}");
        assert!(block.contains(&"Scale 1:22.5"), "{block:?}");
        assert!(day.contains("2026") && day.ends_with("· A4"), "{day}");
    }
}

#[test]
fn a_figure_says_what_it_shows_unless_it_decorates() {
    let mut drawing = Drawing::new(DVec2::new(50.0, 20.0));
    let place = DVec2::new(50.0, 10.0);
    let label = Label::new(place, Anchor::Right, plain("W3"), Ink::Primary);
    drawing.shapes.push(Shape::Label(label));
    let figure = |alternative| {
        Block::Figure(Figure {
            content: FigureContent::Drawing(drawing.clone()),
            caption: None,
            alternative,
        })
    };
    let described = figure(Alternative::Text(plain("A turnout")));
    let layout = set(&document(vec![described, figure(Alternative::Decorative)])).unwrap();
    let roles = layout.elements.iter().map(|element| &element.role);
    let mut figures = roles.filter(|role| matches!(role, Role::Figure { .. }));
    let is_described = |role: &Role| matches!(role, Role::Figure { alternative, .. } if alternative == "A turnout");
    assert!(figures.next().is_some_and(is_described));
    assert_eq!(figures.next(), None);
    let decoration = texts(&layout, |owner| owner == Owner::Artifact(Artifact::Layout));
    assert_eq!(decoration, ["W3"]);
}

#[test]
fn a_label_keeps_its_size_and_ends_at_its_place_however_it_is_turned() {
    let place = DVec2::new(40.0, 40.0);
    let run = |label: Label| {
        let mut drawing = Drawing::new(DVec2::splat(80.0));
        drawing.shapes.push(Shape::Label(label));
        let alternative = Alternative::Decorative;
        let figure = Figure {
            content: FigureContent::Drawing(drawing),
            caption: None,
            alternative,
        };
        let layout = set(&document(vec![Block::Figure(figure)])).unwrap();
        let items = layout.pages.into_iter().flat_map(|page| page.items);
        let mut runs = items.filter_map(|item| match item.mark {
            Mark::Text(run) if run.text == "Siding" => Some(run),
            Mark::Text(_) | Mark::Line(_) | Mark::Area(_) | Mark::Picture(_) => None,
        });
        runs.next().unwrap()
    };
    let label = |anchor| Label::new(place, anchor, plain("Siding"), Ink::Primary);
    let start = run(label(Anchor::Left));
    assert!((start.size - LABEL_SIZE.millimetres()).abs() < 1e-9);
    let level = run(label(Anchor::Right));
    let width = start.at.x - level.at.x;
    let upwards = run(Label {
        size: LABEL_SIZE * 3.0,
        turn: Angle::QUARTER_TURN,
        ..label(Anchor::Right)
    });
    assert!((upwards.size - 3.0 * start.size).abs() < 1e-9);
    assert_eq!(upwards.turn, Angle::QUARTER_TURN);
    let expected = start.at + DVec2::Y * 3.0 * width;
    assert!(upwards.at.distance(expected) < 1e-9, "{upwards:?}");
}

#[test]
fn a_cutout_is_seen_only_in_its_window() {
    let label = |text| {
        Shape::Label(Label::new(
            DVec2::ONE,
            Anchor::Left,
            plain(text),
            Ink::Primary,
        ))
    };
    let cutout = |corner, size, shapes| {
        Shape::Cutout(Cutout {
            corner: DVec2::splat(corner),
            size: DVec2::splat(size),
            shapes,
        })
    };
    let mut drawing = Drawing::new(DVec2::splat(60.0));
    let inner = cutout(20.0, 40.0, vec![label("inside")]);
    drawing.shapes = vec![
        cutout(10.0, 30.0, vec![label("cut"), inner]),
        label("whole"),
    ];
    let layout = set(&document(vec![Block::Figure(Figure {
        content: FigureContent::Drawing(drawing),
        caption: None,
        alternative: Alternative::Decorative,
    })]));
    let layout = layout.unwrap();
    assert!(layout.has_windows());
    let window = |text: &str| {
        let mut items = layout.pages[0].items.iter();
        items
            .find(|item| super::tests::text(item) == Some(text))
            .unwrap()
            .window
    };
    let [cut, inside] = ["cut", "inside"].map(|text| window(text).unwrap());
    assert_eq!(cut.size, DVec2::splat(30.0));
    assert_eq!(inside.at - cut.at, DVec2::splat(10.0));
    assert_eq!(inside.size, DVec2::splat(20.0));
    assert_eq!(window("whole"), None);
}

#[test]
fn a_figure_has_to_fit_its_page() {
    let page = PageFormat::default();
    let figure = |size| {
        let drawing = Drawing::new(size);
        let alternative = Alternative::Decorative;
        document(vec![Block::Figure(Figure {
            content: FigureContent::Drawing(drawing),
            caption: None,
            alternative,
        })])
    };
    assert_eq!(set(&figure(page.figure_size(0))).unwrap().pages.len(), 1);
    let wide = figure(page.content_size() + DVec2::X);
    assert_eq!(set(&wide), Err(LayoutError::FigureTooLarge));
}

#[test]
fn a_legend_is_a_list_of_meanings() {
    let mut sample = Drawing::new(LEGEND_SAMPLE);
    let ink = Ink::Layer([200, 0, 0]);
    let label = Label::new(DVec2::ONE, Anchor::Left, plain("sample"), ink);
    sample.shapes.push(Shape::Label(label));
    let entry = |meaning: &str| LegendEntry {
        sample: sample.clone(),
        meaning: plain(meaning),
        width: LegendWidth::Column,
    };
    let entries = ["Track", "Joint", "Grid", "Station"].map(entry).to_vec();
    let count = entries.len();
    let layout = set(&document(vec![Block::Legend(entries)])).unwrap();
    let content = texts(&layout, |owner| matches!(owner, Owner::Element(_)));
    let expected = ["Harbour – Parts list", "Track", "Joint", "Grid", "Station"];
    assert_eq!(content, expected);
    let samples = texts(&layout, |owner| owner == Owner::Artifact(Artifact::Layout));
    assert_eq!(samples.len(), count);
}

#[test]
fn a_document_without_a_title_goes_by_its_kind() {
    let mut document = document(Vec::new());
    document.title.clear();
    assert_eq!(set(&document).unwrap().title, "Parts list");
}

#[test]
fn an_image_stands_below_its_caption_on_the_same_page() {
    let photo = Attachment::new(&sample_photo("someone"), "").unwrap();
    let room = DVec2::new(100.0, 8.0);
    let picture = Picture::fitting(photo, room).unwrap();
    let figure = Block::Figure(Figure {
        content: FigureContent::Picture(picture),
        caption: Some(plain("Note 1: the depot")),
        alternative: Alternative::Text(plain("A depot with two tracks")),
    });
    let layout = set(&document(vec![figure; 40])).unwrap();
    assert!(layout.pages.len() > 1);
    let mut count = 0;
    for page in &layout.pages {
        for (item, before) in page.items.iter().skip(1).zip(&page.items) {
            let Mark::Picture(placed) = &item.mark else {
                continue;
            };
            assert_eq!(text(before), Some("Note 1: the depot"));
            let bottom = placed.at.y + placed.picture.size.y;
            assert!(bottom <= layout.page_size.y, "{bottom}");
            count += 1;
        }
    }
    assert_eq!(count, 40);
}
