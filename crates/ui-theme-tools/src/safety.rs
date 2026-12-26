// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The safety controls (design system 16), connected to nothing.

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::StopControl;
use spwk_ui_kit::api::StopState;
use spwk_ui_kit::api::TrackPower;
use spwk_ui_kit::api::TrackPowerControl;
use spwk_ui_kit::api::TrackPowerLabels;

use crate::stage::Stage;

const POWERS: [TrackPower; 5] = [
    TrackPower::Off,
    TrackPower::On,
    TrackPower::SwitchingOn,
    TrackPower::PartlyOn,
    TrackPower::Unknown,
];

/// The page, which remembers that the user tried a control.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SafetyPage {
    was_used: bool,
}

impl SafetyPage {
    pub(crate) fn show(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        stage.caption(ui, MessageId::new("gallery-safety-hint"));
        for (title, label, state) in [
            (
                MessageId::new("gallery-stop"),
                MessageId::new("gallery-stop-idle"),
                StopState::Idle,
            ),
            (
                MessageId::new("gallery-stop-active"),
                MessageId::new("gallery-stop-triggered"),
                StopState::Triggered,
            ),
        ] {
            let label = stage.text(label);
            self.always_usable(ui, stage, title, |ui, kit| {
                StopControl::new("stop", &label, state)
                    .show(ui, kit)
                    .is_some()
            });
        }
        self.power(ui, stage);
        if self.was_used {
            stage.caption(ui, MessageId::new("gallery-safety-used"));
        }
    }

    fn power(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        let name = stage.text(MessageId::new("gallery-power"));
        let labels = TrackPowerLabels {
            off: &stage.text(MessageId::new("gallery-power-off")),
            on: &stage.text(MessageId::new("gallery-power-on")),
            switching_on: &stage.text(MessageId::new("gallery-power-switching")),
            partly_on: &stage.text(MessageId::new("gallery-power-partly")),
            unknown: &stage.text(MessageId::new("gallery-power-unknown")),
        };
        for power in POWERS {
            let title = match power {
                TrackPower::Off => MessageId::new("gallery-power-off"),
                TrackPower::On => MessageId::new("gallery-power-on"),
                TrackPower::SwitchingOn => MessageId::new("gallery-power-switching"),
                TrackPower::PartlyOn => MessageId::new("gallery-power-partly"),
                TrackPower::Unknown => MessageId::new("gallery-power-unknown"),
            };
            self.always_usable(ui, stage, title, |ui, kit| {
                let control = TrackPowerControl::new("power", &name, labels, power);
                control.show(ui, kit).clicked()
            });
        }
    }

    /// Shows a control that is never unavailable in its other states.
    fn always_usable(
        &mut self,
        ui: &mut Ui,
        stage: Stage<'_>,
        title: MessageId,
        mut show: impl FnMut(&mut Ui, &Kit) -> bool,
    ) {
        stage.safety_poses(ui, title, |ui, kit, _| {
            ScrollArea::horizontal().show(ui, |ui| self.was_used |= show(ui, kit));
        });
    }
}
