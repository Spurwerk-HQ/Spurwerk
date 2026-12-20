// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the spike watches in each window every frame: the pointer entering, leaving and being
//! released, and every change of the window's geometry, as log lines with the frame number.

use std::collections::HashMap;
use std::time::Instant;

use eframe::egui::{Context, Pos2};

use crate::chrome::Geometry;
use crate::dock::WindowKey;

/// Enters older than this many frames are forgotten.
const ENTER_MEMORY_FRAMES: u64 = 600;

/// The pointer entered a window.
pub struct Enter {
    pub window: WindowKey,
    pub frame: u64,
    pub at: Instant,
    /// Where it entered, in the window's points.
    pub pos: Pos2,
}

#[derive(Default)]
struct Seen {
    pointer: Option<Pos2>,
    geometry: String,
}

/// The last frame's view of every window.
#[derive(Default)]
pub struct Watch {
    seen: HashMap<WindowKey, Seen>,
    enters: Vec<Enter>,
}

impl Watch {
    /// Compares the window with the last frame and returns the lines to log.
    pub fn observe(
        &mut self,
        ctx: &Context,
        window: WindowKey,
        frame: u64,
        geometry: &Geometry,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let (latest, released, interact) = ctx.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.any_released(),
                i.pointer.interact_pos(),
            )
        });
        let seen = self.seen.entry(window).or_default();
        match (seen.pointer, latest) {
            (None, Some(pos)) => {
                lines.push(format!(
                    "pointer entered window {window} at {pos:?}, frame {frame}"
                ));
                self.enters.push(Enter {
                    window,
                    frame,
                    at: Instant::now(),
                    pos,
                });
            }
            (Some(_), None) => lines.push(format!("pointer left window {window}, frame {frame}")),
            _ => {}
        }
        seen.pointer = latest;
        if released {
            let place = match interact {
                Some(pos) if ctx.content_rect().contains(pos) => "inside",
                Some(_) => "outside",
                None => "unknown",
            };
            lines.push(format!(
                "pointer released in window {window} at {interact:?} ({place}), frame {frame}"
            ));
        }
        let described = geometry.describe();
        if described != seen.geometry {
            lines.push(format!("window {window} geometry: {described}"));
            seen.geometry = described;
        }
        self.enters
            .retain(|e| e.frame + ENTER_MEMORY_FRAMES >= frame);
        lines
    }

    /// The first enter, from `frame` on, into a window other than `except`.
    pub fn enter_since(&self, frame: u64, except: WindowKey) -> Option<&Enter> {
        self.enters
            .iter()
            .find(|e| e.frame >= frame && e.window != except)
    }

    /// Forgets a window that closed.
    pub fn forget(&mut self, window: WindowKey) {
        self.seen.remove(&window);
        self.enters.retain(|e| e.window != window);
    }
}
