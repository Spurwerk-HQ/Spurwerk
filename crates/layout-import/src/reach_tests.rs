// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Pieces at the edge of what a plan reaches.

use glam::DVec2;
use proptest::prelude::*;
use spwk_geometry::api::FARTHEST;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_shared_kernel::api::Angle;
use spwk_testkit::api::sample_track_articles;
use spwk_track::api::TrackBed;

use crate::tests::imported;
use crate::tests::layout;

fn end(x: f64, y: f64, direction: f64) -> Pose {
    Pose::new(DVec2::new(x, y), Angle::from_degrees(direction))
}

fn only(line: usize, shape: ImportedShape) -> ImportedPiece {
    ImportedPiece {
        line,
        label: None,
        suggestion: None,
        scale: None,
        shape,
        layer: 0,
        heights: [].into(),
        bed: TrackBed::default(),
    }
}

fn of(pieces: Vec<ImportedPiece>) -> ImportedLayout {
    ImportedLayout {
        pieces,
        ..ImportedLayout::default()
    }
}

#[test]
fn a_piece_that_is_larger_than_a_plan_reaches_is_left_out() {
    let far = FARTHEST.millimetres();
    let wide = vec![
        end(-far, 0.0, 180.0),
        end(-far + 100.0, 0.0, 0.0),
        end(far, 0.0, 0.0),
    ];
    let near = vec![end(0.0, 0.0, 180.0), end(100.0, 0.0, 0.0)];
    let pieces = [wide, near].into_iter().zip([3, 4]);
    let pieces = pieces.map(|(ends, line)| only(line, ImportedShape::Ends(ends)));
    let import = imported(&of(pieces.collect())).unwrap();
    assert_eq!(import.unshaped(), [3]);
    assert_eq!(import.project().track().pieces().len(), 1);
}

#[test]
fn an_article_that_lies_beyond_reach_is_left_out() {
    let mut layout = layout(["WL", "", ""]);
    layout.joints.clear();
    layout.pieces.truncate(1);
    let mut articles = sample_track_articles().into_iter();
    let turnout = articles.find(|article| article.number().unwrap().number == "WL");
    let turnout = turnout.unwrap().track.geometry;
    let far = FARTHEST.millimetres();
    let beyond = Placement::new(DVec2::new(far + 0.2, 0.0), Angle::from_degrees(180.0));
    layout.pieces[0].shape = ImportedShape::Ends(turnout.placed(beyond).endpoints().to_vec());
    let import = imported(&layout).unwrap();
    assert_eq!(import.unshaped(), [layout.pieces[0].line]);
}

/// A coordinate of any size within reach.
fn coordinate() -> impl Strategy<Value = f64> {
    let far = FARTHEST.millimetres();
    prop_oneof![-far..=far, -1_000.0..1_000.0, Just(far), Just(-far)]
}

proptest! {
    #[test]
    fn ends_anywhere_within_reach_make_a_project(
        ends in prop::collection::vec((coordinate(), coordinate(), -720.0..720.0), 0..6),
    ) {
        let ends = ends.into_iter().map(|(x, y, direction)| end(x, y, direction));
        let import = imported(&of(vec![only(1, ImportedShape::Ends(ends.collect()))]));
        prop_assert!(import.is_ok(), "{import:?}");
    }
}
