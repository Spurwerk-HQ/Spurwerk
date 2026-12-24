// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects for tests.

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
use spwk_document::api::Date;
use spwk_document::api::Drawing;
use spwk_document::api::PageFormat;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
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
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Colour;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;

use crate::request::DocumentRequest;

pub(crate) fn request() -> DocumentRequest {
    DocumentRequest {
        language: "en-GB".to_owned(),
        lengths: LengthUnit::Millimetres,
        date: Some(Date {
            year: 2026,
            month: 12,
            day: 24,
        }),
        page: PageFormat::default(),
    }
}

/// A circle of free track around a straight article, on a layer with a name and a colour.
pub(crate) fn circle() -> Project {
    let mut editor = Editor::new(Project::default());
    let title = ProjectSettings::default().with_title("Harbour".to_owned());
    let layer = editor.project().track().layers().first().cloned();
    let mut layer = layer.unwrap();
    layer.name = "Station".to_owned();
    layer.colour = Some(Colour([180, 40, 40]));
    let start = Pose::new(DVec2::new(100.0, -400.0), Angle::ZERO);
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
    editor.project().clone()
}

/// The circle on a layer that is not shown.
pub(crate) fn hidden_circle() -> Project {
    let mut editor = Editor::new(circle());
    let mut layer = editor.project().track().layers().first().cloned().unwrap();
    layer.is_visible = false;
    editor.execute(Command::ChangeLayer(layer)).unwrap();
    editor.project().clone()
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

/// Panics if a point of `drawing` lies outside it.
pub(crate) fn assert_inside(drawing: &Drawing) {
    let area = |point: DVec2| {
        let is_inside = point.cmpge(DVec2::ZERO).all() && point.cmple(drawing.size).all();
        assert!(is_inside, "{point} of {}", drawing.size);
    };
    for shape in &drawing.shapes {
        match shape {
            Shape::Label(label) => area(label.at),
            Shape::Stroke(stroke) => {
                area(stroke.path.start);
                for segment in &stroke.path.segments {
                    match *segment {
                        Segment::Line(end) | Segment::Cubic([.., end]) => area(end),
                    }
                }
            }
        }
    }
}
