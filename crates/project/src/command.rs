// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What can be done to a Project.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::BedChange;
use spwk_track::api::BridgeKind;
use spwk_track::api::Cutting;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;
use spwk_track::api::NewPiece;
use spwk_track::api::Purpose;
use spwk_track::api::Refit;
use spwk_track::api::Refusal;

use crate::copied::Copied;
use crate::settings::ProjectSettings;

/// One edit of a Project, which is undone as one.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Command {
    /// Changes the settings of the Project.
    ChangeSettings(ProjectSettings),
    /// Places a piece of an article.
    PlaceArticle {
        /// The article.
        article: Arc<Article>,
        /// Where it goes.
        placement: Placement,
        /// The layer it goes on.
        layer: ObjectId,
    },
    /// Lays flex track.
    PlaceFlex {
        /// Its article.
        article: Arc<Article>,
        /// The way that it is bent to.
        curve: Curve,
        /// The layer it goes on.
        layer: ObjectId,
    },
    /// Places track of no article, one piece per curve.
    PlaceFree {
        /// The curves.
        curves: Vec<Curve>,
        /// The layer they go on.
        layer: ObjectId,
    },
    /// Places many pieces at once, as an import does.
    PlaceMany {
        /// The articles that the pieces use.
        articles: Vec<Arc<Article>>,
        /// The pieces.
        pieces: Vec<NewPiece>,
    },
    /// Places copies of objects, pieces joined as they were.
    Paste {
        /// The copies.
        copied: Copied,
        /// The movement that they follow from where they were copied.
        movement: Placement,
        /// The layer they go on.
        layer: ObjectId,
    },
    /// Adds a drawing object.
    Annotate {
        /// What it shows and where.
        shape: DrawingShape,
        /// The layer it goes on.
        layer: ObjectId,
    },
    /// Lets a drawing object show something else.
    Redraw {
        /// The object.
        object: ObjectId,
        /// What it shows and where.
        shape: DrawingShape,
    },
    /// Lets a drawing object stand for something else.
    SetPurpose {
        /// The object.
        object: ObjectId,
        /// What it stands for.
        purpose: Purpose,
    },
    /// Puts the figures of groups in the place of the groups.
    Ungroup(BTreeSet<ObjectId>),
    /// Adds a file to a note.
    Attach {
        /// The note.
        note: ObjectId,
        /// The file.
        attachment: Attachment,
    },
    /// Takes objects away.
    Remove(BTreeSet<ObjectId>),
    /// Moves and turns objects together.
    Move {
        /// The pieces.
        pieces: BTreeSet<ObjectId>,
        /// The movement of the plan that they follow.
        movement: Placement,
    },
    /// Moves and turns groups of objects, each by a movement of its own.
    Arrange(Vec<(BTreeSet<ObjectId>, Placement)>),
    /// Mirrors objects together.
    Mirror {
        /// The pieces.
        pieces: BTreeSet<ObjectId>,
        /// The mirroring movement of the plan that they follow.
        movement: Placement,
        /// The articles that take the place of those that are not their own mirror image.
        counterparts: BTreeMap<ArticleId, Arc<Article>>,
    },
    /// Joins two endpoints that meet.
    Connect(EndpointRef, EndpointRef),
    /// Parts the two endpoints that are joined here.
    Disconnect(EndpointRef),
    /// Insulates the joint at an endpoint, or makes it conduct, as seen from there.
    Insulate(EndpointRef, Insulation),
    /// Sets the height of an endpoint and of the one joined to it, or leaves it to the track around.
    SetHeight(EndpointRef, Option<Length>),
    /// Changes one property of what track lies on.
    ChangeBed {
        /// The pieces.
        pieces: BTreeSet<ObjectId>,
        /// The property with its new value.
        change: BedChange,
    },
    /// Parts pieces from each other and from all others.
    Separate(BTreeSet<ObjectId>),
    /// Closes the gap between two endpoints with free track, no tighter than the settings allow.
    Bridge {
        /// The endpoints.
        ends: [EndpointRef; 2],
        /// How the track leads from one to the other.
        kind: BridgeKind,
    },
    /// Cuts a piece at the place nearest to a point in millimetres.
    Split {
        /// The piece.
        piece: ObjectId,
        /// The point.
        point: (f64, f64),
        /// Which track the cut may go through.
        cutting: Cutting,
    },
    /// Makes one piece of the two that are joined here.
    Merge(EndpointRef),
    /// Lays free or flex track along other curves of the plan.
    Reshape {
        /// The piece.
        piece: ObjectId,
        /// The curves, each of which begins where the one before ends.
        curves: Vec<Curve>,
    },
    /// Lays a part of a line anew.
    Refit(Refit),
    /// Gives two joined pieces an easement of this length, or none if it is zero.
    Ease {
        /// The two pieces, the easement between two or all three.
        pieces: BTreeSet<ObjectId>,
        /// The length of the easement.
        length: Length,
    },
    /// Locks objects or releases them.
    SetLocked {
        /// The pieces.
        pieces: BTreeSet<ObjectId>,
        /// Whether they are locked afterwards.
        is_locked: bool,
    },
    /// Moves objects to another layer.
    MoveToLayer {
        /// The pieces.
        pieces: BTreeSet<ObjectId>,
        /// The layer.
        layer: ObjectId,
    },
    /// Gives the pieces of articles that the Project uses the version of them that is here.
    UpdateArticles(Vec<Arc<Article>>),
    /// Adds a layer with this name.
    AddLayer(String),
    /// Changes a layer.
    ChangeLayer(Layer),
    /// Takes an empty layer away.
    RemoveLayer(ObjectId),
}

/// Why a command changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CommandError {
    /// The track plan refuses it.
    #[error(transparent)]
    Track(#[from] Refusal),
    /// The Project uses the article in another version.
    #[error("the Project uses the article in another version")]
    OtherVersion,
    /// The Project does not hold the content of a file that a note names.
    #[error("a note names a file that the Project does not hold")]
    UnknownFile,
    /// The Project would hold more or larger files than its own file can.
    #[error("the Project cannot hold so many or so large files")]
    TooManyFiles,
}
