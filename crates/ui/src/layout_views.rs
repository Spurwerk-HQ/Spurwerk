// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the panels show of the layout.

use eframe::egui::Context;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use spwk_l10n::api::LengthUnit;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::PlanAccess;
use spwk_ui_canvas::api::PlanCanvas;
use spwk_ui_canvas::api::PlanRequest;
use spwk_ui_canvas::api::PlanView;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Wheel;
use spwk_ui_canvas::api::Zoom;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::docking::panel::Panel;
use crate::inspector;
use crate::object_list::ObjectList;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectState;

/// The views of the open Project, which share one selection.
#[derive(Debug, Default)]
pub(crate) struct LayoutViews {
    canvas: PlanCanvas,
    objects: ObjectList,
    selection: Selection,
    /// The Project that the views were last shown for.
    opening: u64,
    requests: Vec<PlanRequest>,
}

/// What the views are shown with.
#[derive(Clone, Copy)]
pub(crate) struct ViewContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) state: &'a ProjectState,
    pub(crate) wheel: Wheel,
    pub(crate) lengths: LengthUnit,
}

impl LayoutViews {
    pub(crate) const fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Whether the keyboard acts on the plan.
    pub(crate) fn has_plan_focus(&self, context: &Context) -> bool {
        self.canvas.has_focus(context)
    }

    /// Follows the Project before any view is shown.
    pub(crate) fn follow(&mut self, state: &ProjectState) {
        if self.opening != state.opening {
            self.opening = state.opening;
            self.selection = Selection::default();
            self.canvas.show_all();
        }
        self.selection.keep_known(state.project.track());
    }

    pub(crate) fn select_all(&mut self, state: &ProjectState) {
        self.selection.choose_all(state.project.track());
    }

    pub(crate) const fn zoom(&mut self, zoom: Zoom) {
        self.canvas.zoom(zoom);
    }

    /// Fills `ui` with the content of `panel`.
    pub(crate) fn show(&mut self, ui: &mut Ui, panel: Panel, context: ViewContext<'_>) {
        if panel == Panel::Objects {
            let request = self.objects.show(ui, context, &mut self.selection);
            self.requests.extend(request);
            return;
        }
        if panel == Panel::Inspector {
            let edit = inspector::show(ui, context, &self.selection);
            self.requests.extend(edit.map(PlanRequest::Edit));
            return;
        }
        if let Some(description) = description(panel) {
            ScrollArea::vertical().show(ui, |ui| {
                let text = context.translator.text(description);
                Paragraph::new("empty", &text).show(ui, context.kit);
            });
            return;
        }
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
        };
        let request = self.canvas.show(ui, view, &mut self.selection);
        self.requests.extend(request);
    }

    /// What the user wants since the last call.
    pub(crate) fn take_requests(&mut self) -> Vec<PlanRequest> {
        std::mem::take(&mut self.requests)
    }
}

/// What belongs into a panel that has no content yet.
const fn description(panel: Panel) -> Option<MessageId> {
    let id = match panel {
        Panel::TrackPlan | Panel::Objects | Panel::Inspector => return None,
        Panel::ControlPanel => MessageId::new("panel-control-panel-description"),
        Panel::Throttles => MessageId::new("panel-throttles-description"),
        Panel::Parts => MessageId::new("panel-parts-description"),
        Panel::Documents => MessageId::new("panel-documents-description"),
        Panel::RollingStock => MessageId::new("panel-rolling-stock-description"),
        Panel::Decoders => MessageId::new("panel-decoders-description"),
    };
    Some(id)
}
