// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Invented track articles of every kind.

#![expect(clippy::unwrap_used, reason = "the values are fixed and valid")]

use std::collections::BTreeMap;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::GeometryOrigin;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::SlipKind;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::published_set;

/// One article in H0 of every kind of track, with its geometry computed where the measures fix it.
///
/// # Panics
///
/// Panics if the domain refuses one of the fixed values.
#[must_use]
pub fn sample_track_articles() -> Vec<Article> {
    let mut articles: Vec<_> = (1_u8..)
        .zip(measures())
        .map(|(key, (number, english, german, measures))| {
            let track = TrackArticle::derived(scale(), GAUGE, measures).unwrap();
            article(key, number, [english, german], track)
        })
        .collect();
    let names = ["Three-way turnout", "Dreiwegweiche"];
    articles.push(article(u8::MAX, "W3", names, three_way()));
    articles
}

/// The gauge of H0.
const GAUGE: Length = Length::from_millimetres(16.5);

fn scale() -> Scale {
    Scale::new(87.0).unwrap()
}

fn mm(value: f64) -> Value<Length> {
    Value::Known {
        value: Length::from_millimetres(value),
        tolerance: None,
        evidence: Some(published_set::from_overview()),
    }
}

fn degrees(value: f64) -> Value<Angle> {
    Value::Known {
        value: Angle::from_degrees(value),
        tolerance: None,
        evidence: Some(published_set::from_instructions()),
    }
}

fn measures() -> Vec<(&'static str, &'static str, &'static str, Measures)> {
    let turnout = |side| Measures::Turnout {
        length: mm(230.0),
        lead: mm(10.0),
        radius: mm(850.0),
        angle: degrees(15.0),
        side,
    };
    let curved = Measures::CurvedTurnout {
        inner_radius: mm(360.0),
        inner_angle: degrees(30.0),
        lead: mm(60.0),
        outer_radius: mm(360.0),
        outer_angle: degrees(30.0),
        side: Side::Left,
    };
    let crossing = Measures::Crossing {
        length: mm(230.0),
        crossing_length: mm(230.0),
        angle: degrees(15.0),
        side: Side::Right,
    };
    let slip = |kind| Measures::Slip {
        kind,
        length: mm(230.0),
        angle: degrees(15.0),
        radius: mm(500.0),
    };
    let turntable = Measures::Turntable {
        diameter: mm(300.0),
        division: degrees(15.0),
    };
    let transfer_table = Measures::TransferTable {
        length: mm(300.0),
        spacing: mm(60.0),
        tracks: Value::Known {
            value: 4,
            tolerance: None,
            evidence: Some(published_set::from_overview()),
        },
    };
    let curve = Measures::Curve {
        radius: mm(360.0),
        angle: degrees(30.0),
    };
    let straight = Measures::Straight { length: mm(230.0) };
    let flex = Measures::Flex { length: mm(900.0) };
    vec![
        ("G230", "Straight", "Gerade", straight),
        ("R360", "Curve", "Bogen", curve),
        ("WL", "Turnout, left", "Weiche links", turnout(Side::Left)),
        (
            "WR",
            "Turnout, right",
            "Weiche rechts",
            turnout(Side::Right),
        ),
        ("BWL", "Curved turnout, left", "Bogenweiche links", curved),
        ("K15", "Crossing", "Kreuzung", crossing),
        (
            "EKW",
            "Single slip",
            "Einfache Kreuzungsweiche",
            slip(SlipKind::Single),
        ),
        (
            "DKW",
            "Double slip",
            "Doppelte Kreuzungsweiche",
            slip(SlipKind::Double),
        ),
        ("DS", "Turntable", "Drehscheibe", turntable),
        ("SB", "Transfer table", "Schiebebühne", transfer_table),
        ("F900", "Flex track", "Flexgleis", flex),
    ]
}

/// A turnout whose measures no kind describes, so that its geometry is stated.
fn three_way() -> TrackArticle {
    let start = Pose::default();
    let straight = Curve::straight(start, Length::from_millimetres(230.0)).unwrap();
    let curve = |side| {
        let radius = Length::from_millimetres(850.0);
        Curve::arc(start, radius, side, Angle::from_degrees(15.0)).unwrap()
    };
    let ways = [
        ("left", curve(Side::Left)),
        ("straight", straight),
        ("right", curve(Side::Right)),
    ];
    let ends = ways.iter().map(|(_, way)| way.end());
    let ends = std::iter::once(start.reversed()).chain(ends).collect();
    let positions = ways.map(|(name, way)| (name.to_owned(), vec![vec![way]]));
    TrackArticle {
        scale: scale(),
        gauge: GAUGE,
        systems: Vec::new(),
        measures: Measures::Other,
        geometry: TrackGeometry::new(ends, positions).unwrap(),
        geometry_origin: GeometryOrigin::Stated(Some(published_set::from_instructions())),
    }
}

fn article(key: u8, number: &str, [english, german]: [&str; 2], track: TrackArticle) -> Article {
    Article {
        id: ArticleId::from_random([key; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::from([
            ("de".to_owned(), german.to_owned()),
            ("en".to_owned(), english.to_owned()),
        ]),
        origin: Origin::Own,
        replaced_by: None,
        sources: published_set::sources(),
        track,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_geometry_agrees_with_the_measures() {
        for article in sample_track_articles() {
            assert_eq!(article.track.check(), Ok(()), "{:?}", article.numbers);
        }
    }
}
