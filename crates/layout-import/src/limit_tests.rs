// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of a whole layout, each kept and passed by one.

use glam::DVec2;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::TrackPlan;

use crate::api::LayoutImportError;
use crate::tests::imported;
use crate::tests::layout;

#[test]
fn more_track_than_a_plan_holds_is_too_much() {
    let straight = |index: u32| {
        let [from, to] = [index, index + 1].map(|x| DVec2::new(x.into(), 0.0));
        Curve::between(from, to).unwrap()
    };
    let way = (0..)
        .map(straight)
        .take(TrackGeometry::MOST_CURVES)
        .collect();
    let shape = TrackGeometry::new(Vec::new(), [(String::new(), vec![way])]).unwrap();
    let mut layout = layout(["", "", ""]);
    layout.joints.clear();
    let mut long = layout.pieces.swap_remove(0);
    long.shape = ImportedShape::Ways(shape);
    layout.pieces = vec![long; TrackPlan::MOST_CURVES / TrackGeometry::MOST_CURVES];
    assert!(imported(&layout).is_ok());
    layout.pieces.push(layout.pieces[0].clone());
    let refused = imported(&layout).unwrap_err();
    assert_eq!(refused, LayoutImportError::TooManyObjects);
}

#[test]
fn a_layout_has_a_limit_of_figures_and_curves_to_draw() {
    let there = Curve::between(DVec2::ZERO, DVec2::X).unwrap();
    let curves = [there, there.reversed()].into_iter().cycle();
    let path = DrawingPath::new(curves.take(9_999).collect()).unwrap();
    let drawn = ImportedDrawing {
        line: 1,
        layer: 0,
        drawing: DrawingShape::Path(path).into(),
    };
    let mut layout = ImportedLayout {
        drawings: vec![drawn; 100],
        ..ImportedLayout::default()
    };
    assert_eq!(imported(&layout).map(|import| import.drawings()), Ok(100));
    layout.drawings.push(ImportedDrawing {
        line: 2,
        layer: 0,
        drawing: DrawingShape::Line([DVec2::ZERO, DVec2::X]).into(),
    });
    let refused = imported(&layout).unwrap_err();
    assert_eq!(refused, LayoutImportError::TooManyObjects);
}

#[test]
fn a_layout_has_a_limit_of_ends_without_ways() {
    let mut layout = layout(["", "", ""]);
    layout.joints.clear();
    let mut turntable = layout.pieces.swap_remove(0);
    turntable.shape = ImportedShape::Ends(vec![Pose::default(); ImportedPiece::MOST_ENDS]);
    layout.pieces = vec![turntable; 78];
    let refused = imported(&layout).unwrap_err();
    assert_eq!(refused, LayoutImportError::TooManyObjects);
}
