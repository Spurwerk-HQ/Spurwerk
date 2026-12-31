// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan as it is drawn and searched, kept from frame to frame.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DVec2;
use rstar::AABB;
use rstar::RTree;
use rstar::primitives::GeomWithData;
use rstar::primitives::Rectangle;
use spwk_geometry::api::Bounds;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Piece;
use spwk_track::api::Support;
use spwk_track::api::TrackPlan;
use spwk_track::api::TrackPoint;

use crate::annotations::Annotation;
use crate::annotations::Annotations;
use crate::keyboard::Direction;
use crate::look::DrawnPiece;
use crate::look::Input;
use crate::look::Look;
use crate::piece_mesh;
use crate::piece_mesh::PieceMesh;
use crate::placeholders::Placeholder;
use crate::placeholders::Placeholders;
use crate::tile::TileKey;
use crate::tile::TileMesh;

/// Half the width of track of an unknown gauge, in millimetres.
const HALF_WIDTH: f64 = 5.0;

type Entry = GeomWithData<Rectangle<[f64; 2]>, ObjectId>;

/// The seen objects with their places, and the triangles of the pieces.
#[derive(Debug, Default)]
pub(crate) struct DrawnPlan {
    look: Look,
    pieces: BTreeMap<ObjectId, Placed>,
    tiles: BTreeMap<TileKey, Tile>,
    index: RTree<Entry>,
    annotations: Annotations,
    placeholders: Placeholders,
    /// The Project that all of this shows.
    shown: Option<Arc<Project>>,
}

/// A piece where it is drawn.
#[derive(Debug)]
pub(crate) struct Placed {
    pub(crate) drawn: DrawnPiece,
    /// The extent with the sleepers.
    pub(crate) bounds: Bounds,
    tile: TileKey,
    mesh: Arc<PieceMesh>,
}

#[derive(Debug, Default)]
struct Tile {
    pieces: BTreeSet<ObjectId>,
    mesh: Option<Arc<TileMesh>>,
}

impl Placed {
    /// Half the width with the sleepers, in millimetres.
    pub(crate) fn half_width(&self) -> f64 {
        half_width(self.drawn.gauge, self.drawn.piece.bed.support)
    }

    /// Half the distance between the rails in millimetres, 0 if it is not known.
    pub(crate) fn half_gauge(&self) -> f64 {
        let gauge = self.drawn.gauge;
        gauge.map_or(0.0, |gauge| gauge.millimetres() / 2.0)
    }

    fn takes_input(&self) -> bool {
        self.drawn.input == Input::Taken
    }
}

/// Half the width of track with its sleepers, in millimetres.
pub(crate) fn half_width(gauge: Option<Length>, support: Support) -> f64 {
    gauge.map_or(HALF_WIDTH, |gauge| {
        piece_mesh::half_width(gauge.millimetres(), support)
    })
}

impl DrawnPlan {
    /// Half the width of new track with its sleepers, in millimetres.
    pub(crate) fn new_half_width(&self) -> f64 {
        half_width(self.look.new_gauge(), Support::Ground)
    }

    /// Follows `project` with the least work: only changed pieces become triangles again, and only
    /// their tiles are put together again.
    pub(crate) fn update(&mut self, project: &Arc<Project>, look: Look) {
        let is_shown = self.shown.as_ref();
        if self.look == look && is_shown.is_some_and(|shown| Arc::ptr_eq(shown, project)) {
            return;
        }
        if self.look != look {
            *self = Self {
                look,
                ..Self::default()
            };
        }
        let mut changed = BTreeSet::new();
        let track = project.track();
        let gone: Vec<_> = self
            .pieces
            .iter()
            .filter(|(id, placed)| {
                let piece = track.piece(**id);
                !piece.is_some_and(|piece| Arc::ptr_eq(piece, &placed.drawn.piece))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in gone {
            changed.extend(self.take_out(id));
        }
        for piece in track.pieces() {
            if !self.pieces.contains_key(&piece.id) {
                changed.extend(self.put_in(project, piece));
            }
        }
        for key in changed {
            self.draw(key);
        }
        self.annotations = Annotations::of(track, &self.look);
        self.placeholders = Placeholders::of(track, &self.look);
        self.shown = Some(Arc::clone(project));
    }

    fn take_out(&mut self, id: ObjectId) -> Option<TileKey> {
        let placed = self.pieces.remove(&id)?;
        self.index.remove(&entry(id, placed.bounds));
        let tile = self.tiles.get_mut(&placed.tile)?;
        tile.pieces.remove(&id);
        Some(placed.tile)
    }

    /// Adds a piece, unless its layer is hidden or its shape is missing.
    fn put_in(&mut self, project: &Project, piece: &Arc<Piece>) -> Option<TileKey> {
        let (colour, input) = self.look.of_layer(piece.layer)?;
        let gauge = self.look.gauge(project, piece);
        let half_width = half_width(gauge, piece.bed.support);
        let curves = piece.curves();
        let bounds = curves.iter().map(spwk_geometry::api::Curve::bounds);
        let bounds = bounds.reduce(Bounds::union)?.grown(half_width);
        let tile = TileKey::at(bounds.centre());
        self.index.insert(entry(piece.id, bounds));
        self.tiles.entry(tile).or_default().pieces.insert(piece.id);
        let drawn = DrawnPiece {
            piece: Arc::clone(piece),
            colour,
            gauge,
            input,
        };
        let placed = Placed {
            mesh: Arc::new(PieceMesh::new(tile.origin(), &drawn, &self.look)),
            drawn,
            bounds,
            tile,
        };
        self.pieces.insert(piece.id, placed);
        Some(tile)
    }

    fn draw(&mut self, key: TileKey) {
        let Some(tile) = self.tiles.get_mut(&key) else {
            return;
        };
        let placed: Vec<_> = tile
            .pieces
            .iter()
            .filter_map(|id| self.pieces.get(id))
            .collect();
        let bounds = placed
            .iter()
            .map(|placed| placed.bounds)
            .reduce(Bounds::union);
        if let Some(bounds) = bounds {
            let drawn = placed
                .iter()
                .map(|placed| (placed.mesh.as_ref(), placed.drawn.gauge));
            tile.mesh = Some(Arc::new(TileMesh::new(key, bounds, drawn)));
        } else {
            self.tiles.remove(&key);
        }
    }

    /// The tiles of which something is seen in `view`.
    pub(crate) fn tiles_in(&self, view: Bounds) -> impl Iterator<Item = (TileKey, &Arc<TileMesh>)> {
        self.tiles
            .iter()
            .filter_map(|(key, tile)| Some((*key, tile.mesh.as_ref()?)))
            .filter(move |(_, mesh)| mesh.bounds.meets(view))
    }

    /// The extent of everything that is seen.
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        let tiles = self.tiles.values().filter_map(|tile| tile.mesh.as_ref());
        let tiles = tiles.map(|mesh| mesh.bounds);
        let others = self.annotations.bounds().into_iter();
        let others = others.chain(self.placeholders.bounds());
        tiles.chain(others).reduce(Bounds::union)
    }

    /// The drawing objects that reach into `view`, the lowest first.
    pub(crate) fn annotations_in(&self, view: Bounds) -> impl Iterator<Item = &Annotation> {
        self.annotations.near(view)
    }

    /// A drawing object that is drawn.
    pub(crate) fn annotation(&self, id: ObjectId) -> Option<&Annotation> {
        self.annotations.get(id)
    }

    /// The placeholders that reach into `view`.
    pub(crate) fn placeholders_in(&self, view: Bounds) -> impl Iterator<Item = &Placeholder> {
        self.placeholders.near(view)
    }

    /// A placeholder that is drawn.
    pub(crate) fn placeholder(&self, id: ObjectId) -> Option<&Placeholder> {
        self.placeholders.get(id)
    }

    /// The object nearest to `point` within `reach` millimetres of it.
    pub(crate) fn object_at(&self, point: DVec2, reach: f64) -> Option<ObjectId> {
        let piece = self.nearest_piece(point, reach);
        let found = piece.into_iter().chain(self.annotations.at(point, reach));
        let found = found.chain(self.placeholders.at(point, reach));
        found
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
            .map(|(id, _)| id)
    }

    /// The piece nearest to `point` whose track lies within `reach` millimetres of it.
    pub(crate) fn piece_at(&self, point: DVec2, reach: f64) -> Option<ObjectId> {
        self.nearest_piece(point, reach).map(|(id, _)| id)
    }

    fn nearest_piece(&self, point: DVec2, reach: f64) -> Option<(ObjectId, f64)> {
        let near = self.near(Bounds::at(point).grown(reach));
        let near = near.filter(|placed| placed.takes_input());
        let distances = near.filter_map(|placed| {
            let curves = placed.drawn.piece.curves();
            let distances = curves.iter().map(|curve| curve.nearest(point).distance);
            let distance = distances.min_by(Length::total_cmp)?.millimetres();
            (distance <= reach + placed.half_gauge()).then_some((placed.drawn.piece.id, distance))
        });
        distances.min_by(|(_, one), (_, other)| one.total_cmp(other))
    }

    /// The place on the track nearest to `point` within `reach` millimetres of it, also on locked
    /// layers.
    pub(crate) fn on_track(
        &self,
        track: &TrackPlan,
        point: DVec2,
        reach: f64,
    ) -> Option<TrackPoint> {
        let places = self.places_on_track(track, point, reach);
        let distance = |place: &TrackPoint| place.position.distance_squared(point);
        places.min_by(|one, other| distance(one).total_cmp(&distance(other)))
    }

    /// What a dimension line measures nearest to `point` within `reach` millimetres: an endpoint
    /// before any other place on the track.
    pub(crate) fn measured_place(
        &self,
        track: &TrackPlan,
        point: DVec2,
        reach: f64,
    ) -> Option<DVec2> {
        let near = self.near(Bounds::at(point).grown(reach));
        let ends = near.flat_map(|placed| placed.drawn.piece.endpoints());
        let ends = ends.map(|(_, end)| (end.position.distance(point), end.position));
        let ends = ends.filter(|(distance, _)| *distance <= reach);
        let end = ends.min_by(|(one, _), (other, _)| one.total_cmp(other));
        let end = end.map(|(_, end)| end);
        end.or_else(|| Some(self.on_track(track, point, reach)?.position))
    }

    /// The place on every piece whose track lies within `reach` millimetres of `point`.
    pub(crate) fn places_on_track(
        &self,
        track: &TrackPlan,
        point: DVec2,
        reach: f64,
    ) -> impl Iterator<Item = TrackPoint> {
        let near = self.near(Bounds::at(point).grown(reach));
        let places = near.filter_map(move |placed| track.point_on(placed.drawn.piece.id, point));
        places.filter(move |place| place.position.distance(point) <= reach)
    }

    /// A piece that is drawn.
    pub(crate) fn piece(&self, id: ObjectId) -> Option<&Placed> {
        self.pieces.get(&id)
    }

    /// The extent of an object that is drawn.
    pub(crate) fn extent(&self, id: ObjectId) -> Option<Bounds> {
        let piece = self.piece(id).map(|placed| placed.bounds);
        piece
            .or_else(|| Some(self.annotation(id)?.bounds))
            .or_else(|| Some(self.placeholder(id)?.bounds))
    }

    /// The objects that take input, with their extents.
    fn open(&self) -> impl Iterator<Item = (ObjectId, Bounds)> {
        let pieces = self.pieces.iter();
        let pieces = pieces.filter(|(_, placed)| placed.takes_input());
        let pieces = pieces.map(|(id, placed)| (*id, placed.bounds));
        let annotations = self.annotations.open();
        let placeholders = self.placeholders.open();
        pieces
            .chain(annotations.map(|(id, annotation)| (id, annotation.bounds)))
            .chain(placeholders.map(|(id, placeholder)| (id, placeholder.bounds)))
    }

    /// The objects that lie wholly in `bounds` and take input.
    pub(crate) fn objects_in(&self, bounds: Bounds) -> impl Iterator<Item = ObjectId> {
        let is_inside = move |object: Bounds| {
            bounds.contains(object.least()) && bounds.contains(object.greatest())
        };
        let inside = self.open().filter(move |(_, extent)| is_inside(*extent));
        inside.map(|(id, _)| id)
    }

    /// The first object that takes input.
    pub(crate) fn first(&self) -> Option<ObjectId> {
        self.open().map(|(id, _)| id).next()
    }

    /// The object that takes input and lies nearest to `from` in the quarter around `direction`.
    pub(crate) fn next(&self, from: ObjectId, direction: Direction) -> Option<ObjectId> {
        let start = self.extent(from)?.centre();
        let others = self.open().filter(|(id, _)| *id != from);
        let distances = others.filter_map(|(id, extent)| {
            let way = extent.centre() - start;
            direction.leads(way).then_some((id, way.length()))
        });
        distances
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
            .map(|(id, _)| id)
    }
    /// The pieces that `bounds` touches.
    pub(crate) fn near(&self, bounds: Bounds) -> impl Iterator<Item = &Placed> {
        let envelope = AABB::from_corners(bounds.least().into(), bounds.greatest().into());
        let entries = self.index.locate_in_envelope_intersecting(envelope);
        entries.filter_map(|entry| self.pieces.get(&entry.data))
    }
}

fn entry(id: ObjectId, bounds: Bounds) -> Entry {
    let corners = Rectangle::from_corners(bounds.least().into(), bounds.greatest().into());
    GeomWithData::new(corners, id)
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Placement;
    use spwk_project::api::Command;
    use spwk_project::api::Editor;
    use spwk_shared_kernel::api::Angle;
    use spwk_theme::api::ColourToken;
    use spwk_theme::api::Theme;
    use spwk_ui_kit::api::Kit;
    use spwk_ui_kit::api::Platform;

    use super::*;
    use crate::test_plan::editor_with;
    use crate::test_plan::piece_id;
    use crate::test_plan::straight;
    use crate::test_plan::three_layers;

    fn show(plan: &mut DrawnPlan, editor: &Editor) {
        let project = Arc::new(editor.project().clone());
        show_in(plan, &project, spwk_theme::api::dark().unwrap());
    }

    fn show_in(plan: &mut DrawnPlan, project: &Arc<Project>, theme: Theme) {
        let kit = Kit::new(theme, Platform::Windows);
        plan.update(project, Look::of(project, &kit));
    }

    fn meshes(plan: &DrawnPlan) -> Vec<*const TileMesh> {
        let everything = plan.bounds().unwrap();
        plan.tiles_in(everything)
            .map(|(_, mesh)| Arc::as_ptr(mesh))
            .collect()
    }

    #[test]
    fn an_edit_draws_only_its_tile_again() {
        let mut editor = editor_with(vec![straight(0.0, 0.0), straight(5000.0, 0.0)]);
        let mut plan = DrawnPlan::default();
        show(&mut plan, &editor);
        let before = meshes(&plan);
        let first = BTreeSet::from([piece_id(editor.project(), 0)]);
        editor.execute(Command::Remove(first)).unwrap();
        show(&mut plan, &editor);
        let [_, far] = before.as_slice() else {
            panic!("{before:?}");
        };
        assert_eq!(meshes(&plan), [*far]);
        editor.undo();
        show(&mut plan, &editor);
        assert_eq!(meshes(&plan).len(), 2);
    }

    #[test]
    fn another_theme_changes_the_track_of_the_same_plan_at_once() {
        let editor = editor_with(vec![straight(0.0, 0.0)]);
        let project = Arc::new(editor.project().clone());
        let id = piece_id(&project, 0);
        let mut plan = DrawnPlan::default();
        let dark = spwk_theme::api::default_theme().unwrap();
        show_in(&mut plan, &project, dark.theme().clone());
        let mut ink = dark.theme().colour(ColourToken::TextPrimary);
        for theme in spwk_theme::api::bundled_themes(&dark).unwrap() {
            let before = Arc::clone(&plan.piece(id).unwrap().mesh);
            show_in(&mut plan, &project, theme.theme().clone());
            let after = &plan.piece(id).unwrap().mesh.centre_lines;
            let mut fresh = DrawnPlan::default();
            show_in(&mut fresh, &project, theme.theme().clone());
            let expected = &fresh.piece(id).unwrap().mesh.centre_lines;
            assert_eq!(after, expected, "{}", theme.id());
            let next = theme.theme().colour(ColourToken::TextPrimary);
            assert_eq!(after != &before.centre_lines, ink != next, "{}", theme.id());
            ink = next;
        }
    }

    #[test]
    fn a_piece_becomes_triangles_only_when_it_changes() {
        let mut editor = editor_with(vec![straight(0.0, 0.0), straight(0.0, 50.0)]);
        let mut plan = DrawnPlan::default();
        show(&mut plan, &editor);
        let [moved, still] = [0, 1].map(|place| piece_id(editor.project(), place));
        let mesh = |plan: &DrawnPlan, id| Arc::downgrade(&plan.piece(id).unwrap().mesh);
        let before = [moved, still].map(|id| mesh(&plan, id));
        let movement = Placement::new(DVec2::new(0.0, -20.0), Angle::ZERO);
        let pieces = BTreeSet::from([moved]);
        editor.execute(Command::Move { pieces, movement }).unwrap();
        show(&mut plan, &editor);
        assert!(!mesh(&plan, moved).ptr_eq(&before[0]));
        assert!(mesh(&plan, still).ptr_eq(&before[1]), "in the same tile");
    }

    #[test]
    fn a_hit_test_on_a_large_layout_looks_at_the_pieces_nearby_only() {
        let places = (0..5_000).map(|place| (f64::from(place % 50), f64::from(place / 50)));
        let curves = places.map(|(column, row)| straight(column * 150.0, row * 40.0));
        let editor = editor_with(curves.collect());
        let mut plan = DrawnPlan::default();
        show(&mut plan, &editor);
        let point = DVec2::new(7.0 * 150.0 + 50.0, 9.0 * 40.0);
        let wanted = Some(piece_id(editor.project(), 9 * 50 + 7));
        assert_eq!(plan.piece_at(point, 5.0), wanted);
        let looked_at = plan.near(Bounds::at(point).grown(5.0)).count();
        assert_eq!(looked_at, 1);
    }

    #[test]
    fn the_pointer_finds_the_nearest_piece() {
        let editor = editor_with(vec![straight(0.0, 0.0), straight(0.0, 50.0)]);
        let mut plan = DrawnPlan::default();
        show(&mut plan, &editor);
        let ids = [0, 1].map(|place| piece_id(editor.project(), place));
        for (y, expected) in [(20.0, Some(ids[0])), (30.0, Some(ids[1])), (80.0, None)] {
            assert_eq!(plan.piece_at(DVec2::new(50.0, y), 15.0), expected, "{y}");
        }
    }

    #[test]
    fn hidden_and_locked_layers_take_no_input() {
        let editor = three_layers();
        let mut plan = DrawnPlan::default();
        show(&mut plan, &editor);
        let [open, hidden, locked] = [0, 1, 2].map(|place| piece_id(editor.project(), place));
        assert!(plan.piece(hidden).is_none());
        assert!(plan.piece(locked).is_some());
        assert_eq!(plan.piece_at(DVec2::new(50.0, 200.0), 15.0), None);
        let everything = plan.bounds().unwrap();
        assert_eq!(plan.objects_in(everything).collect::<Vec<_>>(), [open]);
        assert_eq!(plan.next(open, Direction::Up), None);
    }
}
