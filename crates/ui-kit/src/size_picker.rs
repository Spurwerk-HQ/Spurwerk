// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control size saved independently of the available pointers (design system 05 §2).

use eframe::egui::Ui;
use flieder_egui::Density;
use flieder_egui::density_picker;
use flieder_egui::design::{Capabilities, DensityPreference};
use flieder_egui::status;
use spwk_ports_platform::api::{ControlSize, InputCapabilities};

use crate::field;
use crate::kit::Kit;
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
    /// Large controls for confirmed touch input.
    pub touch: &'label str,
    /// Why a saved desktop size is overridden.
    pub override_notice: &'label str,
}

impl SizePicker<'_> {
    /// Shows the saved choice, returning a change only on activation.
    pub fn show(&self, ui: &mut Ui, kit: &Kit, saved: ControlSize) -> Option<ControlSize> {
        let id = ui.make_persistent_id("control-size");
        field::label(ui, kit, id, self.label);
        let labels = [
            (ControlSize::Automatic, self.automatic),
            (ControlSize::Comfortable, self.comfortable),
            (ControlSize::Compact, self.compact),
            (ControlSize::Touch, self.touch),
        ];
        let lookup = |choice| {
            labels
                .into_iter()
                .find(|(size, _)| preference(*size) == choice)
        };
        let picker = |ui: &mut Ui| {
            density_picker::show(
                ui,
                id,
                self.label,
                preference(saved),
                kit.input,
                Density::Comfortable,
                |choice| lookup(choice).map_or(self.automatic, |(_, label)| label),
            )
        };
        let next = match style::view(kit) {
            Some(view) => view.scope(ui, id.with("view"), picker).inner,
            None => picker(ui),
        };
        if kit.input == Capabilities::Touch
            && matches!(saved, ControlSize::Compact | ControlSize::Comfortable)
        {
            status::show(ui, id.with("override"), self.override_notice);
        }
        next.and_then(lookup).map(|(size, _)| size)
    }
}
