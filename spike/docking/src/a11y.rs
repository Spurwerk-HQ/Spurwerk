// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the screen-reader check of floating windows adds to every window: a named root node, live
//! regions with ids of their own, and the focused widget for the log.

use std::collections::HashMap;

use eframe::egui::accesskit::Live;
use eframe::egui::{self, Context, Id, Sense, Ui};

use crate::dock::WindowKey;

/// Which windows announce the emergency stop.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StopLive {
    /// Every window's notice band is an assertive live region.
    All,
    /// Only the notice band of the window that has the focus.
    Focused,
}

/// Names the window's root node by its title; egui leaves it empty.
pub fn name_window(ctx: &Context, title: &str) {
    ctx.accesskit_node_builder(egui::accesskit_root_id(), |n| n.set_label(title));
}

/// Shows `text` as a live region whose id depends only on the window and `name`.
pub fn live_label(ui: &mut Ui, window: WindowKey, name: &str, text: &str, live: Live) {
    let shown = ui.label(text);
    let region = ui.interact(
        shown.rect,
        Id::unique(("spike-live", window, name)),
        Sense::hover(),
    );
    ui.ctx().accesskit_node_builder(region.id, |n| {
        n.set_role(egui::Role::Label);
        n.set_value(text);
        n.set_live(live);
    });
}

/// The widget that had egui's focus in each window in the last frame.
#[derive(Default)]
pub struct FocusLog {
    last: HashMap<WindowKey, (Option<Id>, Option<bool>)>,
}

impl FocusLog {
    /// A line for the log when the window's focused widget or its own focus changed.
    pub fn observe(&mut self, ctx: &Context, window: WindowKey) -> Option<String> {
        let now = (
            ctx.memory(|m| m.focused()),
            ctx.input(|i| i.viewport().focused),
        );
        let before = self.last.insert(window, now);
        (before != Some(now)).then(|| {
            format!(
                "window {window} focused widget {:?}, window focused {:?}",
                now.0, now.1
            )
        })
    }
}
