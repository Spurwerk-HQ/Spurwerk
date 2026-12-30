// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which vehicles of a file go into the Collection (R-IO-11, R-IO-17, design system 13 §19).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_collection::api::Collection;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ImportedVehicle;
use spwk_rolling_stock::api::NewVehicle;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::dialog_table;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::vehicle_import_rest;
use crate::vehicle_preview::VehiclePreview;
use crate::vehicle_text::VehicleText;

/// Says whether the vehicle is added.
const RESULT: DialogColumn = DialogColumn::text(MessageId::new("layout-result"), 2.0);

/// The dialog about one file.
#[derive(Debug)]
pub(crate) struct VehicleImportDialog {
    preview: Arc<VehiclePreview>,
    /// The places of the vehicles that the Collection holds already.
    known: BTreeSet<usize>,
    /// The places of those that are added.
    chosen: BTreeSet<usize>,
    /// The current vehicle.
    current: usize,
    /// The current row of the table with everything else.
    current_rest: usize,
}

struct Rows<'a> {
    dialog: &'a VehicleImportDialog,
    /// The texts with a column of their own.
    texts: &'a [VehicleText],
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.dialog.vehicles().len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(vehicle) = self.dialog.vehicles().get(row) else {
            return Cow::default();
        };
        match self.texts.get(column) {
            Some(text) => text.of(vehicle.vehicle.data()).into(),
            None => self.translator.text(self.dialog.result(row)),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.dialog.chosen.contains(&row)
    }
}

impl VehicleImportDialog {
    pub(crate) fn new(preview: Arc<VehiclePreview>, collection: &Collection) -> Self {
        let vehicles = preview.read.vehicles.iter();
        let vehicles: Vec<_> = vehicles.map(|one| one.vehicle.clone()).collect();
        let known = collection.known_among(&vehicles);
        let new = (0..vehicles.len()).filter(|place| !known.contains(place));
        Self {
            chosen: new.collect(),
            known,
            preview,
            current: 0,
            current_rest: 0,
        }
    }

    /// Shows the dialog until the user decides; the outcome holds the vehicles to add.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        (translator, unit): (&Translator, LengthUnit),
    ) -> DialogOutcome<Vec<NewVehicle>> {
        let title = translator.text(MessageId::new("vehicle-import-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let count = Arguments::new().number("count", Number::whole(self.chosen.len()));
        let add = translator.text_with(MessageId::new("vehicle-import-add"), &count);
        let mut dialog = Dialog::new("vehicle-import", &title, &cancel).kind(DialogKind::Preview);
        if !self.chosen.is_empty() {
            dialog = dialog.action(ActionKind::Default, &add, ());
        }
        let before = self.chosen.len();
        let outcome = dialog.show(ui, kit, |ui| {
            for (place, paragraph) in self.summary(translator).iter().enumerate() {
                Paragraph::new(place, paragraph).show(ui, kit);
            }
            if !self.vehicles().is_empty() {
                self.buttons(ui, (kit, translator));
                self.table(ui, (kit, translator));
            }
            let (read, current) = (&self.preview.read, self.current_rest);
            let picked = vehicle_import_rest::show(ui, (kit, translator), unit, read, current);
            self.current_rest = picked.unwrap_or(current);
        });
        if self.chosen.len() != before {
            // The default button names the number.
            ui.request_repaint();
        }
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => DialogOutcome::Chosen(self.chosen_vehicles()),
        }
    }

    fn vehicles(&self) -> &[ImportedVehicle] {
        &self.preview.read.vehicles
    }

    fn chosen_vehicles(&self) -> Vec<NewVehicle> {
        let chosen = self.chosen.iter();
        let chosen = chosen.filter_map(|place| self.vehicles().get(*place));
        chosen.map(|one| one.vehicle.clone()).collect()
    }

    /// What becomes of the vehicle at `place`.
    fn result(&self, place: usize) -> MessageId {
        match (self.known.contains(&place), self.chosen.contains(&place)) {
            (false, true) => MessageId::new("vehicle-import-added"),
            (false, false) => MessageId::new("vehicle-import-left-out"),
            (true, true) => MessageId::new("vehicle-import-added-again"),
            (true, false) => MessageId::new("vehicle-import-known"),
        }
    }

    /// The paragraphs above the table.
    fn summary(&self, translator: &Translator) -> Vec<String> {
        let name = Arguments::new().text("name", &self.preview.name);
        let count = self.vehicles().len();
        if count == 0 {
            return vec![translator.text_with(MessageId::new("vehicle-import-none"), &name)];
        }
        let arguments = name.number("count", Number::whole(count));
        let found = translator.text_with(MessageId::new("vehicle-import-found"), &arguments);
        let known = (!self.known.is_empty()).then(|| {
            let known = Arguments::new().number("count", Number::whole(self.known.len()));
            translator.text_with(MessageId::new("vehicle-import-some-known"), &known)
        });
        [found].into_iter().chain(known).collect()
    }

    /// Adds the buttons that choose every vehicle or none.
    fn buttons(&mut self, ui: &mut Ui, (kit, translator): (&Kit, &Translator)) {
        let all = translator.text(MessageId::new("vehicle-import-all"));
        let none = translator.text(MessageId::new("vehicle-import-no-one"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space2);
            if Button::new("all", &all)
                .show_in_dialog_row(ui, kit)
                .clicked()
            {
                self.chosen = (0..self.vehicles().len()).collect();
            }
            if Button::new("none", &none)
                .show_in_dialog_row(ui, kit)
                .clicked()
            {
                self.chosen.clear();
            }
        });
    }

    fn table(&mut self, ui: &mut Ui, look: (&Kit, &Translator)) {
        let titled = VehicleText::ALL.map(|text| DialogColumn::text(text.title(), text.share()));
        let wanted: Vec<_> = [RESULT].into_iter().chain(titled).collect();
        let fitting = dialog_table::columns_that_fit(ui, look, &wanted);
        // The result stands last and is never left out, nor is the name.
        let texts = fitting.saturating_sub(1).max(1);
        let columns: Vec<_> = titled.into_iter().take(texts).chain([RESULT]).collect();
        let rows = Rows {
            dialog: self,
            texts: VehicleText::ALL.get(..texts).unwrap_or_default(),
            translator: look.1,
        };
        let table = DialogTable {
            id: "vehicle-import",
            label: MessageId::new("vehicle-import-list"),
            columns: &columns,
        };
        if let Some(request) = table.ask(ui, look, &rows, self.current) {
            self.follow(request);
        }
    }

    /// Does what the user asked of the table, in which every vehicle is chosen on its own.
    fn follow(&mut self, request: TableRequest) {
        match request {
            TableRequest::Focus(row) => self.current = row,
            TableRequest::Choose(row) | TableRequest::Toggle(row) | TableRequest::Open(row) => {
                if !self.chosen.remove(&row) {
                    self.chosen.insert(row);
                }
                self.current = row;
            }
            TableRequest::Extend { rows, focused } => {
                self.chosen.extend(rows);
                self.current = focused;
            }
            TableRequest::Remove | TableRequest::Sort(_) | _ => {}
        }
    }
}
