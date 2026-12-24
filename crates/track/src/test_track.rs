// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small plans for the tests of this crate.

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Tolerance;
use crate::piece::Source;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;

pub(crate) fn id(number: u64) -> ObjectId {
    ObjectId::new(number).unwrap()
}

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

/// A line of `count` free straights of 100 mm along the x axis, numbered from 1.
pub(crate) fn line_of(count: u32) -> TrackPlan {
    let plan = TrackPlan::default();
    let layer = plan.layers()[0].id;
    let pieces = (0..count).map(|index| {
        let start = DVec2::new(f64::from(index) * 100.0, 0.0);
        let curve = Curve::between(start, start + DVec2::new(100.0, 0.0)).unwrap();
        NewPiece::free(curve, layer)
    });
    let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
    let mut placed = plan.clone();
    placed.apply(&edit);
    placed
}

/// A turnout of 200 mm that diverges to the left by 15° after 20 mm.
pub(crate) fn turnout() -> TrackGeometry {
    turnout_to(Side::Left)
}

/// The turnout that diverges to side.
pub(crate) fn turnout_to(side: Side) -> TrackGeometry {
    let measures = Measures::Turnout {
        length: Value::plain(mm(200.0)),
        lead: Value::plain(mm(20.0)),
        radius: Value::plain(mm(600.0)),
        angle: Value::plain(Angle::from_degrees(15.0)),
        side,
    };
    measures.geometry().unwrap()
}

/// A straight, a turnout after it and a straight at each of its other ends, numbered from 1.
pub(crate) fn fork() -> TrackPlan {
    let plan = TrackPlan::default();
    let layer = plan.layers()[0].id;
    let shape = turnout();
    let straight = |start: Pose| NewPiece::free(Curve::straight(start, mm(100.0)).unwrap(), layer);
    let ends: Vec<Pose> = shape.endpoints().to_vec();
    let entry = Pose::new(DVec2::new(-100.0, 0.0), Angle::ZERO);
    let pieces = vec![
        straight(entry),
        NewPiece {
            source: Source::Free,
            geometry: Arc::new(shape),
            placement: Placement::IDENTITY,
            layer,
        },
        straight(ends[1]),
        straight(ends[2]),
    ];
    let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
    let mut placed = plan.clone();
    placed.apply(&edit);
    placed
}
