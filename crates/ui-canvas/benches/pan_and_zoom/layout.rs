// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A synthetic H0 layout with as many pieces of track as a large one has (A3).

use std::error::Error;

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

pub(crate) const PIECES: usize = 5_000;
/// The room that ovals and yards take, in millimetres, and how many of them lie side by side.
const CELL: DVec2 = DVec2::new(2_400.0, 1_200.0);
const COLUMNS: usize = 5;
const CELLS_PER_LEVEL: usize = 30;
/// How far a level lies beside the one below, so that their track does not coincide.
const LEVEL_SHIFT: DVec2 = DVec2::new(150.0, 90.0);
const STRAIGHT: f64 = 220.0;
const RADII: [f64; 3] = [360.0, 420.0, 480.0];
const STRAIGHTS_PER_SIDE: usize = 6;
const CURVES_PER_END: usize = 6;
const YARD_TRACKS: usize = 8;
const YARD_SPACING: f64 = 60.0;
const YARD_STRAIGHTS: usize = 8;
/// The diverging track of a turnout.
const BRANCH_RADIUS: f64 = 870.0;
const BRANCH_ANGLE: f64 = 15.0;

/// The layout, whose pieces follow each other in cells of ovals and yards on stacked levels.
pub(crate) fn large() -> Result<Project, Box<dyn Error>> {
    let mut curves = Vec::new();
    for cell in 0.. {
        if curves.len() >= PIECES {
            break;
        }
        let origin = origin(cell);
        if cell % 3 == 2 {
            yard(origin, &mut curves)?;
        } else {
            ovals(origin, &mut curves)?;
        }
    }
    curves.truncate(PIECES);
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers().first();
    let layer = layer.ok_or("a new Project has a layer")?.id;
    editor.execute(Command::PlaceFree { curves, layer })?;
    Ok(editor.project().clone())
}

#[expect(
    clippy::cast_precision_loss,
    reason = "the numbers of cells and pieces are small"
)]
const fn number(count: usize) -> f64 {
    count as f64
}

fn origin(cell: usize) -> DVec2 {
    let level = number(cell / CELLS_PER_LEVEL);
    let place = cell % CELLS_PER_LEVEL;
    let place = DVec2::new(number(place % COLUMNS), number(place / COLUMNS));
    place * CELL + LEVEL_SHIFT * level
}

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

/// Three ovals inside each other.
fn ovals(origin: DVec2, curves: &mut Vec<Curve>) -> Result<(), Box<dyn Error>> {
    let centre = origin + CELL / 2.0;
    let half = STRAIGHT * number(STRAIGHTS_PER_SIDE) / 2.0;
    for radius in RADII {
        let mut pose = Pose::new(centre - DVec2::new(half, radius), Angle::ZERO);
        for _ in 0..2 {
            for _ in 0..STRAIGHTS_PER_SIDE {
                pose = add(curves, Curve::straight(pose, mm(STRAIGHT))?);
            }
            let angle = Angle::from_degrees(180.0 / number(CURVES_PER_END));
            for _ in 0..CURVES_PER_END {
                pose = add(curves, Curve::arc(pose, mm(radius), Side::Left, angle)?);
            }
        }
    }
    Ok(())
}

/// Parallel tracks, each with a branch at every straight.
fn yard(origin: DVec2, curves: &mut Vec<Curve>) -> Result<(), Box<dyn Error>> {
    for track in 0..YARD_TRACKS {
        let start = origin + DVec2::new(STRAIGHT, YARD_SPACING * number(track + 1));
        let mut pose = Pose::new(start, Angle::ZERO);
        for _ in 0..YARD_STRAIGHTS {
            let angle = Angle::from_degrees(BRANCH_ANGLE);
            add(
                curves,
                Curve::arc(pose, mm(BRANCH_RADIUS), Side::Left, angle)?,
            );
            pose = add(curves, Curve::straight(pose, mm(STRAIGHT))?);
        }
    }
    Ok(())
}

/// Adds `curve` and returns where it ends.
fn add(curves: &mut Vec<Curve>, curve: Curve) -> Pose {
    let end = curve.end();
    curves.push(curve);
    end
}
