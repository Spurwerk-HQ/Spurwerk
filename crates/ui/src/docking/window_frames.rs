// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the windows are on the desktop.

use std::collections::BTreeMap;

use eframe::egui::Context;
use eframe::egui::Pos2;
use eframe::egui::Rect;

use crate::docking::arrangement::DockWindow;

/// The frame of each window in pixels of the desktop, where the platform reports it.
#[derive(Debug, Default)]
pub(crate) struct WindowFrames(BTreeMap<DockWindow, Rect>);

impl WindowFrames {
    /// Notes the frame of `window`, which `context` draws.
    pub(crate) fn follow(&mut self, context: &Context, window: DockWindow) {
        match context.input(|input| input.viewport().outer_rect) {
            Some(outer) => {
                let frame = outer * context.pixels_per_point();
                self.0.insert(window, frame);
            }
            None => self.forget(window),
        }
    }

    pub(crate) fn forget(&mut self, window: DockWindow) {
        self.0.remove(&window);
    }

    /// The corner of `window` at the top left.
    pub(crate) fn corner(&self, window: DockWindow) -> Option<Pos2> {
        self.0.get(&window).map(|frame| frame.min)
    }

    /// The window other than `host` that has `place` in its frame; floating ones lie in front.
    pub(crate) fn window_at(&self, place: Pos2, host: DockWindow) -> Option<DockWindow> {
        let mut frames = self.0.iter().rev();
        let hit = frames.find(|(window, frame)| **window != host && frame.contains(place));
        hit.map(|(window, _)| *window)
    }
}
