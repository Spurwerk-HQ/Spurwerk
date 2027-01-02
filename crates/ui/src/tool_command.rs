// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Taking up a tool of the plan (design system 14 §3).

use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Figure;
use spwk_ui_canvas::api::Instrument;
use spwk_ui_canvas::api::Tool;

use crate::drawing_dialog::figure_name;
use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::workspace::Workspace;

/// The tools for drawing objects.
pub(crate) const DRAWING_TOOLS: [Tool; 6] = {
    let [line, dimension, rectangle, ellipse, text, note] = Figure::ALL;
    [
        Tool::Annotate(line),
        Tool::Annotate(dimension),
        Tool::Annotate(rectangle),
        Tool::Annotate(ellipse),
        Tool::Annotate(text),
        Tool::Annotate(note),
    ]
};

/// The tools that measure on the plan.
pub(crate) const MEASURING_TOOLS: [Tool; 3] = [
    Tool::Measure(Instrument::Ruler),
    Tool::Measure(Instrument::Protractor),
    Tool::Measure(Instrument::TrackWay),
];

/// The name in the settings, which stays the same in every version.
pub(crate) const fn id(tool: Tool) -> &'static str {
    match tool {
        Tool::Select => "tool-select",
        Tool::Draw => "tool-draw",
        Tool::Cut => "tool-cut",
        Tool::Annotate(Figure::Line) => "tool-line",
        Tool::Annotate(Figure::Dimension) => "tool-dimension",
        Tool::Annotate(Figure::Rectangle) => "tool-rectangle",
        Tool::Annotate(Figure::Ellipse) => "tool-ellipse",
        Tool::Annotate(Figure::Text) => "tool-text",
        Tool::Annotate(Figure::Note) => "tool-note",
        Tool::Measure(Instrument::Ruler) => "tool-ruler",
        Tool::Measure(Instrument::Protractor) => "tool-protractor",
        Tool::Measure(Instrument::TrackWay) => "tool-track-way",
    }
}

pub(crate) const fn label(tool: Tool) -> MessageId {
    match tool {
        Tool::Select => MessageId::new("command-tool-select"),
        Tool::Draw => MessageId::new("command-tool-draw"),
        Tool::Cut => MessageId::new("command-tool-cut"),
        Tool::Annotate(figure) => figure_name(figure),
        Tool::Measure(Instrument::Ruler) => MessageId::new("command-tool-ruler"),
        Tool::Measure(Instrument::Protractor) => MessageId::new("command-tool-protractor"),
        Tool::Measure(Instrument::TrackWay) => MessageId::new("command-tool-track-way"),
    }
}

/// Whether the user can take up `tool` now.
pub(crate) fn is_available(tool: Tool, situation: &Situation<'_>) -> bool {
    let is_usable = match tool {
        Tool::Select | Tool::Measure(_) => true,
        Tool::Draw | Tool::Cut | Tool::Annotate(_) => {
            situation.project.access == ProjectAccess::Editable
        }
    };
    situation.shown == Workspace::Plan && is_usable
}
