// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects whose lists hold every kind of part.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;

/// The distance between the rows of track.
const ROW: f64 = 60.0;

fn article(key: u8, number: &str, measures: Measures, origin: Origin) -> Arc<Article> {
    let name = |tag: &str, name: &str| (tag.to_owned(), name.to_owned());
    Arc::new(Article {
        id: ArticleId::from_random([key; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::from([
            name("en-GB", "Track, 1/2\" longer"),
            name("de-DE", "Gleis für Lücken"),
        ]),
        origin,
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle::derived(
            Scale::new(87.0).unwrap(),
            Length::from_millimetres(16.5),
            measures,
        )
        .unwrap(),
    })
}

/// A layout with own, flexible, third-party and free track and one insulated rail.
pub(crate) fn mixed() -> Project {
    let length = |value| Value::plain(Length::from_millimetres(value));
    let straight = |value| Measures::Straight {
        length: length(value),
    };
    let flex = Measures::Flex {
        length: length(900.0),
    };
    let third_party = Origin::ThirdParty(ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: "0".to_owned(),
    });
    let articles = [
        article(1, "G1", straight(200.0), Origin::Own),
        article(1, "G1", straight(200.0), Origin::Own),
        article(2, "F9", flex, Origin::Own),
        article(3, "S5", straight(100.0), third_party),
    ];
    let mut editor = Editor::new(Project::default());
    let layer = ObjectId::FIRST;
    let mut row = 0.0;
    for article in articles {
        let placement = Placement::new(DVec2::new(0.0, row), Angle::ZERO);
        let place = Command::PlaceArticle {
            article,
            placement,
            layer,
        };
        editor.execute(place).unwrap();
        row += ROW;
    }
    let free = |from: f64| {
        let end = DVec2::new(from + 100.1, row);
        Curve::between(DVec2::new(from, row), end).unwrap()
    };
    let curves = vec![free(0.0), free(100.1)];
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    let joint = EndpointRef {
        piece: editor.project().last_id(),
        index: EndpointIndex(0),
    };
    let insulate = Command::Insulate(joint, Insulation::Left);
    editor.execute(insulate).unwrap();
    editor.project().clone()
}

/// An empty Project and one with every kind of part.
pub(crate) fn projects() -> [Project; 2] {
    [Project::default(), mixed()]
}
