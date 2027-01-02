// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The toasts of the main window, one after the other (design system 12 §10, 13 §10).

use std::collections::VecDeque;

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Toast;
use spwk_ui_kit::api::ToastState;

/// The messages that wait for their time, the one that is shown first.
#[derive(Debug, Default)]
pub(crate) struct ToastQueue {
    waiting: VecDeque<String>,
    /// How many messages are gone, so that a message like the one before it is announced again.
    gone: usize,
    /// Whether the toast is to take the focus.
    is_awaited: bool,
}

impl ToastQueue {
    pub(crate) fn push(&mut self, text: String) {
        self.waiting.push_back(text);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Lets the toast take the focus.
    pub(crate) const fn enter(&mut self) {
        self.is_awaited = true;
    }

    /// Shows the first message until its time has passed.
    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) {
        let Some(text) = self.waiting.front() else {
            return;
        };
        let close = translator.text(MessageId::new("dialog-close"));
        let mut toast = Toast::new(("toast", self.gone), text, &close);
        if std::mem::take(&mut self.is_awaited) {
            toast = toast.focused();
        }
        if toast.show(ui, kit) == ToastState::Gone {
            self.waiting.pop_front();
            self.gone += 1;
        }
    }
}
