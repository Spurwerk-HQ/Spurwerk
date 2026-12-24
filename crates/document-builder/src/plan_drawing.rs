// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Draws a track plan with its grid, its dimensions and a scale bar.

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
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Insulation;
use spwk_track::api::Piece;

use crate::plan_document::PlanOptions;
use crate::plan_document::PlannedTrack;

// All lengths are millimetres on the paper.

/// The free edge around the track, in which the marks of joints find room.
const EDGE: f64 = 4.0;
/// The space for the height at the right.
const HEIGHT_COLUMN: f64 = 24.0;
/// The space for the width and for the scale bar at the bottom.
const DIMENSION_ROW: f64 = 6.0;
const SCALE_BAR_ROW: f64 = 8.0;
/// Between a dimension line and its text.
const TEXT_GAP: f64 = 1.0;
/// Half the length of a mark at the end of a dimension line.
const END_MARK: f64 = 1.0;
/// Half the length of a mark at a joint, and between the two marks of an insulated one.
const JOINT_MARK: f64 = 1.2;
const INSULATION_GAP: f64 = 0.8;
/// Between a piece of track and its label, and the shortest piece that has one.
const LABEL_GAP: f64 = 1.5;
const LEAST_LABELLED: f64 = 12.0;
/// The least distance between two lines of the grid.
const LEAST_GRID: f64 = 5.0;
/// The least length of the scale bar.
const LEAST_SCALE_BAR: f64 = 25.0;
/// How far a drawn curve may leave the track.
const TOLERANCE: f64 = 0.05;
/// By how much a grid or a scale bar grows at each step, over and over.
const STEPS: [f64; 3] = [2.0, 2.5, 2.0];

/// The room for the track itself on `page` with a legend of this many entries.
pub(crate) fn plan_area(page: PageFormat, legend_entries: usize) -> DVec2 {
    let beside = DVec2::new(HEIGHT_COLUMN, DIMENSION_ROW + SCALE_BAR_ROW);
    page.figure_size(legend_entries) - beside - 2.0 * DVec2::splat(EDGE)
}

/// The distance on the layout between two lines of the grid: a multiple of the Project's grid that
/// keeps the lines apart on paper.
pub(crate) fn grid_step(project: &Project, scale: Scale) -> Length {
    let least = LEAST_GRID * scale.ratio();
    let spacing = project.settings().grid_spacing().millimetres();
    Length::from_millimetres(grown(spacing, least))
}

/// The first of `value`, 2, 5, 10, 20 … times it that reaches `least`.
fn grown(mut value: f64, least: f64) -> f64 {
    for step in STEPS.iter().cycle() {
        if value >= least {
            break;
        }
        value *= step;
    }
    value
}

/// Draws `track` for `page`.
pub(crate) fn draw(
    project: &Project,
    track: &PlannedTrack<'_>,
    page: PageFormat,
    options: PlanOptions,
) -> Drawing {
    let entries = track.legend(project, options).len();
    let width = page.figure_size(entries).x;
    let plan = track.bounds.size() / options.scale.ratio();
    let sheet = Sheet {
        origin: DVec2::new((width - HEIGHT_COLUMN - plan.x) / 2.0, EDGE),
        plan,
        corner: track.bounds.least().with_y(track.bounds.greatest().y),
        ratio: options.scale.ratio(),
    };
    let height = plan.y + 2.0 * EDGE + DIMENSION_ROW + SCALE_BAR_ROW;
    let mut drawing = Drawing::new(DVec2::new(width, height));
    let shapes = &mut drawing.shapes;
    let step = grid_step(project, options.scale);
    sheet.grid(step, shapes);
    for (piece, curves) in &track.pieces {
        let Some(layer) = track.layers.get(&piece.layer) else {
            continue;
        };
        let ink = options.colours.ink(layer);
        shapes.extend(curves.iter().map(|curve| sheet.track(curve, ink)));
    }
    sheet.joints(project, track, shapes);
    for (piece, curves) in &track.pieces {
        shapes.extend(sheet.label(project, piece, curves));
    }
    sheet.dimensions(shapes);
    sheet.scale_bar(step, shapes);
    drawing
}

/// Where the plan lies in its drawing.
#[derive(Clone, Copy, Debug)]
struct Sheet {
    /// The top left corner of the track in the drawing.
    origin: DVec2,
    /// Width and height of the track on paper.
    plan: DVec2,
    /// The top left corner of the track on the layout.
    corner: DVec2,
    ratio: f64,
}

impl Sheet {
    fn place(&self, point: DVec2) -> DVec2 {
        let from_corner = (point - self.corner) / self.ratio;
        self.origin + DVec2::new(from_corner.x, -from_corner.y)
    }

    fn end(&self) -> DVec2 {
        self.origin + self.plan
    }

    /// Lines at the multiples of `step` that cross the track and its edge.
    fn grid(&self, step: Length, shapes: &mut Vec<Shape>) {
        let edge = DVec2::splat(EDGE);
        let (least, greatest) = (self.origin - edge, self.end() + edge);
        let step = step.millimetres();
        let paper_step = step / self.ratio;
        let first = |corner: f64| (corner / step).ceil() * step - corner;
        // The first lines right of and above the lower left corner of the drawn area.
        let on_layout = (least - self.origin) * self.ratio;
        let left = self.corner.x + on_layout.x;
        let mut x = least.x + first(left) / self.ratio;
        while x <= greatest.x {
            let [top, bottom] = [least.y, greatest.y].map(|y| DVec2::new(x, y));
            shapes.push(straight(top, bottom, Ink::Grid, LineWeight::Fine));
            x += paper_step;
        }
        let below = self.corner.y - (greatest.y - self.origin.y) * self.ratio;
        let mut y = greatest.y - first(below) / self.ratio;
        while y >= least.y {
            let [start, end] = [least.x, greatest.x].map(|x| DVec2::new(x, y));
            shapes.push(straight(start, end, Ink::Grid, LineWeight::Fine));
            y -= paper_step;
        }
    }

    fn track(&self, curve: &Curve, ink: Ink) -> Shape {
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
        Shape::Stroke(Stroke {
            path: Path { start, segments },
            ink,
            weight: LineWeight::Track,
            kind: LineKind::Solid,
        })
    }

    /// A mark at every joint of which both pieces are drawn.
    fn joints(&self, project: &Project, track: &PlannedTrack<'_>, shapes: &mut Vec<Shape>) {
        let plan = project.track();
        for connection in plan.connections() {
            let [one, other] = connection.ends();
            let is_drawn = [one, other].iter().all(|end| {
                plan.piece(end.piece)
                    .is_some_and(|piece| track.layers.contains_key(&piece.layer))
            });
            if let Some(pose) = plan.endpoint(one).filter(|_| is_drawn) {
                let across = on_paper(pose.left());
                let at = self.place(pose.position);
                shapes.extend(joint(at, across, connection.insulation()));
            }
        }
    }

    /// The article number beside the middle of a piece that is long enough.
    fn label(&self, project: &Project, piece: &Piece, curves: &[Curve]) -> Option<Shape> {
        let curve = curves.first()?;
        let length = curve.length().millimetres();
        let article = piece.source.article()?;
        let number = project.article(article).and_then(ArticleUse::number)?;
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
        Some(Shape::Label(Label {
            at: self.place(middle.position) + across * LABEL_GAP,
            anchor,
            text: Text::Plain(number.number.clone()),
            ink: Ink::Primary,
        }))
    }

    /// The width below and the height to the right of the track.
    fn dimensions(&self, shapes: &mut Vec<Shape>) {
        let (start, end) = (self.origin, self.end());
        let y = end.y + EDGE + DIMENSION_ROW - END_MARK;
        let [left, right] = [start.x, end.x].map(|x| DVec2::new(x, y));
        shapes.extend(measured(left, right));
        shapes.push(Shape::Label(Label {
            at: (left + right) / 2.0 - DVec2::Y * TEXT_GAP,
            anchor: Anchor::Middle,
            text: self.length(self.plan.x),
            ink: Ink::Secondary,
        }));
        let x = end.x + EDGE + 2.0 * END_MARK;
        let [top, bottom] = [start.y, end.y].map(|y| DVec2::new(x, y));
        shapes.extend(measured(top, bottom));
        shapes.push(Shape::Label(Label {
            at: (top + bottom) / 2.0 + DVec2::X * TEXT_GAP,
            anchor: Anchor::Left,
            text: self.length(self.plan.y),
            ink: Ink::Secondary,
        }));
    }

    /// A bar as long as some steps of the grid.
    fn scale_bar(&self, step: Length, shapes: &mut Vec<Shape>) {
        let length = grown(step.millimetres(), LEAST_SCALE_BAR * self.ratio) / self.ratio;
        let y = self.end().y + EDGE + DIMENSION_ROW + SCALE_BAR_ROW - END_MARK;
        let start = DVec2::new(self.origin.x, y);
        let end = start + DVec2::X * length;
        shapes.extend(measured(start, end));
        shapes.push(Shape::Label(Label {
            at: end + DVec2::X * TEXT_GAP,
            anchor: Anchor::Left,
            text: self.length(length),
            ink: Ink::Primary,
        }));
    }

    /// What is `paper` millimetres long on the paper.
    fn length(&self, paper: f64) -> Text {
        Text::Length(Length::from_millimetres(paper * self.ratio))
    }
}

/// A direction of the layout, whose y points up, on paper.
fn on_paper(direction: DVec2) -> DVec2 {
    DVec2::new(direction.x, -direction.y)
}

/// A straight line.
pub(crate) fn straight(start: DVec2, end: DVec2, ink: Ink, weight: LineWeight) -> Shape {
    Shape::Stroke(Stroke {
        path: Path {
            start,
            segments: vec![Segment::Line(end)],
        },
        ink,
        weight,
        kind: LineKind::Solid,
    })
}

/// A dimension line with a mark at both ends.
fn measured(start: DVec2, end: DVec2) -> [Shape; 3] {
    let along = (end - start).normalize_or_zero();
    let across = along.perp() * END_MARK;
    let line = |start, end| straight(start, end, Ink::Secondary, LineWeight::Fine);
    [
        line(start, end),
        line(start - across, start + across),
        line(end - across, end + across),
    ]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_grows_in_round_steps() {
        for (least, expected) in [
            (1.0, 10.0),
            (10.0, 10.0),
            (11.0, 20.0),
            (30.0, 50.0),
            (60.0, 100.0),
            (400.0, 500.0),
        ] {
            assert!((grown(10.0, least) - expected).abs() < 1e-9, "{least}");
        }
    }

    #[test]
    fn grid_lines_lie_on_multiples_of_the_step() {
        let sheet = Sheet {
            origin: DVec2::splat(EDGE),
            plan: DVec2::new(60.0, 40.0),
            corner: DVec2::new(-37.0, 412.0),
            ratio: 10.0,
        };
        let mut shapes = Vec::new();
        sheet.grid(Length::from_millimetres(100.0), &mut shapes);
        assert_eq!(shapes.len(), 7 + 5);
        for shape in shapes {
            let Shape::Stroke(stroke) = shape else {
                panic!("a grid has only lines");
            };
            let start = stroke.path.start;
            let end = match stroke.path.segments.as_slice() {
                [Segment::Line(end)] => *end,
                other => panic!("not straight: {other:?}"),
            };
            let layout = if (start.x - end.x).abs() < 1e-9 {
                sheet.corner.x + (start.x - sheet.origin.x) * sheet.ratio
            } else {
                sheet.corner.y - (start.y - sheet.origin.y) * sheet.ratio
            };
            assert!((layout / 100.0 - (layout / 100.0).round()).abs() < 1e-9);
        }
    }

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
