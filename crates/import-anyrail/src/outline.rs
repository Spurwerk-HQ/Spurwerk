// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The shapes of figures, lines and areas.

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;

use crate::geometry;
use crate::schema::Name;
use crate::value::Node;

/// A corner of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Corner {
    Sharp(DVec2),
    /// The line runs in a curve from the middle of one edge to the middle of the next.
    Round(DVec2),
}

impl Corner {
    const fn point(self) -> DVec2 {
        match self {
            Self::Sharp(point) | Self::Round(point) => point,
        }
    }
}

/// Whether the last corner of a line leads back to the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Course {
    Open,
    Closed,
}

impl Course {
    pub(crate) fn of(figure: Node<'_>) -> Self {
        if figure.is_on(Name::IsClosed) {
            Self::Closed
        } else {
            Self::Open
        }
    }
}

/// The corners of a line or an area on a layer.
pub(crate) fn corners(line: Node<'_>) -> Option<Vec<Corner>> {
    let styles = line.pairs(Name::CornerStyles);
    let round = styles.filter_map(|(point, style)| {
        let is_round = style?.is_on(Name::CornerStyle);
        is_round.then_some(point?.id)
    });
    let round: BTreeSet<_> = round.collect();
    let corners = line.objects(Name::Points).map(|node| {
        let point = geometry::point(node)?;
        Some(if round.contains(&node.id) {
            Corner::Round(point)
        } else {
            Corner::Sharp(point)
        })
    });
    corners.collect()
}

/// The path along `corners`; `None` if there is nothing to see.
pub(crate) fn path(corners: &[Corner], course: Course) -> Option<DrawingShape> {
    let last = corners.len().checked_sub(1)?;
    let turned = |number: usize, corner: Corner| match course {
        // The ends of a line are no corners.
        Course::Open if number == 0 || number == last => Corner::Sharp(corner.point()),
        Course::Open | Course::Closed => corner,
    };
    let corners = corners.iter().enumerate();
    let mut corners: Vec<_> = corners
        .map(|(number, corner)| turned(number, *corner))
        .collect();
    if course == Course::Closed {
        corners.extend(corners.first().copied());
    }
    let first = *corners.first()?;
    let mut curves = Vec::new();
    // Where the curve about the first corner of a closed line begins is known at its end.
    let mut leaves = first.point();
    for (number, (from, to)) in corners.iter().zip(corners.iter().skip(1)).enumerate() {
        let middle = from.point().midpoint(to.point());
        match from {
            Corner::Sharp(_) => leaves = from.point(),
            Corner::Round(corner) if number > 0 => {
                curves.extend(around(leaves, *corner, middle));
                leaves = middle;
            }
            Corner::Round(_) => leaves = middle,
        }
        let reaches = match to {
            Corner::Sharp(point) => *point,
            Corner::Round(_) => middle,
        };
        curves.extend(Curve::between(leaves, reaches).ok());
        leaves = reaches;
        if curves.len() > DrawingPath::MOST_CURVES {
            return None;
        }
    }
    if let (Corner::Round(corner), Some(start)) = (first, curves.first()) {
        curves.extend(around(leaves, corner, start.start().position));
    }
    if let [curve] = curves.as_slice()
        && matches!(curve.shape(), Shape::Straight)
    {
        return Some(DrawingShape::Line(
            [curve.start(), curve.end()].map(|end| end.position),
        ));
    }
    DrawingPath::new(curves).map(DrawingShape::Path)
}

/// The curve from one point to another whose tangents meet in `corner`.
fn around(from: DVec2, corner: DVec2, to: DVec2) -> Option<Curve> {
    /// A cubic curve is the parabola whose control points lie at this share of the way to the
    /// corner.
    const PARABOLA: f64 = 2.0 / 3.0;
    let handles = [from, to].map(|end| end.lerp(corner, PARABOLA));
    let [first, second] = handles;
    Curve::bezier(Bezier([from, first, second, to])).ok()
}

/// The frame between two corners of a figure, turned about its middle.
pub(crate) fn frame(figure: Node<'_>) -> Option<Frame> {
    let corner = |name| geometry::point(figure.object(name)?);
    let frame = Frame::between(corner(Name::Start)?, corner(Name::End)?);
    let turn = Angle::from_radians(figure.number(Name::Rotation)?).normalised();
    Some(Frame {
        centre: Pose::new(frame.centre.position, turn),
        ..frame
    })
}

/// A rectangle whose corners are rounded with `radius`.
pub(crate) fn rectangle(frame: Frame, radius: Length) -> Option<DrawingShape> {
    let half = [frame.width, frame.height].map(|size| size.millimetres() / 2.0);
    let [half_width, half_height] = half;
    let radius = radius.millimetres().min(half_width).min(half_height);
    let radius = Length::from_millimetres(radius);
    if radius <= Length::ZERO {
        return Some(DrawingShape::Rectangle(frame));
    }
    let corners = frame.corners();
    let mut curves = Vec::new();
    for (corner, next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        let side = *next - *corner;
        let along = Angle::from_radians(side.to_angle());
        let inset = side.normalize_or_zero() * radius.millimetres();
        // Rounded sides may leave nothing of a straight.
        curves.extend(Curve::between(*corner + inset, *next - inset).ok());
        let start = Pose::new(*next - inset, along);
        let arc = Curve::arc(start, radius, Side::Left, Angle::QUARTER_TURN);
        curves.push(arc.ok()?);
    }
    DrawingPath::new(curves).map(DrawingShape::Path)
}
