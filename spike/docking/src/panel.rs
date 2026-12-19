// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels of the spike's workbench and their stand-in content.

use eframe::egui::{self, Color32, Ui};
use serde::{Deserialize, Serialize};

/// A panel of the workbench; each exists once, in exactly one window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Panel {
    Plan,
    Inspector,
    Layers,
    Throttle,
    Messages,
}

impl Panel {
    /// Every panel, in the order of the first layout.
    pub const ALL: [Panel; 5] = [
        Panel::Plan,
        Panel::Inspector,
        Panel::Layers,
        Panel::Throttle,
        Panel::Messages,
    ];

    /// The panel's title, shown on its tab and as the title of a window it floats in.
    pub fn title(self) -> &'static str {
        match self {
            Panel::Plan => "Plan",
            Panel::Inspector => "Inspector",
            Panel::Layers => "Layers",
            Panel::Throttle => "Throttle",
            Panel::Messages => "Messages",
        }
    }
}

/// State behind the panels, shared by every window.
pub struct Content {
    pub notes: String,
    pub speed: f32,
    pub layers: [bool; 3],
    /// The newest events of the spike, newest last.
    pub messages: Vec<String>,
}

/// Most messages kept for the Messages panel.
const MESSAGES_KEPT: usize = 12;

impl Content {
    pub fn new() -> Self {
        Self {
            notes: String::from("Turnout W12"),
            speed: 0.0,
            layers: [true, true, false],
            messages: Vec::new(),
        }
    }

    /// Adds a message for the Messages panel, dropping the oldest beyond the limit.
    pub fn push_message(&mut self, message: String) {
        self.messages.push(message);
        if self.messages.len() > MESSAGES_KEPT {
            let excess = self.messages.len() - MESSAGES_KEPT;
            self.messages.drain(..excess);
        }
    }
}

/// Shows a panel's content.
pub fn ui(ui: &mut Ui, panel: Panel, content: &mut Content) {
    match panel {
        Panel::Plan => plan(ui),
        Panel::Inspector => {
            ui.label("Selected object");
            ui.text_edit_singleline(&mut content.notes);
        }
        Panel::Layers => {
            for (on, name) in content
                .layers
                .iter_mut()
                .zip(["Track", "Electrical", "Scenery"])
            {
                ui.checkbox(on, name);
            }
        }
        Panel::Throttle => {
            ui.add(egui::Slider::new(&mut content.speed, 0.0..=126.0).text("Speed step"));
        }
        Panel::Messages => {
            for message in &content.messages {
                ui.label(message);
            }
        }
    }
}

/// A stand-in for the plan canvas: a framed area with a cross.
fn plan(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let painter = ui.painter_at(rect);
    let stroke = egui::Stroke::new(1.0, Color32::from_gray(110));
    painter.rect_stroke(rect.shrink(8.0), 0.0, stroke, egui::StrokeKind::Inside);
    painter.line_segment([rect.left_top(), rect.right_bottom()], stroke);
    painter.line_segment([rect.right_top(), rect.left_bottom()], stroke);
    ui.allocate_rect(rect, egui::Sense::hover());
}
