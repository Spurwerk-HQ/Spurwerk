// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Draws a track plan to scale.

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Drawing;
use spwk_document::api::Ink;
use spwk_document::api::Label;
use spwk_document::api::LineKind;
use spwk_document::api::LineWeight;
use spwk_document::api::PageFormat;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_document::api::Stroke;
use spwk_document::api::Text;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape as CurveShape;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::DrawingObject;
use spwk_track::api::Figure;
use spwk_track::api::Insulation;
use spwk_track::api::Piece;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use crate::annotation_drawing::DrawingInks;
use crate::plan_document::PlanOptions;
use crate::sheet::DIMENSION_ROW;
use crate::sheet::EDGE;
use crate::sheet::HEIGHT_COLUMN;
use crate::sheet::SCALE_BAR_ROW;
use crate::sheet::Sheet;
use crate::sheet::TEXT_GAP;
use crate::sheet::TOLERANCE;
use crate::sheet::frame;
use crate::sheet::grid_step;
use crate::sheet::line;
use crate::sheet::on_paper;
use crate::sheet::straight;
use crate::shown_plan::Placeholder;
use crate::shown_plan::ShownNote;
use crate::shown_plan::ShownPiece;
use crate::shown_plan::ShownPlan;
use crate::shown_plan::source_of;

// All lengths are millimetres on the paper.

/// Half the length of a mark at a joint, and between the two marks of an insulated one.
const JOINT_MARK: f64 = 1.2;
const INSULATION_GAP: f64 = 0.8;
/// From the middle of the track to the edge of the bridge that it lies on.
const BRIDGE_EDGE: f64 = 1.0;
/// Half the side of the square of a placeholder.
const SQUARE: f64 = 1.5;
/// Between a piece of track and its label, and the shortest piece that has one.
const LABEL_GAP: f64 = 1.5;
const LEAST_LABELLED: f64 = 12.0;

/// The room for the plan itself on `page` with a legend of this many rows.
pub(crate) fn plan_area(page: PageFormat, legend_rows: usize) -> DVec2 {
    let beside = DVec2::new(HEIGHT_COLUMN, DIMENSION_ROW + SCALE_BAR_ROW);
    page.figure_size(legend_rows) - beside - 2.0 * DVec2::splat(EDGE)
}

/// Draws the whole of `shown`, with its dimensions, in the middle of `page`.
pub(crate) fn draw(
    project: &Project,
    shown: &ShownPlan<'_>,
    page: PageFormat,
    options: PlanOptions,
) -> (Drawing, Sheet) {
    let width = page.content_size().x;
    let bounds = shown.bounds(options.scale);
    let plan = bounds.size() / options.scale.ratio();
    let sheet = Sheet {
        origin: DVec2::new((width - HEIGHT_COLUMN - plan.x) / 2.0, EDGE),
        plan,
        corner: bounds.least().with_y(bounds.greatest().y),
        ratio: options.scale.ratio(),
    };
    let height = plan.y + 2.0 * EDGE + DIMENSION_ROW + SCALE_BAR_ROW;
    let mut drawing = Drawing::new(DVec2::new(width, height));
    let shapes = &mut drawing.shapes;
    sheet.plan(project, shown, options, shapes);
    sheet.dimensions(shapes);
    sheet.scale_bar(grid_step(project, options.scale), DIMENSION_ROW, shapes);
    (drawing, sheet)
}

impl Sheet {
    /// The grid, and everything of `shown` on it.
    pub(crate) fn plan(
        &self,
        project: &Project,
        shown: &ShownPlan<'_>,
        options: PlanOptions,
        shapes: &mut Vec<Shape>,
    ) {
        self.grid(grid_step(project, options.scale), shapes);
        let ink = |layer| {
            let layer = shown.layers.get(&layer);
            layer.map_or(Ink::Primary, |layer| options.style.colours.ink(layer))
        };
        let inks = |drawing: &DrawingObject, figure: &Figure<'_>| DrawingInks {
            usual: if figure.purpose.is_benchwork() {
                Ink::Secondary
            } else {
                ink(drawing.layer)
            },
            own: figure.look.colour.map(|own| options.style.colours.own(own)),
        };
        for drawing in &shown.drawings {
            shapes.extend(drawing.figures().filter_map(|figure| {
                let DrawingInks { usual, own } = inks(drawing, &figure);
                self.area(figure, own.unwrap_or(usual))
            }));
        }
        for ShownPiece { piece, curves, .. } in &shown.pieces {
            let ink = ink(piece.layer);
            let track = curves.iter();
            shapes.extend(track.flat_map(|curve| self.track(curve, piece.bed, ink)));
        }
        self.joints(project, shown, shapes);
        for ShownPiece { piece, curves, .. } in &shown.pieces {
            shapes.extend(self.label(project, shown, piece, curves));
        }
        for placeholder in &shown.placeholders {
            shapes.extend(self.placeholder(project, shown, placeholder));
        }
        for drawing in &shown.drawings {
            let figures = drawing.figures();
            shapes.extend(figures.flat_map(|figure| self.figure(figure, inks(drawing, &figure))));
        }
        self.layer_tags(project, shown, shapes);
        for ShownNote { number, note, .. } in &shown.notes {
            shapes.extend(self.note(note, *number));
        }
    }

    /// Track along `curve`, dashed where it is hidden, between the edges of the bridge if it lies on
    /// one.
    fn track(&self, curve: &Curve, bed: TrackBed, ink: Ink) -> Vec<Shape> {
        let mut shapes = Vec::new();
        if bed.support == Support::Bridge {
            let tolerance = Length::from_millimetres(TOLERANCE * self.ratio);
            for side in [BRIDGE_EDGE, -BRIDGE_EDGE] {
                let side = Length::from_millimetres(side * self.ratio);
                // A curve that is tighter than the edge is far away has no inner one.
                let edges = curve.parallel(side, tolerance).unwrap_or_default();
                let edges = edges.iter();
                shapes.extend(edges.map(|edge| self.curve(edge, ink, LineWeight::Fine)));
            }
        }
        let mut track = self.curve(curve, ink, LineWeight::Track);
        track.kind = track_line(bed);
        shapes.push(track);
        shapes.into_iter().map(Shape::Stroke).collect()
    }

    fn curve(&self, curve: &Curve, ink: Ink, weight: LineWeight) -> Stroke {
        let start = self.place(curve.start().position);
        let line = |point| Segment::Line(self.place(point));
        let segments = if curve.shape() == CurveShape::Straight {
            vec![line(curve.end().position)]
        } else {
            let tolerance = Length::from_millimetres(TOLERANCE * self.ratio);
            let cubic = |Bezier([_, first, second, end]): Bezier| {
                Segment::Cubic([first, second, end].map(|point| self.place(point)))
            };
            curve.beziers(tolerance).map_or_else(
                |_not_fitted| {
                    let points = curve.polyline(tolerance);
                    points.into_iter().skip(1).map(line).collect()
                },
                |beziers| beziers.into_iter().map(cubic).collect(),
            )
        };
        Stroke {
            path: Path { start, segments },
            ink,
            weight,
            kind: LineKind::Solid,
        }
    }

    /// A mark at every joint of which both pieces are on visible layers.
    fn joints(&self, project: &Project, shown: &ShownPlan<'_>, shapes: &mut Vec<Shape>) {
        let plan = project.track();
        for connection in plan.connections() {
            let [one, other] = connection.ends();
            let is_drawn = [one, other].iter().all(|end| {
                plan.piece(end.piece)
                    .is_some_and(|piece| shown.layers.contains_key(&piece.layer))
            });
            // A placeholder does not know where its ends are.
            let pose = plan.endpoint(one).or_else(|| plan.endpoint(other));
            if let Some(pose) = pose.filter(|pose| is_drawn && self.shows(pose.position)) {
                let across = on_paper(pose.left());
                let at = self.place(pose.position);
                shapes.extend(joint(at, across, connection.insulation()));
            }
        }
    }

    /// The article number beside the middle of a piece that is long enough.
    fn label(
        &self,
        project: &Project,
        shown: &ShownPlan<'_>,
        piece: &Piece,
        curves: &[Curve],
    ) -> Option<Shape> {
        let curve = curves.first()?;
        let length = curve.length().millimetres();
        let text = article_label(project, shown, piece)?;
        if length / self.ratio < LEAST_LABELLED {
            return None;
        }
        let middle: Pose = curve.pose_at(Length::from_millimetres(length / 2.0));
        let mut across = on_paper(middle.left());
        // Above the track, or to its right where the track runs up or down.
        if across.y > 0.0 {
            across = -across;
        }
        let anchor = if across.x.abs() < across.y.abs() {
            Anchor::Middle
        } else if across.x > 0.0 {
            Anchor::Left
        } else {
            Anchor::Right
        };
        let at = self.place(middle.position) + across * LABEL_GAP;
        Some(Shape::Label(Label::new(at, anchor, text, Ink::Primary)))
    }
}

const fn track_line(bed: TrackBed) -> LineKind {
    match bed.cover {
        Cover::Open => LineKind::Solid,
        Cover::Hidden => LineKind::Dashed,
    }
}

/// Track on `bed` from `start` to `end`, which stand level beside each other.
pub(crate) fn track_sample(start: DVec2, end: DVec2, bed: TrackBed) -> Vec<Shape> {
    let mut track = line(start, end, Ink::Primary, LineWeight::Track);
    track.kind = track_line(bed);
    let mut shapes = vec![Shape::Stroke(track)];
    if bed.support == Support::Bridge {
        let edge = |side: DVec2| straight(start + side, end + side, Ink::Primary, LineWeight::Fine);
        shapes.extend([DVec2::Y, DVec2::NEG_Y].map(|side| edge(side * BRIDGE_EDGE)));
    }
    shapes
}

/// The number of the article of `piece`, with the mark of the data that it comes from.
fn article_label(project: &Project, shown: &ShownPlan<'_>, piece: &Piece) -> Option<Text> {
    let article = project.article(piece.source.article()?)?;
    let number = &article.number()?.number;
    let mark = source_of(project, piece).and_then(|source| shown.mark_of(source));
    let text = mark.map_or_else(|| number.clone(), |mark| format!("{number} ({mark})"));
    Some(Text::Plain(text))
}

/// The mark of a joint: a line across the track, and a second one beside it over each rail that is
/// interrupted. `across` points to the left rail.
pub(crate) fn joint(at: DVec2, across: DVec2, insulation: Insulation) -> Vec<Shape> {
    let across = across * JOINT_MARK;
    let beside = at + across.perp().normalize_or_zero() * INSULATION_GAP;
    let line = |start, end, weight| straight(start, end, Ink::Primary, weight);
    let mut shapes = vec![line(at - across, at + across, LineWeight::Fine)];
    if insulation.interrupts_left() {
        shapes.push(line(beside, beside + across, LineWeight::Track));
    }
    if insulation.interrupts_right() {
        shapes.push(line(beside, beside - across, LineWeight::Track));
    }
    shapes
}

impl Sheet {
    /// A crossed square in place of a piece whose shape is not known, with lines to its joints.
    fn placeholder(
        &self,
        project: &Project,
        shown: &ShownPlan<'_>,
        placeholder: &Placeholder<'_>,
    ) -> Vec<Shape> {
        let at = self.place(placeholder.stand_in.place);
        let joints = placeholder.stand_in.joints.iter();
        let mut shapes: Vec<_> = joints
            .map(|joint| {
                let mut line = line(at, self.place(*joint), Ink::Secondary, LineWeight::Fine);
                line.kind = LineKind::Dashed;
                Shape::Stroke(line)
            })
            .collect();
        shapes.extend(crossed_square(at));
        if let Some(text) = article_label(project, shown, placeholder.piece) {
            let above = at - DVec2::Y * (SQUARE + TEXT_GAP);
            let label = Label::new(above, Anchor::Middle, text, Ink::Primary);
            shapes.push(Shape::Label(label));
        }
        shapes
    }
}

/// What stands for a piece whose shape is not known.
pub(crate) fn crossed_square(at: DVec2) -> [Shape; 3] {
    let half = DVec2::splat(SQUARE);
    let [rising, falling] =
        [half, half.perp()].map(|way| straight(at - way, at + way, Ink::Primary, LineWeight::Fine));
    [frame(at - half, at + half, Ink::Primary), rising, falling]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_insulated_joint_shows_which_rail_is_interrupted() {
        for (insulation, count) in [
            (Insulation::None, 1),
            (Insulation::Left, 2),
            (Insulation::Right, 2),
            (Insulation::Both, 3),
        ] {
            assert_eq!(joint(DVec2::ZERO, DVec2::Y, insulation).len(), count);
        }
    }
}
