// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog for the basic data of a vehicle (design system 13 §19).

use eframe::egui::Ui;
use spwk_collection::api::CollectionCommand;
use spwk_l10n::api::Arguments;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::Vehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_rolling_stock::api::VehicleError;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::TextExtent;
use spwk_ui_kit::api::TextField;

use crate::measure_text;
use crate::measure_text::MeasureForm;
use crate::vehicle_text::VehicleText;

/// An example of a length in the explanation of a wrong one.
const EXAMPLE: Length = Length::from_millimetres(250.0);

/// What the user has entered so far.
#[derive(Clone, Debug)]
pub(crate) struct VehicleForm {
    /// The vehicle that changes; `None` for a new one.
    id: Option<ObjectId>,
    /// Everything except the sizes.
    data: VehicleData,
    sizes: [SizeEntry; 4],
    /// Whether the user has tried to go on with data that describe no vehicle.
    is_refused: bool,
}

/// A size as the user types it; an empty text is an unknown size.
#[derive(Clone, Debug)]
struct SizeEntry {
    label: MessageId,
    size: Option<Length>,
    /// What cannot be read as a size.
    unread: Option<String>,
}

impl SizeEntry {
    const fn new(label: MessageId, size: Option<Length>) -> Self {
        let unread = None;
        Self {
            label,
            size,
            unread,
        }
    }

    fn show(&mut self, ui: &mut Ui, look: MeasureForm<'_>) {
        let MeasureForm {
            kit,
            translator,
            unit,
            ..
        } = look;
        let with_unit = |length| measure_text::with_unit(length, translator, unit);
        let known = self.size.map_or_else(String::new, with_unit);
        let shown = self.unread.as_ref().unwrap_or(&known);
        let values = Arguments::new();
        let (example, most) = (with_unit(EXAMPLE), with_unit(Dimensions::LARGEST));
        let values = values.text("example", &example).text("most", &most);
        let wrong = translator.text_with(MessageId::new("vehicle-size-unreadable"), &values);
        let label = translator.text(self.label);
        let field = TextField::new(self.label.as_str(), &label)
            .access(look.access)
            .error(self.unread.is_some().then_some(&*wrong));
        let Some(typed) = field.show(ui, kit, shown) else {
            return;
        };
        let read = translator.read_length(&typed, unit);
        self.size = read.filter(|size| *size > Length::ZERO && *size <= Dimensions::LARGEST);
        let is_wrong = self.size.is_none() && !typed.trim().is_empty();
        self.unread = is_wrong.then_some(typed);
    }
}

impl VehicleForm {
    /// The empty form for a vehicle to add.
    pub(crate) fn empty() -> Self {
        Self::with(None, VehicleData::default())
    }

    /// The form that changes `vehicle`.
    pub(crate) fn of(vehicle: &Vehicle) -> Self {
        Self::with(Some(vehicle.id()), vehicle.data().clone())
    }

    fn with(id: Option<ObjectId>, data: VehicleData) -> Self {
        let Dimensions {
            length_over_buffers,
            length_over_couplings,
            width,
            bogie_distance,
        } = data.dimensions;
        let sizes = [
            SizeEntry::new(
                MessageId::new("vehicle-length-over-buffers"),
                length_over_buffers,
            ),
            SizeEntry::new(
                MessageId::new("vehicle-length-over-couplings"),
                length_over_couplings,
            ),
            SizeEntry::new(MessageId::new("vehicle-width"), width),
            SizeEntry::new(MessageId::new("vehicle-bogie-distance"), bogie_distance),
        ];
        Self {
            id,
            data,
            sizes,
            is_refused: false,
        }
    }

    /// Shows the dialog until the user decides; the outcome is the edit.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        look: MeasureForm<'_>,
    ) -> DialogOutcome<CollectionCommand> {
        let text = |id| look.translator.text(id);
        let (title, apply) = match (look.access, self.id) {
            (FieldAccess::ReadOnly, _) => (MessageId::new("vehicle-title"), None),
            (FieldAccess::Editable, Some(_)) => {
                let apply = MessageId::new("vehicle-apply");
                (MessageId::new("vehicle-title"), Some(apply))
            }
            (FieldAccess::Editable, None) => {
                let apply = MessageId::new("vehicle-add");
                (MessageId::new("vehicle-add-title"), Some(apply))
            }
        };
        let (title, apply) = (text(title), apply.map(text));
        let cancel = text(match look.access {
            FieldAccess::Editable => MessageId::new("dialog-cancel"),
            FieldAccess::ReadOnly => MessageId::new("dialog-close"),
        });
        let mut dialog = Dialog::new("vehicle", &title, &cancel);
        if let Some(apply) = &apply {
            dialog = dialog.action(ActionKind::Default, apply, ());
        }
        let outcome = dialog.show(ui, look.kit, |ui| self.fields(ui, look));
        match outcome {
            DialogOutcome::Open => return DialogOutcome::Open,
            DialogOutcome::Cancelled => return DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => {}
        }
        if let Some(Ok(vehicle)) = self.vehicle() {
            return DialogOutcome::Chosen(match self.id {
                Some(id) => CollectionCommand::ChangeVehicle(Vehicle::new(id, vehicle)),
                None => CollectionCommand::AddVehicles(vec![vehicle]),
            });
        }
        // Refused data open the dialog anew, with the focus on its first field.
        self.is_refused = true;
        ui.request_repaint();
        DialogOutcome::Open
    }

    fn fields(&mut self, ui: &mut Ui, look: MeasureForm<'_>) {
        if look.access == FieldAccess::Editable {
            self.explain(ui, look);
        }
        let MeasureForm {
            kit,
            translator,
            access,
            ..
        } = look;
        for kind in VehicleText::ALL {
            let label = translator.text(kind.label());
            let field = TextField::new(kind.label().as_str(), &label);
            let field = field.access(access);
            let value = kind.of_mut(&mut self.data);
            if let Some(typed) = field.show(ui, kit, value) {
                *value = typed;
            }
        }
        for size in &mut self.sizes {
            size.show(ui, look);
        }
        let label = translator.text(MessageId::new("vehicle-note"));
        let field = TextField::new("note", &label)
            .extent(TextExtent::Lines)
            .access(access);
        if let Some(note) = field.show(ui, kit, &self.data.note) {
            self.data.note = note;
        }
    }

    /// Says what the form needs, or what is wrong with a text.
    fn explain(&self, ui: &mut Ui, look: MeasureForm<'_>) {
        let (kit, translator) = (look.kit, look.translator);
        let problem = self.vehicle().and_then(Result::err);
        let is_unnamed = problem == Some(VehicleError::Unnamed);
        if is_unnamed || problem.is_none() {
            let hint = translator.text(MessageId::new("vehicle-needs-name"));
            let kind = if is_unnamed && self.is_refused {
                ParagraphKind::Error
            } else {
                ParagraphKind::Hint
            };
            Paragraph::new("problem", &hint).kind(kind).show(ui, kit);
        } else {
            let long = translator.text(MessageId::new("vehicle-text-too-long"));
            let long = Paragraph::new("problem", &long);
            long.kind(ParagraphKind::Error).show(ui, kit);
        }
    }

    /// The vehicle as entered, or `None` while a size cannot be read.
    fn vehicle(&self) -> Option<Result<NewVehicle, VehicleError>> {
        if self.sizes.iter().any(|entry| entry.unread.is_some()) {
            return None;
        }
        let [buffers, couplings, width, bogies] = &self.sizes;
        let dimensions = Dimensions {
            length_over_buffers: buffers.size,
            length_over_couplings: couplings.size,
            width: width.size,
            bogie_distance: bogies.size,
        };
        Some(NewVehicle::new(VehicleData {
            dimensions,
            ..self.data.clone()
        }))
    }
}
