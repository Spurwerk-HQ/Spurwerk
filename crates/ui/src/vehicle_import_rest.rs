// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an import of vehicles tells beside them: the places that need attention and what Spurwerk has
//! no place for yet (R-IO-17).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::Places;
use spwk_ports_interchange::api::UnusedPart;
use spwk_ports_interchange::api::VehicleProblem;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::layout_text;
use crate::vehicle_import_text;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("layout-entry"), 1.4),
    DialogColumn {
        title: MessageId::new("layout-count"),
        kind: ColumnKind::Number,
        share: 0.6,
    },
    DialogColumn::text(MessageId::new("layout-result"), 2.0),
];

/// A row of the table.
enum Entry<'a> {
    Problem(&'a VehicleProblem),
    Unused(UnusedPart, usize),
}

struct Rows<'a> {
    entries: Vec<Entry<'a>>,
    current: usize,
    translator: &'a Translator,
    unit: LengthUnit,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.entries.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let translator = self.translator;
        let Some(entry) = self.entries.get(row) else {
            return Cow::default();
        };
        match (entry, column) {
            (Entry::Problem(problem), 0) => {
                layout_text::place(Places::Lines, problem.line, translator).into()
            }
            (Entry::Problem(problem), 2) => {
                vehicle_import_text::problem(&problem.kind, translator, self.unit).into()
            }
            (Entry::Unused(part, _), 0) => translator.text(vehicle_import_text::unused(*part)),
            (Entry::Unused(_, count), 1) => {
                let count = Number::whole(*count);
                translator.conventions().format_number(count).into()
            }
            (Entry::Unused(..), 2) => translator.text(MessageId::new("layout-left-out")),
            _ => Cow::default(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

/// Adds the table to `ui`, unless there is nothing to tell; returns the row that becomes the
/// current one.
pub(crate) fn show(
    ui: &mut Ui,
    (kit, translator): (&Kit, &Translator),
    unit: LengthUnit,
    read: &ImportedVehicles,
    current: usize,
) -> Option<usize> {
    let problems = read.problems.iter().map(Entry::Problem);
    let unused = read.unused.iter();
    let unused = unused.map(|(part, count)| Entry::Unused(*part, *count));
    let rows = Rows {
        entries: problems.chain(unused).collect(),
        current,
        translator,
        unit,
    };
    if rows.entries.is_empty() {
        return None;
    }
    let text = translator.text(MessageId::new("vehicle-import-rest"));
    Paragraph::new("rest", &text).show(ui, kit);
    let table = DialogTable {
        id: "vehicle-import-rest",
        label: MessageId::new("vehicle-import-rest-list"),
        columns: &COLUMNS,
    };
    let request = table.show(ui, (kit, translator), &rows, current)?;
    let (RowRequest::Select(row) | RowRequest::Open(row)) = request;
    Some(row)
}
