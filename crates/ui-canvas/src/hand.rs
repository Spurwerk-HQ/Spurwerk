// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The piece of track that the user is about to place (R-TRK-1, design system 14 §3).

use std::mem;
use std::sync::Arc;

use eframe::egui::Pos2;
use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawnTrack;
use spwk_track::api::EndpointRef;
use spwk_track::api::TrackDistances;
use spwk_track::api::TrackPlan;

use crate::gesture::Snapping;
use crate::keyboard::Direction;
use crate::laying::Laying;

/// How far one command turns what joins nothing.
const TURN_STEP: Angle = Angle::from_degrees(15.0);

/// A piece of an article that is not on the plan yet.
#[derive(Clone, Debug)]
pub(crate) struct Hand {
    article: Arc<Article>,
    distances: TrackDistances,
    /// The endpoint that leads: it follows the pointer and joins the plan.
    own: EndpointIndex,
    placement: Placement,
    /// Whether the user moved the piece in small steps, which snapping would undo.
    is_nudged: bool,
    /// Flex track whose start lies fast and whose end the user moves.
    laying: Option<Laying>,
    /// The greatest ID of the plan when the piece was last held.
    last_id: ObjectId,
    /// Where the pointer was last seen, since only its movement takes the piece along.
    pub(crate) pointer: Option<Pos2>,
}

/// Where a piece in hand would be placed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HeldPiece {
    pub(crate) placement: Placement,
    /// The endpoint that leads.
    pub(crate) own: EndpointIndex,
    /// Where its leading endpoint lies.
    pub(crate) end: Pose,
    pub(crate) hold: Hold,
}

/// What holds a piece in hand where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hold {
    Nothing,
    /// It joins this endpoint of the plan, and snapping closes this gap.
    Joint(EndpointRef, Length),
    /// It takes the place of track in the straight line of this piece.
    Line(ObjectId),
    /// It lies beside this piece at this distance.
    Beside(ObjectId, Length),
}

impl Hand {
    /// Takes up `article` at the last free end of `beside` or else of the plan, or at `centre`
    /// where no end is free. `distances` tell how far it lies beside other track.
    pub(crate) fn new(
        (article, distances): (Arc<Article>, TrackDistances),
        plan: &TrackPlan,
        beside: Option<ObjectId>,
        centre: DVec2,
    ) -> Self {
        let mut hand = Self {
            article,
            distances,
            own: EndpointIndex(0),
            placement: Placement::new(centre, Angle::ZERO),
            is_nudged: false,
            laying: None,
            last_id: plan.last_id(),
            pointer: None,
        };
        let beside = beside.and_then(|piece| plan.open_ends_of(piece).last());
        if let Some((end, _)) = beside.or_else(|| plan.open_endpoints().last()) {
            hand.join(plan, end);
        }
        hand
    }

    /// The last piece of track that came to `plan` since the last call.
    pub(crate) fn newly_placed(&mut self, plan: &TrackPlan) -> Option<ObjectId> {
        let last = plan.last_id();
        let before = mem::replace(&mut self.last_id, last);
        plan.piece(last)
            .map(|piece| piece.id)
            .filter(|id| *id > before)
    }

    pub(crate) const fn article(&self) -> &Arc<Article> {
        &self.article
    }

    pub(crate) fn geometry(&self) -> &TrackGeometry {
        &self.article.track.geometry
    }

    /// Where the piece would be placed.
    pub(crate) fn held(&self, plan: &TrackPlan, snapping: Snapping) -> HeldPiece {
        let snapping = if self.is_nudged {
            Snapping::OFF
        } else {
            snapping
        };
        let reach = snapping.reach;
        let snap = reach.and_then(|reach| plan.snap(self.geometry(), self.placement, reach));
        let Some(snap) = snap else {
            let end = self.end(self.own);
            if let Some(held) = reach.and_then(|reach| self.held_by_track(plan, end, reach)) {
                return held;
            }
            let position = snapping.on_grid(end.position);
            let shift = Placement::new(position - end.position, Angle::ZERO);
            return HeldPiece {
                placement: self.placement.then(shift),
                own: self.own,
                end: Pose::new(position, end.direction),
                hold: Hold::Nothing,
            };
        };
        let from = self.end(snap.own).position;
        let end = self.geometry().endpoint(snap.own);
        let end = end.map_or(self.end(snap.own), |end| snap.placement.pose(end));
        let gap = Length::from_millimetres(from.distance(end.position));
        HeldPiece {
            placement: snap.placement,
            own: snap.own,
            end,
            hold: Hold::Joint(snap.target, gap),
        }
    }

    /// How track next to `end` takes the piece into its line or holds it beside itself.
    fn held_by_track(&self, plan: &TrackPlan, end: Pose, reach: Length) -> Option<HeldPiece> {
        let geometry = self.geometry();
        let piece_at = |placement: Placement, own, hold| HeldPiece {
            placement,
            own,
            end: placement.pose(self.drawn(own)),
            hold,
        };
        if let Some(line) = plan.straight_near(end.position, reach)
            && let Some(placement) = plan.on_line(geometry, self.placement, line)
        {
            return Some(piece_at(placement, self.own, Hold::Line(line)));
        }
        // A piece that would lead away from the track begins with its other end.
        let other = EndpointIndex(usize::from(self.own.0 == 0));
        let turned = Placement::aligning(self.drawn(other), end);
        let mut ways = [(self.own, self.placement), (other, turned)].into_iter();
        ways.find_map(|(own, placement)| {
            let snap = plan.snap_beside(geometry, own, placement, &self.distances, reach)?;
            let hold = Hold::Beside(snap.piece, snap.distance);
            Some(piece_at(snap.placement, own, hold))
        })
    }
    /// Where the endpoint `index` lies without snapping.
    fn end(&self, index: EndpointIndex) -> Pose {
        self.placement.pose(self.drawn(index))
    }

    /// Where the endpoint `index` lies in the drawing of the article.
    fn drawn(&self, index: EndpointIndex) -> Pose {
        self.geometry().endpoint(index).unwrap_or(ORIGIN)
    }

    pub(crate) const fn laying(&self) -> Option<Laying> {
        self.laying
    }

    pub(crate) fn is_flex(&self) -> bool {
        matches!(self.article.track.measures, Measures::Flex { .. })
    }

    /// Lets flex track begin where it is held; from now on its end follows the user.
    pub(crate) fn begin(&mut self, plan: &TrackPlan, snapping: Snapping) {
        let start = self.held(plan, snapping).end.reversed();
        self.laying = Some(Laying::new(start, self.geometry().length()));
    }

    /// Takes the end of flex track back; returns whether there was one.
    pub(crate) fn stop_laying(&mut self) -> bool {
        self.laying.take().is_some()
    }

    /// Goes on behind flex track that was laid as `drawn` says.
    pub(crate) fn go_on_behind(&mut self, drawn: &DrawnTrack) {
        let end = drawn.curve.end();
        self.placement = Placement::aligning(self.drawn(self.own), end.reversed());
        self.is_nudged = false;
        let length = self.geometry().length();
        self.laying = drawn.end.is_none().then(|| Laying::new(end, length));
    }

    /// Holds the leading endpoint, or the end of flex track, at `point`.
    pub(crate) fn follow(&mut self, point: DVec2) {
        if let Some(laying) = &mut self.laying {
            laying.follow(point);
            return;
        }
        self.shift(point - self.end(self.own).position);
        self.is_nudged = false;
    }

    /// Moves the piece by `distance` in millimetres and keeps it there.
    pub(crate) fn nudge(&mut self, distance: DVec2, plan: &TrackPlan, snapping: Snapping) {
        if let Some(laying) = &mut self.laying {
            laying.nudge(distance, plan, snapping);
            return;
        }
        self.placement = self.held(plan, snapping).placement;
        self.shift(distance);
        self.is_nudged = true;
    }

    fn shift(&mut self, distance: DVec2) {
        self.placement = self.placement.then(Placement::new(distance, Angle::ZERO));
    }

    /// Joins the leading endpoint to `target`.
    pub(crate) fn join(&mut self, plan: &TrackPlan, target: EndpointRef) {
        if let Some((laying, end)) = self.laying.as_mut().zip(plan.endpoint(target)) {
            laying.follow(end.position);
            return;
        }
        if let Some(placement) = plan.placement_at(self.geometry(), self.own, target, false) {
            self.placement = placement;
            self.is_nudged = false;
        }
    }

    /// Joins the nearest free end in the quarter around `direction`. A turnout also goes to the
    /// joints of straight lines, into which it fits.
    pub(crate) fn go(&mut self, direction: Direction, plan: &TrackPlan, snapping: Snapping) {
        if let Some(laying) = &mut self.laying {
            laying.go(direction, plan);
            return;
        }
        let held = self.held(plan, snapping);
        let target = match held.hold {
            Hold::Joint(target, _) => Some(target),
            Hold::Nothing | Hold::Line(_) | Hold::Beside(..) => None,
        };
        let is_turnout = self.geometry().endpoints().len() > 2;
        let joints = is_turnout.then(|| plan.straight_joints());
        let others = plan
            .open_endpoints()
            .chain(joints.into_iter().flatten())
            .filter(|(end, _)| Some(*end) != target);
        let distances = others.filter_map(|(end, at)| {
            let way = at.position - held.end.position;
            direction.leads(way).then_some((end, way.length()))
        });
        let nearest = distances.min_by(|(_, one), (_, other)| one.total_cmp(other));
        if let Some((end, _)) = nearest {
            self.join(plan, end);
        }
    }

    /// Lets the next endpoint lead where the piece joins the plan, and turns it by a step to
    /// `side` elsewhere. Flex track whose start lies fast does not turn.
    pub(crate) fn turn(&mut self, side: Side, plan: &TrackPlan, snapping: Snapping) {
        if self.laying.is_some() {
            return;
        }
        let held = self.held(plan, snapping);
        if held.hold == Hold::Nothing {
            self.placement = self.placement.then(turn_step(held.end.position, side));
            return;
        }
        let count = self.geometry().endpoints().len();
        let step = match side {
            Side::Left => 1,
            Side::Right => count - 1,
        };
        self.own = EndpointIndex((held.own.0 + step) % count);
        match held.hold {
            Hold::Joint(target, _) => self.join(plan, target),
            Hold::Line(_) | Hold::Beside(..) | Hold::Nothing => {
                self.placement = Placement::aligning(self.drawn(self.own), held.end);
            }
        }
    }

    /// Goes on at the next endpoint of the piece that was placed as `held` says.
    pub(crate) fn go_on(&mut self, held: HeldPiece) {
        let ends = self.geometry().endpoints();
        let mut others = ends.iter().enumerate();
        let exit = others.find(|(index, _)| *index != held.own.0);
        if let Some((_, exit)) = exit
            && let Some(lead) = ends.get(held.own.0)
        {
            let exit = held.placement.pose(*exit);
            self.placement = Placement::aligning(*lead, exit.reversed());
            self.own = held.own;
            self.is_nudged = false;
        }
    }
}

const ORIGIN: Pose = Pose::new(DVec2::ZERO, Angle::ZERO);

/// The turn about `point` by one step to `side`.
#[must_use]
pub fn turn_step(point: DVec2, side: Side) -> Placement {
    let angle = match side {
        Side::Left => TURN_STEP,
        Side::Right => -TURN_STEP,
    };
    Placement::turning(point, angle)
}
