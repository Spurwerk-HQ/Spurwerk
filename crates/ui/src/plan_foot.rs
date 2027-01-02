// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line below the plan with the tool in use (design system 14 §3).

use eframe::egui::Rect;
use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Figure;
use spwk_ui_canvas::api::Instrument;
use spwk_ui_canvas::api::Tool;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::ToolLine;
use spwk_ui_kit::api::ToolLineOutcome;

use crate::layout_views::ViewContext;
use crate::project_desk::ProjectAccess;
use crate::situation::HandState;
use crate::tool_command;

/// Parts the place of the panel into that of the plan and that of the line below it.
pub(crate) fn split(place: Rect, kit: &Kit) -> (Rect, Rect) {
    let border = (place.bottom() - ToolLine::height(kit)).max(place.top());
    (place.with_max_y(border), place.with_min_y(border))
}

/// Fills `place` with the line; its outcome says whether the user goes back to selecting.
pub(crate) fn show(
    ui: &mut Ui,
    context: ViewContext<'_>,
    (tool, hand): (Tool, HandState),
    place: Rect,
) -> ToolLineOutcome {
    let translator = context.translator;
    let holds = hand == HandState::Holding;
    let name = translator.text(if holds {
        MessageId::new("tool-place")
    } else {
        tool_command::label(tool)
    });
    let hint = translator.text(if holds {
        MessageId::new("tool-place-hint")
    } else {
        hint(tool, &context.state.access)
    });
    let line = ToolLine::new("tool-line", &name, &hint);
    if tool == Tool::Select && !holds {
        return line.show(ui, context.kit, place);
    }
    let end = translator.text(MessageId::new("tool-end"));
    let after = translator.text(tool_command::label(Tool::Select));
    line.end(&end, &after).show(ui, context.kit, place)
}

/// What the pointer does with `tool`.
fn hint(tool: Tool, access: &ProjectAccess) -> MessageId {
    match tool {
        Tool::Select if *access == ProjectAccess::Editable => MessageId::new("tool-select-hint"),
        Tool::Select => MessageId::new("tool-select-only-hint"),
        Tool::Draw => MessageId::new("tool-draw-hint"),
        Tool::Cut => MessageId::new("tool-cut-hint"),
        Tool::Annotate(Figure::Line | Figure::Dimension) => MessageId::new("tool-line-hint"),
        Tool::Annotate(Figure::Rectangle | Figure::Ellipse) => MessageId::new("tool-area-hint"),
        Tool::Annotate(Figure::Text) => MessageId::new("tool-text-hint"),
        Tool::Annotate(Figure::Note) => MessageId::new("tool-note-hint"),
        Tool::Measure(Instrument::Ruler) => MessageId::new("tool-ruler-hint"),
        Tool::Measure(Instrument::Protractor) => MessageId::new("tool-protractor-hint"),
        Tool::Measure(Instrument::TrackWay) => MessageId::new("tool-track-way-hint"),
    }
}
