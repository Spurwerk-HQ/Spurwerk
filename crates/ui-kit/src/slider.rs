// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The slider (design system 11 §6).

use std::ops::RangeInclusive;

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs;
use flieder_egui::inputs::Scale;

use crate::kit::Kit;

/// A value in a range, of which the position matters more than the exact number.
#[derive(Clone, Debug)]
#[must_use = "a slider does nothing until it is shown"]
pub struct Slider<'a> {
    key: IdSalt,
    label: &'a str,
    text: &'a str,
    range: RangeInclusive<f64>,
    step: f64,
    line: SliderLine,
}

/// Which way the values of a slider grow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderLine {
    /// To the right.
    #[default]
    Horizontal,
    /// Upwards.
    Vertical,
}

impl<'a> Slider<'a> {
    /// A slider from 0 to 1 in steps of a hundredth, with a key that is unique among the elements
    /// beside it and the same in every frame.
    ///
    /// `text` is the value with its unit, as the user reads it.
    pub fn new(key: impl AsIdSalt, label: &'a str, text: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            text,
            range: 0.0..=1.0,
            step: 0.01,
            line: SliderLine::Horizontal,
        }
    }

    /// Sets the values that the slider takes, `step` apart.
    pub const fn range(mut self, range: RangeInclusive<f64>, step: f64) -> Self {
        self.range = range;
        self.step = step;
        self
    }

    /// Sets which way the values grow.
    pub const fn line(mut self, line: SliderLine) -> Self {
        self.line = line;
        self
    }

    /// Adds the slider to `ui` between its label and its value, and returns another value once the
    /// user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: f64) -> Option<f64> {
        kit.input(ui, |ui| {
            let id = ui.make_persistent_id(self.key);
            let Ok(scale) = Scale::try_new(self.range, self.step) else {
                ui.add_enabled_ui(false, |ui| {
                    ui.label(self.label);
                    ui.label(self.text);
                });
                return None;
            };
            let scale = scale.with_step_aligned_pages();
            let slider = inputs::Slider::new(id, self.label, scale);
            let slider = match self.line {
                SliderLine::Vertical => slider.vertical(),
                SliderLine::Horizontal => slider,
            };
            slider.show(ui, value, |_| self.text.to_owned())
        })
    }
}

#[cfg(test)]
mod tests;
