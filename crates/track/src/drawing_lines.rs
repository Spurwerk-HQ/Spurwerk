// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines and the edges of drawing objects as points.

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::drawing_object::DrawingShape;
use crate::drawing_object::Frame;

impl DrawingShape {
    /// Whether the shape is the edge of an area that it can fill.
    #[must_use]
    pub fn encloses_area(&self) -> bool {
        match self {
            Self::Rectangle(_) | Self::Ellipse(_) => true,
            Self::Path(path) => path.is_closed(),
            Self::Line(_)
            | Self::Dimension(_)
            | Self::Text(_)
            | Self::Note(_)
            | Self::Marker(_)
            | Self::Group(_) => false,
        }
    }

    /// The edge of the area that the shape can fill, as a polyline within `tolerance`, or `None` if
    /// it encloses none or the edge has more than `most` points.
    #[must_use]
    pub fn area_edge(&self, tolerance: Length, most: usize) -> Option<Vec<DVec2>> {
        let lines = self
            .encloses_area()
            .then(|| self.lines_within(tolerance, most));
        lines??.into_iter().next()
    }

    /// The lines that draw the shape, within `tolerance`; a text, a note and a marker have none.
    #[must_use]
    pub fn lines(&self, tolerance: Length) -> Vec<Vec<DVec2>> {
        self.lines_within(tolerance, usize::MAX).unwrap_or_default()
    }

    /// The same lines, or `None` if they have more than `most` points together.
    #[must_use]
    pub fn lines_within(&self, tolerance: Length, most: usize) -> Option<Vec<Vec<DVec2>>> {
        let lines = match self {
            Self::Line(ends) => vec![ends.to_vec()],
            Self::Dimension(dimension) => dimension.lines(),
            Self::Rectangle(frame) => vec![frame.outline()],
            Self::Ellipse(frame) => vec![frame.ellipse(tolerance)],
            Self::Path(path) => vec![path.line_within(tolerance, most)?],
            Self::Text(_) | Self::Note(_) | Self::Marker(_) => Vec::new(),
            Self::Group(group) => {
                let mut left = most;
                let mut lines = Vec::new();
                for figure in &group.figures {
                    let more = figure.shape.lines_within(tolerance, left)?;
                    left -= point_count(&more);
                    lines.extend(more);
                }
                lines
            }
        };
        (point_count(&lines) <= most).then_some(lines)
    }

    /// Straight lines between the points that give the shape its place, for a picture that has no
    /// room for more: an ellipse and a text are their frames, a note and a marker have none.
    #[must_use]
    pub fn rough_lines(&self) -> Vec<Vec<DVec2>> {
        match self {
            Self::Line(_) | Self::Dimension(_) | Self::Path(_) => vec![self.points()],
            Self::Rectangle(frame) | Self::Ellipse(frame) => vec![frame.outline()],
            Self::Text(label) => vec![label.frame().outline()],
            Self::Note(_) | Self::Marker(_) => Vec::new(),
            Self::Group(group) => {
                let figures = group.figures.iter();
                figures
                    .flat_map(|figure| figure.shape.rough_lines())
                    .collect()
            }
        }
    }
}

fn point_count(lines: &[Vec<DVec2>]) -> usize {
    lines.iter().map(Vec::len).sum()
}

impl Frame {
    /// A closed line along the corners.
    fn outline(&self) -> Vec<DVec2> {
        let corners = self.corners();
        let [first, ..] = corners;
        corners.into_iter().chain([first]).collect()
    }

    /// A closed line around the ellipse that fills the frame, within `tolerance`.
    fn ellipse(&self, tolerance: Length) -> Vec<DVec2> {
        let [along, across] = self.axes();
        // A circle of 1 mm, because one as large as the frame could be longer than a curve can be.
        let around = Pose::new(DVec2::X, Angle::QUARTER_TURN);
        let radius = Length::from_millimetres(1.0);
        let circle = Curve::arc(around, radius, Side::Left, Angle::FULL_TURN);
        let tolerance = tolerance * along.length().max(across.length()).recip();
        let points = circle.map_or_else(|_| Vec::new(), |circle| circle.polyline(tolerance));
        let on_ellipse = |share: DVec2| self.centre.position + along * share.x + across * share.y;
        points.into_iter().map(on_ellipse).collect()
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Bounds;

    use super::*;
    use crate::group::Group;

    const TOLERANCE: Length = Length::from_millimetres(0.1);

    #[test]
    fn an_ellipse_fills_its_frame() {
        let greatest = DVec2::new(200.0, 100.0);
        let frame = Frame::between(DVec2::ZERO, greatest);
        let ellipse = DrawingShape::Ellipse(frame).lines(TOLERANCE).remove(0);
        let around = Bounds::around(ellipse.iter().copied()).unwrap();
        assert!(around.least().distance(DVec2::ZERO) < 0.5);
        assert!(around.greatest().distance(greatest) < 0.5);
        assert!(ellipse[0].distance(ellipse[ellipse.len() - 1]) < 1e-9);
    }

    #[test]
    fn lines_end_with_the_points_they_may_have() {
        let rectangle = DrawingShape::Rectangle(Frame::between(DVec2::ZERO, DVec2::ONE));
        assert!(rectangle.area_edge(TOLERANCE, 5).is_some());
        assert_eq!(rectangle.area_edge(TOLERANCE, 4), None);
        let figures = vec![
            rectangle.into(),
            DrawingShape::Line([DVec2::ZERO, DVec2::ONE]).into(),
        ];
        let group = DrawingShape::Group(Group {
            figures,
            imported_as: None,
        });
        assert_eq!(
            group.lines_within(TOLERANCE, 7),
            Some(group.lines(TOLERANCE))
        );
        assert_eq!(group.lines_within(TOLERANCE, 6), None);
        assert!(!group.encloses_area());
        // Nothing in the group is curved.
        assert_eq!(group.rough_lines(), group.lines(TOLERANCE));
    }
}
