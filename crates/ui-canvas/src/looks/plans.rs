// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects for the reference images alone.

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;

use crate::test_plan::editor_with;
use crate::test_plan::piece_id;
use crate::test_plan::straight;

/// A straight of 100 mm and a bend after it.
pub(super) fn short_bend() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(start.end(), radius, Side::Left, Angle::from_degrees(30.0)).unwrap();
    Arc::new(editor_with(vec![start, bend]).project().clone())
}

/// Four straights in a line whose joints interrupt the left rail, the right one and both.
pub(super) fn insulated_line() -> Arc<Project> {
    let mut editor = editor_with([0.0, 100.0, 200.0, 300.0].map(|x| straight(x, 0.0)).into());
    for (place, insulation) in [Insulation::Left, Insulation::Right, Insulation::Both]
        .into_iter()
        .enumerate()
    {
        let end = EndpointRef {
            piece: piece_id(editor.project(), place),
            index: EndpointIndex(1),
        };
        editor.execute(Command::Insulate(end, insulation)).unwrap();
    }
    Arc::new(editor.project().clone())
}

/// Straights above each other: on roadbed, on a bridge, hidden, without sleepers and usual.
pub(super) fn on_every_bed() -> Arc<Project> {
    let rows = [0.0, 45.0, 90.0, 135.0, 180.0];
    let mut editor = editor_with(rows.map(|y| straight(0.0, y)).into());
    for (place, change) in [
        BedChange::Support(Support::Roadbed),
        BedChange::Support(Support::Bridge),
        BedChange::Cover(Cover::Hidden),
        BedChange::Sleepers(Sleepers::Covered),
    ]
    .into_iter()
    .enumerate()
    {
        let pieces = [piece_id(editor.project(), place)].into();
        editor
            .execute(Command::ChangeBed { pieces, change })
            .unwrap();
    }
    Arc::new(editor.project().clone())
}

/// An oval that rises from its first joint to the middle of the other side and falls again.
pub(super) fn climbing() -> Arc<Project> {
    let mut editor = Editor::new(Project::clone(&oval()));
    for (place, height) in [(0, 0.0), (3, 30.0)] {
        let end = EndpointRef {
            piece: piece_id(editor.project(), place),
            index: EndpointIndex(0),
        };
        let height = Some(Length::from_millimetres(height));
        editor.execute(Command::SetHeight(end, height)).unwrap();
    }
    Arc::new(editor.project().clone())
}

/// A bend below the minimum radius between a gap and a free end.
pub(super) fn faulty() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let after_gap = Pose::new(DVec2::new(104.0, 0.0), Angle::ZERO);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(after_gap, radius, Side::Left, Angle::from_degrees(40.0)).unwrap();
    let mut editor = editor_with(vec![start, bend]);
    let settings = editor.project().settings().clone();
    let minimum = Some(Length::from_millimetres(360.0));
    let settings = settings.with_minimum_radius(minimum).unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    Arc::new(editor.project().clone())
}

/// An oval of two straights and four quarter circles.
pub(super) fn oval() -> Arc<Project> {
    let straight = |at| Curve::straight(at, Length::from_millimetres(300.0)).unwrap();
    let quarter = |at| {
        let radius = Length::from_millimetres(200.0);
        Curve::arc(at, radius, Side::Left, Angle::from_degrees(90.0)).unwrap()
    };
    let mut at = Pose::new(DVec2::ZERO, Angle::ZERO);
    let mut curves = Vec::new();
    for _ in 0..2 {
        for piece in [&straight as &dyn Fn(Pose) -> Curve, &quarter, &quarter] {
            let curve = piece(at);
            at = curve.end();
            curves.push(curve);
        }
    }
    Arc::new(editor_with(curves).project().clone())
}
