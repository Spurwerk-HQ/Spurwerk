// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The question before an article is cut (R-TRK-6).

use eframe::egui::Ui;
use glam::DVec2;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Cutting;
use spwk_ui_canvas::api::object_name;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

/// The cut that waits for the user's answer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CutDialog {
    pub(crate) piece: ObjectId,
    pub(crate) point: DVec2,
}

impl CutDialog {
    /// Asks whether to cut the article; closes when the piece is gone.
    pub(crate) fn show(
        self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        project: &Project,
    ) -> DialogOutcome<Edit> {
        let Some(object) = project.track().object(self.piece) else {
            return DialogOutcome::Cancelled;
        };
        let text = |id| translator.text(id);
        let name = object_name(project, object, translator);
        let arguments = Arguments::new().text("name", &name);
        let description = translator.text_with(MessageId::new("cut-text"), &arguments);
        let title = text(MessageId::new("cut-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let cut = text(MessageId::new("cut-apply"));
        let edit = Edit::Split {
            piece: self.piece,
            point: self.point.into(),
            cutting: Cutting::AnyTrack,
        };
        Dialog::new("cut", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Default, &cut, edit)
            .show(ui, kit, |_| ())
    }
}
