// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Buttons, boxes and sliders.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::ButtonVariant;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::CheckState;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::RadioGroup;
use spwk_ui_kit::api::SizePicker;
use spwk_ui_kit::api::Slider;
use spwk_ui_kit::api::Switch;
use spwk_ui_kit::api::ToggleButton;

use crate::samples::Samples;
use crate::stage::Stage;

pub(crate) fn show(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    buttons(ui, stage);
    marks(ui, stage, samples);
    choices(ui, stage, samples);
    sizes(ui, stage, samples);
}

fn buttons(ui: &mut Ui, stage: Stage<'_>) {
    for (title, variant) in [
        (MessageId::new("gallery-button"), ButtonVariant::Standard),
        (
            MessageId::new("gallery-button-primary"),
            ButtonVariant::Primary,
        ),
        (
            MessageId::new("gallery-button-destructive"),
            ButtonVariant::Destructive,
        ),
    ] {
        stage.states(ui, title, |ui, kit, state| {
            Button::new("button", state).variant(variant).show(ui, kit);
        });
    }
}

/// What is on or off, each state in a row of its own.
fn marks(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let other = match samples.marked {
        Marked::Yes => Marked::No,
        Marked::No => Marked::Yes,
    };
    let marked = samples.marked;
    for (title, state) in [
        (MessageId::new("gallery-toggle"), marked),
        (MessageId::new("gallery-toggle-other"), other),
    ] {
        stage.states(ui, title, |ui, kit, name| {
            let changed = ToggleButton::new("toggle", name).show(ui, kit, state);
            if changed.is_some() {
                samples.marked = other;
            }
        });
    }
    for (title, state) in [
        (MessageId::new("gallery-switch"), marked),
        (MessageId::new("gallery-switch-other"), other),
    ] {
        stage.states(ui, title, |ui, kit, name| {
            let changed = Switch::new("switch", name).show(ui, kit, state);
            if changed.is_some() {
                samples.marked = other;
            }
        });
    }
    for (title, state) in [
        (MessageId::new("gallery-check"), marked.into()),
        (MessageId::new("gallery-check-other"), other.into()),
        (MessageId::new("gallery-check-mixed"), CheckState::Mixed),
    ] {
        stage.states(ui, title, |ui, kit, name| {
            let changed = CheckBox::new("check", name).show(ui, kit, state);
            if changed.is_some() {
                samples.marked = other;
            }
        });
    }
}

fn choices(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let options = [
        MessageId::new("gallery-first"),
        MessageId::new("gallery-second"),
    ];
    let options = options.map(|option| stage.text(option));
    let options = options.each_ref().map(AsRef::as_ref);
    stage.states(ui, MessageId::new("gallery-radio"), |ui, kit, name| {
        let group = RadioGroup::new("radio", name, &options);
        samples.choice = group
            .show(ui, kit, samples.choice)
            .unwrap_or(samples.choice);
    });
    stage.states(ui, MessageId::new("gallery-drop-down"), |ui, kit, name| {
        let field = DropDown::new("drop-down", name, &options);
        samples.choice = field
            .show(ui, kit, samples.choice)
            .unwrap_or(samples.choice);
    });
    stage.states(ui, MessageId::new("gallery-slider"), |ui, kit, name| {
        let percent = Number {
            value: samples.share * 100.0,
            decimals: 0,
        };
        let percent = Arguments::new().number("percent", percent);
        let percent = stage
            .translator
            .text_with(MessageId::new("gallery-percent"), &percent);
        let slider = Slider::new("slider", name, &percent);
        samples.share = slider.show(ui, kit, samples.share).unwrap_or(samples.share);
    });
}

fn sizes(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let title = MessageId::new("settings-control-size");
    stage.states(ui, title, |ui, kit, name| {
        let picker = SizePicker {
            label: name,
            automatic: &stage.text(MessageId::new("settings-control-size-automatic")),
            comfortable: &stage.text(MessageId::new("settings-control-size-comfortable")),
            compact: &stage.text(MessageId::new("settings-control-size-compact")),
            touch: &stage.text(MessageId::new("settings-control-size-touch")),
            override_notice: &stage.text(MessageId::new("gallery-control-size-override")),
        };
        if let Some(size) = picker.show(ui, kit, samples.size) {
            samples.size = size;
        }
    });
}
