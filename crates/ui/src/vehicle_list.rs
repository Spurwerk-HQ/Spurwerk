// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel with the vehicles of the Collection (R-COL-10, design system 13 §25).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_collection::api::Collection;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_rolling_stock::api::Vehicle;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::ButtonVariant;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::Sorting;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionFault;
use crate::collection_text;
use crate::layout_views::ViewContext;
use crate::situation::Ability;
use crate::vehicle_form::VehicleForm;
use crate::vehicle_text::VehicleText;

/// The titles and the rows that the table shows at least; without room for them the panel scrolls.
const LEAST_ROWS: f32 = 4.0;

/// What the user wants with the vehicles.
#[derive(Clone, Debug)]
pub(crate) enum VehicleRequest {
    /// Shows the data of a vehicle to change them, or to add it.
    Describe(Box<VehicleForm>),
    /// Asks for a file with vehicles.
    Import,
    /// Takes these vehicles out of the Collection.
    Remove(BTreeSet<ObjectId>),
    /// Replaces the damaged file of the Collection.
    Recover,
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug)]
pub(crate) struct VehicleList {
    sorted_by: VehicleText,
    direction: SortDirection,
    selected: BTreeSet<ObjectId>,
    /// The current row's vehicle.
    focused: Option<ObjectId>,
    /// `None` until the next frame sorts the vehicles.
    rows: Option<SortedRows>,
}

/// The vehicles in the order of the list.
#[derive(Debug)]
struct SortedRows {
    collection: Arc<Collection>,
    vehicles: Vec<ObjectId>,
}

impl Default for VehicleList {
    fn default() -> Self {
        Self {
            sorted_by: VehicleText::Name,
            direction: SortDirection::Ascending,
            selected: BTreeSet::new(),
            focused: None,
            rows: None,
        }
    }
}

impl VehicleList {
    /// Fills `ui` with the list; returns what the user wants with the vehicles.
    pub(crate) fn show(&mut self, ui: &mut Ui, context: ViewContext<'_>) -> Option<VehicleRequest> {
        let scrolled = ScrollArea::vertical().show(ui, |ui| self.content(ui, context));
        scrolled.inner
    }

    fn content(&mut self, ui: &mut Ui, context: ViewContext<'_>) -> Option<VehicleRequest> {
        let (kit, translator) = (context.kit, context.translator);
        let state = &context.state.collection;
        if let CollectionAccess::ReadOnly(fault) = state.access {
            let reason = collection_text::read_only(fault, &state.versions, translator);
            Paragraph::new("read-only", &reason).show(ui, kit);
            if fault == CollectionFault::Damaged {
                let label = translator.text(collection_text::recover_label(&state.versions));
                if Button::new("recover", &label).show(ui, kit).clicked() {
                    return Some(VehicleRequest::Recover);
                }
            }
        }
        let rows = self.rows.take();
        let rows = rows.filter(|rows| Arc::ptr_eq(&rows.collection, &state.collection));
        let rows = rows.unwrap_or_else(|| self.sort(&state.collection));
        let is_editable = state.access == CollectionAccess::Editable;
        if rows.vehicles.is_empty() && is_editable {
            let empty = translator.text(MessageId::new("vehicles-empty"));
            Paragraph::new("empty", &empty).show(ui, kit);
            ui.add_space(kit.length(LengthToken::Space2));
        }
        let asked = ui.add_enabled_ui(is_editable, |ui| self.buttons(ui, context, &rows));
        if rows.vehicles.is_empty() {
            self.rows = Some(rows);
            return asked.inner;
        }

        let order = (self.sorted_by, self.direction);
        let least = LEAST_ROWS * kit.length(LengthToken::SizeRowDense);
        let room = vec2(ui.available_width(), ui.available_height().max(least));
        let table = ui.allocate_ui(room, |ui| self.table(ui, context, &rows));
        let request = table.inner;
        let followed = request.and_then(|request| self.follow(request, &rows));
        if order == (self.sorted_by, self.direction) {
            self.rows = Some(rows);
        } else {
            ui.request_repaint();
        }
        let request = asked.inner.or(followed);
        request.filter(|request| is_editable || matches!(request, VehicleRequest::Describe(_)))
    }

    /// Adds the buttons over the table that have something to act on.
    fn buttons(
        &self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        rows: &SortedRows,
    ) -> Option<VehicleRequest> {
        let kit = context.kit;
        let text = |id| context.translator.text(id);
        let add = text(MessageId::new("vehicles-add"));
        let import = text(MessageId::new("vehicles-import"));
        let change = text(MessageId::new("vehicles-change"));
        let remove = text(MessageId::new("vehicles-remove"));
        let row = ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space2);
            let is_added = Button::new("add", &add).show(ui, kit).clicked();
            let mut asked = is_added.then(new_vehicle);
            let can_import = context.surroundings.abilities.vehicle_import == Ability::Given;
            if can_import && Button::new("import", &import).show(ui, kit).clicked() {
                asked = Some(VehicleRequest::Import);
            }
            let changed = self.selected.first().filter(|_| self.selected.len() == 1);
            if let Some(vehicle) = changed
                && Button::new("change", &change).show(ui, kit).clicked()
            {
                asked = describe(rows, *vehicle);
            }
            let remove = Button::new("remove", &remove).variant(ButtonVariant::Destructive);
            if !self.selected.is_empty() && remove.show(ui, kit).clicked() {
                asked = Some(self.removal());
            }
            asked
        });
        row.inner
    }

    fn table(
        &self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        rows: &SortedRows,
    ) -> Option<TableRequest> {
        let translator = context.translator;
        let titles = VehicleText::ALL.map(|text| translator.text(text.title()));
        let columns = VehicleText::ALL.iter().zip(&titles);
        let columns = columns.map(|(text, title)| Column {
            title,
            kind: ColumnKind::Text,
            share: text.share(),
        });
        let mut columns: Vec<_> = columns.collect();
        columns.truncate(Table::columns_that_fit(ui, context.kit, &columns));
        let label = translator.text(MessageId::new("panel-rolling-stock"));
        let selected = translator.text(MessageId::new("vehicle-selected"));
        let sorted = self.sorting_label(translator);
        let mut texts = VehicleText::ALL.iter();
        let sorting = Sorting {
            column: texts
                .position(|text| *text == self.sorted_by)
                .unwrap_or_default(),
            direction: self.direction,
            label: &sorted,
        };
        let table = Table::new("vehicles", &label, &columns, &selected).sorting(sorting);
        let place = |focused| rows.vehicles.iter().position(|one| *one == focused);
        let shown = ShownRows {
            rows,
            selected: &self.selected,
        };
        table.show(ui, context.kit, &shown, self.focused.and_then(place))
    }

    /// The title of the sorted column with the order in words.
    fn sorting_label(&self, translator: &Translator) -> String {
        let title = translator.text(self.sorted_by.title());
        let id = match self.direction {
            SortDirection::Ascending => MessageId::new("column-sorted-ascending"),
            SortDirection::Descending => MessageId::new("column-sorted-descending"),
        };
        translator.text_with(id, &Arguments::new().text("title", &title))
    }

    /// Does what the user asked of the table.
    fn follow(&mut self, request: TableRequest, rows: &SortedRows) -> Option<VehicleRequest> {
        let vehicle = |row: usize| rows.vehicles.get(row).copied();
        match request {
            TableRequest::Focus(row) => self.focused = vehicle(row),
            TableRequest::Choose(row) => self.choose(vehicle(row)?),
            TableRequest::Toggle(row) => {
                let vehicle = vehicle(row)?;
                if !self.selected.remove(&vehicle) {
                    self.selected.insert(vehicle);
                }
                self.focused = Some(vehicle);
            }
            TableRequest::Extend {
                rows: range,
                focused,
            } => {
                self.selected = rows.vehicles.get(range)?.iter().copied().collect();
                self.focused = vehicle(focused);
            }
            TableRequest::Open(row) => {
                self.choose(vehicle(row)?);
                return describe(rows, vehicle(row)?);
            }
            TableRequest::Remove if !self.selected.is_empty() => return Some(self.removal()),
            TableRequest::Sort(column) => self.sort_by(*VehicleText::ALL.get(column)?),
            TableRequest::Remove | _ => {}
        }
        None
    }

    fn choose(&mut self, vehicle: ObjectId) {
        self.selected = [vehicle].into();
        self.focused = Some(vehicle);
    }

    /// Asks to delete the selected vehicles.
    fn removal(&self) -> VehicleRequest {
        VehicleRequest::Remove(self.selected.clone())
    }

    fn sort_by(&mut self, text: VehicleText) {
        self.direction = match self.direction {
            SortDirection::Ascending if self.sorted_by == text => SortDirection::Descending,
            SortDirection::Ascending | SortDirection::Descending => SortDirection::Ascending,
        };
        self.sorted_by = text;
    }

    /// The vehicles of `collection` in the chosen order, those without the text always last, and
    /// the selection without the vehicles that are gone.
    fn sort(&mut self, collection: &Arc<Collection>) -> SortedRows {
        self.selected.retain(|id| collection.vehicle(*id).is_some());
        self.focused = self.focused.filter(|id| collection.vehicle(*id).is_some());
        let vehicles = collection.vehicles();
        let vehicles = vehicles.map(|one| (self.sorted_by.of(one.data()).to_lowercase(), one.id()));
        let (mut known, mut unknown): (Vec<_>, Vec<_>) =
            vehicles.partition(|(text, _)| !text.is_empty());
        known.sort();
        unknown.sort();
        if self.direction == SortDirection::Descending {
            known.reverse();
        }
        let vehicles = known.into_iter().chain(unknown);
        SortedRows {
            collection: Arc::clone(collection),
            vehicles: vehicles.map(|(_, id)| id).collect(),
        }
    }
}

fn new_vehicle() -> VehicleRequest {
    VehicleRequest::Describe(Box::new(VehicleForm::empty()))
}

/// Asks for other data of `vehicle`.
fn describe(rows: &SortedRows, vehicle: ObjectId) -> Option<VehicleRequest> {
    let vehicle = rows.collection.vehicle(vehicle)?;
    Some(VehicleRequest::Describe(Box::new(VehicleForm::of(vehicle))))
}

/// The rows with what is selected in them.
struct ShownRows<'a> {
    rows: &'a SortedRows,
    selected: &'a BTreeSet<ObjectId>,
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.rows.vehicles.len()
    }

    fn id(&self, row: usize) -> u64 {
        let vehicle = self.rows.vehicles.get(row);
        vehicle.map_or(0, |vehicle| vehicle.number())
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let vehicle = self.rows.vehicles.get(row);
        let vehicle = vehicle.and_then(|id| self.rows.collection.vehicle(*id));
        let text = VehicleText::ALL.get(column);
        text.zip(vehicle.map(Vehicle::data))
            .map_or_else(Cow::default, |(text, data)| text.of(data).into())
    }

    fn is_selected(&self, row: usize) -> bool {
        let vehicle = self.rows.vehicles.get(row);
        vehicle.is_some_and(|vehicle| self.selected.contains(vehicle))
    }
}
