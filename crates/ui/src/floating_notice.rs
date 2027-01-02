// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The notice that a floating window cannot be read yet (ADR-0049 rule 3).

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::NoticeBand;

use crate::preferences::FloatingNotice;

/// Whether the notice is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticeState {
    Closed,
    Open,
    /// The notice is open and takes the focus.
    Awaited,
}

impl NoticeState {
    /// Shows the notice unless it is closed, and returns whether the user wants to see it again
    /// once they close it.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> Option<FloatingNotice> {
        if *self == Self::Closed {
            return None;
        }
        let label = translator.text(MessageId::new("floating-notice"));
        let text = translator.text(MessageId::new("floating-notice-text"));
        let close = translator.text(MessageId::new("dialog-close"));
        let never = translator.text(MessageId::new("notice-never-again"));
        let actions = [close.as_ref(), never.as_ref()];
        let mut band = NoticeBand::new("floating-notice", &label, &text, &actions);
        if *self == Self::Awaited {
            band = band.focused();
            *self = Self::Open;
        }
        let action = band.show(ui, kit)?;
        *self = Self::Closed;
        Some(if action == 0 {
            FloatingNotice::Wanted
        } else {
            FloatingNotice::Unwanted
        })
    }
}
