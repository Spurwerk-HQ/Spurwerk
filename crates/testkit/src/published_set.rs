// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An invented data set of our own data.
#![expect(clippy::unwrap_used, reason = "the values are fixed and valid")]

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Conductors;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::Evidence;
use spwk_catalogue::api::EvidenceStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::PublishedParts;
use spwk_catalogue::api::SourceKind;
use spwk_catalogue::api::TrackSystem;
use spwk_catalogue::api::TrackSystemId;
use spwk_catalogue::api::Value;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::WebAddress;

use crate::track_articles::sample_track_articles;

const LICENCE: &str = "ODbL-1.0 AND LicenseRef-DbCL-1.0";
const OVERVIEW: &str = "overview";
const INSTRUCTIONS: &str = "instructions";
const SYSTEM: &str = "7a1c04f6-2f5d-4be0-9b8e-3a4d5c6e7f80";

/// The articles of an invented company, whose data could be published.
///
/// # Panics
///
/// Panics if the domain refuses one of the fixed values.
#[must_use]
pub fn sample_published_parts() -> PublishedParts {
    let system = system();
    let mut articles = sample_track_articles();
    for article in &mut articles {
        article.origin = Origin::Bundled {
            licence: LICENCE.to_owned(),
        };
        article.track.systems = vec![system.id];
        let mut sources = sources();
        sources.retain(|source| article.evidence().any(|one| one.source == source.key));
        article.sources = sources;
    }
    PublishedParts {
        id: "0f9d7c52-4c37-4d0e-8a55-6f1f0f3b2a10".parse().unwrap(),
        company: "Example Track Ltd".to_owned(),
        licence: LICENCE.to_owned(),
        range_checked: Some("2026-11-30".to_owned()),
        sources: sources(),
        systems: vec![system],
        articles,
    }
}

/// The evidence of measures that are read in the instructions.
pub(crate) fn from_instructions() -> Evidence {
    evidence(INSTRUCTIONS, EvidenceStatus::Confirmed)
}

/// The evidence of measures that are read in the overview of the range.
pub(crate) fn from_overview() -> Evidence {
    evidence(OVERVIEW, EvidenceStatus::Provisional)
}

fn evidence(source: &str, status: EvidenceStatus) -> Evidence {
    Evidence {
        source: source.to_owned(),
        checked: "2026-11-30".to_owned(),
        status,
    }
}

/// The sources of all invented articles, in the order of their keys.
pub(crate) fn sources() -> Vec<Arc<DataSource>> {
    let address = WebAddress::parse("https://example.com/track/overview").unwrap();
    let sources = [
        DataSource {
            key: INSTRUCTIONS.to_owned(),
            kind: SourceKind::Instructions,
            title: "Instructions of the turnouts".to_owned(),
            edition: Some("3/2025".to_owned()),
            address: None,
        },
        DataSource {
            key: OVERVIEW.to_owned(),
            kind: SourceKind::RangeOverview,
            title: "Example track, geometry".to_owned(),
            edition: Some("2026".to_owned()),
            address: Some(address),
        },
    ];
    sources.map(Arc::new).into()
}

fn system() -> TrackSystem {
    let length = |millimetres| Value::Known {
        value: Length::from_millimetres(millimetres),
        tolerance: None,
        evidence: Some(from_overview()),
    };
    let id: TrackSystemId = SYSTEM.parse().unwrap();
    TrackSystem {
        id,
        brand: "Example".to_owned(),
        names: BTreeMap::from([
            ("de".to_owned(), "Beispielgleis".to_owned()),
            ("en".to_owned(), "Example track".to_owned()),
        ]),
        scale: Scale::new(87.0).unwrap(),
        gauge: length(16.5),
        rail_height: length(2.1),
        sleeper_length: Value::Unknown,
        sleeper_spacing: Value::Unknown,
        conductors: Value::Known {
            value: Conductors::TwoRails,
            tolerance: None,
            evidence: Some(from_overview()),
        },
        track_spacing: length(62.0),
        rail_joiner: Value::Known {
            value: "J1".to_owned(),
            tolerance: None,
            evidence: Some(from_overview()),
        },
        insulated_rail_joiner: Value::Unknown,
    }
}
