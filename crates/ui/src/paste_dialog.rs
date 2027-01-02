// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The question before pieces of another scale are pasted (R-TRK-20).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::catalogue_text;
use crate::clipboard::ScaleCheck;

/// Pasting that waits for the user's answer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PasteDialog {
    /// The scale of the copied pieces and that of the Project.
    pub(crate) scales: [Scale; 2],
}

impl PasteDialog {
    /// Asks whether to paste the pieces as they are.
    pub(crate) fn show(
        self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<ScaleCheck> {
        let text = |id| translator.text(id);
        let [from, to] = self
            .scales
            .map(|scale| catalogue_text::scale_name(scale, translator));
        let arguments = Arguments::new().text("from", &from).text("to", &to);
        let description = translator.text_with(MessageId::new("paste-scale-text"), &arguments);
        let title = text(MessageId::new("paste-scale-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let paste = text(MessageId::new("paste-scale-apply"));
        Dialog::new("paste-scale", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Default, &paste, ScaleCheck::Answered)
            .show(ui, kit, |_| ())
    }
}
