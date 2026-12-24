// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Moving over the plan with the pointer (design system 14 §3).

use eframe::egui::InputState;
use eframe::egui::Key;
use eframe::egui::PointerButton;
use eframe::egui::Response;
use eframe::egui::Ui;
use eframe::egui::Vec2;

use crate::camera::Camera;

/// How far the wheel turns for a zoom by the factor e, in points.
const WHEEL_ZOOM: f32 = 200.0;

/// What the mouse wheel does without a modifier key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wheel {
    /// Scrolls; with Ctrl or ⌘ it zooms.
    #[default]
    Scrolls,
    /// Zooms; with Ctrl or ⌘ it scrolls.
    Zooms,
}

impl Wheel {
    /// How far to scroll and how much to zoom when egui reports this distance and this factor.
    fn read(self, distance: Vec2, factor: f32) -> (Vec2, f32) {
        match self {
            Self::Scrolls => (distance, factor),
            Self::Zooms => {
                let scrolled = Vec2::new(distance.x, factor.ln() * WHEEL_ZOOM);
                (scrolled, (distance.y / WHEEL_ZOOM).exp())
            }
        }
    }
}

/// Whether the pointer pushes the plan, so that a drag does nothing else.
pub(crate) fn is_panning(ui: &Ui, response: &Response) -> bool {
    let is_held = ui.input(|input| input.key_down(Key::Space));
    response.dragged_by(PointerButton::Middle)
        || (is_held && response.dragged_by(PointerButton::Primary))
}

/// The camera after the wheel, the touchpad and a panning drag of this frame.
pub(crate) fn follow(ui: &Ui, response: &Response, camera: Camera, wheel: Wheel) -> Camera {
    let mut camera = camera;
    if is_panning(ui, response) {
        camera = camera.panned(response.drag_delta());
    }
    let touch = ui.input(InputState::multi_touch);
    if let Some(at) = response.hover_pos() {
        if let Some(touch) = touch {
            return camera.panned(touch.translation_delta).zoomed_at(
                f64::from(touch.zoom_delta),
                at,
                response.rect,
            );
        }
        let (distance, factor) =
            ui.input(|input| wheel.read(input.smooth_scroll_delta(), input.zoom_delta()));
        camera = camera
            .panned(distance)
            .zoomed_at(f64::from(factor), at, response.rect);
    }
    camera
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_swaps_what_the_wheel_does() {
        let turned = Vec2::new(0.0, 200.0);
        assert_eq!(Wheel::Scrolls.read(turned, 1.0), (turned, 1.0));
        let (distance, factor) = Wheel::Zooms.read(turned, 1.0);
        assert_eq!(distance, Vec2::ZERO);
        assert!((factor - 1.0_f32.exp()).abs() < 1e-5);
        let (distance, factor) = Wheel::Zooms.read(Vec2::ZERO, 1.0_f32.exp());
        assert!((distance - turned).length() < 1e-3);
        assert!((factor - 1.0).abs() < 1e-5);
    }
}
