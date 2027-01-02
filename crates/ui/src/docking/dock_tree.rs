// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The tiles that lay out the panels of one window, built from its area and read back.

use eframe::egui::Context;
use eframe::egui::Id;
use eframe::egui::Rect;
use egui_tiles::Behavior;
use egui_tiles::Container;
use egui_tiles::Linear;
use egui_tiles::LinearDir;
use egui_tiles::Tile;
use egui_tiles::TileId;
use egui_tiles::Tiles;
use egui_tiles::Tree;

use crate::docking::area::Area;
use crate::docking::area::Direction;
use crate::docking::area::Group;
use crate::docking::area::Part;
use crate::docking::area::Split;
use crate::docking::panel::Panel;

/// The tiles of a window for one frame.
///
/// The same area gives the same tiles, so a drag goes on over the frames.
#[derive(Debug)]
pub(crate) struct DockTree {
    tree: Tree<Panel>,
    splits: Vec<PlacedSplit>,
}

/// A split and the tiles of its parts.
#[derive(Debug)]
struct PlacedSplit {
    /// The indices of the parts that lead to the split.
    path: Vec<usize>,
    direction: Direction,
    parts: Vec<TileId>,
}

/// The place between two parts of a split.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Gap {
    /// The indices of the parts that lead to the split.
    pub(crate) path: Vec<usize>,
    /// The part before the gap.
    pub(crate) index: usize,
    pub(crate) direction: Direction,
    pub(crate) rect: Rect,
    /// The lengths of the parts before and after the gap.
    pub(crate) lengths: [f32; 2],
}

impl Gap {
    /// The size of the part before the gap, from 0 to 1 of both parts; half where both have none.
    pub(crate) fn share(&self) -> f32 {
        let [before, after] = self.lengths;
        let whole = before + after;
        if whole > 0.0 { before / whole } else { 0.5 }
    }
}

impl DockTree {
    /// The tiles for `area` with an ID that is unique in the program.
    pub(crate) fn new(id: Id, area: &Area) -> Self {
        let mut tiles = Tiles::default();
        let mut splits = Vec::new();
        let root = insert(&mut tiles, &mut splits, area, &[]);
        Self {
            tree: Tree::new(id, root, tiles),
            splits,
        }
    }

    /// Shows the tiles with `behavior` in all of `ui`.
    pub(crate) fn show(&mut self, ui: &mut eframe::egui::Ui, behavior: &mut dyn Behavior<Panel>) {
        self.tree.ui(behavior, ui);
    }

    /// How the panels lie now; `None` without panels.
    pub(crate) fn area(&self) -> Option<Area> {
        read(&self.tree.tiles, self.tree.root()?)
    }

    /// The panel whose title the pointer drags or has just released.
    pub(crate) fn dragged(&self, context: &Context) -> Option<Panel> {
        let tile = self.tree.dragged_id(context)?;
        self.tree.tiles.get_pane(&tile).copied()
    }

    /// The ID that a drag of `panel` has in egui.
    pub(crate) fn drag_id(&self, panel: Panel) -> Option<Id> {
        let tile = self.tree.tiles.find_pane(&panel)?;
        Some(tile.egui_id(self.tree.id()))
    }

    /// The gaps between the parts, once they are laid out.
    pub(crate) fn gaps(&self) -> Vec<Gap> {
        let gaps = self.splits.iter().flat_map(|split| {
            let pairs = split.parts.windows(2).enumerate();
            pairs.filter_map(|(index, pair)| {
                let [before, after] = pair else {
                    return None;
                };
                let before = self.tree.tiles.rect(*before)?;
                let after = self.tree.tiles.rect(*after)?;
                let mut rect = before.union(after);
                let lengths = match split.direction {
                    Direction::Row => {
                        rect.min.x = before.max.x;
                        rect.max.x = after.min.x;
                        [before.width(), after.width()]
                    }
                    Direction::Column => {
                        rect.min.y = before.max.y;
                        rect.max.y = after.min.y;
                        [before.height(), after.height()]
                    }
                };
                Some(Gap {
                    path: split.path.clone(),
                    index,
                    direction: split.direction,
                    rect,
                    lengths,
                })
            })
        });
        gaps.collect()
    }
}

/// Puts the tiles of `area` into `tiles` and notes its splits.
fn insert(
    tiles: &mut Tiles<Panel>,
    splits: &mut Vec<PlacedSplit>,
    area: &Area,
    path: &[usize],
) -> TileId {
    match area {
        Area::Group(group) => insert_group(tiles, group),
        Area::Split(split) => insert_split(tiles, splits, split, path),
    }
}

fn insert_group(tiles: &mut Tiles<Panel>, group: &Group) -> TileId {
    let panels = group.panels().iter();
    let tabs: Vec<_> = panels.map(|panel| tiles.insert_pane(*panel)).collect();
    let active = tabs.get(group.active_index()).copied();
    let mut tabs = egui_tiles::Tabs::new(tabs);
    if let Some(active) = active {
        tabs.set_active(active);
    }
    tiles.insert_container(Container::Tabs(tabs))
}

fn insert_split(
    tiles: &mut Tiles<Panel>,
    splits: &mut Vec<PlacedSplit>,
    split: &Split,
    path: &[usize],
) -> TileId {
    let direction = split.direction();
    let mut parts = Vec::with_capacity(split.parts().len());
    for (index, part) in split.parts().iter().enumerate() {
        let path = [path, &[index]].concat();
        parts.push(insert(tiles, splits, &part.area, &path));
    }
    let line = match direction {
        Direction::Row => LinearDir::Horizontal,
        Direction::Column => LinearDir::Vertical,
    };
    let mut linear = Linear::new(line, parts.clone());
    for (tile, part) in parts.iter().zip(split.parts()) {
        linear.shares.set_share(*tile, part.share);
    }
    splits.push(PlacedSplit {
        path: path.to_vec(),
        direction,
        parts,
    });
    tiles.insert_container(Container::Linear(linear))
}

/// What the tile holds; a drop leaves tiles without panels and tabs that hold splits.
fn read(tiles: &Tiles<Panel>, tile: TileId) -> Option<Area> {
    let container = match tiles.get(tile)? {
        Tile::Pane(panel) => return Area::group(vec![*panel], 0),
        Tile::Container(container) => container,
    };
    match container {
        Container::Linear(linear) => {
            let parts = linear.children.iter().filter_map(|child| {
                Some(Part {
                    share: linear.shares[*child],
                    area: read(tiles, *child)?,
                })
            });
            let direction = match linear.dir {
                LinearDir::Horizontal => Direction::Row,
                LinearDir::Vertical => Direction::Column,
            };
            Area::split(direction, parts.collect())
        }
        Container::Tabs(_) | Container::Grid(_) => {
            let active = match container {
                Container::Tabs(tabs) => tabs.active,
                Container::Linear(_) | Container::Grid(_) => None,
            };
            read_tabs(tiles, container, active)
        }
    }
}

/// The panels of one place; a split among them stays and takes the other panels in.
fn read_tabs(tiles: &Tiles<Panel>, container: &Container, active: Option<TileId>) -> Option<Area> {
    let children = container.children().copied();
    let areas: Vec<_> = children
        .filter_map(|child| Some((child, read(tiles, child)?)))
        .collect();
    let is_split = |(_, area): &(TileId, Area)| matches!(area, Area::Split(_));
    let (splits, groups): (Vec<_>, Vec<_>) = areas.into_iter().partition(is_split);
    let front = groups.iter().find(|(tile, _)| Some(*tile) == active);
    let front = front.and_then(|(_, area)| area.panels().first().copied());
    let others = splits.iter().skip(1).chain(&groups);
    let panels: Vec<_> = others.flat_map(|(_, area)| area.panels()).collect();
    let Some((_, split)) = splits.into_iter().next() else {
        let active = panels.iter().position(|panel| Some(*panel) == front);
        return Area::group(panels, active.unwrap_or_default());
    };
    Some(panels.into_iter().fold(split, Area::with_first))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::docking::arrangement::Arrangement;
    use crate::workspace::Workspace;

    fn group(panels: &[Panel], active: usize) -> Area {
        Area::group(panels.to_vec(), active).unwrap()
    }

    fn split(direction: Direction, parts: [(f32, Area); 2]) -> Area {
        let parts = parts.map(|(share, area)| Part { share, area });
        Area::split(direction, parts.into()).unwrap()
    }

    #[test]
    fn the_tiles_hold_the_area() {
        let tools = [Panel::Objects, Panel::Inspector, Panel::Parts];
        let area = split(
            Direction::Row,
            [
                (3.0, group(&[Panel::TrackPlan], 0)),
                (
                    1.5,
                    split(
                        Direction::Column,
                        [(1.0, group(&tools, 1)), (0.5, group(&[Panel::Decoders], 0))],
                    ),
                ),
            ],
        );
        let tree = DockTree::new(Id::unique("tree"), &area);
        assert_eq!(tree.area(), Some(area));
    }

    #[test]
    fn the_same_area_gives_the_same_tiles() {
        let arrangement = Arrangement::initial(Workspace::Plan);
        let area = arrangement.main.unwrap();
        let trees = [(); 2].map(|()| DockTree::new(Id::unique("tree"), &area));
        let ids = trees.map(|tree| tree.drag_id(Panel::Inspector));
        assert!(ids[0].is_some());
        assert_eq!(ids[0], ids[1]);
    }

    #[test]
    fn a_panel_dropped_on_a_split_joins_its_first_group() {
        let mut tiles = Tiles::default();
        let panes = [Panel::TrackPlan, Panel::Objects, Panel::Inspector];
        let [plan, objects, inspector] = panes.map(|panel| tiles.insert_pane(panel));
        let row = tiles.insert_horizontal_tile(vec![plan, objects]);
        let root = tiles.insert_tab_tile(vec![row, inspector]);
        let expected = split(
            Direction::Row,
            [
                (1.0, group(&[Panel::TrackPlan, Panel::Inspector], 1)),
                (1.0, group(&[Panel::Objects], 0)),
            ],
        );
        assert_eq!(read(&tiles, root), Some(expected));
    }

    #[test]
    fn a_gap_between_parts_without_a_length_lies_in_the_middle() {
        for (lengths, share) in [([30.0, 10.0], 0.75), ([0.0, 10.0], 0.0), ([0.0, 0.0], 0.5)] {
            let gap = Gap {
                path: Vec::new(),
                index: 0,
                direction: Direction::Row,
                rect: Rect::ZERO,
                lengths,
            };
            assert_eq!(gap.share(), share, "{lengths:?}");
        }
    }

    #[test]
    fn a_line_moves_only_the_parts_beside_it() {
        let shares = |area: &Area| {
            let Area::Split(split) = area else {
                panic!("{area:?}");
            };
            let parts = split.parts().iter();
            parts.map(|part| part.share).collect::<Vec<_>>()
        };
        let row = |share| {
            let panels = [Panel::TrackPlan, Panel::Objects, Panel::Inspector];
            let parts = panels.map(|panel| Part {
                share,
                area: group(&[panel], 0),
            });
            Area::split(Direction::Row, parts.into()).unwrap()
        };
        for (distance, expected) in [
            (50.0, [1.5, 0.5, 1.0]),
            (-1000.0, [0.4, 1.6, 1.0]),
            (1000.0, [1.6, 0.4, 1.0]),
        ] {
            let mut area = row(1.0);
            area.move_line(&[], 0, [100.0, 100.0], (distance, 40.0));
            assert_eq!(shares(&area), expected, "{distance}");
        }
        let mut narrow = row(1.0);
        narrow.move_line(&[], 1, [30.0, 30.0], (5.0, 40.0));
        assert_eq!(shares(&narrow), [1.0; 3]);

        let mut nested = split(
            Direction::Column,
            [(1.0, group(&[Panel::Parts], 0)), (1.0, row(1.0))],
        );
        nested.move_line(&[1], 1, [100.0, 100.0], (50.0, 40.0));
        let Area::Split(outer) = &nested else {
            panic!("{nested:?}");
        };
        assert_eq!(shares(&outer.parts()[1].area), [1.0, 1.5, 0.5]);
        assert_eq!(shares(&nested), [1.0, 1.0]);
    }
}
