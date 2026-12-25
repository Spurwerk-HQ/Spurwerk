// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The safety controls in every window (design system 16).

use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_hal::api::TrackPower;
use spwk_l10n::api::Translator;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::PowerLabel;
use spwk_ui_kit::api::PowerState;
use spwk_ui_kit::api::TrackPowerControl;
use spwk_ui_kit::api::Urgency;

use crate::operation_desk::OperationBusy;
use crate::operation_desk::OperationDesk;

/// How often the windows look for a new state while a command station is connected.
///
/// The runtime never wakes the windows itself, so that it shares no lock with them.
const POLL: Duration = Duration::from_millis(50);

/// Follows the operation and keeps what the safety controls show.
#[derive(Debug)]
pub(crate) struct Safety {
    desk: Box<dyn OperationDesk>,
    view: SafetyView,
}

/// What the safety controls show in this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SafetyView {
    power: LayoutPower,
    switching: Switching,
    urgency: Urgency,
}

/// Whether the user can switch the track power.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Switching {
    #[default]
    Impossible,
    Possible,
}

/// What the user did with a safety control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SafetyAction {
    /// Wants the track power switched.
    SwitchTrackPower(TrackPower),
}

impl Safety {
    pub(crate) fn new(desk: Box<dyn OperationDesk>) -> Self {
        Self {
            desk,
            view: SafetyView::default(),
        }
    }

    /// Takes in the newest state and says what the controls show.
    pub(crate) fn follow(&mut self, context: &Context) -> SafetyView {
        let snapshot = self.desk.snapshot();
        let power = snapshot.track_power();
        if power != self.view.power {
            self.view.urgency = urgency(self.view.power, power);
            self.view.power = power;
        }
        self.view.switching = if snapshot.can_switch_track_power() {
            Switching::Possible
        } else {
            Switching::Impossible
        };
        if !snapshot.connections.is_empty() {
            context.request_repaint_after(POLL);
        }
        self.view
    }

    /// Does what the user asked for.
    pub(crate) fn act(&mut self, action: SafetyAction) -> Result<(), OperationBusy> {
        let SafetyAction::SwitchTrackPower(power) = action;
        self.desk.ask(Request::SwitchTrackPower(power))
    }
}

/// Power that goes off without anyone asking for it is read at once.
const fn urgency(before: LayoutPower, now: LayoutPower) -> Urgency {
    let was_on = matches!(before, LayoutPower::On | LayoutPower::PartlyOn);
    let is_lost = matches!(
        now,
        LayoutPower::Off | LayoutPower::PartlyOn | LayoutPower::Unknown
    );
    if was_on && is_lost {
        Urgency::Assertive
    } else {
        Urgency::Polite
    }
}

impl SafetyView {
    /// Adds the row of the safety controls to `ui`, unless nothing connected has to do with them.
    pub(crate) fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> Option<SafetyAction> {
        let state = power_state(self.power)?;
        spwk_ui_kit::api::show_safety_row(ui, kit, |ui| {
            let name = translator.text(MessageId::new("track-power"));
            let control = TrackPowerControl::new(&name, state).urgency(self.urgency);
            let width = ui.available_width();
            let is_clicked = ui
                .add_enabled_ui(self.switching == Switching::Possible, |ui| {
                    let label = |state| power_label(state, translator);
                    control.show(ui, kit, width, label).clicked()
                })
                .inner;
            is_clicked.then(|| SafetyAction::SwitchTrackPower(next(state)))
        })
    }
}

const fn power_state(power: LayoutPower) -> Option<PowerState> {
    Some(match power {
        LayoutPower::None => return None,
        LayoutPower::Unknown => PowerState::Unknown,
        LayoutPower::Off => PowerState::Off,
        LayoutPower::On => PowerState::On,
        LayoutPower::PartlyOn => PowerState::PartlyOn,
        LayoutPower::SwitchingOn => PowerState::SwitchingOn,
        LayoutPower::SwitchingOff => PowerState::SwitchingOff,
    })
}

/// What activating the control asks for: power comes on only from a layout that is known to be off.
const fn next(state: PowerState) -> TrackPower {
    match state {
        PowerState::Off => TrackPower::On,
        PowerState::On
        | PowerState::SwitchingOn
        | PowerState::SwitchingOff
        | PowerState::PartlyOn
        | PowerState::Unknown => TrackPower::Off,
    }
}

fn power_label(state: PowerState, translator: &Translator) -> PowerLabel {
    let (full, short) = match state {
        PowerState::Off => (
            MessageId::new("track-power-off"),
            MessageId::new("track-power-off-short"),
        ),
        PowerState::On => (
            MessageId::new("track-power-on"),
            MessageId::new("track-power-on-short"),
        ),
        PowerState::SwitchingOn => (
            MessageId::new("track-power-switching-on"),
            MessageId::new("track-power-switching-on-short"),
        ),
        PowerState::SwitchingOff => (
            MessageId::new("track-power-switching-off"),
            MessageId::new("track-power-switching-off-short"),
        ),
        PowerState::PartlyOn => (
            MessageId::new("track-power-partly-on"),
            MessageId::new("track-power-partly-on-short"),
        ),
        PowerState::Unknown => (
            MessageId::new("track-power-unknown"),
            MessageId::new("track-power-unknown-short"),
        ),
    };
    PowerLabel {
        full: translator.text(full).into_owned(),
        short: translator.text(short).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_power_that_goes_off_unasked_is_read_at_once() {
        use LayoutPower as Power;
        for (before, now, expected) in [
            (Power::On, Power::Off, Urgency::Assertive),
            (Power::On, Power::PartlyOn, Urgency::Assertive),
            (Power::PartlyOn, Power::Unknown, Urgency::Assertive),
            (Power::On, Power::SwitchingOff, Urgency::Polite),
            (Power::SwitchingOff, Power::Off, Urgency::Polite),
            (Power::SwitchingOn, Power::On, Urgency::Polite),
        ] {
            assert_eq!(urgency(before, now), expected, "{before:?} {now:?}");
        }
    }

    #[test]
    fn power_comes_on_only_from_a_layout_that_is_off() {
        for state in PowerState::ALL {
            let is_on = next(state) == TrackPower::On;
            assert_eq!(is_on, state == PowerState::Off, "{state:?}");
        }
    }
}
