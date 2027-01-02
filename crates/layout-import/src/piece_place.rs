// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where an imported piece lies, and its shape about its own origin.

use std::sync::Arc;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_track::api::Source;

use crate::article_fit::ArticleFit;
use crate::derived_ways;
use crate::matcher::Recognition;
use crate::storable::Storable;

/// The parts of a placed piece; `None` if no track can join its ends or it reaches further than a
/// plan does.
pub(crate) fn place(
    piece: &ImportedPiece,
    recognition: Recognition,
    fit: Option<(ArticleFit, Arc<TrackGeometry>)>,
    storable: &mut Storable,
) -> Option<(Source, Arc<TrackGeometry>, Placement, Vec<EndpointIndex>)> {
    if let (Recognition::Article(article), Some((fit, geometry))) = (recognition, fit) {
        let placed = (Source::Article(article), geometry, fit.placement, fit.ends);
        return fit.placement.is_within_reach().then_some(placed);
    }
    let geometry = match &piece.shape {
        ImportedShape::Ways(geometry) => storable.geometry(piece.line, geometry)?,
        ImportedShape::Ends(ends) | ImportedShape::SomeEnds { known: ends, .. } => {
            derived_ways::geometry(ends)?
        }
    };
    // The piece begins at its own origin, as every other piece of free track does.
    let first = geometry.endpoints().first().copied();
    let start = first.map_or_else(Pose::default, Pose::reversed);
    let placement = Placement::aligning(Pose::default(), start);
    let geometry = geometry.placed(placement.inverse());
    let ends = (0..geometry.endpoints().len()).map(EndpointIndex).collect();
    // About its own origin a piece can reach further than about that of the layout.
    (placement.is_within_reach() && geometry.is_within_reach()).then_some((
        Source::Free,
        Arc::new(geometry),
        placement,
        ends,
    ))
}
