// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The [`Dock`] with `egui_dock`: one `DockState` per window, whose egui window surfaces are
//! handed to the app as native windows. `egui_dock` ignores a tab released outside its window,
//! so the tab being dragged is tracked through `on_tab_button` and taken out here.

use eframe::egui::{self, Response, Ui, WidgetText};
use egui_dock::{
    DockArea, DockState, NodeIndex, NodePath, Style, Surface, SurfaceIndex, TabViewer,
};

use crate::dock::{Dock, DockCtx, Request, panel_menu, released_outside};
use crate::panel::{self, Panel};

/// A docking layout of one window, kept in an `egui_dock` `DockState`.
pub struct EguiDock {
    state: DockState<Panel>,
    dragging: Option<Panel>,
}

impl EguiDock {
    /// The first layout: the plan with the inspector beside it and the throttle below, or the
    /// given panels as tabs of one group.
    pub fn new(panels: &[Panel]) -> Self {
        if panels != Panel::ALL {
            return Self::with_state(DockState::new(panels.to_vec()));
        }
        let mut state = DockState::new(vec![Panel::Plan]);
        let surface = state.main_surface_mut();
        let [plan, _] = surface.split_right(
            NodeIndex::root(),
            0.72,
            vec![Panel::Inspector, Panel::Layers],
        );
        surface.split_below(plan, 0.7, vec![Panel::Throttle, Panel::Messages]);
        Self::with_state(state)
    }

    /// A layout read back from [`Dock::save`].
    pub fn load(value: serde_json::Value) -> Result<Self, String> {
        serde_json::from_value(value)
            .map(Self::with_state)
            .map_err(|e| format!("egui_dock layout: {e}"))
    }

    fn with_state(state: DockState<Panel>) -> Self {
        Self {
            state,
            dragging: None,
        }
    }

    /// Takes the dragged tab out of the layout when it is released outside the window.
    fn take_dropped_outside(
        &mut self,
        ui: &Ui,
        dragged: Option<Panel>,
    ) -> Option<(Panel, egui::Pos2)> {
        let pos = released_outside(ui.ctx())?;
        let panel = dragged?;
        self.remove(panel).then_some((panel, pos))
    }

    /// Takes the tabs out of every egui window surface, which `egui_dock` creates when a tab is
    /// dropped away from every dock target or ejected from its menu.
    fn take_window_surfaces(&mut self) -> Vec<Panel> {
        let windows: Vec<SurfaceIndex> = self
            .state
            .iter_surfaces_indexed()
            .filter(|(_, surface)| matches!(surface, Surface::Window(..)))
            .map(|(index, _)| index)
            .collect();
        let mut panels = Vec::new();
        for index in windows {
            if let Some(Surface::Window(tree, _)) = self.state.remove_surface(index) {
                panels.extend(tree.iter().flat_map(|node| node.iter_tabs().copied()));
            }
        }
        panels
    }
}

struct Viewer<'a, 'b> {
    cx: &'a mut DockCtx<'b>,
    dragging: &'a mut Option<Panel>,
}

impl TabViewer for Viewer<'_, '_> {
    type Tab = Panel;

    fn id(&mut self, tab: &mut Panel) -> egui::Id {
        egui::Id::unique(("spike-panel", *tab))
    }

    fn title(&mut self, tab: &mut Panel) -> WidgetText {
        tab.title().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Panel) {
        panel::ui(ui, *tab, self.cx.content);
    }

    fn context_menu(&mut self, ui: &mut Ui, tab: &mut Panel, _path: NodePath) {
        panel_menu(ui, *tab, self.cx);
    }

    fn on_tab_button(&mut self, tab: &mut Panel, response: &Response) {
        if response.dragged() || response.drag_stopped() {
            *self.dragging = Some(*tab);
        }
    }

    fn is_closeable(&self, _tab: &Panel) -> bool {
        false
    }
}

impl Dock for EguiDock {
    fn ui(&mut self, ui: &mut Ui, cx: &mut DockCtx<'_>) {
        let id = egui::Id::unique(("spike-dock-area", cx.here));
        let style = Style::from_egui(ui.style());
        // The release frame may no longer report the tab as dragged, so the last frame's tab
        // stands in for it.
        let previous = self.dragging.take();
        DockArea::new(&mut self.state)
            .id(id)
            .style(style)
            .show_close_buttons(false)
            .show_add_buttons(false)
            .show_inside(
                ui,
                &mut Viewer {
                    cx,
                    dragging: &mut self.dragging,
                },
            );
        let dragged = self.dragging.or(previous);
        if let Some((panel, pos)) = self.take_dropped_outside(ui, dragged) {
            self.dragging = None;
            cx.requests.push(Request::Dropped(panel, pos));
        }
        let dropped = self.take_window_surfaces();
        if !dropped.is_empty() {
            let pos = ui
                .input(|i| i.pointer.interact_pos())
                .unwrap_or_else(|| ui.ctx().content_rect().center());
            cx.requests
                .extend(dropped.into_iter().map(|p| Request::Dropped(p, pos)));
        }
    }

    fn remove(&mut self, panel: Panel) -> bool {
        match self.state.find_tab(&panel) {
            Some(path) => self.state.remove_tab(path).is_some(),
            None => false,
        }
    }

    fn insert(&mut self, panel: Panel) {
        self.state.push_to_first_leaf(panel);
    }

    fn panels(&self) -> Vec<Panel> {
        self.state.iter_all_tabs().map(|(_, tab)| *tab).collect()
    }

    fn save(&self) -> Result<serde_json::Value, String> {
        serde_json::to_value(&self.state).map_err(|e| format!("egui_dock layout: {e}"))
    }
}
