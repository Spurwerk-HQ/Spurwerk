// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A Project that documents and exports are tested with.

#![expect(clippy::unwrap_used, reason = "the values are fixed and valid")]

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
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::Colour;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Frame;
use spwk_track::api::Insulation;
use spwk_track::api::Label;
use spwk_track::api::Note;

/// A circle of free track around a straight article, on a layer with a name and a colour, with some
/// drawing objects and two notes inside it.
///
/// # Panics
///
/// Panics if the domain refuses one of the fixed values.
#[must_use]
pub fn sample_project() -> Project {
    let mut editor = Editor::new(Project::default());
    let title = ProjectSettings::default().with_title("Harbour".to_owned());
    let layer = editor.project().track().layers().first().cloned();
    let mut layer = layer.unwrap();
    "Station".clone_into(&mut layer.name);
    layer.colour = Some(Colour([180, 40, 40]));
    let start = Pose::new(
        DVec2 {
            x: 100.0,
            y: -400.0,
        },
        Angle::ZERO,
    );
    let radius = Length::from_millimetres(400.0);
    let half = Angle::from_degrees(180.0);
    let first = Curve::arc(start, radius, Side::Left, half).unwrap();
    let second = Curve::arc(first.end(), radius, Side::Left, half).unwrap();
    for command in [
        Command::ChangeSettings(title.unwrap()),
        Command::ChangeLayer(layer.clone()),
        Command::PlaceArticle {
            article: straight_article(),
            placement: Placement::new(DVec2::ZERO, Angle::ZERO),
            layer: layer.id,
        },
        Command::PlaceFree {
            curves: vec![first, second],
            layer: layer.id,
        },
    ] {
        editor.execute(command).unwrap();
    }
    let joint = EndpointRef {
        piece: editor.project().last_id(),
        index: EndpointIndex(0),
    };
    let insulate = Command::Insulate(joint, Insulation::Left);
    editor.execute(insulate).unwrap();
    for shape in drawings() {
        let layer = layer.id;
        editor.execute(Command::Annotate { shape, layer }).unwrap();
    }
    editor.project().clone()
}

fn drawings() -> [DrawingShape; 5] {
    let at = |x, y| DVec2 { x, y };
    let size = Length::from_millimetres(40.0);
    let note = |at, text: &str, link| {
        DrawingShape::Note(Note {
            at,
            text: text.to_owned(),
            link,
            files: Vec::new(),
        })
    };
    [
        DrawingShape::Ellipse(Frame {
            centre: Pose::new(at(100.0, 200.0), Angle::from_degrees(30.0)),
            width: size * 4.0,
            height: size * 2.0,
        }),
        DrawingShape::Dimension(Dimension {
            ends: [at(0.0, 0.0), at(230.0, 0.0)],
            offset: size,
            text_size: size,
        }),
        DrawingShape::Text(Label {
            start: Pose::new(at(-100.0, -200.0), Angle::from_degrees(-15.0)),
            text_size: size,
            text: "Siding for\ntwo wagons".to_owned(),
        }),
        note(at(-150.0, 100.0), "Buy a signal", None),
        note(
            at(300.0, -100.0),
            "Drawing of the depot",
            WebAddress::parse("https://spurwerk.example/plan"),
        ),
    ]
}

fn straight_article() -> Arc<Article> {
    let measures = Measures::Straight {
        length: Value::plain(Length::from_millimetres(230.0)),
    };
    Arc::new(Article {
        id: ArticleId::from_random([1; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: "G1".to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::from([("en-GB".to_owned(), "Example straight".to_owned())]),
        origin: Origin::Own,
        track: TrackArticle {
            scale: Scale::new(87.0).unwrap(),
            gauge: Length::from_millimetres(16.5),
            geometry: measures.geometry().unwrap(),
            measures,
        },
    })
}
