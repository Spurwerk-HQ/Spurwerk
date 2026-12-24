// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands that make track and change how it is joined.

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Cutting;
use spwk_track::api::EndpointRef;
use spwk_track::api::Object;
use spwk_track::api::Piece;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::turn_step;

use crate::cut_dialog::CutDialog;
use crate::joining::Joining;
use crate::project_desk::ProjectAccess;
use crate::shape_dialog::ShapeDialog;
use crate::shape_dialog::ShapeUse;
use crate::situation::HandState;
use crate::situation::Situation;
use crate::workspace::Workspace;

/// The measures of added track, which the user changes in the inspector.
const ADDED_LENGTH: Length = Length::from_millimetres(100.0);
pub(crate) const ADDED_RADIUS: Length = Length::from_millimetres(400.0);
pub(crate) const ADDED_TURN: Angle = Angle::from_degrees(30.0);

/// Something the user can do with track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TrackCommand {
    /// Adds a straight at the free end of the selection.
    AddStraight,
    /// Adds a curve at the free end of the selection.
    AddCurve(Side),
    /// Opens the dialog for new track by its measures.
    NewShape,
    /// Opens the dialog for track beside the selection.
    Parallel,
    /// Turns the piece in hand or else the selection.
    Turn(Side),
    /// Joins the free ends of two pieces, with new track where they are apart.
    Join,
    /// Parts the selection from all other track.
    Separate,
    /// Cuts a piece in its middle.
    Halve,
    /// Makes one piece of two.
    Merge,
    /// Opens the dialog for the easement between two pieces.
    Ease,
    /// Opens the dialog for the shape of a piece.
    ChangeShape,
    /// Opens the dialog for the length of a straight run.
    Lengthen,
    /// Opens the dialog that slides a turnout along its line.
    Slide,
}

impl TrackCommand {
    /// The commands that make new track.
    pub(crate) const ADDITIONS: [Self; 5] = [
        Self::AddStraight,
        Self::AddCurve(Side::Left),
        Self::AddCurve(Side::Right),
        Self::NewShape,
        Self::Parallel,
    ];
    pub(crate) const TURNS: [Self; 2] = [Self::Turn(Side::Left), Self::Turn(Side::Right)];
    /// The commands for the track that is selected.
    pub(crate) const JOINTS: [Self; 8] = [
        Self::Join,
        Self::Separate,
        Self::Halve,
        Self::Merge,
        Self::Ease,
        Self::ChangeShape,
        Self::Lengthen,
        Self::Slide,
    ];

    /// The name in the settings, which stays the same in every version.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::AddStraight => "add-straight",
            Self::AddCurve(Side::Left) => "add-curve-left",
            Self::AddCurve(Side::Right) => "add-curve-right",
            Self::Turn(Side::Left) => "turn-left",
            Self::Turn(Side::Right) => "turn-right",
            Self::Join => "join-track",
            Self::Separate => "separate-track",
            Self::Halve => "halve-track",
            Self::Merge => "merge-track",
            Self::Parallel => "parallel-track",
            Self::Ease => "ease-track",
            Self::NewShape => "new-shape",
            Self::ChangeShape => "change-shape",
            Self::Lengthen => "lengthen-track",
            Self::Slide => "slide-turnout",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::AddStraight => MessageId::new("command-add-straight"),
            Self::AddCurve(Side::Left) => MessageId::new("command-add-curve-left"),
            Self::AddCurve(Side::Right) => MessageId::new("command-add-curve-right"),
            Self::Turn(Side::Left) => MessageId::new("command-turn-left"),
            Self::Turn(Side::Right) => MessageId::new("command-turn-right"),
            Self::Join => MessageId::new("command-join-track"),
            Self::Separate => MessageId::new("command-separate-track"),
            Self::Halve => MessageId::new("command-halve-track"),
            Self::Merge => MessageId::new("command-merge-track"),
            Self::Parallel => MessageId::new("command-parallel-track"),
            Self::Ease => MessageId::new("command-ease-track"),
            Self::NewShape => MessageId::new("command-new-shape"),
            Self::ChangeShape => MessageId::new("command-change-shape"),
            Self::Lengthen => MessageId::new("command-lengthen-track"),
            Self::Slide => MessageId::new("command-slide-turnout"),
        }
    }

    /// Whether the command makes pieces that the user goes on with.
    pub(crate) const fn makes_pieces(self) -> bool {
        match self {
            Self::AddStraight | Self::AddCurve(_) => true,
            Self::Turn(_)
            | Self::Join
            | Self::Separate
            | Self::Halve
            | Self::Merge
            | Self::Parallel
            | Self::Ease
            | Self::NewShape
            | Self::ChangeShape
            | Self::Lengthen
            | Self::Slide => false,
        }
    }

    /// Whether the command does anything now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        if situation.shown != Workspace::Plan {
            return false;
        }
        let track = situation.project.project.track();
        let objects = situation.selection.objects();
        situation.project.access == ProjectAccess::Editable
            && match self {
                Self::NewShape => situation.layer.is_some(),
                Self::AddStraight | Self::AddCurve(_) if !has_track(situation) => {
                    situation.layer.is_some()
                }
                Self::AddStraight | Self::AddCurve(_) => free_end(situation).is_some(),
                Self::ChangeShape => self.shape_dialog(situation).is_some(),
                Self::Lengthen => track.straight_length(objects).is_some(),
                Self::Slide => chosen_turnout(situation).is_some(),
                Self::Turn(_) => {
                    situation.hand == HandState::Holding || situation.selection.is_editable(track)
                }
                Self::Separate => {
                    situation.selection.is_editable(track)
                        && objects
                            .iter()
                            .any(|piece| track.connections_of(*piece).next().is_some())
                }
                Self::Parallel => {
                    let mut pieces = objects.iter().filter_map(|id| track.piece(*id));
                    situation.layer.is_some() && pieces.any(|piece| piece.only_way().is_some())
                }
                Self::Ease => track
                    .eased_joint(objects)
                    .is_some_and(|joint| joint.pieces().all(|piece| track.is_editable(piece))),
                Self::Join => free_pair(situation).is_some(),
                Self::Halve => middle(situation).is_some(),
                Self::Merge => self.edit(situation).is_some(),
            }
    }

    /// The dialog that the command opens for the shape of track.
    pub(crate) fn shape_dialog(self, situation: &Situation<'_>) -> Option<ShapeDialog> {
        match self {
            Self::NewShape => {
                let place = free_end(situation).or_else(|| {
                    let track = situation.project.project.track();
                    Some((clear_place(track), situation.layer?))
                });
                let (start, layer) = place?;
                let usual = Curve::straight(start, ADDED_LENGTH).ok()?;
                Some(ShapeDialog::new(ShapeUse::New(layer), usual))
            }
            Self::ChangeShape => {
                let piece = chosen_piece(situation).filter(|piece| has_free_shape(piece))?;
                let [curve] = piece.curves().try_into().ok()?;
                Some(ShapeDialog::new(ShapeUse::Change(piece.id), curve))
            }
            Self::AddStraight
            | Self::AddCurve(_)
            | Self::Parallel
            | Self::Turn(_)
            | Self::Join
            | Self::Separate
            | Self::Halve
            | Self::Merge
            | Self::Ease
            | Self::Lengthen
            | Self::Slide => None,
        }
    }

    /// The question that the command asks before it cuts an article.
    pub(crate) fn cut_dialog(self, situation: &Situation<'_>) -> Option<CutDialog> {
        let (piece, point) = (self == Self::Halve).then(|| middle(situation))??;
        let piece = matches!(piece.source, Source::Article(_)).then_some(piece.id)?;
        Some(CutDialog { piece, point })
    }

    /// How the command joins the two selected pieces.
    pub(crate) fn joining(self, situation: &Situation<'_>) -> Option<Joining> {
        let ends = (self == Self::Join).then(|| free_pair(situation))??;
        Joining::of(&situation.project.project, ends)
    }

    /// What the command does to the Project without asking.
    pub(crate) fn edit(self, situation: &Situation<'_>) -> Option<Edit> {
        let track = situation.project.project.track();
        let selection = situation.selection;
        match self {
            Self::Parallel
            | Self::Join
            | Self::Ease
            | Self::NewShape
            | Self::ChangeShape
            | Self::Lengthen
            | Self::Slide => None,
            Self::Turn(_) if situation.hand == HandState::Holding => None,
            Self::Turn(side) => {
                let pieces = selection.objects();
                let shown = pieces.iter().filter_map(|id| track.object(*id));
                let bounds = shown.filter_map(Object::bounds).reduce(Bounds::union)?;
                Some(Edit::Move {
                    pieces: pieces.clone(),
                    movement: turn_step(bounds.centre(), side),
                })
            }
            Self::AddStraight => {
                addition(situation, |start| Curve::straight(start, ADDED_LENGTH).ok())
            }
            Self::AddCurve(side) => {
                let radius = situation.project.project.settings().minimum_radius();
                let radius = radius.unwrap_or(ADDED_RADIUS);
                addition(situation, |start| {
                    Curve::arc(start, radius, side, ADDED_TURN).ok()
                })
            }
            Self::Separate => Some(Edit::Separate(selection.objects().clone())),
            Self::Halve => {
                let (piece, point) = middle(situation)?;
                let is_loose = !matches!(piece.source, Source::Article(_));
                is_loose.then(|| Edit::Split {
                    piece: piece.id,
                    point: point.into(),
                    cutting: Cutting::LooseTrack,
                })
            }
            Self::Merge => {
                let [one, other] = editable_pair(situation)?;
                let [first, second] = [track.piece(one)?, track.piece(other)?];
                let can_merge = first.source == second.source && has_free_shape(first);
                let mut joints = track.connections_of(one);
                let joint = joints.find(|(_, end)| end.piece == other);
                joint.filter(|_| can_merge).map(|(end, _)| Edit::Merge(end))
            }
        }
    }
}

/// New track along the curve that begins at the free end of the selection, or below the plan while
/// no track is selected.
fn addition(situation: &Situation<'_>, curve: impl FnOnce(Pose) -> Option<Curve>) -> Option<Edit> {
    let (start, layer) = if has_track(situation) {
        free_end(situation)?
    } else {
        (
            clear_place(situation.project.project.track()),
            situation.layer?,
        )
    };
    Some(Edit::PlaceFree {
        curves: vec![curve(start)?],
        layer,
    })
}

/// Whether a piece of track is selected.
fn has_track(situation: &Situation<'_>) -> bool {
    let track = situation.project.project.track();
    let mut objects = situation.selection.objects().iter();
    objects.any(|id| track.piece(*id).is_some())
}

/// The last free end of the one selected piece, with its layer.
fn free_end(situation: &Situation<'_>) -> Option<(Pose, ObjectId)> {
    let piece = chosen_piece(situation)?;
    let track = situation.project.project.track();
    let (_, end) = track.open_ends_of(piece.id).last()?;
    Some((end, piece.layer))
}

/// A place below the whole plan where something new meets nothing.
pub(crate) fn clear_place(track: &TrackPlan) -> Pose {
    let bounds = track.objects().filter_map(Object::bounds);
    let bounds = bounds.reduce(Bounds::union);
    let place = bounds.map_or(DVec2::ZERO, |bounds| {
        bounds.least() - DVec2::Y * ADDED_LENGTH.millimetres()
    });
    Pose::new(place, Angle::ZERO)
}

/// The selected piece, if it is the only one and can be changed.
fn chosen_piece<'a>(situation: &Situation<'a>) -> Option<&'a Piece> {
    let mut objects = situation.selection.objects().iter();
    let (Some(piece), None) = (objects.next(), objects.next()) else {
        return None;
    };
    let track = situation.project.project.track();
    let piece = track.piece(*piece)?;
    track.is_editable(piece.id).then_some(&**piece)
}

/// The selected piece, if it has more than two ends.
pub(crate) fn chosen_turnout(situation: &Situation<'_>) -> Option<ObjectId> {
    let piece = chosen_piece(situation)?;
    (piece.endpoints().count() > 2).then_some(piece.id)
}

/// The two selected pieces, if they are the only ones and can be changed.
fn editable_pair(situation: &Situation<'_>) -> Option<[ObjectId; 2]> {
    let mut objects = situation.selection.objects().iter();
    let (Some(one), Some(other), None) = (objects.next(), objects.next(), objects.next()) else {
        return None;
    };
    let track = situation.project.project.track();
    situation
        .selection
        .is_editable(track)
        .then_some([*one, *other])
}

/// The nearest free ends of the two selected pieces.
fn free_pair(situation: &Situation<'_>) -> Option<[EndpointRef; 2]> {
    let [one, other] = editable_pair(situation)?;
    situation
        .project
        .project
        .track()
        .nearest_open_ends(one, other)
}

/// The selected piece and its middle, if it has one way that can be cut.
fn middle<'a>(situation: &Situation<'a>) -> Option<(&'a Piece, DVec2)> {
    let piece = chosen_piece(situation)?;
    piece.only_way()?;
    let [curve] = piece.curves().try_into().ok()?;
    let middle: Pose = Curve::pose_at(&curve, curve.length() * 0.5);
    Some((piece, middle.position))
}

const fn has_free_shape(piece: &Piece) -> bool {
    match piece.source {
        Source::Free | Source::Flex(_) => true,
        Source::Article(_) | Source::Cut(_) => false,
    }
}
