// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The emergency-stop control on a screen of its own.

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use spwk_ui_kit::api::EmergencyStopControl;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

const LABEL: &str = "Emergency stop";

/// A window with the control, which is drawn already.
pub(super) struct Screen {
    harness: Harness<'static, bool>,
}

impl Screen {
    pub(super) fn open() -> Self {
        let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Linux);
        let installed = kit.clone();
        let harness = Harness::builder()
            .with_context_setup(move |context| installed.install(context))
            .build_ui_state(
                move |ui, is_triggered: &mut bool| {
                    *is_triggered |= EmergencyStopControl::new(LABEL, LABEL, "").show(ui, &kit);
                },
                false,
            );
        Self { harness }
    }

    /// Presses the control and says whether it triggers the stop in the frame of the press.
    pub(super) fn press(&mut self) -> bool {
        *self.harness.state_mut() = false;
        let pos = self.harness.get_by_label(LABEL).rect().center();
        for pressed in [true, false] {
            self.harness.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.step();
        *self.harness.state()
    }
}
