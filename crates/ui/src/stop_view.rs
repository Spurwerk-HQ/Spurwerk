// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the windows show of the emergency stop (design system 16 §3 and §6).

use eframe::egui::Ui;
use spwk_emergency_stop::api::LaneProgress;
use spwk_emergency_stop::api::LaneState;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::Stop;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::Watched;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::EmergencyStopControl;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::StopBand;
use spwk_ui_kit::api::StopBandFocus;
use spwk_ui_kit::api::StopLine;
use spwk_ui_kit::api::StopOutcome;
use spwk_ui_kit::api::StopProgress;
use spwk_ui_kit::api::StopState;

use crate::shortcut_text;

/// Runs `show` with the control in the present state.
pub(crate) fn with_control<T>(
    kit: &Kit,
    translator: &Translator,
    state: &LatchState,
    show: impl FnOnce(EmergencyStopControl<'_>) -> T,
) -> T {
    let ready = translator.text(MessageId::new("emergency-stop"));
    let triggered = translator.text(MessageId::new("emergency-stop-active"));
    let keys = shortcut_text::stop_keys(kit.platform(), translator);
    let state = if state.stop.is_some() {
        StopState::Triggered
    } else {
        StopState::Ready
    };
    show(EmergencyStopControl::new(&ready, &triggered, &keys).state(state))
}

/// Adds the band about `stop`, which `state` has, to `ui` and returns whether the user releases it.
pub(crate) fn show_band(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    (stop, state): (Stop, &LatchState),
    focus: StopBandFocus,
) -> bool {
    let lanes = &state.lanes;
    let name = translator.text(MessageId::new("emergency-stop"));
    let title = title(stop.cause, lanes, translator);
    let release = translator.text(MessageId::new("emergency-stop-release"));
    let (outcome, text) = if state.is_confirmed() {
        let text = MessageId::new("emergency-stop-complete");
        (StopOutcome::Confirmed, text)
    } else {
        let text = MessageId::new("emergency-stop-unconfirmed");
        (StopOutcome::Unconfirmed, text)
    };
    let outcome_text = translator.text(text);
    let mut reports: Vec<_> = lanes.iter().map(|lane| line(lane, translator)).collect();
    if reports.is_empty() {
        let text = translator.text(MessageId::new("emergency-stop-no-station"));
        reports.push(StopLine {
            text: text.into_owned(),
            progress: StopProgress::Lost,
        });
    }
    let mut band = StopBand::new(&name, &title, &reports).release(&release);
    if !lanes.is_empty() {
        band = band.outcome(outcome, &outcome_text);
    }
    band.show(ui, kit, focus)
}

/// Adds a band to `ui` while a command station has not confirmed the stop that the user has
/// released, and returns whether the user closes it.
pub(crate) fn show_warning(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    state: &LatchState,
) -> bool {
    let lines: Vec<_> = state
        .unconfirmed()
        .map(|lane| line(lane, translator))
        .collect();
    if lines.is_empty() {
        return false;
    }
    let name = translator.text(MessageId::new("emergency-stop"));
    let title = translator.text(MessageId::new("emergency-stop-released-unconfirmed"));
    let close = translator.text(MessageId::new("emergency-stop-close-warning"));
    StopBand::new(&name, &title, &lines)
        .close(&close)
        .show(ui, kit, StopBandFocus::Left)
}

/// What stopped the layout.
fn title(cause: StopCause, lanes: &[LaneState], translator: &Translator) -> String {
    let named = |id, connection| {
        let lane = lanes.iter().find(|lane| lane.id == connection);
        let name = lane.map_or("", |lane| &lane.name);
        translator.text_with(id, &Arguments::new().text("name", name))
    };
    let id = match cause {
        StopCause::Station(connection) => {
            return named(MessageId::new("emergency-stop-cause-station"), connection);
        }
        StopCause::LostConnection(connection) => {
            return named(
                MessageId::new("emergency-stop-cause-lost-connection"),
                connection,
            );
        }
        StopCause::Input(StopInput::Shortcut) => MessageId::new("emergency-stop-cause-shortcut"),
        StopCause::Input(StopInput::Quit) => MessageId::new("emergency-stop-cause-quitting"),
        StopCause::Input(StopInput::SystemEnd) => MessageId::new("emergency-stop-cause-system-end"),
        StopCause::Silence(Watched::Windows) => {
            MessageId::new("emergency-stop-cause-window-watchdog")
        }
        StopCause::Silence(Watched::Runtime) => {
            MessageId::new("emergency-stop-cause-runtime-watchdog")
        }
        StopCause::Input(StopInput::Control | _) | _ => {
            MessageId::new("emergency-stop-cause-control")
        }
    };
    translator.text(id).into_owned()
}

fn line(lane: &LaneState, translator: &Translator) -> StopLine {
    let (id, progress) = match lane.progress {
        LaneProgress::Sending => (
            MessageId::new("emergency-stop-sending"),
            StopProgress::Awaited,
        ),
        LaneProgress::Sent => (MessageId::new("emergency-stop-sent"), StopProgress::Awaited),
        LaneProgress::Confirmed => (
            MessageId::new("emergency-stop-confirmed"),
            StopProgress::Confirmed,
        ),
        LaneProgress::Lost => (MessageId::new("emergency-stop-lost"), StopProgress::Lost),
    };
    let name = Arguments::new().text("name", &lane.name);
    StopLine {
        text: translator.text_with(id, &name),
        progress,
    }
}
