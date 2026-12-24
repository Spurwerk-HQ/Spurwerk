// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joining and parting endpoints.

use std::collections::BTreeSet;

use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::Connection;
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
        let other = self.connected(end).ok_or(Refusal::UnknownEndpoint)?;
        self.editable(end.piece)?;
        self.editable(other.piece)?;
        let mut edit = Edit::default();
        edit.push(Change::Parted(Connection::new(end, other)));
        Ok(edit)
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
                    parted.insert(Connection::new(end, other));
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
    use super::*;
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

    #[test]
    fn a_locked_neighbour_keeps_its_connections() {
        let mut plan = line_of(2);
        let edit = plan.set_locked(&[id(1)].into(), true).unwrap();
        plan.apply(&edit);
        assert_eq!(plan.separate(&[id(2)].into()), Err(Refusal::Locked));
    }
}
