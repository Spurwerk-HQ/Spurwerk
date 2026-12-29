// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control size saved independently of the available pointers (design system 05 §2).

use eframe::egui::{Id, Ui};
use flieder_egui::Density;
use flieder_egui::density_picker;
use flieder_egui::design::{Capabilities, DensityPreference};
use flieder_egui::segmented::{Preview, PreviewState};
use flieder_egui::status;
use spwk_ports_platform::api::{ControlSize, InputCapabilities};

use crate::field;
use crate::kit::Kit;
use crate::pose::Pose;
use crate::style;

pub(crate) const fn preference(size: ControlSize) -> DensityPreference {
    match size {
        ControlSize::Automatic => DensityPreference::Automatic,
        ControlSize::Comfortable => DensityPreference::Comfortable,
        ControlSize::Compact => DensityPreference::Compact,
        ControlSize::Touch => DensityPreference::Touch,
    }
}

pub(crate) const fn capabilities(input: InputCapabilities) -> Capabilities {
    match input {
        InputCapabilities::Precise => Capabilities::Precise,
        InputCapabilities::Touch => Capabilities::Touch,
        InputCapabilities::Hybrid => Capabilities::Hybrid,
        InputCapabilities::Unknown => Capabilities::Unknown,
    }
}

/// The translated label, choices and explanation of a device override.
#[derive(Clone, Copy, Debug)]
pub struct SizePicker<'label> {
    /// Visible and accessible name of the radio group.
    pub label: &'label str,
    /// Follows the available input devices.
    pub automatic: &'label str,
    /// Standard desktop controls.
    pub comfortable: &'label str,
    /// Smaller desktop controls.
    pub compact: &'label str,
    /// Large controls on all devices.
    pub touch: &'label str,
    /// Why a saved desktop size is overridden.
    pub override_notice: &'label str,
}

impl SizePicker<'_> {
    /// Shows the saved choice, returning a change only on activation.
    pub fn show(&self, ui: &mut Ui, kit: &Kit, saved: ControlSize) -> Option<ControlSize> {
        let next = self.with_picker(ui, kit, saved, |ui, id| {
            density_picker::show(
                ui,
                id,
                self.label,
                preference(saved),
                kit.input,
                Density::Comfortable,
                |choice| self.caption(choice),
            )
        });
        next.and_then(|choice| self.option(choice))
            .map(|(size, _)| size)
    }

    /// Illustrates the kit's pose on `target` without taking focus or accepting input.
    pub fn preview(&self, ui: &mut Ui, kit: &Kit, selected: ControlSize, target: ControlSize) {
        let state = match (ui.is_enabled(), kit.pose()) {
            (false, _) => PreviewState::Disabled,
            (true, None | Some(Pose::Rest)) => PreviewState::Rest,
            (true, Some(Pose::Hovered)) => PreviewState::Hovered,
            (true, Some(Pose::Pressed)) => PreviewState::Pressed,
            (true, Some(Pose::Focused)) => PreviewState::Focused,
        };
        let sample = Preview {
            selected: preference(selected),
            target: preference(target),
            state,
        };
        self.with_picker(ui, kit, selected, |ui, id| {
            density_picker::preview(
                ui,
                id,
                self.label,
                sample,
                kit.input,
                Density::Comfortable,
                |choice| self.caption(choice),
            );
        });
    }

    fn option(&self, choice: DensityPreference) -> Option<(ControlSize, &str)> {
        [
            (ControlSize::Automatic, self.automatic),
            (ControlSize::Comfortable, self.comfortable),
            (ControlSize::Compact, self.compact),
            (ControlSize::Touch, self.touch),
        ]
        .into_iter()
        .find(|(size, _)| preference(*size) == choice)
    }

    fn caption(&self, choice: DensityPreference) -> &str {
        self.option(choice)
            .map_or(self.automatic, |(_, label)| label)
    }

    fn with_picker<R>(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        selected: ControlSize,
        draw: impl FnOnce(&mut Ui, Id) -> R,
    ) -> R {
        let id = ui.make_persistent_id("control-size");
        field::label(ui, kit, id, self.label);
        let picker = |ui: &mut Ui| draw(ui, id);
        let response = match style::view(kit) {
            Some(view) => view.scope(ui, id.with("view"), picker).inner,
            None => picker(ui),
        };
        if kit.input != Capabilities::Precise
            && matches!(selected, ControlSize::Compact | ControlSize::Comfortable)
        {
            status::show(ui, id.with("override"), self.override_notice);
        }
        response
    }
}
