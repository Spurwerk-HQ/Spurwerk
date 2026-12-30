// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The slider (design system 11 §6).

use std::ops::RangeInclusive;

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs;
use flieder_egui::inputs::Scale;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// The height of the throttle in control heights.
const VERTICAL_CONTROLS: f32 = 4.0;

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
    face: SliderFace,
}

/// Whose looks a slider has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderFace {
    /// Its own, between its label and its value.
    Labelled,
    /// Those of the speed control of a throttle, which says name and speed itself.
    Throttle,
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
            face: SliderFace::Labelled,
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

    /// Makes it the speed control of a throttle: upright, with a thumb for touch, without texts.
    pub(crate) const fn for_throttle(mut self) -> Self {
        self.line = SliderLine::Vertical;
        self.face = SliderFace::Throttle;
        self
    }

    /// Minimum diameter before Flieder adds the thumb outline.
    pub(crate) fn throttle_minimum(kit: &Kit) -> f32 {
        kit.length(LengthToken::SizeControl)
            .max(kit.length(LengthToken::SizeTouchTarget))
    }

    /// Draws the track and returns a proposed adjustment.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: f64) -> Option<f64> {
        let id = ui.make_persistent_id(self.key);
        let Ok(scale) = Scale::try_new(self.range, self.step) else {
            if self.face == SliderFace::Labelled {
                ui.add_enabled_ui(false, |ui| {
                    ui.label(self.label);
                    ui.label(self.text);
                });
            }
            return None;
        };
        let mut slider = inputs::Slider::new(id, self.label, scale.with_step_aligned_pages());
        if self.line == SliderLine::Vertical {
            slider = slider.vertical();
        }
        if self.face == SliderFace::Throttle {
            let diameter = Self::throttle_minimum(kit);
            slider = slider
                .external_labels()
                .touch_thumb()
                .length(diameter * VERTICAL_CONTROLS);
            let colour = |token| kit.theme().colour(token).opaque_rgb();
            if let (Some(track), Some(fill), Some(thumb)) = (
                colour(ColourToken::ThrottleTrackRest),
                colour(ColourToken::ThrottleValueRest),
                colour(ColourToken::ThrottleThumbRest),
            ) {
                slider = slider.colours(track, fill, thumb);
            }
        }
        slider.show(ui, value, |_| self.text.to_owned())
    }
}

#[cfg(test)]
mod tests;
