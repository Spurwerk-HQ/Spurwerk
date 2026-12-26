// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An invented data set.

use std::collections::BTreeMap;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

const TOOL: &str = "Example tool";
const BRAND: &str = "Example";

/// The import of a file whose SHA-256 consists of the digit `version`.
pub(crate) fn import(version: char) -> ImportedSet {
    let source = ThirdPartySource {
        tool: TOOL.to_owned(),
        collection: "Example track in N".to_owned(),
        licence: None,
        version: version.to_string().repeat(64),
    };
    let mm = |value| Value::plain(Length::from_millimetres(value));
    let turnout = Measures::Turnout {
        length: mm(111.0),
        lead: mm(8.0),
        radius: mm(430.0),
        angle: Value::plain(Angle::from_degrees(15.0)),
        side: Side::Left,
    };
    let articles = [
        ("T15", "Turnout, left", turnout),
        ("S111", "Straight", Measures::Straight { length: mm(111.0) }),
    ];
    let articles = articles.map(|(number, name, measures)| Article {
        id: ArticleId::imported(&[TOOL, BRAND, number]),
        numbers: vec![ArticleNumber {
            brand: BRAND.to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::from([("und".to_owned(), name.to_owned())]),
        origin: Origin::ThirdParty(source.clone()),
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle::derived(
            Scale::new(160.0).unwrap(),
            Length::from_millimetres(9.0),
            measures,
        )
        .unwrap(),
    });
    ImportedSet::new(source, articles)
}
