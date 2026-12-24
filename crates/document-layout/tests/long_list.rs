// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a parts list of several pages is set.

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use std::fmt::Write as _;

use spwk_catalogue::api::Catalogue;
use spwk_document::api::Date;
use spwk_document::api::PageFormat;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::parts_list;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Page;
use spwk_document_layout::api::lay_out_in_own_language;
use spwk_l10n::api::Languages;
use spwk_prices::api::PriceList;
use spwk_shared_kernel::api::LengthUnit;
use spwk_testkit::api::sample_articles;

/// Enough for three pages.
const ARTICLES: u8 = 100;

/// The words of each page in their order, those on one line in one line, below their height in
/// millimetres.
fn pages(language: &str) -> String {
    let request = DocumentRequest {
        language: language.to_owned(),
        lengths: LengthUnit::Millimetres,
        date: Some(Date {
            year: 2026,
            month: 12,
            day: 24,
        }),
        page: PageFormat::default(),
    };
    let list = parts_list(
        &sample_articles(ARTICLES),
        (&Catalogue::default(), &PriceList::default()),
        &request,
    );
    let layout = lay_out_in_own_language(&list, &Languages::bundled().unwrap()).unwrap();
    let mut text = String::new();
    for (page, number) in layout.pages.iter().zip(1..) {
        writeln!(text, "Page {number}").unwrap();
        add_lines(&mut text, page);
    }
    text
}

fn add_lines(text: &mut String, page: &Page) {
    let mut line = None;
    for item in &page.items {
        let Mark::Text(run) = &item.mark else {
            continue;
        };
        let height = format!("{:5.1}", run.at.y);
        if line.as_ref() == Some(&height) {
            write!(text, " | {}", run.text).unwrap();
        } else {
            write!(text, "\n{height}  {}", run.text).unwrap();
            line = Some(height);
        }
    }
    text.push_str("\n\n");
}

#[test]
fn a_list_of_several_pages_in_english() {
    insta::assert_snapshot!(pages("en-GB"));
}

#[test]
fn a_list_of_several_pages_in_german() {
    insta::assert_snapshot!(pages("de-DE"));
}
