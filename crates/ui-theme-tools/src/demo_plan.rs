// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan of the gallery.

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::ThirdPartySource;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_plan_check::api::CheckRule;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::PlanCheck;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Heights;
use spwk_track::api::Insulation;
use spwk_track::api::Piece;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::Figure;

const GAUGE: Length = Length::from_millimetres(16.5);
const STRAIGHT: f64 = 100.0;
/// The straights in a line; the last one stands for an article that is missing.
const STRAIGHTS: usize = 5;
/// Between the line and the bend after it, too far apart to be joined.
const GAP: f64 = 4.0;
const BEND: Length = Length::from_millimetres(200.0);
const MINIMUM_RADIUS: Length = Length::from_millimetres(360.0);
/// How far the line rises before the missing article.
const RISE: Length = Length::from_millimetres(12.0);
const JOINTS: [Insulation; 3] = [Insulation::Left, Insulation::Right, Insulation::Both];

/// A plan with an object of every kind and something for the checks to find.
#[derive(Debug)]
pub(crate) struct DemoPlan {
    pub(crate) project: Arc<Project>,
    pub(crate) findings: Vec<Finding>,
    pub(crate) heights: Heights,
}

/// The plan with `text` as its words.
pub(crate) fn demo_plan(text: &str) -> Option<DemoPlan> {
    let mut editor = Editor::new(Project::default());
    let settings = editor.project().settings().clone();
    let settings = settings.with_gauge(Some(GAUGE)).ok()?;
    let settings = settings.with_minimum_radius(Some(MINIMUM_RADIUS)).ok()?;
    editor.execute(Command::ChangeSettings(settings)).ok()?;
    let layer = editor.project().track().layers().first()?.id;
    let curves = curves()?;
    editor.execute(Command::PlaceFree { curves, layer }).ok()?;
    let pieces: Vec<_> = editor
        .project()
        .track()
        .pieces()
        .map(|one| one.id)
        .collect();
    for (piece, insulation) in pieces.iter().zip(JOINTS) {
        let end = EndpointRef {
            piece: *piece,
            index: EndpointIndex(1),
        };
        editor.execute(Command::Insulate(end, insulation)).ok()?;
    }
    let ends = [
        (*pieces.first()?, EndpointIndex(0), Length::ZERO),
        (*pieces.get(STRAIGHTS - 2)?, EndpointIndex(1), RISE),
    ];
    for (piece, index, height) in ends {
        let end = EndpointRef { piece, index };
        let command = Command::SetHeight(end, Some(height));
        editor.execute(command).ok()?;
    }
    for shape in drawings(text) {
        editor.execute(Command::Annotate { shape, layer }).ok()?;
    }
    let project = without_article(editor.project(), *pieces.get(STRAIGHTS - 1)?)?;
    let rules: Vec<Box<dyn CheckRule>> = vec![Box::new(MinimumRadius), Box::new(LooseEnds)];
    let findings = PlanCheck::new(rules).findings(&project, &|| false)?;
    Some(DemoPlan {
        heights: project.track().heights(),
        project: Arc::new(project),
        findings,
    })
}

/// A line of straights and a tight bend behind a gap.
fn curves() -> Option<Vec<Curve>> {
    let mut at = Pose::new(DVec2::ZERO, Angle::ZERO);
    let mut curves = Vec::new();
    for _ in 0..STRAIGHTS {
        let straight = Curve::straight(at, Length::from_millimetres(STRAIGHT)).ok()?;
        at = straight.end();
        curves.push(straight);
    }
    at.position.x += GAP;
    curves.push(Curve::arc(at, BEND, Side::Left, Angle::from_degrees(40.0)).ok()?);
    Some(curves)
}

/// One drawing object of every kind, above the line.
fn drawings(text: &str) -> [DrawingShape; 6] {
    let at = DVec2::from_array;
    let mut words = Figure::Text.shape(at([320.0, 90.0]), DVec2::ZERO);
    if let DrawingShape::Text(label) = &mut words {
        text.clone_into(&mut label.text);
    }
    let mut note = Figure::Note.shape(at([480.0, 170.0]), DVec2::ZERO);
    if let DrawingShape::Note(label) = &mut note {
        text.clone_into(&mut label.text);
    }
    [
        Figure::Dimension.shape(at([0.0, 40.0]), at([STRAIGHT, 40.0])),
        Figure::Line.shape(at([140.0, 60.0]), at([280.0, 60.0])),
        Figure::Rectangle.shape(at([0.0, 100.0]), at([120.0, 170.0])),
        Figure::Ellipse.shape(at([150.0, 90.0]), at([280.0, 170.0])),
        words,
        note,
    ]
}

/// `project` with the article of `missing` in no Catalogue.
fn without_article(project: &Project, missing: ObjectId) -> Option<Project> {
    let id = ArticleId::from_random([1; 16]);
    let pieces = project.track().pieces().map(|piece| {
        let mut piece = Piece::clone(piece);
        if piece.id == missing {
            piece.placement = Placement::new(piece.start().position, Angle::ZERO);
            piece.source = Source::Article(id);
            piece.geometry = None;
        }
        piece
    });
    let layers = project.track().layers().to_vec();
    let connections: Vec<_> = project.track().connections().collect();
    let track = TrackPlan::from_parts(layers, pieces, connections).ok()?;
    let drawings = project.track().drawings().map(|one| one.as_ref().clone());
    let track = track.with_drawings(drawings).ok()?;
    let source = ThirdPartySource {
        tool: String::new(),
        collection: String::new(),
        licence: None,
        version: String::new(),
    };
    let reference = ArticleReference {
        id,
        number: None,
        source,
    };
    let articles = vec![ArticleUse::Referenced(reference)];
    Project::from_parts(project.settings().clone(), articles, track).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_has_every_overlay() {
        let plan = demo_plan("Station").unwrap();
        let track = plan.project.track();
        assert_eq!(track.pieces().len(), STRAIGHTS + 1);
        assert_eq!(track.drawings().len(), 6);
        assert_eq!(
            track.pieces().filter(|one| one.geometry.is_none()).count(),
            1
        );
        let rules: std::collections::BTreeSet<_> = plan
            .findings
            .iter()
            .map(|finding| finding.message)
            .collect();
        assert!(rules.len() >= 2, "{rules:?}");
        let first = track.pieces().next().unwrap();
        assert_eq!(plan.heights.rises(first).len(), 1);
    }
}
