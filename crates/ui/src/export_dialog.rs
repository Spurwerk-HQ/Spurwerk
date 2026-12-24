// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that asks what is exported (design system 12 §3).

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;

/// What the user has chosen so far: the place of an exporter in the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ExportDialog {
    chosen: usize,
}

impl ExportDialog {
    /// Shows the dialog with `exporters`; the outcome is the place of the chosen one.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        exporters: &[ExporterDescriptor],
    ) -> DialogOutcome<usize> {
        let text = |id| translator.text(id);
        let title = text(MessageId::new("export-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let choose = text(MessageId::new("export-choose-file"));
        let label = text(MessageId::new("export-what"));
        let names: Vec<_> = exporters
            .iter()
            .map(|one| text(one.component.name))
            .collect();
        let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
        let hint = exporters.get(self.chosen);
        let hint = hint.map_or_else(Default::default, |one| text(one.component.description));
        Dialog::new("export", &title, &cancel)
            .action(ActionKind::Default, &choose, self.chosen)
            .show(ui, kit, |ui| {
                let field = DropDown::new("what", &label, &names).hint(&hint);
                if let Some(chosen) = field.show(ui, kit, self.chosen) {
                    self.chosen = chosen;
                }
            })
    }
}
