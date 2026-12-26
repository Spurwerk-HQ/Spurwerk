// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan with what belongs to it.

use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::PlanAccess;
use spwk_ui_canvas::api::PlanView;
use spwk_ui_canvas::api::Tool;
use spwk_ui_kit::api::ToolLineOutcome;

use super::LayoutViews;
use super::ViewContext;
use crate::docking::panel::Panel;
use crate::empty_view;
use crate::overlay::Overlay;
use crate::plan_foot;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectState;
use crate::situation::HandState;
use crate::view_request::ViewRequest;

impl LayoutViews {
    /// Shows the plan with the line about the tool below it.
    pub(super) fn show_plan(&mut self, ui: &mut Ui, context: ViewContext<'_>) {
        let (plan, foot) = plan_foot::split(ui.available_rect_before_wrap(), context.kit);
        let above = UiBuilder::new().id_salt("plan").max_rect(plan);
        ui.scope_builder(above, |ui| self.show_canvas(ui, context));
        if self.has_nothing_to_show(context.state) {
            let place = empty_view::middle(plan, context.kit);
            let middle = UiBuilder::new().id_salt("empty-plan").max_rect(place);
            let is_chosen = ui.scope_builder(middle, |ui| {
                let text = context.translator.text(MessageId::new("plan-empty"));
                let action = MessageId::new("plan-empty-catalogue");
                let action = context.translator.text(action);
                empty_view::show(ui, context.kit, &text, &action)
            });
            if is_chosen.inner {
                self.requests.push(ViewRequest::Enter(Panel::Catalogue));
            }
        }
        let tool = (self.tool(), self.hand());
        if plan_foot::show(ui, context, tool, foot) == ToolLineOutcome::Ended {
            self.set_tool(Tool::Select);
        }
    }

    /// Whether the plan is empty and the user does nothing in it that would fill it.
    fn has_nothing_to_show(&self, state: &ProjectState) -> bool {
        state.access == ProjectAccess::Editable
            && self.tool() == Tool::Select
            && self.hand() == HandState::Empty
            && state.project.track().objects().next().is_none()
    }

    fn show_canvas(&mut self, ui: &mut Ui, context: ViewContext<'_>) {
        let view = PlanView {
            kit: context.kit,
            translator: context.translator,
            project: &context.state.project,
            wheel: context.wheel,
            access: if context.state.access == ProjectAccess::Editable {
                PlanAccess::Editable
            } else {
                PlanAccess::ReadOnly
            },
            lengths: context.lengths,
            layer: self.layer_of_new_track(&context.state.project),
            grid: self.grid,
            heights: match self.overlay {
                Some(Overlay::Heights) => Some(self.heights.get()),
                None => None,
            },
            findings: &context.state.findings,
            preview: &self.preview,
        };
        let request = self.canvas.show(ui, view, &mut self.selection);
        self.follow_request(request, Panel::TrackPlan, context.state);
    }
}
