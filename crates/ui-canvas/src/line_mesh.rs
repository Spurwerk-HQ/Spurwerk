// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lines as triangles that keep their width at every zoom (04 §7.2).
//!
//! A vertex holds its point on the line and the normal there, so that the shader sets the width.

use glam::DVec2;
use lyon::math::Point;
use lyon::math::point;
use lyon::path::Path;
use lyon::tessellation::BuffersBuilder;
use lyon::tessellation::Side;
use lyon::tessellation::StrokeOptions;
use lyon::tessellation::StrokeTessellator;
use lyon::tessellation::StrokeVertex;
use lyon::tessellation::StrokeVertexConstructor;
use lyon::tessellation::VertexBuffers;

use crate::bytes::Bytes;

/// The bytes of a vertex: point, normal, side, both half widths and colour.
pub(crate) const VERTEX_BYTES: u64 = 32;
/// How far the triangles of a line may leave it, in millimetres; the lines come as points already.
const TOLERANCE: f32 = 0.1;

/// How a line looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LineStyle {
    /// Half the width on the layout in millimetres.
    pub(crate) half_width: f32,
    /// The least half width on the screen in points.
    pub(crate) least_half_width: f32,
    /// Red, green, blue and opacity in sRGB.
    pub(crate) colour: [u8; 4],
}

/// The triangles of some lines as the graphics device reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LineMesh {
    pub(crate) vertices: Bytes,
    pub(crate) indices: Vec<u32>,
}

impl LineMesh {
    /// The size of the buffer for the indices in bytes.
    pub(crate) const fn index_bytes(&self) -> usize {
        self.indices.len() * size_of::<u32>()
    }

    /// Adds the triangles of `other`.
    pub(crate) fn append(&mut self, other: &Self) {
        let held = u64::try_from(self.vertices.len()).unwrap_or(u64::MAX) / VERTEX_BYTES;
        // Lines beyond the last vertex that an index can name are left out.
        let Ok(held) = u32::try_from(held) else {
            return;
        };
        self.vertices.append(&other.vertices);
        let indices = other.indices.iter();
        self.indices
            .extend(indices.map(|index| index.saturating_add(held)));
    }
}

/// Turns lines into triangles.
pub(crate) struct LineMesher {
    tessellator: StrokeTessellator,
    /// The point that the vertices are relative to.
    origin: DVec2,
    buffers: VertexBuffers<Vertex, u32>,
}

#[derive(Clone, Copy, Debug)]
struct Vertex {
    at: [f32; 2],
    normal: [f32; 2],
    /// 1 on the one edge of the line and -1 on the other.
    side: f32,
    style: LineStyle,
}

impl StrokeVertexConstructor<Vertex> for LineStyle {
    fn new_vertex(&mut self, vertex: StrokeVertex<'_, '_>) -> Vertex {
        Vertex {
            at: vertex.position_on_path().to_array(),
            normal: vertex.normal().to_array(),
            side: match vertex.side() {
                Side::Positive => 1.0,
                Side::Negative => -1.0,
            },
            style: *self,
        }
    }
}

impl LineMesher {
    pub(crate) fn new(origin: DVec2) -> Self {
        Self {
            tessellator: StrokeTessellator::new(),
            origin,
            buffers: VertexBuffers::new(),
        }
    }

    /// Adds the line through `points`; fewer than two make none.
    pub(crate) fn add(&mut self, points: &[DVec2], style: LineStyle) {
        let [first, rest @ ..] = points else {
            return;
        };
        if rest.is_empty() {
            return;
        }
        let mut path = Path::builder();
        path.begin(self.near(*first));
        for point in rest {
            path.line_to(self.near(*point));
        }
        path.end(false);
        let options = StrokeOptions::tolerance(TOLERANCE);
        let mut output = BuffersBuilder::new(&mut self.buffers, style);
        // Only a line with more vertices than an index can name fails, and it is left out then.
        let _tessellated = self
            .tessellator
            .tessellate_path(&path.build(), &options, &mut output);
    }

    fn near(&self, at: DVec2) -> Point {
        let near = (at - self.origin).as_vec2();
        point(near.x, near.y)
    }

    pub(crate) fn finish(self) -> LineMesh {
        let mut mesh = LineMesh::default();
        for vertex in &self.buffers.vertices {
            let [x, y] = vertex.at;
            let [right, up] = vertex.normal;
            let widths = [vertex.style.half_width, vertex.style.least_half_width];
            for value in [x, y, right, up, vertex.side].into_iter().chain(widths) {
                mesh.vertices.push(value);
            }
            mesh.vertices.push_colour(vertex.style.colour);
        }
        mesh.indices = self.buffers.indices;
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLE: LineStyle = LineStyle {
        half_width: 0.5,
        least_half_width: 1.0,
        colour: [1, 2, 3, 255],
    };

    #[test]
    fn a_line_is_two_triangles_about_its_points() {
        let mut mesher = LineMesher::new(DVec2::new(1_000_000.0, 0.0));
        let start = DVec2::new(1_000_000.25, 5.0);
        mesher.add(&[start, start + DVec2::new(100.0, 0.0)], STYLE);
        let vertices = mesher.buffers.vertices.clone();
        assert_eq!(vertices.len(), 4);
        for vertex in &vertices {
            let [x, y] = vertex.at;
            assert!((x - 0.25).abs() < 1e-6 || (x - 100.25).abs() < 1e-6, "{x}");
            assert!((y - 5.0).abs() < 1e-6, "{y}");
            assert!((vertex.normal[1].abs() - 1.0).abs() < 1e-6);
        }
        assert!(vertices.iter().map(|vertex| vertex.side).sum::<f32>().abs() < 1e-6);
        let mesh = mesher.finish();
        assert_eq!(mesh.indices.len(), 6);
        assert_eq!(u64::try_from(mesh.vertices.len()), Ok(4 * VERTEX_BYTES));
    }

    #[test]
    fn joined_lines_keep_their_triangles() {
        let line = |y: f64| {
            let mut mesher = LineMesher::new(DVec2::ZERO);
            mesher.add(&[DVec2::new(0.0, y), DVec2::new(100.0, y)], STYLE);
            mesher
        };
        let mut both = line(0.0);
        both.add(&[DVec2::new(0.0, 5.0), DVec2::new(100.0, 5.0)], STYLE);
        let mut joined = line(0.0).finish();
        joined.append(&line(5.0).finish());
        assert_eq!(joined, both.finish());
    }

    #[test]
    fn a_single_point_is_no_line() {
        let mut mesher = LineMesher::new(DVec2::ZERO);
        mesher.add(&[], STYLE);
        mesher.add(&[DVec2::ZERO], STYLE);
        assert_eq!(mesher.finish(), LineMesh::default());
    }
}
