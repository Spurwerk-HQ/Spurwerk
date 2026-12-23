// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The windows and monitors of the desktop, which egui does not list.

use winit::dpi::LogicalSize;
use winit::dpi::PhysicalPosition;
use winit::window::Window;

use crate::docking::arrangement::WindowPlace;
use crate::docking::window_place::Monitor;

/// The monitors that `window` can be on.
#[expect(
    clippy::cast_precision_loss,
    reason = "desktops are far smaller than the largest whole number of an f32"
)]
pub(crate) fn monitors(window: &Window) -> Vec<Monitor> {
    let monitors = window.available_monitors().map(|monitor| {
        let position = monitor.position();
        let size = monitor.size();
        Monitor {
            position: [position.x as f32, position.y as f32],
            size: [size.width as f32, size.height as f32],
        }
    });
    monitors.collect()
}

/// Puts the new `window` where the user left it, unless nobody would see it there.
///
/// `zoom` is the size of everything in the window, 1 for the normal size.
pub(crate) fn restore(window: &Window, place: &WindowPlace, zoom: f32) {
    let monitors = monitors(window);
    if let Some([x, y]) = place.visible_corner(&monitors) {
        window.set_outer_position(PhysicalPosition::new(x, y));
    }
    let [width, height] = place.fitting_size(&monitors, place.scale);
    #[expect(
        clippy::let_underscore_must_use,
        reason = "the size at once, on platforms that send no event for it"
    )]
    let _ = window.request_inner_size(LogicalSize::new(width * zoom, height * zoom));
}
