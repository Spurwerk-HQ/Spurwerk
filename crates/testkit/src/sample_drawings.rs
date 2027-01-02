// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A Project with drawings that have a look of their own.

#![expect(clippy::unwrap_used, reason = "the values are fixed and valid")]

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Colour;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;
use spwk_track::api::Group;
use spwk_track::api::Label;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::NewDrawing;
use spwk_track::api::Purpose;

use crate::sample_layers::sample_layers;

const SAND: Colour = Colour([176, 160, 96]);
const BLUE: Colour = Colour([0, 64, 200]);
const RED: Colour = Colour([176, 64, 48]);

/// The Project of [`sample_layers`] with a filled platform that has a round end and reaches below
/// the track, a line of every type below it, of which the last is heavy, and blue words. Above it lie a table
/// edge, a piece of benchwork and a building of several figures.
///
/// # Panics
///
/// Panics if the domain refuses one of the fixed values.
#[must_use]
pub fn sample_drawings() -> Project {
    let project = sample_layers();
    let track = project.track().clone();
    let layer = track.layers().first().unwrap().id;
    let mut id = project.last_id();
    let looks = drawings().into_iter().map(|(shape, look)| NewDrawing {
        look,
        ..shape.into()
    });
    let drawings = looks.chain(objects()).map(|drawing| {
        id = id.next().unwrap();
        DrawingObject::new(id, layer, drawing)
    });
    let drawings: Vec<_> = drawings.collect();
    let track = track.with_drawings(drawings).unwrap();
    let articles = project.used_articles().cloned();
    Project::from_parts(project.settings().clone(), articles, track).unwrap()
}

/// The objects that stand for something on the layout.
fn objects() -> [NewDrawing; 3] {
    let at = |x, y| DVec2 { x, y };
    let line = |height| DrawingShape::Line([at(0.0, height), at(400.0, height)]);
    let red = DrawingLook {
        colour: Some(RED),
        is_filled: true,
        ..DrawingLook::default()
    };
    let name = Label {
        start: Pose::new(at(280.0, 65.0), Angle::ZERO),
        text_size: Length::from_millimetres(16.0),
        text: "Shed".to_owned(),
    };
    let shed = Group {
        figures: vec![
            NewDrawing {
                look: red,
                ..DrawingShape::Rectangle(Frame::between(at(270.0, 50.0), at(380.0, 110.0))).into()
            },
            DrawingShape::Line([at(270.0, 90.0), at(380.0, 90.0)]).into(),
            DrawingShape::Text(name).into(),
        ],
        imported_as: None,
    };
    let standing_for = |purpose, shape: DrawingShape| NewDrawing {
        purpose,
        ..shape.into()
    };
    [
        standing_for(Purpose::TableEdge, line(140.0)),
        standing_for(Purpose::Benchwork(None), line(125.0)),
        standing_for(Purpose::Building, DrawingShape::Group(shed)),
    ]
}

fn drawings() -> Vec<(DrawingShape, DrawingLook)> {
    let at = |x, y| DVec2 { x, y };
    let millimetres = Length::from_millimetres;
    let own = |colour| DrawingLook {
        colour: Some(colour),
        ..DrawingLook::default()
    };
    let round_end = Curve::arc(
        Pose::new(at(300.0, -60.0), Angle::ZERO),
        millimetres(40.0),
        Side::Left,
        Angle::HALF_TURN,
    );
    let platform = DrawingPath::new(vec![
        Curve::between(at(50.0, -60.0), at(300.0, -60.0)).unwrap(),
        round_end.unwrap(),
        Curve::between(at(300.0, 20.0), at(50.0, 20.0)).unwrap(),
        Curve::between(at(50.0, 20.0), at(50.0, -60.0)).unwrap(),
    ]);
    let platform_look = DrawingLook {
        width: LineWidth::Real(millimetres(4.0)),
        is_filled: true,
        ..own(SAND)
    };
    let mut drawings = vec![(DrawingShape::Path(platform.unwrap()), platform_look)];
    let types = [
        LineType::Solid,
        LineType::Dashed,
        LineType::Dotted,
        LineType::DashDot,
        LineType::DashDotDot,
        LineType::Centre,
        LineType::Phantom,
    ];
    for (row, line) in (0_u8..).zip(types) {
        let below = -90.0 - 12.0 * f64::from(row);
        let look = DrawingLook {
            line,
            ..DrawingLook::default()
        };
        let ends = [at(0.0, below), at(400.0, below)];
        drawings.push((DrawingShape::Line(ends), look));
    }
    if let Some((_, last)) = drawings.last_mut() {
        last.width = LineWidth::Heavy;
    }
    let words = Label {
        start: Pose::new(at(60.0, 60.0), Angle::ZERO),
        text_size: millimetres(24.0),
        text: "Platform 1".to_owned(),
    };
    drawings.push((DrawingShape::Text(words), own(BLUE)));
    drawings
}
