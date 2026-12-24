// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands that mirror pieces and line them up with each other (R-TRK-14).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use glam::DVec2;
use spwk_catalogue::api::ArticleId;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;

use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::workspace::Workspace;

const HALF_TURN: Angle = Angle::from_degrees(180.0);
const QUARTER_TURN: Angle = Angle::from_degrees(90.0);
/// Pieces that differ by less count as lined up.
const ROUNDING: Length = Length::from_millimetres(0.001);
const ROUNDING_TURN: Angle = Angle::from_degrees(0.001);

/// Which sides of the plan change places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Flip {
    LeftToRight,
    TopToBottom,
}

/// What the groups of joined pieces share afterwards with the one that has the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Alignment {
    /// The height on the plan at which they begin.
    Row,
    /// The place from left to right at which they begin.
    Column,
    /// The direction in which they begin.
    Direction,
}

/// Something the user can do with the place of the selected pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ArrangeCommand {
    Mirror(Flip),
    Align(Alignment),
}

/// What a command comes to.
#[derive(Debug)]
pub(crate) enum Arranged {
    /// It changes the Project.
    Edit(Edit),
    /// The Catalogue knows no mirrored counterpart of these articles.
    NoCounterpart(BTreeSet<ArticleId>),
    /// There is nothing to do.
    Nothing,
}

impl ArrangeCommand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Mirror(Flip::LeftToRight),
        Self::Mirror(Flip::TopToBottom),
        Self::Align(Alignment::Row),
        Self::Align(Alignment::Column),
        Self::Align(Alignment::Direction),
    ];

    /// The name in the settings, which stays the same in every version.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Mirror(Flip::LeftToRight) => "mirror-left-to-right",
            Self::Mirror(Flip::TopToBottom) => "mirror-top-to-bottom",
            Self::Align(Alignment::Row) => "align-row",
            Self::Align(Alignment::Column) => "align-column",
            Self::Align(Alignment::Direction) => "align-direction",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::Mirror(Flip::LeftToRight) => MessageId::new("command-mirror-left-to-right"),
            Self::Mirror(Flip::TopToBottom) => MessageId::new("command-mirror-top-to-bottom"),
            Self::Align(Alignment::Row) => MessageId::new("command-align-row"),
            Self::Align(Alignment::Column) => MessageId::new("command-align-column"),
            Self::Align(Alignment::Direction) => MessageId::new("command-align-direction"),
        }
    }

    /// Whether the command does anything now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        let track = situation.project.project.track();
        let pieces = situation.selection.objects();
        let least = match self {
            Self::Mirror(_) => 1,
            Self::Align(_) => 2,
        };
        let has_shape = |id| {
            track
                .piece(id)
                .is_some_and(|piece| piece.geometry.is_some())
        };
        situation.shown == Workspace::Plan
            && situation.project.access == ProjectAccess::Editable
            && situation.selection.is_editable(track)
            && pieces.len() >= least
            && pieces.iter().all(|id| has_shape(*id))
    }

    /// What the command does to the Project.
    pub(crate) fn arranged(self, situation: &Situation<'_>) -> Arranged {
        match self {
            Self::Mirror(flip) => mirror(situation, flip),
            Self::Align(alignment) => {
                let track = situation.project.project.track();
                let selection = situation.selection;
                let movements = align(track, selection.objects(), selection.focused(), alignment);
                if movements.is_empty() {
                    Arranged::Nothing
                } else {
                    Arranged::Edit(Edit::Arrange(movements))
                }
            }
        }
    }
}

/// Mirrors the selection about its middle, where the counterparts of its articles are known.
fn mirror(situation: &Situation<'_>, flip: Flip) -> Arranged {
    let project = &situation.project.project;
    let catalogue = &situation.project.catalogue;
    let pieces = situation.selection.objects();
    let shown: Vec<_> = pieces
        .iter()
        .filter_map(|id| project.track().piece(*id))
        .collect();
    let curves = shown.iter().flat_map(|piece| piece.curves());
    let Some(bounds) = curves.map(|curve| curve.bounds()).reduce(Bounds::union) else {
        return Arranged::Nothing;
    };
    let mut counterparts = BTreeMap::new();
    let mut missing = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for piece in &shown {
        let Source::Article(id) = piece.source else {
            continue;
        };
        if piece.placement.is_mirrored() || !seen.insert(id) {
            continue;
        }
        let shape = piece.geometry.as_deref();
        if shape.is_some_and(|shape| shape.mirror_image_in(shape).is_some()) {
            continue;
        }
        let article = project.whole_article(id, catalogue);
        let other = article.and_then(|article| catalogue.mirrored(article));
        let other = other.and_then(|other| project.version_to_place(other, catalogue));
        if let Some(other) = other {
            counterparts.insert(id, other);
        } else {
            missing.insert(id);
        }
    }
    if !missing.is_empty() {
        return Arranged::NoCounterpart(missing);
    }
    Arranged::Edit(Edit::Mirror {
        pieces: pieces.clone(),
        movement: flipped(bounds.centre(), flip),
        counterparts,
    })
}

/// The mirroring movement about `centre`.
fn flipped(centre: DVec2, flip: Flip) -> Placement {
    let (offset, rotation) = match flip {
        Flip::LeftToRight => (DVec2::X * centre.x * 2.0, HALF_TURN),
        Flip::TopToBottom => (DVec2::Y * centre.y * 2.0, Angle::ZERO),
    };
    Placement::new(offset, rotation).mirrored()
}

/// How each group of joined pieces moves to line up with the one that holds `focused`.
fn align(
    track: &TrackPlan,
    pieces: &BTreeSet<ObjectId>,
    focused: Option<ObjectId>,
    alignment: Alignment,
) -> Vec<(BTreeSet<ObjectId>, Placement)> {
    let lead = focused.filter(|id| pieces.contains(id));
    let Some(lead) = lead.or_else(|| pieces.first().copied()) else {
        return Vec::new();
    };
    let start = |id: ObjectId| track.piece(id).map(|piece| piece.start());
    let Some(wanted) = start(lead) else {
        return Vec::new();
    };
    let others = track.groups(pieces).into_iter();
    let others = others.filter(|group| !group.contains(&lead));
    others
        .filter_map(|group| {
            let movement = lining_up(start(*group.first()?)?, wanted, alignment);
            moves(movement).then_some((group, movement))
        })
        .collect()
}

/// Whether `movement` does more than rounding does.
fn moves(movement: Placement) -> bool {
    movement.offset().length() > ROUNDING.millimetres() || movement.rotation().abs() > ROUNDING_TURN
}

/// The movement after which `start` shares with `wanted` what `alignment` says.
fn lining_up(start: Pose, wanted: Pose, alignment: Alignment) -> Placement {
    let way = wanted.position - start.position;
    match alignment {
        Alignment::Row => Placement::new(DVec2::Y * way.y, Angle::ZERO),
        Alignment::Column => Placement::new(DVec2::X * way.x, Angle::ZERO),
        Alignment::Direction => {
            let turn = (wanted.direction - start.direction).normalised();
            // Track has no front, so it never turns by more than a quarter.
            let turn = if turn.abs() > QUARTER_TURN {
                (turn + HALF_TURN).normalised()
            } else {
                turn
            };
            Placement::turning(start.position, turn)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(x: f64, y: f64, degrees: f64) -> Pose {
        Pose::new(DVec2::new(x, y), Angle::from_degrees(degrees))
    }

    #[test]
    fn a_group_lines_up_with_the_smallest_movement() {
        let (start, wanted) = (pose(10.0, 20.0, 170.0), pose(50.0, 60.0, 0.0));
        for (alignment, expected) in [
            (Alignment::Row, pose(10.0, 60.0, 170.0)),
            (Alignment::Column, pose(50.0, 20.0, 170.0)),
            (Alignment::Direction, pose(10.0, 20.0, 180.0)),
        ] {
            let after = lining_up(start, wanted, alignment).pose(start);
            assert!(after.position.distance(expected.position) < 1e-9);
            let kink = (after.direction - expected.direction).normalised();
            assert!(kink.abs() < Angle::from_degrees(1e-9), "{alignment:?}");
        }
    }

    #[test]
    fn a_flip_leaves_the_middle_where_it_is() {
        let centre = DVec2::new(30.0, 40.0);
        let right_above = DVec2::new(35.0, 47.0);
        for (flip, expected) in [
            (Flip::LeftToRight, DVec2::new(25.0, 47.0)),
            (Flip::TopToBottom, DVec2::new(35.0, 33.0)),
        ] {
            let movement = flipped(centre, flip);
            assert!(movement.point(centre).distance(centre) < 1e-9);
            assert!(movement.point(right_above).distance(expected) < 1e-9);
        }
    }
}
