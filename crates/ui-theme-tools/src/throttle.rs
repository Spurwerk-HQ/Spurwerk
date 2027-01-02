// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The elements of a throttle (design system 15 §6).

use eframe::egui::RichText;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::TextToken;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::RadioGroup;
use spwk_ui_kit::api::Slider;
use spwk_ui_kit::api::SliderLine;
use spwk_ui_kit::api::ToggleButton;

use crate::stage::Stage;

/// The speed steps of DCC beyond standing still.
const STEPS: f64 = 126.0;
/// What the example does at the last step.
const KILOMETRES_PER_HOUR: f64 = 140.0;

/// How a throttle stands with its vehicle.
#[derive(Clone, Copy, Debug)]
enum Hold {
    Manual,
    Automatic,
    NoVehicle,
    Lost,
}

const HOLDS: [Hold; 4] = [Hold::Manual, Hold::Automatic, Hold::NoVehicle, Hold::Lost];

/// The page with the values of its throttles.
#[derive(Debug)]
pub(crate) struct ThrottlePage {
    step: f64,
    direction: usize,
    light: Marked,
}

impl Default for ThrottlePage {
    fn default() -> Self {
        Self {
            step: 56.0,
            direction: 0,
            light: Marked::Yes,
        }
    }
}

impl ThrottlePage {
    pub(crate) fn show(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        stage.caption(ui, MessageId::new("gallery-throttle-hint"));
        stage.cells(ui, &HOLDS, |ui, hold| self.throttle(ui, stage, hold));
    }

    fn throttle(&mut self, ui: &mut Ui, stage: Stage<'_>, hold: Hold) {
        match hold {
            Hold::Manual => stage.caption(ui, MessageId::new("gallery-throttle-manual")),
            Hold::Automatic => stage.caption(ui, MessageId::new("gallery-throttle-automatic")),
            Hold::NoVehicle => {
                return stage.caption(ui, MessageId::new("gallery-throttle-no-vehicle"));
            }
            Hold::Lost => {
                let text = stage.text(MessageId::new("gallery-throttle-lost"));
                let lost = Paragraph::new("lost", &text).kind(ParagraphKind::Error);
                lost.show(ui, stage.kit);
            }
        }
        if !matches!(hold, Hold::Manual) {
            ui.disable();
        }
        self.speed(ui, stage);
        self.direction(ui, stage);
        let stop = stage.text(MessageId::new("gallery-throttle-stop"));
        if Button::new("stop", &stop).show(ui, stage.kit).clicked() {
            self.step = 0.0;
        }
        let light = stage.text(MessageId::new("gallery-throttle-light"));
        let light = ToggleButton::new("light", &light).show(ui, stage.kit, self.light);
        self.light = light.unwrap_or(self.light);
    }

    fn speed(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        let whole = |value| Number { value, decimals: 0 };
        let speed = whole(self.step / STEPS * KILOMETRES_PER_HOUR);
        let kilometres = Arguments::new().number("speed", speed);
        let readout = MessageId::new("gallery-throttle-speed");
        let readout = stage.translator.text_with(readout, &kilometres);
        let font = stage.kit.font(TextToken::Speed);
        let colour = stage.kit.colour(ColourToken::TextPrimary);
        ui.label(RichText::new(&readout).font(font).color(colour));
        let steps = Arguments::new()
            .text("speed", &readout)
            .number("step", whole(self.step))
            .number("steps", whole(STEPS));
        let steps = stage
            .translator
            .text_with(MessageId::new("gallery-throttle-step"), &steps);
        let label = stage.text(MessageId::new("gallery-throttle-control"));
        let slider = Slider::new("speed", &label, &steps)
            .range(0.0..=STEPS, 1.0)
            .line(SliderLine::Vertical);
        self.step = slider.show(ui, stage.kit, self.step).unwrap_or(self.step);
    }

    fn direction(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        let options = [
            MessageId::new("gallery-throttle-forward"),
            MessageId::new("gallery-throttle-reverse"),
        ];
        let options = options.map(|option| stage.text(option));
        let options = options.each_ref().map(AsRef::as_ref);
        let label = stage.text(MessageId::new("gallery-throttle-direction"));
        let group = RadioGroup::new("direction", &label, &options);
        let chosen = group.show(ui, stage.kit, self.direction);
        self.direction = chosen.unwrap_or(self.direction);
    }
}
