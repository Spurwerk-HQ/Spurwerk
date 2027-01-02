// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a plan lies on paper, with its grid, its dimensions and a scale bar.

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Ink;
use spwk_document::api::Label;
use spwk_document::api::LineKind;
use spwk_document::api::LineWeight;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_document::api::Stroke;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

// All lengths are millimetres on the paper.

/// The free edge around the plan, in which the marks of joints find room.
pub(crate) const EDGE: f64 = 4.0;
/// The space for the height at the right.
pub(crate) const HEIGHT_COLUMN: f64 = 24.0;
/// The space for the width and for the scale bar at the bottom.
pub(crate) const DIMENSION_ROW: f64 = 6.0;
pub(crate) const SCALE_BAR_ROW: f64 = 8.0;
/// Between a line and the text beside it.
pub(crate) const TEXT_GAP: f64 = 1.0;
/// Half the length of a mark at the end of a dimension line.
const END_MARK: f64 = 1.0;
/// The least distance between two lines of the grid.
const LEAST_GRID: f64 = 5.0;
/// The most lines of the grid in one direction, more than any paper has at the least distance.
const MOST_GRID_LINES: u32 = 1_000;
/// The least length of the scale bar.
const LEAST_SCALE_BAR: f64 = 25.0;
/// By how much a grid or a scale bar grows at each step, over and over.
const STEPS: [f64; 3] = [2.0, 2.5, 2.0];
/// How far a drawn curve may leave its exact course.
pub(crate) const TOLERANCE: f64 = 0.05;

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

/// Where the plan lies in its drawing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet {
    /// The top left corner of the plan in the drawing.
    pub(crate) origin: DVec2,
    /// Width and height of the plan on paper.
    pub(crate) plan: DVec2,
    /// The top left corner of the plan on the layout.
    pub(crate) corner: DVec2,
    /// The number behind the colon of the scale.
    pub(crate) ratio: f64,
}

impl Sheet {
    pub(crate) fn place(&self, point: DVec2) -> DVec2 {
        let from_corner = (point - self.corner) / self.ratio;
        self.origin + DVec2::new(from_corner.x, -from_corner.y)
    }

    /// Whether `point` of the layout lies on the plan or its edge.
    pub(crate) fn shows(&self, point: DVec2) -> bool {
        let edge = DVec2::splat(EDGE);
        let at = self.place(point);
        at.cmpge(self.origin - edge).all() && at.cmple(self.end() + edge).all()
    }

    fn end(&self) -> DVec2 {
        self.origin + self.plan
    }

    /// Lines at the multiples of `step` that cross the plan and its edge.
    pub(crate) fn grid(&self, step: Length, shapes: &mut Vec<Shape>) {
        let edge = DVec2::splat(EDGE);
        let (least, greatest) = (self.origin - edge, self.end() + edge);
        let step = step.millimetres();
        let paper_step = step / self.ratio;
        let first = |corner: f64| (corner / step).ceil() * step - corner;
        // The first lines right of and above the lower left corner of the drawn area.
        let on_layout = (least - self.origin) * self.ratio;
        let left = self.corner.x + on_layout.x;
        let x = least.x + first(left) / self.ratio;
        for x in multiples(paper_step, greatest.x - x).map(|from_first| x + from_first) {
            let [top, bottom] = [least.y, greatest.y].map(|y| DVec2::new(x, y));
            shapes.push(straight(top, bottom, Ink::Grid, LineWeight::Fine));
        }
        let below = self.corner.y - (greatest.y - self.origin.y) * self.ratio;
        let y = greatest.y - first(below) / self.ratio;
        for y in multiples(paper_step, y - least.y).map(|from_first| y - from_first) {
            let [start, end] = [least.x, greatest.x].map(|x| DVec2::new(x, y));
            shapes.push(straight(start, end, Ink::Grid, LineWeight::Fine));
        }
    }

    /// The width below and the height to the right of the plan.
    pub(crate) fn dimensions(&self, shapes: &mut Vec<Shape>) {
        let (start, end) = (self.origin, self.end());
        let y = end.y + EDGE + DIMENSION_ROW - END_MARK;
        let [left, right] = [start.x, end.x].map(|x| DVec2::new(x, y));
        shapes.extend(measured(left, right));
        let above = (left + right) / 2.0 - DVec2::Y * TEXT_GAP;
        let width = self.length(self.plan.x);
        let width = Label::new(above, Anchor::Middle, width, Ink::Secondary);
        shapes.push(Shape::Label(width));
        let x = end.x + EDGE + 2.0 * END_MARK;
        let [top, bottom] = [start.y, end.y].map(|y| DVec2::new(x, y));
        shapes.extend(measured(top, bottom));
        let beside = (top + bottom) / 2.0 + DVec2::X * TEXT_GAP;
        let height = self.length(self.plan.y);
        let height = Label::new(beside, Anchor::Left, height, Ink::Secondary);
        shapes.push(Shape::Label(height));
    }

    /// A bar as long as some steps of the grid, at the lower end of its row, which begins `below`
    /// the edge of the plan.
    pub(crate) fn scale_bar(&self, step: Length, below: f64, shapes: &mut Vec<Shape>) {
        let length = grown(step.millimetres(), LEAST_SCALE_BAR * self.ratio) / self.ratio;
        let y = self.end().y + EDGE + below + SCALE_BAR_ROW - END_MARK;
        let start = DVec2::new(self.origin.x, y);
        let end = start + DVec2::X * length;
        shapes.extend(measured(start, end));
        let beside = end + DVec2::X * TEXT_GAP;
        let label = Label::new(beside, Anchor::Left, self.length(length), Ink::Primary);
        shapes.push(Shape::Label(label));
    }

    /// What is `paper` millimetres long on the paper.
    fn length(&self, paper: f64) -> Text {
        Text::Length(Length::from_millimetres(paper * self.ratio))
    }
}

/// The multiples of `step` from zero to `last`, at most as many as a grid has lines.
fn multiples(step: f64, last: f64) -> impl Iterator<Item = f64> {
    let multiples = (0..MOST_GRID_LINES).map(move |index| f64::from(index) * step);
    multiples.take_while(move |multiple| *multiple <= last)
}

/// A direction of the layout, whose y points up, on paper.
pub(crate) fn on_paper(direction: DVec2) -> DVec2 {
    DVec2::new(direction.x, -direction.y)
}

/// The four sides of the area between two corners.
pub(crate) fn frame(corner: DVec2, opposite: DVec2, ink: Ink) -> Shape {
    let sides = [
        DVec2::new(opposite.x, corner.y),
        opposite,
        DVec2::new(corner.x, opposite.y),
        corner,
    ];
    Shape::Stroke(Stroke {
        path: Path {
            start: corner,
            segments: sides.map(Segment::Line).to_vec(),
        },
        ink,
        weight: LineWeight::Fine,
        kind: LineKind::Solid,
    })
}

/// A straight line.
pub(crate) fn straight(start: DVec2, end: DVec2, ink: Ink, weight: LineWeight) -> Shape {
    Shape::Stroke(line(start, end, ink, weight))
}

/// The stroke of a straight line.
pub(crate) fn line(start: DVec2, end: DVec2, ink: Ink, weight: LineWeight) -> Stroke {
    Stroke {
        path: Path {
            start,
            segments: vec![Segment::Line(end)],
        },
        ink,
        weight,
        kind: LineKind::Solid,
    }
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
    fn a_grid_ends_at_its_limit() {
        let sheet = Sheet {
            origin: DVec2::ZERO,
            plan: DVec2::splat(1e5),
            corner: DVec2::ZERO,
            ratio: 1.0,
        };
        let mut shapes = Vec::new();
        sheet.grid(Length::from_millimetres(10.0), &mut shapes);
        assert_eq!(shapes.len(), 2 * MOST_GRID_LINES as usize);
    }
}
