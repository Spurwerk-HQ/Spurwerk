// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

/// A point of the layout in millimetres; the y axis points up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// To the right.
    pub x_mm: f64,
    /// Up.
    pub y_mm: f64,
}

impl Point {
    /// The distance to another point.
    #[must_use]
    pub fn distance_mm(self, other: Self) -> f64 {
        (self.x_mm - other.x_mm).hypot(self.y_mm - other.y_mm)
    }
}

/// One stretch of a curve.
///
/// Angles are degrees counter-clockwise from the x axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// A straight line.
    Line {
        /// Where it starts.
        start: Point,
        /// Where it ends.
        end: Point,
    },
    /// A part of a circle.
    Arc {
        /// The centre of the circle.
        centre: Point,
        /// Never negative.
        radius_mm: f64,
        /// The direction from the centre to the start.
        start_deg: f64,
        /// Positive counter-clockwise; more than a full turn for a helix.
        sweep_deg: f64,
    },
    /// A cubic Bézier curve.
    Bezier {
        /// Where it starts.
        start: Point,
        /// The control point after the start.
        start_control: Point,
        /// The control point before the end.
        end_control: Point,
        /// Where it ends.
        end: Point,
    },
}

impl Segment {
    /// Where the segment starts.
    #[must_use]
    pub fn start(&self) -> Point {
        match *self {
            Self::Line { start, .. } | Self::Bezier { start, .. } => start,
            Self::Arc { centre, radius_mm, start_deg, .. } => {
                on_circle(centre, radius_mm, start_deg)
            }
        }
    }

    /// Where the segment ends.
    #[must_use]
    pub fn end(&self) -> Point {
        match *self {
            Self::Line { end, .. } | Self::Bezier { end, .. } => end,
            Self::Arc { centre, radius_mm, start_deg, sweep_deg } => {
                on_circle(centre, radius_mm, start_deg + sweep_deg)
            }
        }
    }

    /// The same curve in the other direction.
    #[must_use]
    pub fn reversed(&self) -> Self {
        match *self {
            Self::Line { start, end } => Self::Line { start: end, end: start },
            Self::Arc { centre, radius_mm, start_deg, sweep_deg } => Self::Arc {
                centre,
                radius_mm,
                start_deg: start_deg + sweep_deg,
                sweep_deg: -sweep_deg,
            },
            Self::Bezier { start, start_control, end_control, end } => Self::Bezier {
                start: end,
                start_control: end_control,
                end_control: start_control,
                end: start,
            },
        }
    }
}

fn on_circle(centre: Point, radius_mm: f64, angle_deg: f64) -> Point {
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    Point { x_mm: centre.x_mm + radius_mm * cos, y_mm: centre.y_mm + radius_mm * sin }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversed_arc_swaps_its_ends() {
        let arc = Segment::Arc {
            centre: Point { x_mm: 10.0, y_mm: 0.0 },
            radius_mm: 5.0,
            start_deg: 0.0,
            sweep_deg: 90.0,
        };
        assert!(arc.start().distance_mm(Point { x_mm: 15.0, y_mm: 0.0 }) < 1e-9);
        assert!(arc.end().distance_mm(Point { x_mm: 10.0, y_mm: 5.0 }) < 1e-9);
        assert!(arc.reversed().start().distance_mm(arc.end()) < 1e-9);
        assert!(arc.reversed().end().distance_mm(arc.start()) < 1e-9);
    }
}
