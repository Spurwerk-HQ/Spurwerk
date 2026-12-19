// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The [`Dock`] with `egui_tiles`: one `Tree` per window; a tab released outside the window is
//! taken out of the tree before `egui_tiles` would drop it at the nearest insertion point.

use eframe::egui::{self, Response, Ui, WidgetText};
use egui_tiles::{
    Behavior, Container, SimplificationOptions, Tile, TileId, Tiles, Tree, UiResponse,
};

use crate::dock::{Dock, DockCtx, Request, WindowKey, panel_menu, released_outside};
use crate::panel::{self, Panel};

/// A docking layout of one window, kept in an `egui_tiles` `Tree`.
pub struct EguiTiles {
    tree: Tree<Panel>,
}

fn tree_id(salt: WindowKey) -> egui::Id {
    egui::Id::unique(("spike-tiles", salt))
}

impl EguiTiles {
    /// The first layout: the plan with the inspector beside it and the throttle below, or the
    /// given panels as tabs of one group.
    pub fn new(panels: &[Panel], salt: WindowKey) -> Self {
        if panels != Panel::ALL {
            return Self {
                tree: Tree::new_tabs(tree_id(salt), panels.to_vec()),
            };
        }
        let mut tiles = Tiles::default();
        let [plan, inspector, layers, throttle, messages] =
            Panel::ALL.map(|p| tiles.insert_pane(p));
        let plan_tabs = tiles.insert_tab_tile(vec![plan]);
        let bottom = tiles.insert_tab_tile(vec![throttle, messages]);
        let left = tiles.insert_vertical_tile(vec![plan_tabs, bottom]);
        let right = tiles.insert_tab_tile(vec![inspector, layers]);
        let root = tiles.insert_horizontal_tile(vec![left, right]);
        Self {
            tree: Tree::new(tree_id(salt), root, tiles),
        }
    }

    /// A layout read back from [`Dock::save`].
    pub fn load(value: serde_json::Value, salt: WindowKey) -> Result<Self, String> {
        let saved: Tree<Panel> =
            serde_json::from_value(value).map_err(|e| format!("egui_tiles layout: {e}"))?;
        let tree = match saved.root() {
            Some(root) => Tree::new(tree_id(salt), root, saved.tiles),
            None => Tree::empty(tree_id(salt)),
        };
        Ok(Self { tree })
    }

    /// Takes the dragged pane out of the tree when its tab is released outside the window.
    fn take_dropped_outside(&mut self, ui: &Ui) -> Option<(Panel, egui::Pos2)> {
        let tile_id = self.tree.dragged_id(ui.ctx())?;
        let pos = released_outside(ui.ctx())?;
        let Some(Tile::Pane(panel)) = self.tree.tiles.get(tile_id) else {
            return None;
        };
        let panel = *panel;
        self.tree.remove_recursively(tile_id);
        Some((panel, pos))
    }
}

/// The first tab group of the tree, depth first.
fn first_tabs(tiles: &Tiles<Panel>, tile_id: TileId) -> Option<TileId> {
    match tiles.get(tile_id)? {
        Tile::Pane(_) => None,
        Tile::Container(Container::Tabs(_)) => Some(tile_id),
        Tile::Container(container) => container
            .children()
            .find_map(|&child| first_tabs(tiles, child)),
    }
}

struct Behave<'a, 'b> {
    cx: &'a mut DockCtx<'b>,
}

impl Behavior<Panel> for Behave<'_, '_> {
    fn pane_ui(&mut self, ui: &mut Ui, _tile_id: TileId, pane: &mut Panel) -> UiResponse {
        panel::ui(ui, *pane, self.cx.content);
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &Panel) -> WidgetText {
        pane.title().into()
    }

    fn on_tab_button(
        &mut self,
        tiles: &mut Tiles<Panel>,
        tile_id: TileId,
        button_response: Response,
    ) -> Response {
        if let Some(Tile::Pane(panel)) = tiles.get(tile_id) {
            let panel = *panel;
            button_response.context_menu(|ui| panel_menu(ui, panel, self.cx));
        }
        button_response
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..SimplificationOptions::default()
        }
    }
}

impl Dock for EguiTiles {
    fn ui(&mut self, ui: &mut Ui, cx: &mut DockCtx<'_>) {
        if let Some((panel, pos)) = self.take_dropped_outside(ui) {
            cx.requests.push(Request::Dropped(panel, pos));
        }
        self.tree.ui(&mut Behave { cx }, ui);
    }

    fn remove(&mut self, panel: Panel) -> bool {
        match self.tree.tiles.find_pane(&panel) {
            Some(tile_id) => !self.tree.remove_recursively(tile_id).is_empty(),
            None => false,
        }
    }

    fn insert(&mut self, panel: Panel) {
        let pane = self.tree.tiles.insert_pane(panel);
        let tabs = self
            .tree
            .root()
            .and_then(|root| first_tabs(&self.tree.tiles, root));
        match tabs.and_then(|id| self.tree.tiles.get_mut(id)) {
            Some(Tile::Container(Container::Tabs(tabs))) => {
                tabs.add_child(pane);
                tabs.set_active(pane);
            }
            _ => {
                let root = self.tree.tiles.insert_tab_tile(vec![pane]);
                self.tree = Tree::new(self.tree.id(), root, std::mem::take(&mut self.tree.tiles));
            }
        }
    }

    fn panels(&self) -> Vec<Panel> {
        self.tree
            .tiles
            .iter()
            .filter_map(|(_, tile)| match tile {
                Tile::Pane(panel) => Some(*panel),
                Tile::Container(_) => None,
            })
            .collect()
    }

    fn save(&self) -> Result<serde_json::Value, String> {
        serde_json::to_value(&self.tree).map_err(|e| format!("egui_tiles layout: {e}"))
    }
}
