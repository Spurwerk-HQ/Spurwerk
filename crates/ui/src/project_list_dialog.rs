// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of the open Projects, from which the user goes to another one (design system 13 §16).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TableRows;

use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::project_desk::Changes;
use crate::project_desk::OpenedProject;
use crate::project_desk::ProjectState;
use crate::project_text;

const COLUMNS: [DialogColumn; 2] = [
    DialogColumn::text(MessageId::new("versions-project"), 2.0),
    DialogColumn::text(MessageId::new("versions-changes"), 1.0),
];

/// The list while it is open.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ProjectListDialog {
    /// The selected Project; at first the shown one.
    selected: Option<u64>,
}

struct Rows<'a> {
    projects: &'a [OpenedProject],
    selected: usize,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.projects.len()
    }

    fn id(&self, row: usize) -> u64 {
        self.projects.get(row).map_or(u64::MAX, |one| one.opening)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(project) = self.projects.get(row) else {
            return Cow::Borrowed("");
        };
        if column == 0 {
            let (file, name) = (project.file.as_ref(), project.name.as_deref());
            Cow::Owned(project_text::name_of(file, name, self.translator))
        } else if project.changes == Changes::Unsaved {
            self.translator.text(MessageId::new("versions-unsaved"))
        } else {
            Cow::Borrowed("")
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.selected
    }
}

impl ProjectListDialog {
    /// Shows the list; the outcome names the Project to go to.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        state: &ProjectState,
    ) -> DialogOutcome<u64> {
        let title = translator.text(MessageId::new("projects-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let show = translator.text(MessageId::new("projects-show"));
        let projects = &*state.open;
        let wanted = self.selected.unwrap_or(state.opening);
        let place = projects.iter().position(|one| one.opening == wanted);
        let selected = place.unwrap_or_default();
        let mut dialog = Dialog::new("projects", &title, &cancel).kind(DialogKind::List);
        if let Some(project) = projects.get(selected) {
            dialog = dialog.action(ActionKind::Default, &show, project.opening);
        }
        let mut opened = None;
        let outcome = dialog.show(ui, kit, |ui| {
            let rows = Rows {
                projects,
                selected,
                translator,
            };
            let table = DialogTable {
                id: "projects",
                label: MessageId::new("projects-title"),
                columns: &COLUMNS,
            };
            let key = |row: usize| projects.get(row).map(|one| one.opening);
            match table.show(ui, (kit, translator), &rows, selected) {
                Some(RowRequest::Open(row)) => opened = key(row),
                Some(RowRequest::Select(row)) => self.selected = key(row),
                None => {}
            }
        });
        opened.map_or(outcome, DialogOutcome::Chosen)
    }
}
