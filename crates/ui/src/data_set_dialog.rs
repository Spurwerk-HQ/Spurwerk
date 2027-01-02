// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs with everything that was imported into the Catalogue (design system 13 §13).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::CatalogueEdit;
use spwk_catalogue::api::CatalogueHistory;
use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;

const COLUMNS: [DialogColumn; 4] = [
    DialogColumn::text(MessageId::new("data-sets-name"), 2.0),
    DialogColumn::text(MessageId::new("data-sets-program"), 1.2),
    DialogColumn {
        title: MessageId::new("data-sets-articles"),
        kind: ColumnKind::Number,
        share: 0.8,
    },
    DialogColumn::text(MessageId::new("data-sets-state"), 1.6),
];

/// Whether a build can import articles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImportOffer {
    /// It holds an importer.
    Offered,
    /// It holds none.
    Missing,
}

/// What the user wants to do with the data sets.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DataSetChoice {
    Import,
    Remove(DataSetId),
    Undo,
    Redo,
}

/// What the dialog shows and offers.
#[derive(Clone, Debug)]
pub(crate) struct DataSets {
    pub(crate) catalogue: Arc<Catalogue>,
    pub(crate) history: CatalogueHistory,
    pub(crate) offer: ImportOffer,
}

/// The label of the button that takes back or repeats `edit`.
fn history_label(translator: &Translator, id: MessageId, edit: CatalogueEdit) -> String {
    let edit = match edit {
        CatalogueEdit::Import => "import",
        CatalogueEdit::Removal => "removal",
    };
    translator.text_with(id, &Arguments::new().text("edit", edit))
}

/// The list of the data sets.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DataSetDialog {
    /// The current data set; at first the first one.
    selected: Option<DataSetId>,
}

struct Listed<'a> {
    set: &'a Arc<ImportedSet>,
    /// Whether a later import has taken its place.
    is_replaced: bool,
}

struct Rows<'a> {
    sets: &'a [Listed<'a>],
    current: usize,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.sets.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(one) = self.sets.get(row) else {
            return Cow::default();
        };
        let source = one.set.source();
        match column {
            0 => Cow::Borrowed(&source.collection),
            1 => Cow::Borrowed(&source.tool),
            2 => {
                let count = Number::whole(one.set.articles().len());
                Cow::Owned(self.translator.conventions().format_number(count))
            }
            _ if one.is_replaced => self.translator.text(MessageId::new("data-sets-earlier")),
            _ => Cow::default(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

/// The data sets by their names; of one name the latest first.
fn sorted(imports: &[Arc<ImportedSet>]) -> Vec<Listed<'_>> {
    let places = imports.iter().enumerate().rev();
    let mut sets: Vec<_> = places
        .map(|(place, set)| {
            let mut later = imports.iter().skip(place + 1);
            Listed {
                set,
                is_replaced: later.any(|later| later.source().is_version_of(set.source())),
            }
        })
        .collect();
    sets.sort_by_key(|one| &one.set.source().collection);
    sets
}

impl DataSetDialog {
    /// Shows the list of the imported data sets.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        shown: &DataSets,
    ) -> DialogOutcome<DataSetChoice> {
        let text = |id| translator.text(id);
        let sets = sorted(shown.catalogue.imports());
        let mut places = sets.iter();
        let place = places.position(|one| Some(one.set.id()) == self.selected);
        let current = place.unwrap_or_default();
        let title = text(MessageId::new("data-sets-title"));
        let close = text(MessageId::new("dialog-close"));
        let import = text(MessageId::new("data-sets-import"));
        let remove = text(MessageId::new("data-set-remove"));
        let label = |id, edit: Option<_>| edit.map(|edit| history_label(translator, id, edit));
        let undo = label(MessageId::new("data-sets-undo"), shown.history.undo);
        let redo = label(MessageId::new("data-sets-redo"), shown.history.redo);
        let mut dialog = Dialog::new("data-sets", &title, &close).kind(DialogKind::List);
        if shown.offer == ImportOffer::Offered {
            dialog = dialog.action(ActionKind::Default, &import, DataSetChoice::Import);
        }
        if let Some(one) = sets.get(current) {
            let choice = DataSetChoice::Remove(one.set.id());
            dialog = dialog.action(ActionKind::Destructive, &remove, choice);
        }
        if let Some(undo) = &undo {
            dialog = dialog.action(ActionKind::Standard, undo, DataSetChoice::Undo);
        }
        if let Some(redo) = &redo {
            dialog = dialog.action(ActionKind::Standard, redo, DataSetChoice::Redo);
        }
        dialog.show(ui, kit, |ui| {
            if sets.is_empty() {
                let empty = text(MessageId::new("data-sets-empty"));
                Paragraph::new("empty", &empty).show(ui, kit);
                return;
            }
            Paragraph::new("hint", &text(MessageId::new("data-sets-hint"))).show(ui, kit);
            let rows = Rows {
                sets: &sets,
                current,
                translator,
            };
            let table = DialogTable {
                id: "data-sets",
                label: MessageId::new("data-sets-title"),
                columns: &COLUMNS,
            };
            if let Some(RowRequest::Select(row) | RowRequest::Open(row)) =
                table.show(ui, (kit, translator), &rows, current)
            {
                self.selected = sets.get(row).map(|one| one.set.id());
            }
        })
    }
}
