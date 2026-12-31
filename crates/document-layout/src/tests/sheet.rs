// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Geometry of the largest calibrated drawing with and without a legend.

use glam::DVec2;
use spwk_document::api::Alternative;
use spwk_document::api::Block;
use spwk_document::api::Drawing;
use spwk_document::api::Edition;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::LegendEntry;
use spwk_document::api::LegendWidth;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_shared_kernel::api::Scale;
use spwk_theme::api::PrintText;
use spwk_theme::api::SHEET_TITLE;

use super::document;
use super::plain;
use super::set;
use super::text;
use crate::element::Role;
use crate::flow::TOLERANCE;
use crate::layout::LayoutError;
use crate::layout::Mark;

fn check_sheet(page: PageFormat, edition: Edition, rows: usize) {
    let size = page.figure_size(rows);
    let drawing = Block::Figure(Figure {
        content: FigureContent::Drawing(Drawing::new(size)),
        caption: None,
        alternative: Alternative::Text(plain("Track")),
    });
    let mut sheet = document(vec![drawing]);
    sheet.page = page;
    sheet.edition = edition;
    sheet.scale = Scale::new(1.0);
    if rows == 1 {
        sheet.blocks.push(Block::Legend(vec![LegendEntry {
            sample: Drawing::new(LEGEND_SAMPLE),
            meaning: plain("Through track"),
            width: LegendWidth::Column,
        }]));
    }
    let layout = set(&sheet).unwrap();
    assert_eq!(layout.pages.len(), 1, "{page:?} {edition:?} {rows}");
    let (at, extent) = layout
        .elements
        .iter()
        .find_map(|e| {
            if let Role::Figure { at, size, .. } = e.role {
                Some((at, size))
            } else {
                None
            }
        })
        .unwrap();
    let margin = page.margin().millimetres();
    let offset = DVec2::new(margin, margin + SHEET_TITLE.height_mm());
    assert!(at.abs_diff_eq(offset, TOLERANCE));
    assert_eq!(extent, size);
    let printed = &layout.pages[0];
    let items = &printed.items;
    assert_eq!(
        items
            .iter()
            .filter(|i| text(i) == Some("Through track"))
            .count(),
        rows
    );
    let mut titles = items.iter().filter_map(|i| match &i.mark {
        Mark::Text(run) if run.style == PrintText::Title => Some(run),
        Mark::Text(_) | Mark::Line(_) | Mark::Picture(_) | Mark::Area(_) => None,
    });
    assert_eq!(titles.next().unwrap().colour, printed.palette.heading);
    assert!(titles.next().is_none());
}

#[test]
fn the_legend_fits_at_full_scale() {
    assert!(SHEET_TITLE.height_mm() <= f64::from(SHEET_TITLE.reserved_mm));
    let points = PrintText::Title.points();
    assert!((points - f64::from(SHEET_TITLE.size_pt)).abs() < TOLERANCE);
    let step = PrintText::Title.line_height() * points;
    assert!((step - f64::from(SHEET_TITLE.line_height_pt)).abs() < TOLERANCE);
    for paper in Paper::ALL {
        for orientation in [Orientation::Portrait, Orientation::Landscape] {
            for edition in Edition::ALL {
                for rows in [1, 0] {
                    check_sheet(PageFormat { paper, orientation }, edition, rows);
                }
            }
        }
    }
}

#[test]
fn the_sheet_requests_a_short_title_instead_of_moving_the_drawing() {
    let size = PageFormat::default().figure_size(0);
    let drawing = Block::Figure(Figure {
        content: FigureContent::Drawing(Drawing::new(size)),
        caption: None,
        alternative: Alternative::Text(plain("Track")),
    });
    let mut sheet = document(vec![drawing]);
    sheet.title = "West station and approaches ".repeat(5);
    for short in [
        None,
        Some("  "),
        Some("West\nStation"),
        Some(sheet.title.as_str()),
    ] {
        let mut trial = sheet.clone();
        trial.sheet_title = short.map(str::to_owned);
        assert_eq!(set(&trial), Err(LayoutError::SheetTitleRequired));
    }
    sheet.sheet_title = Some("West".to_owned());
    let layout = set(&sheet).unwrap();
    assert_eq!(layout.pages.len(), 1);
    assert!(layout.title.contains(&sheet.title));
    assert!(
        layout.pages[0]
            .items
            .iter()
            .any(|item| text(item) == Some("West"))
    );
    sheet.blocks = vec![super::table(2)];
    let list = set(&sheet).unwrap();
    assert!(
        !list.pages[0]
            .items
            .iter()
            .any(|item| text(item) == Some("West"))
    );
}
