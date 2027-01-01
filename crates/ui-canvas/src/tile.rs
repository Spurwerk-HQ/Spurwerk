// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The triangles of the track in one square of the plan.

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_shared_kernel::api::Length;

use crate::piece_mesh::PieceMesh;

/// The length of an edge of a tile in millimetres.
const EDGE: f64 = 500.0;
/// The size in bytes beyond which no further piece goes into a buffer. Every device takes buffers of
/// 256 MiB.
const FULL_BUFFER: usize = 64 << 20;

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
    /// The triangles in parts, of which each buffer is small enough for the graphics device.
    pub(crate) track: Vec<PieceMesh>,
}

impl TileMesh {
    /// The triangles of `pieces`, each with its gauge; all of them lie in `bounds`.
    pub(crate) fn new<'a>(
        key: TileKey,
        bounds: Bounds,
        pieces: impl Iterator<Item = (&'a PieceMesh, Option<Length>)>,
    ) -> Self {
        Self::in_parts(key, bounds, pieces, FULL_BUFFER)
    }

    /// The same tile, whose buffers take no further piece once one holds `full` bytes.
    fn in_parts<'a>(
        key: TileKey,
        bounds: Bounds,
        pieces: impl Iterator<Item = (&'a PieceMesh, Option<Length>)>,
        full: usize,
    ) -> Self {
        let mut track = Vec::new();
        let mut part = PieceMesh::default();
        let mut least: Option<Length> = None;
        for (piece, gauge) in pieces {
            if part.largest_buffer() >= full {
                track.push(std::mem::take(&mut part));
            }
            part.append(piece);
            let gauges = least.into_iter().chain(gauge);
            least = gauges.min_by(Length::total_cmp);
        }
        track.push(part);
        Self {
            origin: key.origin(),
            bounds,
            gauge: least,
            track,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line_mesh::LineMesher;
    use crate::line_mesh::LineStyle;
    use crate::line_mesh::VERTEX_BYTES;

    #[test]
    fn a_full_buffer_takes_no_further_piece() {
        let style = LineStyle {
            half_width: 0.5,
            least_half_width: 1.0,
            colour: [255; 4],
        };
        let mut rails = LineMesher::new(DVec2::ZERO);
        rails.add(&[DVec2::ZERO, DVec2::X], style);
        let piece = PieceMesh {
            rails: rails.finish(),
            ..PieceMesh::default()
        };
        let pieces = std::iter::repeat_n((&piece, None), 5);
        let key = TileKey::at(DVec2::ZERO);
        // A piece has four vertices.
        let two = 8 * usize::try_from(VERTEX_BYTES).unwrap();
        let tile = TileMesh::in_parts(key, Bounds::at(DVec2::ZERO), pieces, two);
        let sizes: Vec<_> = tile.track.iter().map(PieceMesh::largest_buffer).collect();
        assert_eq!(sizes, [two, two, two / 2]);
    }
}
