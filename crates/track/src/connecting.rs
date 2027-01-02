// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joining and parting endpoints.

use std::collections::BTreeSet;

use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connection::Connection;
use crate::connection::Insulation;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::EndpointRef;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// How far two joined endpoints may differ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    /// The greatest distance between them.
    pub gap: Length,
    /// The greatest kink between them.
    pub kink: Angle,
}

impl Default for Tolerance {
    /// What the play of rail joiners takes up in the smaller scales.
    fn default() -> Self {
        Self {
            gap: Length::from_millimetres(0.5),
            kink: Angle::from_degrees(1.0),
        }
    }
}

impl Tolerance {
    /// Whether two endpoints that look away from their pieces meet.
    #[must_use]
    pub fn joins(self, one: Pose, other: Pose) -> bool {
        let gap = one.position.distance(other.position);
        let kink = (one.direction - other.reversed().direction).normalised();
        gap <= self.gap.millimetres() && kink.abs() <= self.kink
    }
}

impl TrackPlan {
    /// Joins two open endpoints that meet.
    ///
    /// # Errors
    ///
    /// The refusal says why the endpoints stay as they are.
    pub fn connect(
        &self,
        one: EndpointRef,
        other: EndpointRef,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let place = |end: EndpointRef| {
            self.editable(end.piece)?;
            if self.is_connected(end) {
                return Err(Refusal::Connected);
            }
            self.endpoint(end).ok_or(Refusal::UnknownEndpoint)
        };
        let (first, second) = (place(one)?, place(other)?);
        if one.piece == other.piece && one.index == other.index {
            return Err(Refusal::UnknownEndpoint);
        }
        if !tolerance.joins(first, second) {
            return Err(Refusal::Apart);
        }
        let mut edit = Edit::default();
        edit.push(Change::Joined(Connection::new(one, other)));
        Ok(edit)
    }

    /// Parts the two endpoints at `end`.
    ///
    /// # Errors
    ///
    /// The refusal says that nothing is joined there or a piece is locked.
    pub fn disconnect(&self, end: EndpointRef) -> Result<Edit, Refusal> {
        let connection = self.editable_connection(end)?;
        let mut edit = Edit::default();
        edit.push(Change::Parted(connection));
        Ok(edit)
    }

    /// Insulates the joint at `end`, or makes it conduct, as seen from there.
    ///
    /// # Errors
    ///
    /// The refusal says that nothing is joined there or a piece is locked.
    pub fn insulate(&self, end: EndpointRef, insulation: Insulation) -> Result<Edit, Refusal> {
        let before = self.editable_connection(end)?;
        let other = self.connected(end).ok_or(Refusal::UnknownEndpoint)?;
        let after = Connection::insulated(end, other, insulation);
        let mut edit = Edit::default();
        if before != after {
            edit.push(Change::Parted(before));
            edit.push(Change::Joined(after));
        }
        Ok(edit)
    }

    /// The connection at `end`, if neither of its pieces is locked.
    fn editable_connection(&self, end: EndpointRef) -> Result<Connection, Refusal> {
        let connection = self.connection(end).ok_or(Refusal::UnknownEndpoint)?;
        for end in connection.ends() {
            self.editable(end.piece)?;
        }
        Ok(connection)
    }

    /// Parts every connection of `pieces`, to each other and to the rest.
    ///
    /// # Errors
    ///
    /// The refusal says that a piece is unknown, or that it or a piece beside it is locked.
    pub fn separate(&self, pieces: &BTreeSet<ObjectId>) -> Result<Edit, Refusal> {
        for piece in pieces {
            self.editable(*piece)?;
            for (_, other) in self.connections_of(*piece) {
                self.editable(other.piece)?;
            }
        }
        let mut edit = Edit::default();
        self.part(&mut edit, pieces, Parting::All);
        Ok(edit)
    }

    /// Completes `edit` with the connections that `pieces` gain by it: each of their open endpoints
    /// joins the nearest open one that it meets.
    pub(crate) fn join_after(
        &self,
        edit: &mut Edit,
        pieces: &BTreeSet<ObjectId>,
        partners: Partners,
        tolerance: Tolerance,
    ) {
        let mut after = self.clone();
        after.apply(edit);
        let mut open: Vec<(EndpointRef, Pose)> = after
            .open_endpoints()
            .filter(|(end, _)| after.editable(end.piece).is_ok())
            .collect();
        while let Some(place) = open.iter().position(|(end, _)| pieces.contains(&end.piece)) {
            let (end, pose) = open.swap_remove(place);
            let distance = |other: &Pose| pose.position.distance_squared(other.position);
            let nearest = open
                .iter()
                .enumerate()
                .filter(|(_, (other, at))| {
                    (partners == Partners::Any || !pieces.contains(&other.piece))
                        && tolerance.joins(pose, *at)
                })
                .min_by(|(_, (_, left)), (_, (_, right))| {
                    distance(left).total_cmp(&distance(right))
                })
                .map(|(place, _)| place);
            if let Some(place) = nearest {
                let (other, _) = open.swap_remove(place);
                edit.push(Change::Joined(Connection::new(end, other)));
            }
        }
    }

    /// Parts every connection of `pieces`, or only those that lead to other pieces.
    pub(crate) fn part(&self, edit: &mut Edit, pieces: &BTreeSet<ObjectId>, extent: Parting) {
        let mut parted = BTreeSet::new();
        for piece in pieces.iter().filter_map(|id| self.piece(*id)) {
            for (end, other) in self.connections_of(piece.id) {
                if extent == Parting::All || !pieces.contains(&other.piece) {
                    parted.extend(self.connection(end));
                }
            }
        }
        for connection in parted {
            edit.push(Change::Parted(connection));
        }
    }
}

/// Which connections of a group of pieces are parted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Parting {
    All,
    ToOthers,
}

/// What the endpoints of a group of pieces may join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Partners {
    Any,
    OutsideGroup,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use glam::DVec2;
    use spwk_catalogue::api::EndpointIndex;
    use spwk_geometry::api::Placement;

    use super::*;
    use crate::cutting::Cutting;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn a_separated_piece_has_no_connections_left() {
        let mut plan = line_of(4);
        let edit = plan.separate(&[id(2)].into()).unwrap();
        plan.apply(&edit);
        assert_eq!(plan.connections_of(id(2)).count(), 0);
        assert_eq!(plan.connections().count(), 1);
    }

    /// The end of the first piece of a line, where the second one begins.
    fn first_joint() -> EndpointRef {
        EndpointRef {
            piece: id(1),
            index: EndpointIndex(1),
        }
    }

    /// Three straights with the left rail interrupted behind the first one.
    fn insulated_line() -> TrackPlan {
        let mut plan = line_of(3);
        let edit = plan.insulate(first_joint(), Insulation::Left).unwrap();
        plan.apply(&edit);
        plan
    }

    #[test]
    fn an_insulated_joint_is_seen_from_both_sides_and_undone() {
        let mut plan = line_of(3);
        let edit = plan.insulate(first_joint(), Insulation::Left).unwrap();
        plan.apply(&edit);
        assert_eq!(plan.insulation(first_joint()), Insulation::Left);
        let other = plan.connected(first_joint()).unwrap();
        assert_eq!(plan.insulation(other), Insulation::Right);
        assert!(plan.insulate(other, Insulation::Right).unwrap().is_empty());
        plan.apply(&edit.reversed());
        assert_eq!(plan, line_of(3));
    }

    #[test]
    fn insulation_survives_edits_of_the_pieces_and_their_undoing() {
        let before = insulated_line();
        let middle = DVec2::new(150.0, 0.0);
        let mirror = Placement::IDENTITY.mirrored();
        let both = [id(1), id(2)].into();
        let none = BTreeMap::new();
        let mirrored = before.mirror_pieces(&both, mirror, &none, Tolerance::default());
        let behind = EndpointRef {
            piece: id(2),
            index: EndpointIndex(1),
        };
        for (edit, expected) in [
            (
                before.split(id(2), middle, id(9), Cutting::LooseTrack),
                Insulation::Left,
            ),
            (before.merge(behind), Insulation::Left),
            (mirrored, Insulation::Right),
        ] {
            let edit = edit.unwrap();
            let mut plan = before.clone();
            plan.apply(&edit);
            assert_eq!(plan.insulation(first_joint()), expected);
            plan.apply(&edit.reversed());
            assert_eq!(plan, before);
        }
        let parted = before.separate(&[id(1)].into()).unwrap();
        let mut plan = before.clone();
        plan.apply(&parted);
        plan.apply(&parted.reversed());
        assert_eq!(plan, before);
    }

    #[test]
    fn a_locked_neighbour_keeps_its_connections() {
        let mut plan = line_of(2);
        let edit = plan.set_locked(&[id(1)].into(), true).unwrap();
        plan.apply(&edit);
        assert_eq!(plan.separate(&[id(2)].into()), Err(Refusal::Locked));
    }
}
