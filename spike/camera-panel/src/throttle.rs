// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A rough throttle after design system 15 §6, only as the host of the train camera: it drives
//! nothing.

use eframe::egui::{self, RichText, Slider, Ui, accesskit};

/// Highest speed step of the fake decoder.
const STEPS: u8 = 126;
/// Top speed of the fake speed profile, in km/h.
const VMAX_KMH: f32 = 100.0;

/// Direction of travel.
#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Reverse,
    Forward,
}

/// The throttle's own state.
pub struct Throttle {
    pub vehicle: &'static str,
    pub address: u16,
    pub step: u8,
    pub direction: Direction,
    pub functions: [bool; 5],
}

impl Throttle {
    pub fn new() -> Self {
        Self {
            vehicle: "BR 212 (DB)",
            address: 3,
            step: 56,
            direction: Direction::Forward,
            functions: [true, false, false, false, false],
        }
    }

    /// Header line: name, address, control mode and backend label.
    pub fn header(&self, ui: &mut Ui) {
        ui.label(RichText::new(self.vehicle).strong().size(16.0));
        ui.label(format!("Address {} · Manual · Virtual layout", self.address));
    }

    /// Speed, direction, stop and functions, laid out vertically.
    pub fn controls(&mut self, ui: &mut Ui) {
        let kmh = f32::from(self.step) / f32::from(STEPS) * VMAX_KMH;
        ui.horizontal(|ui| {
            let value_text = format!("{kmh:.0} km/h, step {} of {STEPS}", self.step);
            let r = ui.add(
                Slider::new(&mut self.step, 0..=STEPS)
                    .vertical()
                    .show_value(false)
                    .text(""),
            );
            ui.ctx().accesskit_node_builder(r.id, |n| {
                n.set_label(format!("Speed of {}", self.vehicle));
                n.set_value(value_text);
            });
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("{kmh:.0} km/h")).size(28.0).monospace());
                ui.label(format!("step {} of {STEPS}", self.step));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.direction, Direction::Reverse, "Reverse");
                    ui.radio_value(&mut self.direction, Direction::Forward, "Forward");
                });
                if ui.button("Stop").clicked() {
                    self.step = 0;
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            const NAMES: [&str; 5] = ["F0 Light", "F1 Sound", "F2 Horn", "F3 Cab light", "F4 Shunting"];
            for (on, name) in self.functions.iter_mut().zip(NAMES) {
                ui.toggle_value(on, name);
            }
        });
    }
}

/// Gives the throttle its `Group` node named after its vehicle.
pub fn group(ui: &mut Ui, vehicle: &str, add: impl FnOnce(&mut Ui)) {
    let builder = egui::UiBuilder::new()
        .id_salt(("throttle", vehicle))
        .accessibility_role(accesskit::Role::Group)
        .accessibility_label(format!("Throttle {vehicle}"));
    ui.scope_builder(builder, add);
}
