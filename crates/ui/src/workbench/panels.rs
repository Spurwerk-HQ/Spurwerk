// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels of the workspace that is shown.

use crate::command::Command;
use eframe::egui::Align;
use eframe::egui::Memory;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Tabs;
use spwk_ui_kit::api::WorkspaceIcon;

use crate::docking::docks::DockContext;
use crate::docking::docks::DockEvents;
use crate::docking::docks::DockKeys;
use crate::docking::docks::Docks;
use crate::docking::focus_cycle::Stop;
use crate::docking::monitor::Monitor;
use crate::docking::panel::Panel;
use crate::floating_notice::NoticeState;
use crate::operation_view::OperationView;
use crate::preferences::FloatingNotice;
use crate::safety::SafetyView;
use crate::workbench::Workbench;
use crate::workspace::Workspace;

/// The least height of a panel with a table, in heights of a row.
const TABLE_PANEL_ROWS: f32 = 10.0;

/// Reserves the toolbar, a stop action, two lines of status and one work target.
pub(super) fn needs_tool_scroll(ui: &Ui, kit: &Kit) -> bool {
    let control = kit.length(LengthToken::SizeControl);
    let status = kit.theme().text_style(TextToken::Caption).line_height.get();
    let safety = kit.length(LengthToken::SizeSafetyMin);
    let gap = kit.length(LengthToken::Space2);
    ui.available_height() < 3.0 * control + safety + 2.0 * status + 3.0 * gap
}

fn workspace_icon(task: Workspace) -> WorkspaceIcon {
    match task {
        Workspace::Plan => WorkspaceIcon::Measure,
        Workspace::Simulate => WorkspaceIcon::Record,
        Workspace::Build => WorkspaceIcon::Layers,
        Workspace::Manage => WorkspaceIcon::Grid,
        Workspace::Operate => WorkspaceIcon::Settings,
    }
}

impl Workbench {
    /// Keeps the non-safety tools reachable below the fixed controls at large text sizes.
    pub(super) fn scrolled_tools(
        &mut self,
        ui: &mut Ui,
        monitors: &dyn Fn() -> Vec<Monitor>,
        safety: &SafetyView,
        command: &mut Option<Command>,
    ) -> DockEvents {
        let control = self.kit.length(LengthToken::SizeControl);
        let gap = self.kit.length(LengthToken::Space2);
        let height = ui.available_height().max(4.0 * (control + gap));
        ScrollArea::vertical()
            .id_salt("workbench-tools")
            .min_scrolled_height(0.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_height(height);
                if self.platform_menus.is_none() {
                    *command = self.menu_bar(ui).or(*command);
                }
                self.safety.show_status(ui, &self.kit, &self.translator);
                self.workspace_tabs(ui, monitors, safety)
            })
            .inner
    }

    /// The workspaces as tabs with the panels of the one that is shown; returns what the user did
    /// in them and in the floating windows.
    pub(super) fn workspace_tabs(
        &mut self,
        ui: &mut Ui,
        monitors: &dyn Fn() -> Vec<Monitor>,
        safety: &SafetyView,
    ) -> DockEvents {
        if self.docks.workspace() != self.shown {
            let arranged = self.preferences.arrangements.get(&self.shown);
            self.docks = Docks::new(self.shown, arranged);
        }
        let translator = &self.translator;
        let names: Vec<_> = self
            .workspaces
            .iter()
            .map(|workspace| translator.text(workspace.descriptor().name))
            .collect();
        let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
        let shown = self.workspaces.iter().position(|one| *one == self.shown);
        let icons: Vec<_> = self
            .workspaces
            .iter()
            .copied()
            .map(workspace_icon)
            .collect();
        let label = translator.text(MessageId::new("workspaces"));
        let is_modal = self.has_dialog();
        let has_notice = self.floating_notice != NoticeState::Closed;
        let notice = has_notice.then_some(Stop::NoticeBand);
        let toast = self.toast.is_some().then_some(Stop::Toast);
        let others: Vec<_> = notice.into_iter().chain(toast).collect();
        let context = DockContext {
            kit: &self.kit,
            translator,
            keys: if is_modal {
                DockKeys::Held
            } else if self.platform_menus.is_some() {
                DockKeys::Platform
            } else {
                DockKeys::Commands(&self.key_map)
            },
            others: &others,
            safety,
            monitors,
        };
        let throttles = &mut self.throttles;
        let accessories = &mut self.accessories;
        let feedback = &mut self.feedback;
        let monitor = &mut self.monitor;
        let operation = OperationView {
            snapshot: self.safety.snapshot(),
            is_stopped: safety.is_stopped(),
        };
        let kit = &self.kit;
        let mut fill = |ui: &mut Ui, panel: Panel| match panel {
            Panel::Throttles => {
                scrolled(ui, |ui| throttles.show(ui, kit, translator, operation));
            }
            Panel::Accessories => {
                scrolled(ui, |ui| accessories.show(ui, kit, translator, operation));
            }
            Panel::Feedback => with_table(ui, kit, |ui| {
                feedback.show(ui, kit, translator, operation);
            }),
            Panel::ProtocolMonitor => with_table(ui, kit, |ui| {
                monitor.show(ui, kit, translator, operation);
            }),
            Panel::TrackPlan
            | Panel::Objects
            | Panel::Inspector
            | Panel::ControlPanel
            | Panel::Parts
            | Panel::Documents
            | Panel::RollingStock
            | Panel::Decoders => scrolled(ui, |ui| {
                let text = translator.text(panel.description());
                Paragraph::new("empty", &text).show(ui, kit);
            }),
        };
        let docks = &mut self.docks;
        let mut events = DockEvents::default();
        let control = kit.length(LengthToken::SizeControl);
        let gap = kit.length(LengthToken::Space2);
        let inset = kit.length(LengthToken::Space3);
        let least = control + gap + control + 2.0 * inset + control;
        let height = ui.available_height().max(least);
        let chosen = ScrollArea::vertical()
            .min_scrolled_height(control)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_height(height);
                Tabs::new("workspaces", &label, &names)
                    .workspace(&icons, &self.title)
                    .show(ui, kit, shown.unwrap_or_default(), |ui, _| {
                        events = docks.show(ui, context, &mut fill);
                    })
            })
            .inner;
        if let Some(workspace) = chosen.and_then(|index| self.workspaces.get(index)) {
            self.shown = *workspace;
        }
        self.follow_docks(ui, events);
        events
    }

    fn follow_docks(&mut self, ui: &Ui, events: DockEvents) {
        if events.is_changed {
            let arrangement = self.docks.arrangement().clone();
            let arrangements = &mut self.preferences.arrangements;
            arrangements.insert(self.docks.workspace(), arrangement);
            self.note_change(ui);
        }
        if events.has_floated
            && self.preferences.floating_notice == FloatingNotice::Wanted
            && spwk_ui_kit::api::has_assistive_technology(ui)
        {
            self.floating_notice = NoticeState::Open;
            ui.request_repaint();
        }
        if let Some((stop, window)) = events.awaited {
            match stop {
                Stop::Emergency => self.safety.await_band(window),
                Stop::NoticeBand => self.floating_notice = NoticeState::Awaited,
                Stop::Toast => {
                    if let Some(toast) = &mut self.toast {
                        toast.await_focus();
                    }
                }
                Stop::Panel(_) => {}
            }
            ui.request_repaint();
        }
    }
}

/// Draws `content` into `ui` with a scroll bar where it is higher.
fn scrolled(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let pane = ui.available_rect_before_wrap();
    let clipped = !ui.clip_rect().contains_rect(pane);
    let view = ScrollArea::vertical()
        .min_scrolled_height(pane.height())
        .show(ui, |ui| {
            content(ui);
            let focus = ui.memory(Memory::focused);
            if let Some(focused) = focus.and_then(|id| ui.read_response(id))
                && focused.gained_focus()
                && focused.layer_id == ui.layer_id()
                && ui.min_rect().contains(focused.rect.center())
                && !ui.clip_rect().contains_rect(focused.rect)
            {
                // egui centres on the clipped height before the outer scroll reveals the pane.
                let offset = (ui.clip_rect().height() - pane.height()) / 2.0;
                ui.scroll_to_rect(
                    focused.rect.translate(vec2(0.0, offset)),
                    Some(Align::Center),
                );
                return clipped;
            }
            false
        });
    if view.inner {
        ui.scroll_to_rect(view.inner_rect, Some(Align::Center));
    }
}

/// Fills a panel with `content`, whose table scrolls by itself; the panel scrolls only where it is
/// too low for the table.
fn with_table(ui: &mut Ui, kit: &Kit, content: impl FnOnce(&mut Ui)) {
    let least = TABLE_PANEL_ROWS * kit.length(LengthToken::SizeRowDense);
    let size = vec2(ui.available_width(), ui.available_height().max(least));
    scrolled(ui, |ui| {
        ui.allocate_ui(size, content);
    });
}
