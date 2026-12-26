// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Drawing objects: what explains a plan and is no track (R-TRK-12).

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_geometry::api::is_distance;
use spwk_geometry::api::is_place;
use spwk_geometry::api::is_size;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::dimension::Anchor;
use crate::dimension::Dimension;
use crate::drawing_look::DrawingLook;
use crate::drawing_look::NewDrawing;
use crate::drawing_look::is_drawable;
use crate::drawing_path::DrawingPath;
use crate::group::Group;
use crate::marker::Marker;
use crate::note::Note;
use crate::purpose::Purpose;

/// The most characters of a text or a note.
pub(crate) const LONGEST_TEXT: usize = 10_000;
/// The width of a letter as a share of the font size, as far as it matters without the font.
const LETTER_WIDTH: f64 = 0.6;
/// The distance of two lines of text as a share of the font size.
const LINE_DISTANCE: f64 = 1.4;

/// A drawing object of a plan.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingObject {
    /// The ID, which no layer and no piece has.
    pub id: ObjectId,
    /// The layer it lies on.
    pub layer: ObjectId,
    /// Whether it is locked against changes.
    pub is_locked: bool,
    /// What it shows and where.
    pub shape: DrawingShape,
    /// How it looks; the figures of a group have looks of their own.
    pub look: DrawingLook,
    /// What it stands for.
    pub purpose: Purpose,
}

/// What a drawing object shows. Points are in millimetres on the layout.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingShape {
    /// A line between two points.
    Line([DVec2; 2]),
    /// A line that gives the distance of two points.
    Dimension(Dimension),
    /// A rectangle.
    Rectangle(Frame),
    /// An ellipse, which is a circle when its frame is a square.
    Ellipse(Frame),
    /// A line of straight and curved parts, or the area within it.
    Path(DrawingPath),
    /// Text on the plan.
    Text(Label),
    /// A note at a point, whose text the plan does not show.
    Note(Note),
    /// The place of something that an imported layout only names.
    Marker(Marker),
    /// Several figures that are one object.
    Group(Group),
}

/// The rectangle that a shape fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The centre, looking along the width.
    pub centre: Pose,
    /// The size along the direction.
    pub width: Length,
    /// The size across the direction.
    pub height: Length,
}

/// Text on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// The start of the first line of text on its baseline, looking along it.
    pub start: Pose,
    /// The font size.
    pub text_size: Length,
    /// The text.
    pub text: String,
}

impl DrawingObject {
    /// The object that shows `drawing` and is not locked.
    #[must_use]
    pub fn new(id: ObjectId, layer: ObjectId, drawing: NewDrawing) -> Self {
        let NewDrawing {
            shape,
            look,
            purpose,
        } = drawing;
        Self {
            id,
            layer,
            is_locked: false,
            shape,
            look,
            purpose,
        }
    }

    /// The object with another shape; what it cannot stand for then becomes a mere drawing.
    #[must_use]
    pub(crate) fn redrawn(&self, shape: DrawingShape) -> Self {
        let purpose = if self.purpose.fits(&shape) {
            self.purpose
        } else {
            Purpose::default()
        };
        Self {
            shape,
            purpose,
            ..*self
        }
    }

    pub(crate) fn is_valid(&self) -> bool {
        is_drawable(&self.shape, &self.look, &self.purpose)
    }

    /// A new drawing with the same shape, look and purpose.
    #[must_use]
    pub fn copied(&self) -> NewDrawing {
        NewDrawing {
            shape: self.shape.clone(),
            look: self.look,
            purpose: self.purpose,
        }
    }

    /// The object after a movement of the plan.
    #[must_use]
    pub fn placed(&self, movement: Placement) -> Self {
        let object = self.clone();
        Self {
            shape: object.shape.placed(movement),
            ..object
        }
    }
}

impl Frame {
    /// The upright frame with two opposite corners.
    #[must_use]
    pub fn between(one: DVec2, other: DVec2) -> Self {
        let size = (other - one).abs();
        Self {
            centre: Pose::new(one.midpoint(other), Angle::ZERO),
            width: Length::from_millimetres(size.x),
            height: Length::from_millimetres(size.y),
        }
    }

    /// The frame without height along a line from one point to another.
    #[must_use]
    pub fn along(from: DVec2, to: DVec2) -> Self {
        Self {
            centre: Pose::new(from.midpoint(to), way(from, to)),
            width: Length::from_millimetres(from.distance(to)),
            height: Length::ZERO,
        }
    }

    /// The corners in their order around the frame.
    #[must_use]
    pub fn corners(&self) -> [DVec2; 4] {
        let [along, across] = self.axes();
        let centre = self.centre.position;
        [
            centre - along - across,
            centre + along - across,
            centre + along + across,
            centre - along + across,
        ]
    }

    /// The ways from the centre to the middle of two sides.
    fn axes(&self) -> [DVec2; 2] {
        [
            self.centre.tangent() * (self.width.millimetres() / 2.0),
            self.centre.left() * (self.height.millimetres() / 2.0),
        ]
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

impl Label {
    /// The lines of the text.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.text.lines()
    }

    /// The start of the line with this number, from 0.
    #[must_use]
    pub fn line_start(&self, line: u32) -> Pose {
        let down = self.text_size * LINE_DISTANCE * f64::from(line);
        self.start.shifted(-down)
    }

    /// About the place that the text fills, since the font is not known here.
    #[must_use]
    pub fn frame(&self) -> Frame {
        let height = self.text_size.millimetres();
        let letters = self.lines().map(|line| line.chars().count()).max();
        let count = |number: usize| f64::from(u32::try_from(number).unwrap_or(u32::MAX));
        let width = count(letters.unwrap_or_default()) * LETTER_WIDTH * height;
        let below = count(self.lines().count().saturating_sub(1)) * LINE_DISTANCE * height;
        let middle =
            self.start.tangent() * (width / 2.0) + self.start.left() * ((height - below) / 2.0);
        Frame {
            centre: Pose::new(self.start.position + middle, self.start.direction),
            width: Length::from_millimetres(width),
            height: Length::from_millimetres(height + below),
        }
    }

    /// The text after `movement`; mirrored text stays readable in its mirrored place.
    fn placed(self, movement: Placement) -> Self {
        if !movement.is_mirrored() {
            return Self {
                start: movement.pose(self.start),
                ..self
            };
        }
        let Frame { centre, .. } = self.frame();
        let mirrored = upright(movement.pose(centre));
        let start = Placement::aligning(centre, mirrored).pose(self.start);
        Self { start, ..self }
    }
}

impl DrawingShape {
    /// The edge of the area that the shape can fill, as a polyline within `tolerance`, or `None` if
    /// it encloses none.
    #[must_use]
    pub fn area_edge(&self, tolerance: Length) -> Option<Vec<DVec2>> {
        let encloses = match self {
            Self::Rectangle(_) | Self::Ellipse(_) => true,
            Self::Path(path) => path.is_closed(),
            Self::Line(_)
            | Self::Dimension(_)
            | Self::Text(_)
            | Self::Note(_)
            | Self::Marker(_)
            | Self::Group(_) => false,
        };
        let edge = encloses.then(|| self.lines(tolerance))?;
        edge.into_iter().next()
    }

    /// Whether everything lies within reach and gives something to see.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let is_text = |text: &str| text.chars().count() <= LONGEST_TEXT;
        let are_ends = |[from, to]: [DVec2; 2]| is_place(from) && is_place(to) && from != to;
        let is_pose = |pose: Pose| is_place(pose.position) && pose.direction.is_finite();
        match self {
            Self::Line(ends) => are_ends(*ends),
            Self::Dimension(dimension) => {
                are_ends(dimension.ends)
                    && is_distance(dimension.offset)
                    && is_size(dimension.text_size)
                    && dimension.anchors.iter().flatten().all(Anchor::is_valid)
            }
            Self::Rectangle(frame) | Self::Ellipse(frame) => {
                is_pose(frame.centre) && is_size(frame.width) && is_size(frame.height)
            }
            Self::Path(path) => path.curves().iter().all(Curve::is_within_reach),
            Self::Text(label) => {
                let has_text = !label.text.trim().is_empty() && is_text(&label.text);
                is_pose(label.start) && is_size(label.text_size) && has_text
            }
            Self::Note(note) => note.is_valid(),
            Self::Marker(marker) => is_place(marker.at),
            Self::Group(group) => group.is_valid(),
        }
    }

    /// The shape after a movement of the plan.
    #[must_use]
    pub fn placed(self, movement: Placement) -> Self {
        let frame = |frame: Frame| Frame {
            centre: upright(movement.pose(frame.centre)),
            ..frame
        };
        match self {
            Self::Line(ends) => Self::Line(ends.map(|end| movement.point(end))),
            Self::Dimension(dimension) => Self::Dimension(Dimension {
                ends: dimension.ends.map(|end| movement.point(end)),
                offset: if movement.is_mirrored() {
                    -dimension.offset
                } else {
                    dimension.offset
                },
                ..dimension
            }),
            Self::Rectangle(place) => Self::Rectangle(frame(place)),
            Self::Ellipse(place) => Self::Ellipse(frame(place)),
            Self::Path(path) => Self::Path(path.placed(movement)),
            Self::Text(label) => Self::Text(label.placed(movement)),
            Self::Note(note) => Self::Note(Note {
                at: movement.point(note.at),
                ..note
            }),
            Self::Marker(marker) => Self::Marker(Marker {
                at: movement.point(marker.at),
                ..marker
            }),
            Self::Group(group) => {
                let figures = group.figures.into_iter().map(|figure| NewDrawing {
                    shape: figure.shape.placed(movement),
                    ..figure
                });
                Self::Group(Group {
                    figures: figures.collect(),
                    ..group
                })
            }
        }
    }

    /// The lines that draw the shape, within `tolerance`; a text, a note and a marker have none.
    #[must_use]
    pub fn lines(&self, tolerance: Length) -> Vec<Vec<DVec2>> {
        match self {
            Self::Line(ends) => vec![ends.to_vec()],
            Self::Dimension(dimension) => dimension.lines(),
            Self::Rectangle(frame) => {
                let corners = frame.corners();
                let [first, ..] = corners;
                vec![corners.into_iter().chain([first]).collect()]
            }
            Self::Ellipse(frame) => vec![frame.ellipse(tolerance)],
            Self::Path(path) => vec![path.line(tolerance)],
            Self::Text(_) | Self::Note(_) | Self::Marker(_) => Vec::new(),
            Self::Group(group) => {
                let figures = group.figures.iter();
                figures
                    .flat_map(|figure| figure.shape.lines(tolerance))
                    .collect()
            }
        }
    }

    /// The first of the points that give the shape its place, with the direction of the shape.
    #[must_use]
    pub fn start(&self) -> Pose {
        match self {
            Self::Line([from, to])
            | Self::Dimension(Dimension {
                ends: [from, to], ..
            }) => Pose::new(*from, way(*from, *to)),
            Self::Rectangle(frame) | Self::Ellipse(frame) => frame.centre,
            Self::Path(path) => path.curves().first().map_or_default(Curve::start),
            Self::Text(label) => label.start,
            Self::Note(note) => Pose::new(note.at, Angle::ZERO),
            Self::Marker(marker) => Pose::new(marker.at, Angle::ZERO),
            Self::Group(group) => {
                let first = group.figures.first();
                first.map_or_default(|figure| figure.shape.start())
            }
        }
    }

    /// The points that give the shape its place.
    #[must_use]
    pub fn points(&self) -> Vec<DVec2> {
        match self {
            Self::Line(ends) => ends.to_vec(),
            Self::Dimension(dimension) => dimension.line().to_vec(),
            Self::Rectangle(frame) | Self::Ellipse(frame) => frame.corners().to_vec(),
            Self::Path(path) => path.points(),
            Self::Text(label) => label.frame().corners().to_vec(),
            Self::Note(note) => vec![note.at],
            Self::Marker(marker) => vec![marker.at],
            Self::Group(group) => {
                let figures = group.figures.iter();
                figures.flat_map(|figure| figure.shape.points()).collect()
            }
        }
    }

    /// The rectangle around the shape; that of a text is an estimate.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        let points = self.points();
        let more = match self {
            Self::Path(path) => return path.bounds(),
            Self::Group(group) => {
                let bounds = group.figures.iter().map(|figure| figure.shape.bounds());
                return bounds.reduce(Bounds::union).unwrap_or_default();
            }
            Self::Dimension(dimension) => dimension.ends.to_vec(),
            Self::Line(_)
            | Self::Rectangle(_)
            | Self::Ellipse(_)
            | Self::Text(_)
            | Self::Note(_)
            | Self::Marker(_) => Vec::new(),
        };
        Bounds::around(points.into_iter().chain(more)).unwrap_or_default()
    }
}

/// The direction from one point to another.
pub(crate) fn way(from: DVec2, to: DVec2) -> Angle {
    Angle::from_radians((to - from).to_angle())
}

/// The pose, turned half around if what is written along it would stand on its head.
pub(crate) fn upright(pose: Pose) -> Pose {
    let direction = pose.direction.normalised();
    let is_upside_down = direction > Angle::QUARTER_TURN || direction <= -Angle::QUARTER_TURN;
    if is_upside_down {
        pose.reversed()
    } else {
        Pose::new(pose.position, direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn at(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y)
    }

    fn label(text: &str) -> Label {
        Label {
            start: Pose::new(at(100.0, 10.0), Angle::ZERO),
            text_size: mm(10.0),
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_dimension_line_runs_beside_what_it_measures() {
        let dimension = Dimension {
            ends: [at(0.0, 0.0), at(-300.0, 0.0)],
            anchors: [None; 2],
            offset: mm(20.0),
            text_size: mm(10.0),
        };
        assert_eq!(dimension.length(), mm(300.0));
        assert_eq!(dimension.line(), [at(0.0, -20.0), at(-300.0, -20.0)]);
        // The figures are never upside down.
        assert!(dimension.middle().direction.abs() < Angle::from_degrees(1e-9));
        let shape = DrawingShape::Dimension(dimension);
        assert_eq!(shape.lines(mm(0.1)).len(), 5);
        assert_eq!(shape.bounds().greatest(), at(0.0, 0.0));
    }

    #[test]
    fn a_frame_along_a_line_has_its_ends_and_no_height() {
        let frame = Frame::along(at(0.0, 0.0), at(0.0, 80.0));
        assert_eq!([frame.width, frame.height], [mm(80.0), Length::ZERO]);
        let [start, end, ..] = frame.corners();
        assert!(start.distance(at(0.0, 0.0)) < 1e-9);
        assert!(end.distance(at(0.0, 80.0)) < 1e-9);
    }

    #[test]
    fn a_line_begins_at_its_first_point_and_leads_to_the_other() {
        let start = DrawingShape::Line([at(10.0, 5.0), at(10.0, 45.0)]).start();
        assert_eq!(start.position, at(10.0, 5.0));
        let across = start.direction - Angle::QUARTER_TURN;
        assert!(across.abs() < Angle::from_degrees(1e-9));
    }

    #[test]
    fn an_ellipse_fills_its_frame() {
        let frame = Frame::between(at(0.0, 0.0), at(200.0, 100.0));
        let ellipse = DrawingShape::Ellipse(frame).lines(mm(0.1)).remove(0);
        let around = Bounds::around(ellipse.iter().copied()).unwrap();
        assert!(around.least().distance(at(0.0, 0.0)) < 0.5);
        assert!(around.greatest().distance(at(200.0, 100.0)) < 0.5);
        assert!(ellipse[0].distance(ellipse[ellipse.len() - 1]) < 1e-9);
    }

    #[test]
    fn mirrored_text_stays_readable_in_its_mirrored_place() {
        let mirror = Placement::new(DVec2::ZERO, Angle::HALF_TURN).mirrored();
        let before = label("Station");
        let mirrored = DrawingShape::Text(before.clone()).placed(mirror);
        let DrawingShape::Text(after) = &mirrored else {
            panic!("{mirrored:?}");
        };
        assert!(after.start.direction.abs() < Angle::from_degrees(1e-9));
        let middles = [&before, after].map(|label| label.frame().centre.position);
        assert!(mirror.point(middles[0]).distance(middles[1]) < 1e-9);
    }

    #[test]
    fn only_what_can_be_seen_is_valid() {
        let point = at(1.0, 1.0);
        let shapes = [
            DrawingShape::Line([point, point]),
            DrawingShape::Line([point, at(f64::NAN, 0.0)]),
            DrawingShape::Rectangle(Frame::between(point, at(5.0, 1.0))),
            DrawingShape::Text(label("  ")),
            DrawingShape::Text(label(&"a".repeat(LONGEST_TEXT + 1))),
        ];
        for shape in shapes {
            assert!(!shape.is_valid(), "{shape:?}");
        }
        assert!(DrawingShape::Text(label("Süd")).is_valid());
        let note = Note {
            at: point,
            text: String::new(),
            link: None,
            files: Vec::new(),
        };
        assert!(DrawingShape::Note(note).is_valid());
    }
}
