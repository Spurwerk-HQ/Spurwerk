// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The seam between the spike's window handling and a docking crate: each window holds one
//! [`Dock`], and moving a panel between windows goes through [`Request`]s.

use eframe::egui::{Context, Pos2, Ui};

use crate::CrateKind;
use crate::panel::{Content, Panel};

/// Identifies a window of the spike; [`MAIN`] is the main window.
pub type WindowKey = u64;

/// The key of the main window.
pub const MAIN: WindowKey = 0;

/// A window a panel can be moved to, for the "Move to" menu.
pub struct Target {
    pub key: WindowKey,
    pub title: String,
}

/// A change of the layout that crosses windows, asked for by a dock and carried out by the app.
pub enum Request {
    /// The panel's menu asked for a window of its own.
    Float(Panel),
    /// The panel's menu asked to move it into another window.
    MoveTo(Panel, WindowKey),
    /// The panel's tab was dropped where the dock cannot place it, at this position in the
    /// window's points, mostly outside the window. The dock has already removed the panel.
    Dropped(Panel, Pos2),
}

/// What a dock needs from the app while it is shown.
pub struct DockCtx<'a> {
    pub content: &'a mut Content,
    pub targets: &'a [Target],
    /// The window this dock is shown in.
    pub here: WindowKey,
    pub requests: Vec<Request>,
}

/// A docking layout of panels inside one window.
pub trait Dock {
    /// Shows the layout in all of `ui` and collects the requests that cross windows.
    fn ui(&mut self, ui: &mut Ui, cx: &mut DockCtx<'_>);
    /// Takes the panel out of the layout; `false` when it is not here.
    fn remove(&mut self, panel: Panel) -> bool;
    /// Adds the panel to the layout, as a tab of the first tab group.
    fn insert(&mut self, panel: Panel);
    /// The panels in the layout.
    fn panels(&self) -> Vec<Panel>;
    /// The layout in the crate's own serde form.
    fn save(&self) -> Result<serde_json::Value, String>;
}

/// Where the pointer was released this frame, in the window's points, when that is outside the
/// window's content.
pub fn released_outside(ctx: &Context) -> Option<Pos2> {
    // `interact_pos` keeps the release position through a `PointerGone` in the same frame.
    let (released, pos) = ctx.input(|i| (i.pointer.any_released(), i.pointer.interact_pos()));
    let pos = pos?;
    (released && !ctx.content_rect().contains(pos)).then_some(pos)
}

/// The menu of a panel's tab: the keyboard and single-pointer way to undock and dock
/// (design system 12 §1).
pub fn panel_menu(ui: &mut Ui, panel: Panel, cx: &mut DockCtx<'_>) {
    if ui.button("Float").clicked() {
        cx.requests.push(Request::Float(panel));
        ui.close();
    }
    ui.menu_button("Move to", |ui| {
        for target in cx.targets.iter().filter(|t| t.key != cx.here) {
            if ui.button(&target.title).clicked() {
                cx.requests.push(Request::MoveTo(panel, target.key));
                ui.close();
            }
        }
    });
}

/// A new layout of the given panels with the chosen crate.
pub fn new_dock(kind: CrateKind, panels: &[Panel], salt: WindowKey) -> Box<dyn Dock> {
    match kind {
        CrateKind::EguiDock => Box::new(crate::dock_egui_dock::EguiDock::new(panels)),
        CrateKind::EguiTiles => Box::new(crate::dock_tiles::EguiTiles::new(panels, salt)),
    }
}

/// A layout read back from [`Dock::save`].
pub fn load_dock(
    kind: CrateKind,
    value: serde_json::Value,
    salt: WindowKey,
) -> Result<Box<dyn Dock>, String> {
    Ok(match kind {
        CrateKind::EguiDock => Box::new(crate::dock_egui_dock::EguiDock::load(value)?),
        CrateKind::EguiTiles => Box::new(crate::dock_tiles::EguiTiles::load(value, salt)?),
    })
}
