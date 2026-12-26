// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Easements between joined pieces (R-TRK-4).

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Easement;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Parting;
use crate::connection::Connection;
use crate::connection::Insulation;
use crate::cutting::END;
use crate::cutting::START;
use crate::cutting::of_way;
use crate::cutting::reversed;
use crate::cutting::way;
use crate::cutting::with_shape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// A place where two pieces with constant radii follow each other, directly or with a clothoid
/// between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EasedJoint {
    /// The endpoint of the flatter piece that looks to the other one.
    entry: EndpointRef,
    /// The endpoint of the tighter piece that looks to the first one.
    exit: EndpointRef,
    transition: Option<ObjectId>,
    /// The curves from the flatter piece to the tighter one.
    curves: [Curve; 2],
    middle: Option<Curve>,
}

/// How long an easement is beside the usual one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EasementPreset {
    /// Half as long.
    Sharp,
    /// The usual length.
    Normal,
    /// Half as long again.
    Broad,
}

impl EasementPreset {
    /// Every preset, the shortest first.
    pub const ALL: [Self; 3] = [Self::Sharp, Self::Normal, Self::Broad];

    const fn share(self) -> f64 {
        match self {
            Self::Sharp => 0.5,
            Self::Normal => 1.0,
            Self::Broad => 1.5,
        }
    }
}

impl EasedJoint {
    /// The pieces that an easement here changes.
    pub fn pieces(&self) -> impl Iterator<Item = ObjectId> {
        [self.entry.piece, self.exit.piece]
            .into_iter()
            .chain(self.transition)
    }

    /// The length of `preset` where the usual easement shifts a straight by `shift`, for the
    /// radii that the pieces have without an easement.
    #[must_use]
    pub fn preset_length(&self, preset: EasementPreset, shift: Length) -> Option<Length> {
        let plain = self.eased(Length::ZERO).ok()?;
        let curvature = |curve: &Curve| curve.end_curvatures()[0].radians_per_millimetre();
        let change = (curvature(&plain.exit) - curvature(&plain.entry)).abs();
        // The first term of the series for the shift of a clothoid, solved for its length.
        let length = (24.0 * shift.millimetres() / change).sqrt();
        Some(Length::from_millimetres(length * preset.share()))
    }

    /// The length of the clothoid, or `None` if there is none.
    #[must_use]
    pub fn transition_length(&self) -> Option<Length> {
        self.middle.map(|curve| curve.length())
    }

    /// The curves with a clothoid of `length`, or without one if it is zero.
    ///
    /// # Errors
    ///
    /// The refusal says that no such clothoid fits.
    pub fn eased(&self, length: Length) -> Result<Easement, Refusal> {
        let [entry, exit] = &self.curves;
        Ok(Easement::new(entry, self.middle.as_ref(), exit, length)?)
    }
}

impl TrackPlan {
    /// The place for an easement that `pieces` name: two pieces that are joined directly or through a
    /// clothoid, that clothoid, or all three. There is none beside track of fixed shape and between
    /// curves that go on alike.
    #[must_use]
    pub fn eased_joint(&self, pieces: &BTreeSet<ObjectId>) -> Option<EasedJoint> {
        let transition = pieces
            .iter()
            .copied()
            .find(|id| self.is_clothoid(*id))
            .or_else(|| {
                let mut partners = self.connections_of(*pieces.first()?);
                let is_between = |id| self.is_clothoid(id) && !pieces.contains(&id);
                let between = partners.find(|(_, end)| is_between(end.piece))?;
                Some(between.1.piece)
            });
        let through = transition.and_then(|id| {
            let mut partners = self.connections_of(id).map(|(_, other)| other);
            Some((id, [partners.next()?, partners.next()?]))
        });
        let through = through.filter(|(id, ends)| {
            let is_end = |piece: &ObjectId| ends.iter().any(|end| end.piece == *piece);
            let names_both = ends.iter().all(|end| pieces.contains(&end.piece));
            pieces.iter().all(|piece| piece == id || is_end(piece))
                && (pieces.contains(id) || names_both)
        });
        if let Some((id, ends)) = through {
            return self.joint_between(ends, Some(id));
        }
        let mut pieces = pieces.iter().copied();
        let (Some(one), Some(other), None) = (pieces.next(), pieces.next(), pieces.next()) else {
            return None;
        };
        let mut joints = self.connections_of(one);
        let (own, other) = joints.find(|(_, end)| end.piece == other)?;
        self.joint_between([own, other], None)
    }

    fn is_clothoid(&self, id: ObjectId) -> bool {
        let curve = self.only_curve(id);
        curve.is_some_and(|curve| matches!(curve.shape(), Shape::Clothoid { .. }))
    }
    fn joint_between(
        &self,
        ends: [EndpointRef; 2],
        transition: Option<ObjectId>,
    ) -> Option<EasedJoint> {
        let [one, other] = ends;
        let bend = |end: EndpointRef| {
            let curvature = self.only_curve(end.piece)?.tightest();
            Some(curvature.radians_per_millimetre().abs())
        };
        let (entry, exit) = if bend(one)? <= bend(other)? {
            (one, other)
        } else {
            (other, one)
        };
        let first = self.only_curve(entry.piece)?;
        let second = self.only_curve(exit.piece)?;
        let first = if entry.index == END {
            first
        } else {
            first.reversed()
        };
        let second = if exit.index == START {
            second
        } else {
            second.reversed()
        };
        let middle = match transition {
            None => None,
            Some(id) => {
                let curve = self.only_curve(id)?;
                let gap = |end: DVec2| end.distance_squared(first.end().position);
                let is_against = gap(curve.end().position) < gap(curve.start().position);
                Some(if is_against { curve.reversed() } else { curve })
            }
        };
        let joint = EasedJoint {
            entry,
            exit,
            transition,
            curves: [first, second],
            middle,
        };
        joint.eased(Length::ZERO).is_ok().then_some(joint)
    }

    /// The curve of free or flex track that has just one.
    fn only_curve(&self, id: ObjectId) -> Option<Curve> {
        let curves = way(self.piece(id)?).ok()?;
        let [curve] = curves.try_into().ok()?;
        Some(curve)
    }

    /// Gives `joint` a clothoid of `length`, or none if it is zero. A new clothoid gets `new_id`.
    ///
    /// # Errors
    ///
    /// The refusal says why the pieces keep their shapes.
    pub fn ease(
        &self,
        joint: &EasedJoint,
        length: Length,
        new_id: ObjectId,
    ) -> Result<Edit, Refusal> {
        let eased = joint.eased(length)?;
        let (entry, exit) = (joint.entry, joint.exit);
        let flat = self.editable(entry.piece)?;
        let tight = self.editable(exit.piece)?;
        let before = joint.transition.map(|id| self.editable(id)).transpose()?;

        let mut group = BTreeSet::from([entry.piece, exit.piece]);
        group.extend(joint.transition);
        let mut change = Edit::default();
        self.part(&mut change, &group, Parting::All);
        for (piece, curve, is_forward) in [
            (flat, eased.entry, entry.index == END),
            (tight, eased.exit, exit.index == START),
        ] {
            let mut curves = vec![curve];
            if !is_forward {
                curves = reversed(&curves);
            }
            change.push(Change::Piece {
                id: piece.id,
                before: Some(Arc::clone(piece)),
                after: Some(Arc::new(with_shape(piece, piece.id, of_way(curves)?))),
            });
        }
        let id = joint.transition.unwrap_or(new_id);
        let after = eased.transition.map(|curve| {
            let source = if flat.source == tight.source {
                flat.source
            } else {
                Source::Free
            };
            let shape = of_way(vec![curve])?;
            Ok::<_, Refusal>(Piece {
                source,
                imported_as: None,
                heights: before.map_or_default(|before| before.heights.clone()),
                ..with_shape(flat, id, shape)
            })
        });
        let after = after.transpose()?.map(Arc::new);
        if before.is_some() || after.is_some() {
            change.push(Change::Piece {
                id,
                before: before.map(Arc::clone),
                after: after.clone(),
            });
        }

        for (own, other) in [flat.id, tight.id]
            .into_iter()
            .flat_map(|id| self.connections_of(id))
            .filter(|(_, other)| !group.contains(&other.piece))
        {
            change.push(Change::Joined(Connection::insulated(
                own,
                other,
                self.insulation(own),
            )));
        }
        let insulation = self.insulation(entry);
        if after.is_some() {
            let end = |index| EndpointRef { piece: id, index };
            // A joint with the clothoid keeps its own insulation; a new one conducts.
            let behind = match joint.transition {
                Some(_) => self.insulation(exit),
                None => Insulation::None,
            };
            change.push(Change::Joined(Connection::insulated(
                entry,
                end(START),
                insulation,
            )));
            change.push(Change::Joined(Connection::insulated(
                exit,
                end(END),
                behind,
            )));
        } else {
            change.push(Change::Joined(Connection::insulated(
                entry, exit, insulation,
            )));
        }
        Ok(change)
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Side;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::placing::NewPiece;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    /// Three straights of 100 mm, an arc of 60° after them and a straight behind it.
    fn bend() -> TrackPlan {
        let mut plan = line_of(3);
        let layer = plan.layers()[0].id;
        let start = plan.piece(id(3)).unwrap().curves()[0].end();
        let arc = Curve::arc(start, mm(400.0), Side::Left, Angle::from_degrees(60.0)).unwrap();
        let behind = Curve::straight(arc.end(), mm(100.0)).unwrap();
        let new = [arc.reversed(), behind].map(|curve| NewPiece::free(curve, layer));
        let edit = plan.place(new, id(4), Tolerance::default()).unwrap();
        plan.apply(&edit);
        plan
    }

    #[test]
    fn an_easement_comes_changes_and_goes_and_all_track_stays_joined() {
        let original = bend();
        let mut plan = original.clone();
        let between = BTreeSet::from([id(3), id(4)]);
        for (pieces, length, count) in [
            (between.clone(), 80.0, 6),
            ([id(9)].into(), 120.0, 6),
            ([id(3), id(4), id(9)].into(), 90.0, 6),
            (between.clone(), 0.0, 5),
        ] {
            let joint = plan.eased_joint(&pieces).unwrap();
            let edit = plan.ease(&joint, mm(length), id(9)).unwrap();
            plan.apply(&edit);
            assert_eq!(plan.pieces().len(), count);
            assert_eq!(plan.connections().count(), count - 1);
            for connection in plan.connections() {
                let [one, other] = connection.ends().map(|end| plan.endpoint(end).unwrap());
                assert!(one.position.distance(other.position) < 1e-5);
            }
        }
        let radius = plan.piece(id(4)).unwrap().curves()[0]
            .tightest()
            .radius()
            .unwrap();
        assert!((radius - mm(400.0)).abs() < mm(1e-3));

        let joint = original.eased_joint(&between).unwrap();
        let edit = original.ease(&joint, mm(80.0), id(9)).unwrap();
        plan = original.clone();
        plan.apply(&edit);
        plan.apply(&edit.reversed());
        assert_eq!(plan, original);
    }

    #[test]
    fn presets_are_shares_of_the_usual_length() {
        let plan = bend();
        let joint = plan.eased_joint(&[id(3), id(4)].into()).unwrap();
        // sqrt(24 · 9 mm · 400 mm)
        let usual = 293.938_8;
        for (preset, share) in EasementPreset::ALL.into_iter().zip([0.5, 1.0, 1.5]) {
            let length = joint.preset_length(preset, mm(9.0)).unwrap();
            assert!((length.millimetres() - usual * share).abs() < 1e-3);
        }
    }

    #[test]
    fn only_neighbours_with_different_radii_have_a_place_for_an_easement() {
        let plan = bend();
        let joint = |pieces: &[u64]| plan.eased_joint(&pieces.iter().map(|n| id(*n)).collect());
        assert_eq!(joint(&[1, 4]), None);
        assert_eq!(joint(&[3]), None);
        assert_eq!(joint(&[2, 3, 4]), None);
        assert_eq!(joint(&[2, 3]), None);
        assert!(joint(&[4, 5]).unwrap().eased(mm(20.0)).is_ok());
    }
}
