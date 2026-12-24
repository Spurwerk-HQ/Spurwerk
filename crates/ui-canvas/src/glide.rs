// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The camera on its way to another view.

use eframe::egui::Ui;
use spwk_theme::api::DurationToken;
use spwk_theme::api::EasingToken;
use spwk_ui_kit::api::Kit;

use crate::camera::Camera;

/// A movement of the camera that began at a time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide {
    from: Camera,
    to: Camera,
    /// The time of egui's input at the start, in seconds.
    start: f64,
}

impl Glide {
    pub(crate) fn new(ui: &Ui, from: Camera, to: Camera) -> Self {
        Self {
            from,
            to,
            start: ui.input(|input| input.time),
        }
    }

    /// The camera in this frame and whether it has arrived.
    pub(crate) fn camera(self, ui: &Ui, kit: &Kit) -> (Camera, bool) {
        let duration = f64::from(kit.seconds(DurationToken::MotionSlow));
        let passed = ui.input(|input| input.time) - self.start;
        if passed >= duration {
            return (self.to, true);
        }
        ui.request_repaint();
        let easing = kit.theme().easing(EasingToken::Move);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a share from 0 to 1 needs no more digits"
        )]
        let progress = easing.progress_at((passed / duration) as f32);
        (self.from.towards(self.to, f64::from(progress)), false)
    }
}
