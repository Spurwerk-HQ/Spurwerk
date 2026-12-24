// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects whose lists hold every kind of part.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceList;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::ListedPart;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::ArticleKey;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::sample_published_parts;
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
        article(101, "G1", straight(200.0), Origin::Own),
        article(101, "G1", straight(200.0), Origin::Own),
        article(102, "F9", flex, Origin::Own),
        article(103, "S5", straight(100.0), third_party),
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
    add_joined_straights(&mut editor, row + ROW);
    editor.project().clone()
}

/// The Catalogue that knows the track system of the layout.
pub(crate) fn catalogue() -> Catalogue {
    let published = PublishedSet::new(sample_published_parts()).unwrap();
    Catalogue::default().with_published(vec![Arc::new(published)])
}

/// Lays two joined straights of the track system at `row`.
fn add_joined_straights(editor: &mut Editor, row: f64) {
    let articles = sample_published_parts().articles;
    let straight = articles
        .into_iter()
        .find(|article| matches!(article.track.measures, Measures::Straight { .. }));
    let straight = Arc::new(straight.unwrap());
    let length = straight.track.geometry.length().millimetres();
    for x in [0.0, length] {
        let place = Command::PlaceArticle {
            article: Arc::clone(&straight),
            placement: Placement::new(DVec2::new(x, row), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
}

/// An empty Project and one with every kind of part.
pub(crate) fn projects() -> [Project; 2] {
    [Project::default(), mixed()]
}

/// The prices of an article and of a joiner.
pub(crate) fn prices() -> PriceList {
    let entries = [("G1", "3.95"), ("J1", "0.125")].map(|(number, amount)| {
        let price = Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        };
        PriceEntry::new("Example", number, price).unwrap()
    });
    PriceList::default().with(entries).unwrap()
}

/// A list from a file with too many, too few and other articles than the layout needs.
pub(crate) fn listed() -> ListedParts {
    let parts = [
        ("G1", "", Some(1)),
        ("F9", "Flex", Some(3)),
        ("G230", "Straight track", Some(2)),
        ("X7", "Station \"Example\"", Some(1)),
        ("X8", "", None),
    ];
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
