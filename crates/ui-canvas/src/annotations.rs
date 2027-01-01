// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The drawing objects of the plan as they are drawn and searched.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::Color32;
use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::Figure;
use spwk_track::api::Frame;
use spwk_track::api::TrackPlan;

use crate::area_mesh::AreaMesh;
use crate::look::DrawnLook;
use crate::look::Input;
use crate::look::Look;
use crate::points_left::PointsLeft;

/// How far the edge of a filled area may leave the true one.
const AREA_TOLERANCE: Length = Length::from_millimetres(0.2);
/// How far a searched curve may leave the true one.
const SEARCH_TOLERANCE: Length = Length::from_millimetres(1.0);
/// The most points of curves that a search looks at; further ones count as straight.
const MOST_SEARCHED: usize = 200_000;

/// The seen drawing objects.
#[derive(Debug, Default)]
pub(crate) struct Annotations {
    objects: BTreeMap<ObjectId, Annotation>,
    /// The order in which they are drawn: by layer and then by age.
    order: Vec<ObjectId>,
}

/// A drawing object where it is drawn.
#[derive(Debug)]
pub(crate) struct Annotation {
    pub(crate) object: Arc<DrawingObject>,
    /// The look of each of its figures.
    pub(crate) looks: Vec<DrawnLook>,
    /// The areas within the lines of its filled figures with their colours.
    pub(crate) areas: Vec<(AreaMesh, Color32)>,
    pub(crate) bounds: Bounds,
    input: Input,
}

impl Annotations {
    /// Those of `plan` whose layers are seen.
    pub(crate) fn of(plan: &TrackPlan, look: &Look) -> Self {
        let layers = (0..).zip(plan.layers());
        let layers: BTreeMap<ObjectId, usize> =
            layers.map(|(rank, layer)| (layer.id, rank)).collect();
        let mut annotations = Self::default();
        let mut order = Vec::new();
        for object in plan.drawings() {
            let Some((looks, input)) = look.of_drawing(object) else {
                continue;
            };
            let annotation = Annotation {
                object: Arc::clone(object),
                areas: areas(object, &looks),
                looks,
                bounds: object.shape.bounds(),
                input,
            };
            order.push((layers.get(&object.layer), object.id));
            annotations.objects.insert(object.id, annotation);
        }
        order.sort_unstable();
        annotations.order = order.into_iter().map(|(_, id)| id).collect();
        annotations
    }

    pub(crate) fn get(&self, id: ObjectId) -> Option<&Annotation> {
        self.objects.get(&id)
    }

    /// Those that reach into `view`, the lowest first.
    pub(crate) fn near(&self, view: Bounds) -> impl Iterator<Item = &Annotation> {
        let objects = self.order.iter().filter_map(|id| self.get(*id));
        objects.filter(move |annotation| annotation.bounds.meets(view))
    }

    /// The extent of all of them.
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        let bounds = self.objects.values().map(|annotation| annotation.bounds);
        bounds.reduce(Bounds::union)
    }

    /// Those that take input, with their IDs in order.
    pub(crate) fn open(&self) -> impl Iterator<Item = (ObjectId, &Annotation)> {
        let objects = self
            .objects
            .iter()
            .map(|(id, annotation)| (*id, annotation));
        objects.filter(|(_, annotation)| annotation.input == Input::Taken)
    }

    /// The object nearest to `point` within `reach` millimetres, with its distance.
    pub(crate) fn at(&self, point: DVec2, reach: f64) -> Option<(ObjectId, f64)> {
        let near = self.open().filter(|(_, annotation)| {
            let place = annotation.bounds.grown(reach);
            place.contains(point)
        });
        let mut left = PointsLeft::of(MOST_SEARCHED);
        let distances =
            near.map(|(id, annotation)| (id, distance(&annotation.object, point, &mut left)));
        distances
            .filter(|(_, distance)| *distance <= reach)
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
    }
}

fn areas(object: &DrawingObject, looks: &[DrawnLook]) -> Vec<(AreaMesh, Color32)> {
    let figures = object.figures().zip(looks);
    let areas = figures.filter_map(|(figure, look)| {
        let edge = figure.shape.area_edge(AREA_TOLERANCE, usize::MAX);
        Some((AreaMesh::within(&edge?), look.area?))
    });
    areas.collect()
}

/// How far `point` is from what the user sees of `object`, in millimetres; the curves are searched
/// as finely as `left` allows.
fn distance(object: &DrawingObject, point: DVec2, left: &mut PointsLeft) -> f64 {
    let distances = object
        .figures()
        .map(|figure| distance_of(figure, point, left));
    distances.fold(f64::INFINITY, f64::min)
}

/// How far `point` is from `figure`. An outline is empty inside, while a text fills its frame.
fn distance_of(figure: Figure<'_>, point: DVec2, left: &mut PointsLeft) -> f64 {
    let shape = figure.shape;
    match shape {
        DrawingShape::Text(label) => distance_from_frame(&label.frame(), point),
        DrawingShape::Note(note) => note.at.distance(point),
        DrawingShape::Marker(marker) => marker.at.distance(point),
        DrawingShape::Line(_)
        | DrawingShape::Dimension(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_)
        | DrawingShape::Group(_) => {
            let lines = left.take_lines(|most| shape.lines_within(SEARCH_TOLERANCE, most));
            let lines = lines.unwrap_or_else(|| shape.rough_lines());
            let is_filled = figure.look.is_filled && shape.encloses_area();
            if is_filled && lines.first().is_some_and(|edge| is_within(edge, point)) {
                return 0.0;
            }
            let parts = lines.iter().flat_map(|line| line.windows(2));
            let distances = parts.filter_map(|part| match part {
                [from, to] => Some(distance_from_line(*from, *to, point)),
                _ => None,
            });
            distances.fold(f64::INFINITY, f64::min)
        }
    }
}

/// Whether `edge`, which its last part closes, goes around `point`.
fn is_within(edge: &[DVec2], point: DVec2) -> bool {
    let mut turns = 0;
    let closing = edge.last().into_iter().chain(edge);
    for (from, to) in closing.zip(edge) {
        let is_left = (*to - *from).perp_dot(point - *from) > 0.0;
        if from.y <= point.y && point.y < to.y && is_left {
            turns += 1;
        } else if to.y <= point.y && point.y < from.y && !is_left {
            turns -= 1;
        }
    }
    turns != 0
}

/// How far `point` is from the line between two points, in millimetres.
pub(crate) fn distance_from_line(from: DVec2, to: DVec2, point: DVec2) -> f64 {
    let way = to - from;
    let share = (point - from).dot(way) / way.length_squared();
    // A line without length has no direction and is a point.
    let share = if share.is_finite() {
        share.clamp(0.0, 1.0)
    } else {
        0.0
    };
    point.distance(from + way * share)
}

fn distance_from_frame(frame: &Frame, point: DVec2) -> f64 {
    let way = point - frame.centre.position;
    let along = way.dot(frame.centre.tangent()).abs() - frame.width.millimetres() / 2.0;
    let across = way.dot(frame.centre.left()).abs() - frame.height.millimetres() / 2.0;
    DVec2::new(along, across).max(DVec2::ZERO).length()
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Angle;
    use spwk_track::api::Group;
    use spwk_track::api::Label;

    use super::*;

    fn distance(object: &DrawingObject, point: DVec2) -> f64 {
        super::distance(object, point, &mut PointsLeft::of(MOST_SEARCHED))
    }

    #[test]
    fn a_search_without_points_left_takes_curves_as_straight() {
        let [id, layer] = [1, 2].map(|id| ObjectId::new(id).unwrap());
        let frame = Frame::between(DVec2::ZERO, DVec2::new(200.0, 100.0));
        let ellipse = DrawingObject::new(id, layer, DrawingShape::Ellipse(frame).into());
        let corner = DVec2::ZERO;
        assert!(distance(&ellipse, corner) > 20.0);
        let mut left = PointsLeft::of(10);
        assert!(super::distance(&ellipse, corner, &mut left) < 1e-9);
        assert!(left.is_used_up());
    }

    #[test]
    fn an_outline_is_empty_inside_and_a_text_is_not() {
        let mm = Length::from_millimetres;
        let frame = Frame::between(DVec2::ZERO, DVec2::new(200.0, 100.0));
        let middle = DVec2::new(100.0, 50.0);
        let [id, layer] = [1, 2].map(|id| ObjectId::new(id).unwrap());
        let object = |shape: DrawingShape| DrawingObject::new(id, layer, shape.into());
        let mut rectangle = object(DrawingShape::Rectangle(frame));
        assert!((distance(&rectangle, middle) - 50.0).abs() < 1e-9);
        rectangle.look.is_filled = true;
        assert!(distance(&rectangle, middle) < 1e-9);
        assert!((distance(&rectangle, DVec2::new(100.0, 120.0)) - 20.0).abs() < 1e-9);
        let ellipse = object(DrawingShape::Ellipse(frame));
        assert!(distance(&ellipse, DVec2::new(200.0, 50.0)) < 1.0);
        let text = object(DrawingShape::Text(Label {
            start: Pose::new(DVec2::ZERO, Angle::ZERO),
            text_size: mm(20.0),
            text: "Station".to_owned(),
        }));
        assert!(distance(&text, DVec2::new(30.0, 10.0)) < 1e-9);
        assert!((distance(&text, DVec2::new(30.0, 25.0)) - 5.0).abs() < 1e-9);
        let group = object(DrawingShape::Group(Group {
            figures: vec![rectangle.copied(), text.copied()],
            imported_as: None,
        }));
        assert!(distance(&group, middle) < 1e-9);
        assert!((distance(&group, DVec2::new(100.0, 120.0)) - 20.0).abs() < 1e-9);
    }
}
