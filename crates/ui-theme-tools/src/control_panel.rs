// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The states of the control panel (design system 03 §8, 15 §4).

use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::SignalAspect;
use spwk_ui_kit::api::TrackState;
use spwk_ui_kit::api::paint_signal;
use spwk_ui_kit::api::paint_track;

use crate::stage::Stage;

const TRACK: [(MessageId, TrackState); 6] = [
    (MessageId::new("gallery-track-free"), TrackState::Free),
    (
        MessageId::new("gallery-track-train"),
        TrackState::TrainRoute,
    ),
    (
        MessageId::new("gallery-track-shunting"),
        TrackState::ShuntingRoute,
    ),
    (
        MessageId::new("gallery-track-occupied"),
        TrackState::Occupied,
    ),
    (MessageId::new("gallery-track-unknown"), TrackState::Unknown),
    (
        MessageId::new("gallery-track-short"),
        TrackState::ShortCircuit,
    ),
];

const SIGNALS: [(MessageId, SignalAspect); 5] = [
    (MessageId::new("gallery-signal-stop"), SignalAspect::Stop),
    (
        MessageId::new("gallery-signal-proceed"),
        SignalAspect::Proceed,
    ),
    (
        MessageId::new("gallery-signal-caution"),
        SignalAspect::Caution,
    ),
    (
        MessageId::new("gallery-signal-shunting"),
        SignalAspect::Shunting,
    ),
    (
        MessageId::new("gallery-signal-unknown"),
        SignalAspect::Unknown,
    ),
];

pub(crate) fn show(ui: &mut Ui, stage: Stage<'_>) {
    let ground = stage.kit.colour(ColourToken::CanvasBackground);
    let padding = stage.kit.length(LengthToken::Space2);
    stage.section(ui, MessageId::new("gallery-track"), |ui| {
        stage.cells(ui, &TRACK, |ui, (name, state)| {
            let place = stage.space(ui, 1.0);
            ui.painter().rect_filled(place, 0.0, ground);
            let ends = place.shrink(padding);
            let ends = [ends.left_center(), ends.right_center()];
            paint_track(ui.painter(), stage.kit, ends, state);
            stage.caption(ui, name);
        });
    });
    stage.section(ui, MessageId::new("gallery-signals"), |ui| {
        stage.cells(ui, &SIGNALS, |ui, (name, aspect)| {
            let place = stage.space(ui, 1.0);
            ui.painter().rect_filled(place, 0.0, ground);
            paint_signal(ui.painter(), stage.kit, place.center(), aspect);
            stage.caption(ui, name);
        });
    });
}
