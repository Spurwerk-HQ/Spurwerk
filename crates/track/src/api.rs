// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::beside::Beside;
pub use crate::clipping::Clipping;
pub use crate::closing::Bridge;
pub use crate::closing::BridgeKind;
pub use crate::closing::ClosingMove;
pub use crate::connecting::Tolerance;
pub use crate::connection::Connection;
pub use crate::connection::Insulation;
pub use crate::cutting::Cutting;
pub use crate::drawing::DrawnTrack;
pub use crate::drawing::Undrawn;
pub use crate::drawing_object::Dimension;
pub use crate::drawing_object::DrawingObject;
pub use crate::drawing_object::DrawingShape;
pub use crate::drawing_object::Frame;
pub use crate::drawing_object::Label;
pub use crate::easing::EasedJoint;
pub use crate::easing::EasementPreset;
pub use crate::edit::Change;
pub use crate::edit::Edit;
pub use crate::exchanging::ArticleShapes;
pub use crate::layer::Colour;
pub use crate::layer::Layer;
pub use crate::lengthening::Lengthening;
pub use crate::mirroring::Counterpart;
pub use crate::note::Alternative;
pub use crate::note::Note;
pub use crate::note::NoteFile;
pub use crate::object::Object;
pub use crate::passage::Passage;
pub use crate::piece::EndpointRef;
pub use crate::piece::Piece;
pub use crate::piece::Source;
pub use crate::placing::NewPiece;
pub use crate::plan::TrackPlan;
pub use crate::refit::Refit;
pub use crate::refusal::Refusal;
pub use crate::sliding::Slide;
pub use crate::snapping::MovementSnap;
pub use crate::snapping::Snap;
pub use crate::stock::Stock;
pub use crate::topology::Journey;
