// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which ends of the objects of a plan are joined.

use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedEnd;

use crate::plan::PlacedObject;

/// For each end of each object the end that it is joined to.
///
/// An object only names the object next to it, not the end, so two objects that touch at several
/// ends need the places of these ends.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Joints(Vec<Vec<Option<ImportedEnd>>>);

/// The number of a piece here is that of its object.
impl Joints {
    /// Joins the ends of objects that touch at a single end.
    pub(crate) fn certain(objects: &[PlacedObject]) -> Self {
        let none = |object: &PlacedObject| vec![None; object.neighbours.len()];
        let mut joints = Self(objects.iter().map(none).collect());
        for (piece, object) in objects.iter().enumerate() {
            for (end, neighbour) in object.neighbours.iter().enumerate() {
                let Some(neighbour) = neighbour.filter(|neighbour| *neighbour > piece) else {
                    continue;
                };
                let mut own = ends_naming(objects, piece, neighbour);
                let mut others = ends_naming(objects, neighbour, piece);
                if let (Some(_), None, Some(other), None) =
                    (own.next(), own.next(), others.next(), others.next())
                {
                    joints.join(ImportedEnd { piece, end }, other);
                }
            }
        }
        joints
    }

    /// Joins the ends of the other objects that name each other, the nearest ones to each other.
    pub(crate) fn join_nearest(&mut self, objects: &[PlacedObject], ends: &[Vec<Option<Pose>>]) {
        let place = |end: ImportedEnd| *ends.get(end.piece)?.get(end.end)?;
        for (piece, object) in objects.iter().enumerate() {
            for (end, neighbour) in object.neighbours.iter().enumerate() {
                let end = ImportedEnd { piece, end };
                let Some(neighbour) = neighbour.filter(|neighbour| *neighbour > piece) else {
                    continue;
                };
                if self.partner(end).is_some() {
                    continue;
                }
                let gap = |other: &ImportedEnd| {
                    let places = place(end).zip(place(*other));
                    places.map_or(f64::INFINITY, |(one, other)| {
                        one.position.distance(other.position)
                    })
                };
                let free = ends_naming(objects, neighbour, piece);
                let free = free.filter(|other| self.partner(*other).is_none());
                if let Some(other) = free.min_by(|one, other| gap(one).total_cmp(&gap(other))) {
                    self.join(end, other);
                }
            }
        }
    }

    /// The end that `end` is joined to.
    pub(crate) fn partner(&self, end: ImportedEnd) -> Option<ImportedEnd> {
        *self.0.get(end.piece)?.get(end.end)?
    }

    fn join(&mut self, one: ImportedEnd, other: ImportedEnd) {
        for (end, partner) in [(one, other), (other, one)] {
            let ends = self.0.get_mut(end.piece);
            if let Some(place) = ends.and_then(|ends| ends.get_mut(end.end)) {
                *place = Some(partner);
            }
        }
    }
}

/// The ends of the object `piece` that name `neighbour`.
fn ends_naming(
    objects: &[PlacedObject],
    piece: usize,
    neighbour: usize,
) -> impl Iterator<Item = ImportedEnd> {
    let object = objects.get(piece).into_iter();
    let ends = object.flat_map(|object| object.neighbours.iter().enumerate());
    ends.filter(move |(_, named)| **named == Some(neighbour))
        .map(move |(end, _)| ImportedEnd { piece, end })
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::plan::ArticleNumber;

    fn object(neighbours: &[usize]) -> PlacedObject {
        PlacedObject {
            article: ArticleNumber(1),
            anchor: Pose::default(),
            anchor_end: 0,
            layer: 0,
            is_hidden: false,
            height: 0,
            far_height_or_grade: 0,
            neighbours: neighbours.iter().copied().map(Some).collect(),
        }
    }

    fn partners(joints: &Joints) -> Vec<Vec<Option<(usize, usize)>>> {
        let of = |ends: &Vec<Option<ImportedEnd>>| {
            let ends = ends.iter();
            ends.map(|end| end.map(|end| (end.piece, end.end)))
                .collect()
        };
        joints.0.iter().map(of).collect()
    }

    #[test]
    fn two_objects_that_name_each_other_once_are_joined() {
        let objects = [object(&[1, 2]), object(&[2, 0]), object(&[2])];
        let mut joints = Joints::certain(&objects);
        // The third object names itself, and the first and second name it in vain.
        joints.join_nearest(&objects, &[]);
        assert_eq!(
            partners(&joints),
            [
                vec![Some((1, 1)), None],
                vec![None, Some((0, 0))],
                vec![None]
            ]
        );
    }

    #[test]
    fn objects_that_touch_twice_are_joined_where_their_ends_lie() {
        let objects = [object(&[1, 1]), object(&[0, 0])];
        let mut joints = Joints::certain(&objects);
        assert_eq!(partners(&joints), [[None, None], [None, None]]);
        let at = |x| Some(Pose::new(DVec2::new(x, 0.0), Angle::ZERO));
        joints.join_nearest(&objects, &[vec![at(0.0), at(9.0)], vec![at(9.0), at(0.0)]]);
        assert_eq!(
            partners(&joints),
            [[Some((1, 1)), Some((1, 0))], [Some((0, 1)), Some((0, 0))]]
        );
    }
}
