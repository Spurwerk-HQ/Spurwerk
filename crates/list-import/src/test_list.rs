// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lists for tests.

use std::sync::Arc;

use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::PublishedSet;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::Separator;
use spwk_project::api::Project;
use spwk_testkit::api::sample_published_parts;

use crate::known_articles::KnownArticles;

/// The list with `lines`, whose fields end with semicolons.
pub(crate) fn list(lines: &[&str]) -> ImportedList {
    let records = lines.iter().zip(1..).map(|(fields, line)| ImportedRecord {
        line,
        fields: fields.split(';').map(str::to_owned).collect(),
    });
    ImportedList {
        separator: Separator::Semicolon,
        records: records.collect(),
        unreadable: Vec::new(),
    }
}

/// Knows the article G230, which was G200, and the joiner J1, both of the brand Example.
pub(crate) fn known() -> KnownArticles {
    let mut parts = sample_published_parts();
    for article in &mut parts.articles {
        if article.numbers.iter().any(|number| number.number == "G230") {
            article.numbers.push(ArticleNumber {
                brand: "Example".to_owned(),
                number: "G200".to_owned(),
                status: NumberStatus::Former,
            });
        }
    }
    let set = PublishedSet::new(parts).unwrap();
    let catalogue = Catalogue::default().with_published(vec![Arc::new(set)]);
    KnownArticles::of(&catalogue, &Project::default())
}
