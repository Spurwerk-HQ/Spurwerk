// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the workbench does for the safety controls of its windows.

use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Toast;
use spwk_ui_kit::api::ToastOutcome;

use crate::protocol_monitor::saving::SaveOutcome;
use crate::safety::SafetyAction;
use crate::safety::SafetyView;
use crate::safety::StopChange;
use crate::workbench::Workbench;

impl Workbench {
    /// Does what the user asked a safety control for, or tells them that it was not done.
    pub(super) fn act(&mut self, action: SafetyAction) {
        if self.safety.act(action).is_err() {
            let text = self.translator.text(MessageId::new("operation-busy"));
            self.notices.push(text.into_owned());
        }
    }

    /// Passes on what the user asked of the locomotives and the accessories, or tells them that it
    /// was not done.
    pub(super) fn drive(&mut self) {
        let requests = self.throttles.take_requests();
        for request in requests.into_iter().chain(self.accessories.take_requests()) {
            if self.safety.ask(request).is_err() {
                let text = self.translator.text(MessageId::new("operation-busy"));
                self.notices.push(text.into_owned());
                return;
            }
        }
    }

    /// Lets the protocol monitor take in its messages, and tells what became of a saved record.
    pub(super) fn follow_monitor(&mut self, ui: &Ui) {
        let project = &mut self.project;
        match self
            .monitor
            .follow(ui, &self.kit, &self.translator, project)
        {
            Some(SaveOutcome::Saved(text)) => self.toast = Some(Toast::new(text)),
            Some(SaveOutcome::Failed(text)) => self.notices.push(text),
            None => {}
        }
    }

    /// Tells the user once that the emergency stop is released, and what that leaves.
    pub(super) fn tell_release(&mut self, ui: &mut Ui, safety: &SafetyView) {
        let text = match safety.stop_change() {
            StopChange::Released => Some(MessageId::new("emergency-stop-released-only")),
            StopChange::ReleasedWithoutPower => Some(MessageId::new("emergency-stop-released")),
            StopChange::None => None,
        };
        if let Some(text) = text {
            self.toast = Some(Toast::new(self.translator.text(text).into_owned()));
        } else if safety.is_stopped() {
            self.toast = None;
        }
        let close = self.translator.text(MessageId::new("dialog-close"));
        if let Some(toast) = &mut self.toast
            && toast.show(ui, &self.kit, &close) == ToastOutcome::Gone
        {
            self.toast = None;
        }
    }
}
