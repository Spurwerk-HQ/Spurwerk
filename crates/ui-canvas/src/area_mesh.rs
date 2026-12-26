// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Filled areas of any form as triangles.

use eframe::egui::Color32;
use eframe::egui::Mesh;
use eframe::egui::Pos2;
use eframe::egui::Shape;
use glam::DVec2;
use lyon::math::point;
use lyon::path::Path;
use lyon::tessellation::BuffersBuilder;
use lyon::tessellation::FillOptions;
use lyon::tessellation::FillTessellator;
use lyon::tessellation::FillVertex;
use lyon::tessellation::VertexBuffers;

/// How far the triangles may leave the edge, in millimetres; the edge comes as points already.
const TOLERANCE: f32 = 0.1;

/// The area within a closed line. Where the line crosses itself, everything within is filled.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AreaMesh {
    points: Vec<DVec2>,
    /// The places of the corners of the triangles among the points.
    corners: Vec<u32>,
}

impl AreaMesh {
    /// The area within `edge`, which a line from its last point closes. It is empty if the edge
    /// holds none.
    #[must_use]
    pub fn within(edge: &[DVec2]) -> Self {
        let [origin, rest @ ..] = edge else {
            return Self::default();
        };
        let near = |at: DVec2| {
            let near = (at - *origin).as_vec2();
            point(near.x, near.y)
        };
        let mut path = Path::builder();
        path.begin(near(*origin));
        for corner in rest {
            path.line_to(near(*corner));
        }
        path.end(true);
        let mut buffers = VertexBuffers::new();
        let vertex = |vertex: FillVertex<'_>| {
            let [x, y] = vertex.position().to_array().map(f64::from);
            *origin + DVec2::from_array([x, y])
        };
        let mut output = BuffersBuilder::new(&mut buffers, vertex);
        let options = FillOptions::non_zero().with_tolerance(TOLERANCE);
        let filled = FillTessellator::new().tessellate_path(&path.build(), &options, &mut output);
        match filled {
            Ok(()) => Self {
                points: buffers.vertices,
                corners: buffers.indices,
            },
            // Only an edge with more corners than an index can name fails.
            Err(_too_large) => Self::default(),
        }
    }

    /// The area in `colour`, with each point where `place` puts it.
    pub fn shape(&self, colour: Color32, place: impl Fn(DVec2) -> Pos2) -> Shape {
        let mut mesh = Mesh::default();
        for point in &self.points {
            mesh.colored_vertex(place(*point), colour);
        }
        mesh.indices.clone_from(&self.corners);
        Shape::mesh(mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(edge: &[(f64, f64)]) -> f64 {
        let edge: Vec<_> = edge.iter().map(|point| DVec2::from(*point)).collect();
        let mesh = AreaMesh::within(&edge);
        let triangles = mesh.corners.as_chunks::<3>().0.iter().map(|corners| {
            let [a, b, c] = [0, 1, 2].map(|corner| mesh.points[corners[corner] as usize]);
            (b - a).perp_dot(c - a).abs() / 2.0
        });
        triangles.sum()
    }

    #[test]
    fn an_area_may_have_a_corner_that_points_inwards() {
        let far = 1e6;
        let edge = [
            (far, 0.0),
            (far + 40.0, 0.0),
            (far + 40.0, 30.0),
            (far + 20.0, 10.0),
            (far, 30.0),
        ];
        assert!((size(&edge) - 800.0).abs() < 0.1);
    }

    #[test]
    fn a_line_without_an_area_fills_nothing() {
        for edge in [&[][..], &[(1.0, 1.0)], &[(0.0, 0.0), (5.0, 0.0)]] {
            assert!(size(edge) < 1e-9, "{edge:?}");
        }
    }
}
