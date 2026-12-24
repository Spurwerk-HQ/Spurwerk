// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the keys do on the canvas (design system 14 §6).

use std::mem;

use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Ui;
use spwk_geometry::api::Placement;
use spwk_project::api::Command;
use spwk_shared_kernel::api::Angle;

use super::PlanCanvas;
use super::PlanRequest;
use super::PlanView;
use super::pointer::can_edit;
use super::pointer::moving;
use crate::camera::Camera;
use crate::gesture::Gesture;
use crate::keyboard;
use crate::keyboard::KeyAction;
use crate::keyboard::Reach;
use crate::selection::Selection;
use crate::tool::Tool;

impl PlanCanvas {
    /// Does what a key press asks for; returns the camera after it.
    pub(super) fn follow_keys(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        selection: &mut Selection,
    ) -> (Camera, Option<PlanRequest>) {
        if selection.focused().is_none()
            && let Some(first) = self.plan.first()
        {
            selection.focus(first);
        }
        if ui.input(|input| input.key_released(Key::Space)) && !mem::take(&mut self.has_panned) {
            if let Some(focused) = selection.focused()
                && self.hand.is_none()
                && self.measurement.is_none()
            {
                selection.toggle(focused);
            }
            return (camera, None);
        }
        let action = keyboard::read(ui);
        if self.hand.is_some() {
            return match action {
                Some(action) => self.move_hand(ui, view, response, camera, action),
                None => (camera, None),
            };
        }
        if matches!(
            self.gesture,
            Some(Gesture::Draw { .. } | Gesture::Bend { .. })
        ) {
            return (camera, None);
        }
        if self.measurement.is_some() {
            let camera = action.map_or(camera, |action| {
                self.key_measurement(view, response, camera, action)
            });
            return (camera, None);
        }
        match action {
            Some(KeyAction::Go(direction, reach)) => {
                let focused = selection.focused();
                let next = focused.and_then(|from| self.plan.next(from, direction));
                let Some(next) = next else {
                    return (camera, None);
                };
                if reach == Reach::Selection {
                    selection.add(focused.into_iter().chain([next]));
                }
                selection.focus(next);
                let bounds = self.plan.extent(next);
                let camera = bounds.map(|bounds| camera.revealing(bounds, response.rect.size()));
                (camera.unwrap_or(self.camera.unwrap_or_default()), None)
            }
            Some(KeyAction::Nudge(distance)) => {
                let movement = Placement::new(distance, Angle::ZERO);
                let request = can_edit(view, selection).then(|| moving(selection, movement));
                (camera, request)
            }
            Some(KeyAction::Remove) => {
                let removal = || Command::Remove(selection.objects().clone());
                let request = can_edit(view, selection).then(|| PlanRequest::Edit(removal()));
                (camera, request)
            }
            Some(KeyAction::Inspect) => {
                if let Some(focused) = selection
                    .focused()
                    .filter(|_| selection.objects().is_empty())
                {
                    selection.choose(focused);
                }
                (camera, Some(PlanRequest::Inspect))
            }
            Some(KeyAction::Cancel) => {
                if self.gesture.take().is_none() && mem::take(&mut self.tool) == Tool::Select {
                    selection.clear();
                }
                (camera, None)
            }
            None => (camera, None),
        }
    }
}
