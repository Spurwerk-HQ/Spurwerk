// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures that make new track or give a piece another shape (R-TRK-2).

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curvature;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::ShapeKind;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::track_command::ADDED_RADIUS;
use crate::track_command::ADDED_TURN;

/// How far a curve of another kind may stray and still lead the same way.
pub(super) const SAME_WAY: Length = Length::from_millimetres(0.1);

/// The choices for the shape of track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Making {
    Straight,
    /// An arc by its start.
    Arc,
    ArcAround,
    ArcOnChord,
    Circle,
    Clothoid,
    Bezier,
}

impl Making {
    pub(super) const ALL: [Self; 7] = [
        Self::Straight,
        Self::Arc,
        Self::ArcAround,
        Self::ArcOnChord,
        Self::Circle,
        Self::Clothoid,
        Self::Bezier,
    ];
}

/// Measures as the user enters them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TrackShape {
    Straight {
        start: Pose,
        length: Length,
    },
    Arc(ArcMeasures),
    ArcAround {
        centre: DVec2,
        radius: Length,
        /// Where the arc begins, seen from the centre.
        from: Angle,
        side: Side,
        angle: Angle,
    },
    ArcOnChord {
        ends: [DVec2; 2],
        radius: Length,
        side: Side,
    },
    Circle {
        centre: DVec2,
        radius: Length,
    },
    Clothoid {
        start: Pose,
        length: Length,
        /// The radii at both ends: zero for a straight, negative to the right.
        radii: [Length; 2],
    },
    Bezier([DVec2; 4]),
}

/// An arc by its start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ArcMeasures {
    pub(super) start: Pose,
    pub(super) radius: Length,
    pub(super) side: Side,
    pub(super) angle: Angle,
}

impl ArcMeasures {
    /// The arc that leads like `curve`, or one of usual size that begins there.
    fn like(curve: &Curve) -> Self {
        let start = curve.start();
        if let Shape::Arc {
            radius,
            side,
            angle,
        } = like(curve, ShapeKind::Arc).unwrap_or(*curve).shape()
        {
            return Self {
                start,
                radius,
                side,
                angle,
            };
        }
        let turn = curve.turn();
        let side = if turn < Angle::ZERO {
            Side::Right
        } else {
            Side::Left
        };
        Self {
            start,
            radius: curve.tightest().radius().unwrap_or(ADDED_RADIUS),
            side,
            angle: if curve.shape() == Shape::Straight {
                ADDED_TURN
            } else {
                turn.abs()
            },
        }
    }

    fn centre(self) -> DVec2 {
        let to_side = self.radius * self.side.sign();
        self.start.shifted(to_side).position
    }
}

impl TrackShape {
    pub(super) const fn making(&self) -> Making {
        match self {
            Self::Straight { .. } => Making::Straight,
            Self::Arc(_) => Making::Arc,
            Self::ArcAround { .. } => Making::ArcAround,
            Self::ArcOnChord { .. } => Making::ArcOnChord,
            Self::Circle { .. } => Making::Circle,
            Self::Clothoid { .. } => Making::Clothoid,
            Self::Bezier(_) => Making::Bezier,
        }
    }

    /// The measures of `curve` as it is.
    pub(super) fn of(curve: &Curve) -> Self {
        Self::like(
            match curve.shape().kind() {
                ShapeKind::Straight => Making::Straight,
                ShapeKind::Arc => Making::Arc,
                ShapeKind::Clothoid => Making::Clothoid,
                ShapeKind::Bezier => Making::Bezier,
            },
            curve,
        )
    }

    /// The measures for a shape that leads like `curve`, or as nearly so as it can.
    pub(super) fn like(making: Making, curve: &Curve) -> Self {
        let (start, end) = (curve.start(), curve.end());
        let arc = ArcMeasures::like(curve);
        let ArcMeasures {
            radius,
            side,
            angle,
            ..
        } = arc;
        match making {
            Making::Straight => Self::Straight {
                start,
                length: curve.length(),
            },
            Making::Arc => Self::Arc(arc),
            Making::ArcAround => {
                let centre = arc.centre();
                let from = Angle::from_radians((start.position - centre).to_angle());
                Self::ArcAround {
                    centre,
                    radius,
                    from,
                    side,
                    angle,
                }
            }
            Making::ArcOnChord => Self::ArcOnChord {
                ends: [start.position, end.position],
                radius,
                side,
            },
            Making::Circle => Self::Circle {
                centre: arc.centre(),
                radius,
            },
            Making::Clothoid => {
                let like = like(curve, ShapeKind::Clothoid).unwrap_or(*curve);
                let radii = if curve.shape() == Shape::Straight {
                    [Length::ZERO, ADDED_RADIUS]
                } else {
                    like.end_curvatures().map(signed_radius)
                };
                Self::Clothoid {
                    start,
                    length: like.length(),
                    radii,
                }
            }
            Making::Bezier => {
                let like = like(curve, ShapeKind::Bezier).map(|curve| curve.shape());
                if let Some(Shape::Bezier(Bezier(points))) = like {
                    return Self::Bezier(points);
                }
                let handle = curve.length().millimetres() / 3.0;
                Self::Bezier([
                    start.position,
                    start.position + start.tangent() * handle,
                    end.position - end.tangent() * handle,
                    end.position,
                ])
            }
        }
    }

    /// The curves of these measures; a circle is made of two halves.
    pub(super) fn curves(&self) -> Result<Vec<Curve>, GeometryError> {
        Ok(vec![match *self {
            Self::Straight { start, length } => Curve::straight(start, length)?,
            Self::Arc(arc) => Curve::arc(arc.start, arc.radius, arc.side, arc.angle)?,
            Self::ArcAround {
                centre,
                radius,
                from,
                side,
                angle,
            } => Curve::arc_around(centre, radius, from, side, angle)?,
            Self::ArcOnChord {
                ends: [start, end],
                radius,
                side,
            } => Curve::arc_between(start, end, radius, side)?,
            Self::Circle { centre, radius } => {
                let half =
                    |from| Curve::arc_around(centre, radius, from, Side::Left, Angle::HALF_TURN);
                return Ok(vec![half(Angle::ZERO)?, half(Angle::HALF_TURN)?]);
            }
            Self::Clothoid {
                start,
                length,
                radii,
            } => {
                let [from, to] = radii.map(curvature);
                Curve::clothoid(start, length, from, to)?
            }
            Self::Bezier(points) => Curve::bezier(Bezier(points))?,
        }])
    }
}

/// The single curve of `kind` that leads like `curve`.
fn like(curve: &Curve, kind: ShapeKind) -> Option<Curve> {
    let curves = curve.converted(kind, SAME_WAY).ok()?;
    let [curve] = curves.try_into().ok()?;
    Some(curve)
}

fn signed_radius(curvature: Curvature) -> Length {
    let radius = curvature.radius().zip(curvature.side());
    radius.map_or(Length::ZERO, |(radius, side)| radius * side.sign())
}

fn curvature(radius: Length) -> Curvature {
    if radius == Length::ZERO {
        Curvature::STRAIGHT
    } else {
        Curvature::per_millimetre(radius.millimetres().recip())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    /// An arc of 60° to the right that begins off the origin.
    fn arc() -> Curve {
        let start = Pose::new(DVec2::new(30.0, -20.0), Angle::from_degrees(200.0));
        Curve::arc(start, mm(400.0), Side::Right, Angle::from_degrees(60.0)).unwrap()
    }

    #[test]
    fn every_shape_of_an_arc_but_the_straight_leads_like_it() {
        for making in Making::ALL {
            let shape = TrackShape::like(making, &arc());
            assert_eq!(shape.making(), making);
            let curves = shape.curves().unwrap();
            match curves.as_slice() {
                [curve] => {
                    let is_like = curve.leads_like(&arc(), SAME_WAY);
                    assert_eq!(is_like, making != Making::Straight, "{making:?}");
                    assert_eq!(TrackShape::of(&arc()).making(), Making::Arc);
                }
                halves => {
                    assert_eq!(making, Making::Circle);
                    let lengths: Length = halves.iter().map(Curve::length).sum();
                    assert!((lengths / mm(800.0) - std::f64::consts::PI).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn a_straight_offers_curves_of_usual_size() {
        let start = Pose::new(DVec2::ZERO, Angle::ZERO);
        let straight = Curve::straight(start, mm(100.0)).unwrap();
        for making in Making::ALL {
            let curves = TrackShape::like(making, &straight).curves();
            assert!(curves.is_ok(), "{making:?}");
        }
    }
}
