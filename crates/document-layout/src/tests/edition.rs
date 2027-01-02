// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Publication colours for titles and section headings.

use spwk_document::api::Block;
use spwk_document::api::Edition;
use spwk_document::api::Section;
use spwk_theme::api::PrintMode;
use spwk_theme::api::PrintText;

use super::document;
use super::plain;
use super::set;
use super::table;
use crate::layout::Mark;

#[test]
fn the_edition_sets_the_title_and_section_ink_only() {
    let section = Block::Section(Section {
        heading: plain("Parts"),
        blocks: vec![Block::Paragraph(plain("Body")), table(1)],
    });
    let mut list = document(vec![section]);
    for (edition, mode) in Edition::ALL.into_iter().zip(PrintMode::ALL) {
        list.edition = edition;
        let layout = set(&list).unwrap();
        let ink = mode.document_heading();
        let mut headings = Vec::new();
        for page in &layout.pages {
            for item in &page.items {
                let Mark::Text(run) = &item.mark else {
                    continue;
                };
                match run.style {
                    PrintText::Title | PrintText::Heading => {
                        headings.push(run.style);
                        let rgb = run.colour;
                        assert_eq!(
                            (rgb.red, rgb.green, rgb.blue),
                            (ink.red, ink.green, ink.blue)
                        );
                    }
                    PrintText::TableHeading => assert_eq!(run.colour, page.palette.table_heading),
                    PrintText::Body | PrintText::Number | PrintText::Label => {
                        assert!([page.palette.ink, page.palette.secondary].contains(&run.colour));
                    }
                }
            }
        }
        assert_eq!(headings, [PrintText::Title, PrintText::Heading]);
    }
}

#[test]
fn every_table_page_has_a_header_and_only_internal_dividers() {
    use crate::layout::Artifact;
    use crate::layout::Owner;

    let mut list = document(vec![table(120)]);
    for edition in Edition::ALL {
        list.edition = edition;
        let layout = set(&list).unwrap();
        let mut total = 0;
        for page in &layout.pages {
            let mut rows = 0;
            let mut rules = 0;
            let mut heads = 0;
            let mut bands = 0;
            for item in &page.items {
                match &item.mark {
                    Mark::Area(_) if item.owner == Owner::Artifact(Artifact::Layout) => bands += 1,
                    Mark::Text(run) if run.style == PrintText::TableHeading => heads += 1,
                    Mark::Text(run) if run.style == PrintText::Number => rows += 1,
                    Mark::Line(line) if item.owner == Owner::Artifact(Artifact::Layout) => {
                        assert!(line.width >= 0.25);
                        rules += 1;
                    }
                    Mark::Text(_) | Mark::Line(_) | Mark::Area(_) | Mark::Picture(_) => {}
                }
            }
            assert_eq!(heads, 2);
            assert!(rows > 0);
            assert_eq!(rules + 1, rows);
            assert_eq!(bands, rows + 1);
            total += rows;
        }
        assert_eq!(total, 120);
    }
}

#[test]
fn a_section_title_stays_with_its_table_header_and_first_row() {
    for lines in 1..36 {
        let section = Block::Section(Section {
            heading: plain("Parts"),
            blocks: vec![table(2)],
        });
        let mut blocks = vec![Block::Paragraph(plain("Before")); lines];
        blocks.push(section);
        let layout = set(&document(blocks)).unwrap();
        let has = |page: &crate::layout::Page, name| {
            page.items
                .iter()
                .any(|item| super::text(item) == Some(name))
        };
        let page = layout.pages.iter().find(|p| has(p, "Parts")).unwrap();
        assert!(has(page, "Quantity"));
        assert!(has(page, "Straight"));
    }
}
