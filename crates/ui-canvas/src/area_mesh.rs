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
use lyon::tessellation::FillGeometryBuilder;
use lyon::tessellation::FillOptions;
use lyon::tessellation::FillTessellator;
use lyon::tessellation::FillVertex;
use lyon::tessellation::GeometryBuilder;
use lyon::tessellation::GeometryBuilderError;
use lyon::tessellation::VertexId;

/// How far the triangles may leave the edge, in millimetres; the edge comes as points already.
const TOLERANCE: f32 = 0.1;
/// The most points of the triangles of an area. A line that crosses itself often has far more crossings
/// than points.
const MOST_POINTS: usize = 20_000;

/// The area within a closed line. Where the line crosses itself, everything within is filled.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AreaMesh {
    points: Vec<DVec2>,
    /// The places of the corners of the triangles among the points.
    corners: Vec<u32>,
}

/// The triangles of an area while they are found.
struct Filling {
    origin: DVec2,
    mesh: AreaMesh,
}

impl AreaMesh {
    /// The most points of an edge whose area is filled.
    pub const MOST_CORNERS: usize = 5_000;

    /// The area within `edge`, which a line from its last point closes. It is empty if the edge
    /// holds none, has more than [`Self::MOST_CORNERS`] points or crosses itself too often.
    #[must_use]
    pub fn within(edge: &[DVec2]) -> Self {
        let [origin, rest @ ..] = edge else {
            return Self::default();
        };
        if edge.len() > Self::MOST_CORNERS {
            return Self::default();
        }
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
        let mut filling = Filling {
            origin: *origin,
            mesh: Self::default(),
        };
        let options = FillOptions::non_zero().with_tolerance(TOLERANCE);
        let filled = FillTessellator::new().tessellate_path(&path.build(), &options, &mut filling);
        match filled {
            Ok(()) => filling.mesh,
            Err(_too_many_points) => Self::default(),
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

impl GeometryBuilder for Filling {
    fn add_triangle(&mut self, a: VertexId, b: VertexId, c: VertexId) {
        self.mesh.corners.extend([a, b, c].map(u32::from));
    }
}

impl FillGeometryBuilder for Filling {
    fn add_fill_vertex(
        &mut self,
        vertex: FillVertex<'_>,
    ) -> Result<VertexId, GeometryBuilderError> {
        let points = &mut self.mesh.points;
        if points.len() == MOST_POINTS {
            return Err(GeometryBuilderError::TooManyVertices);
        }
        let id = VertexId::from_usize(points.len());
        let [x, y] = vertex.position().to_array().map(f64::from);
        points.push(self.origin + DVec2::from_array([x, y]));
        Ok(id)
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

    #[test]
    fn an_edge_that_crosses_itself_too_often_fills_nothing() {
        // One zigzag over another, each with this many points.
        let half = 200;
        let places = (0..half).map(f64::from);
        let side = |place: f64| if place % 2.0 == 0.0 { 0.0 } else { 200.0 };
        let down = places.clone().map(|place| (place, side(place)));
        let across = places.map(|place| (side(place), f64::from(half) - place));
        let edge: Vec<_> = down.chain(across).map(DVec2::from).collect();
        assert_eq!(AreaMesh::within(&edge), AreaMesh::default());
    }
}
