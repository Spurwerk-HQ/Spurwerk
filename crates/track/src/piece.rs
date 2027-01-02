// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track pieces and their connections.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::track_bed::TrackBed;

/// What a track piece is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// An article in its fixed shape.
    Article(ArticleId),
    /// Flex track of this article, bent and cut on the layout.
    Flex(ArticleId),
    /// A part of this article, which was cut from it and else keeps its shape.
    Cut(ArticleId),
    /// Track of no article.
    Free,
}

impl Source {
    /// The article, unless the track is free.
    #[must_use]
    pub const fn article(self) -> Option<ArticleId> {
        match self {
            Self::Article(article) | Self::Flex(article) | Self::Cut(article) => Some(article),
            Self::Free => None,
        }
    }
}

/// What the file of another program says about a piece of track that was imported from it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImportedAs {
    /// The program that wrote the file.
    pub tool: String,
    /// The brand, or an empty text.
    pub brand: String,
    /// The article number, or an empty text.
    pub number: String,
    /// The name, or an empty text.
    pub name: String,
}

impl ImportedAs {
    /// The brand, the number and the name, as far as the file says them.
    #[must_use]
    pub fn title(&self) -> String {
        let words = [&self.brand, &self.number, &self.name];
        let words = words.map(|word| word.trim()).into_iter();
        let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
        words.join(" ")
    }
}

/// One placed piece of track.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The ID of the piece.
    pub id: ObjectId,
    /// What it is made of.
    pub source: Source,
    /// Its shape about its own origin, or `None` while its article is missing.
    pub geometry: Option<Arc<TrackGeometry>>,
    /// Where it lies.
    pub placement: Placement,
    /// The layer it lies on.
    pub layer: ObjectId,
    /// Whether the piece is locked against changes.
    pub is_locked: bool,
    /// The heights of its endpoints that the user set. A joint has them at both of its ends.
    pub heights: BTreeMap<EndpointIndex, Length>,
    /// What it lies on and what covers it.
    pub bed: TrackBed,
    /// What a file it was imported from says about it, while it has no article.
    pub imported_as: Option<Arc<ImportedAs>>,
}

impl Piece {
    /// The endpoints on the layout, looking away from the piece.
    pub fn endpoints(&self) -> impl Iterator<Item = (EndpointIndex, Pose)> {
        let endpoints = self
            .geometry
            .as_deref()
            .map_or(&[][..], TrackGeometry::endpoints);
        endpoints
            .iter()
            .enumerate()
            .map(|(index, pose)| (EndpointIndex(index), self.placement.pose(*pose)))
    }

    /// An endpoint on the layout.
    #[must_use]
    pub fn endpoint(&self, index: EndpointIndex) -> Option<Pose> {
        self.geometry
            .as_deref()?
            .endpoint(index)
            .map(|pose| self.placement.pose(pose))
    }

    /// Where the piece begins: its first endpoint, looking into the piece, or its origin while its
    /// shape is not known.
    #[must_use]
    pub fn start(&self) -> Pose {
        let origin = Pose::new(self.placement.offset(), self.placement.rotation());
        let first = self.endpoint(EndpointIndex(0));
        first.map_or(origin, Pose::reversed)
    }

    /// The length of the longest way through the piece.
    #[must_use]
    pub fn length(&self) -> Length {
        let geometry = self.geometry.as_deref();
        geometry.map_or(Length::ZERO, TrackGeometry::length)
    }

    /// How many curves the ways of the piece have, as far as its shape is known.
    pub(crate) fn curve_count(&self) -> usize {
        self.geometry
            .as_deref()
            .map_or(0, TrackGeometry::curve_count)
    }

    /// The way through the piece, unless it has several.
    #[must_use]
    pub fn only_way(&self) -> Option<&Route> {
        let mut ways = self.geometry.as_deref()?.routes();
        let way = ways.next()?;
        ways.next().is_none().then_some(way)
    }

    /// Whether the piece can take another shape: free or flex track between two ends.
    #[must_use]
    pub fn has_free_shape(&self) -> bool {
        matches!(self.source, Source::Free | Source::Flex(_)) && self.is_plain()
    }

    /// Gives the piece another shape. The heights of ends that it no longer has go.
    pub(crate) fn take_shape(&mut self, geometry: Arc<TrackGeometry>) {
        self.heights
            .retain(|end, _| geometry.endpoint(*end).is_some());
        self.geometry = Some(geometry);
    }

    /// Whether one way joins two ends of the piece.
    pub(crate) fn is_plain(&self) -> bool {
        let way = self.only_way().map(|way| (way.from(), way.to()));
        matches!(way, Some((Some(_), Some(_))))
    }

    /// Whether a file can hold the piece: its placement and a shape of its own lie within reach.
    pub(crate) fn is_within_reach(&self) -> bool {
        let shape = self.geometry.as_deref();
        let own = shape.filter(|_| !matches!(self.source, Source::Article(_)));
        self.placement.is_within_reach() && own.is_none_or(TrackGeometry::is_within_reach)
    }

    /// Every curve of the piece on the layout.
    #[must_use]
    pub fn curves(&self) -> Vec<Curve> {
        self.geometry.as_deref().map_or_else(Vec::new, |geometry| {
            geometry
                .curves()
                .iter()
                .map(|curve| curve.placed(self.placement))
                .collect()
        })
    }
}

/// An endpoint of a piece of the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EndpointRef {
    /// The piece.
    pub piece: ObjectId,
    /// The endpoint of the piece.
    pub index: EndpointIndex,
}
