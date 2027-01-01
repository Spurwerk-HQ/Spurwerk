// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lines of straight and curved parts that a drawing shows.

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;

/// Up to which distance in millimetres the end of a part and the start of the next are one point.
const TOGETHER: f64 = 1e-3;

/// A line without a gap that can have corners.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingPath(Vec<Curve>);

impl DrawingPath {
    /// The most parts of a path.
    pub const MOST_CURVES: usize = 10_000;

    /// The path along `curves`, or `None` if there is none, one does not begin where the one before
    /// ends or there are more than a path can have.
    #[must_use]
    pub fn new(curves: Vec<Curve>) -> Option<Self> {
        let is_joined = curves.windows(2).all(|pair| match pair {
            [one, next] => is_together(one.end().position, next.start().position),
            _ => true,
        });
        let is_path = is_joined && !curves.is_empty() && curves.len() <= Self::MOST_CURVES;
        is_path.then_some(Self(curves))
    }

    /// Its parts, at least one.
    #[must_use]
    pub fn curves(&self) -> &[Curve] {
        &self.0
    }

    /// Whether it ends where it begins.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        let ends = self.0.first().zip(self.0.last());
        ends.is_some_and(|(first, last)| is_together(first.start().position, last.end().position))
    }

    pub(crate) fn placed(&self, movement: Placement) -> Self {
        Self(self.0.iter().map(|curve| curve.placed(movement)).collect())
    }

    /// The points along the path, within `tolerance`, or `None` if there are more than `most`.
    pub(crate) fn line_within(&self, tolerance: Length, most: usize) -> Option<Vec<DVec2>> {
        let mut line = Vec::new();
        for curve in &self.0 {
            // The first point of a part is the last one of the part before.
            line.pop();
            line.extend(curve.polyline(tolerance));
            if line.len() > most {
                return None;
            }
        }
        Some(line)
    }

    /// Where the parts begin and end.
    pub(crate) fn points(&self) -> Vec<DVec2> {
        let starts = self.0.iter().map(|curve| curve.start().position);
        let end = self.0.last().map(|curve| curve.end().position);
        starts.chain(end).collect()
    }

    pub(crate) fn bounds(&self) -> Bounds {
        let bounds = self.0.iter().map(Curve::bounds);
        bounds.reduce(Bounds::union).unwrap_or_default()
    }
}

fn is_together(one: DVec2, other: DVec2) -> bool {
    one.distance(other) <= TOGETHER
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Pose;
    use spwk_geometry::api::Side;
    use spwk_shared_kernel::api::Angle;

    use super::*;

    fn side(from: (f64, f64), to: (f64, f64)) -> Curve {
        Curve::between(from.into(), to.into()).unwrap()
    }

    #[test]
    fn a_path_has_no_gap() {
        let sides = [
            side((0.0, 0.0), (30.0, 0.0)),
            side((30.0, 0.0), (0.0, 40.0)),
            side((0.0, 40.0), (0.0, 0.0)),
        ];
        let [first, second, third] = sides;
        assert_eq!(DrawingPath::new(Vec::new()), None);
        assert_eq!(DrawingPath::new(vec![first, third]), None);
        let open = DrawingPath::new(vec![first, second]).unwrap();
        assert!(!open.is_closed());
        let closed = DrawingPath::new(vec![first, second, third]).unwrap();
        assert!(closed.is_closed());
        let line = |most| closed.line_within(Length::from_millimetres(0.1), most);
        assert_eq!(line(4).unwrap().len(), 4);
        assert_eq!(line(3), None);
        assert!((closed.bounds().size() - DVec2::new(30.0, 40.0)).length() < 0.01);
        assert_eq!(
            DrawingPath::new(vec![first; DrawingPath::MOST_CURVES + 1]),
            None
        );
    }

    #[test]
    fn a_single_loop_is_closed() {
        let radius = Length::from_millimetres(10.0);
        let arc = |angle| {
            let arc = Curve::arc(Pose::default(), radius, Side::Left, angle);
            DrawingPath::new(vec![arc.unwrap()]).unwrap()
        };
        assert!(arc(Angle::FULL_TURN).is_closed());
        assert!(!arc(Angle::HALF_TURN).is_closed());
    }
}
