// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The toasts of the main window, one after the other (design system 12 §10, 13 §10).

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Toast;

/// The main window's stream of completed work.
#[derive(Debug, Default)]
pub(crate) struct ToastQueue(Toast);

impl ToastQueue {
    pub(crate) fn push(&mut self, text: String) {
        self.0.push(text);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn enter(&mut self) {
        self.0.await_focus();
    }

    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) {
        if !self.is_empty() {
            let close = translator.text(MessageId::new("dialog-close"));
            let _state = self.0.show(ui, kit, &close);
        }
    }
}
