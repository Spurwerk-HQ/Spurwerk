// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! States that a component shows without the pointer or the focus, as the gallery needs them.

use eframe::egui::Response;
use eframe::egui::Ui;

use crate::focus;
use crate::kit::Kit;

/// A state that otherwise only the pointer or the keyboard brings about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    /// An example without additional feedback.
    Rest,
    /// Under the pointer.
    Hovered,
    /// Being pressed.
    Pressed,
    /// Reached with the keyboard.
    Focused,
}

impl Kit {
    /// Whether the element of `response` looks as if the pointer is over it.
    pub(crate) fn shows_hover(&self, response: &Response) -> bool {
        response.enabled() && (self.pose() == Some(Pose::Hovered) || response.hovered())
    }

    /// Whether the element of `response` looks as if it is being pressed.
    pub(crate) fn shows_press(&self, response: &Response) -> bool {
        let is_pressed = response.is_pointer_button_down_on() && response.contains_pointer();
        response.enabled() && (self.pose() == Some(Pose::Pressed) || is_pressed)
    }

    /// Whether the element of `response` shows the focus indicator.
    pub(crate) fn shows_focus(&self, ui: &Ui, response: &Response) -> bool {
        self.pose() == Some(Pose::Focused) || response.has_focus() && focus::is_visible(ui)
    }
}

#[cfg(test)]
mod tests;
