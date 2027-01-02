// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The places on the track that a dimension line follows, in the part `track`.

use serde::Serialize;
use spwk_catalogue::api::EndpointIndex;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Point;
use spwk_format_article::api::point;
use spwk_format_article::api::vector;
use spwk_format_article::deserialize_tagged;
use spwk_track::api::Anchor;
use spwk_track::api::AnchorPlace;

use crate::parts::id::Id;

/// A place on a piece, which moves with it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum AnchorValue {
    /// An endpoint.
    End {
        /// The piece.
        piece: Id,
        /// The place of the endpoint in the list of its geometry, from 0.
        endpoint: u32,
    },
    /// Another point on the track.
    Within {
        /// The piece.
        piece: Id,
        /// The point about the origin of the piece, before its placement.
        at_mm: Point,
    },
}

deserialize_tagged! {
    AnchorValue by kind {
        piece: Id,
        endpoint: u32,
        at_mm: Point,
    }
    End { piece, endpoint }
    Within { piece, at_mm }
}

impl From<Anchor> for AnchorValue {
    fn from(anchor: Anchor) -> Self {
        let piece = anchor.piece.into();
        match anchor.place {
            // No article has so many endpoints that the number would not fit.
            AnchorPlace::End(index) => Self::End {
                piece,
                endpoint: u32::try_from(index.0).unwrap_or(u32::MAX),
            },
            AnchorPlace::Within(at) => Self::Within {
                piece,
                at_mm: point(at),
            },
        }
    }
}

impl TryFrom<AnchorValue> for Anchor {
    type Error = Invalid;

    fn try_from(anchor: AnchorValue) -> Result<Self, Invalid> {
        let (piece, place) = match anchor {
            AnchorValue::End { piece, endpoint } => {
                let index = usize::try_from(endpoint).or(Err(Invalid))?;
                (piece, AnchorPlace::End(EndpointIndex(index)))
            }
            AnchorValue::Within { piece, at_mm } => (piece, AnchorPlace::Within(vector(at_mm))),
        };
        Ok(Self {
            piece: piece.try_into()?,
            place,
        })
    }
}
