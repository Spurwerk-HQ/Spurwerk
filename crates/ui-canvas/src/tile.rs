// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The triangles of the track in one square of the plan.

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_shared_kernel::api::Length;

use crate::piece_mesh::PieceMesh;

/// The length of an edge of a tile in millimetres.
const EDGE: f64 = 500.0;

/// The place of a tile in the grid of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TileKey(i64, i64);

impl TileKey {
    /// The tile that holds `point`.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "A place beyond the range of the grid falls into its last tile."
    )]
    pub(crate) fn at(point: DVec2) -> Self {
        let place = (point / EDGE).floor();
        Self(place.x as i64, place.y as i64)
    }

    /// The lower left corner in millimetres.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Any point near the tile serves as the origin of its vertices."
    )]
    pub(crate) fn origin(self) -> DVec2 {
        DVec2::new(self.0 as f64, self.1 as f64) * EDGE
    }
}

/// What the graphics device draws of one tile, relative to `origin`.
#[derive(Clone, Debug)]
pub(crate) struct TileMesh {
    pub(crate) origin: DVec2,
    /// The extent of everything in the tile, which can reach beyond its square.
    pub(crate) bounds: Bounds,
    /// The smallest gauge in the tile, or `None` if no piece has one.
    pub(crate) gauge: Option<Length>,
    pub(crate) track: PieceMesh,
}

impl TileMesh {
    /// The triangles of `pieces`, each with its gauge; all of them lie in `bounds`.
    pub(crate) fn new<'a>(
        key: TileKey,
        bounds: Bounds,
        pieces: impl Iterator<Item = (&'a PieceMesh, Option<Length>)>,
    ) -> Self {
        let mut track = PieceMesh::default();
        let mut least: Option<Length> = None;
        for (piece, gauge) in pieces {
            track.append(piece);
            let gauges = least.into_iter().chain(gauge);
            least = gauges.min_by(Length::total_cmp);
        }
        Self {
            origin: key.origin(),
            bounds,
            gauge: least,
            track,
        }
    }
}
