// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields that several sections of the inspector use.

use eframe::egui::AsIdSalt;
use eframe::egui::Ui;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::CheckState;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::LabelPlace;

use super::Inspected;
use crate::measure_fields::LONGEST_TRACK;
use crate::measure_text::MeasureForm;

impl Inspected<'_> {
    /// Adds a length that only tells something.
    pub(super) fn fixed(&self, ui: &mut Ui, label: MessageId, length: Length) {
        let form = MeasureForm {
            access: FieldAccess::ReadOnly,
            ..self.form
        };
        form.show(ui, label, Some(length), Length::ZERO..=LONGEST_TRACK);
    }

    /// Adds a list of `names`, of which `shown` holds; "Mixed" where the objects differ. Returns the
    /// index of the name that the user chooses.
    pub(super) fn choice(
        &self,
        ui: &mut Ui,
        key: impl AsIdSalt,
        label: &str,
        names: &[&str],
        shown: Option<usize>,
    ) -> Option<usize> {
        let mixed = self.context.translator.text(self.form.no_value);
        let can_edit = self.form.access == FieldAccess::Editable;
        let chosen = ui.add_enabled_ui(can_edit, |ui| {
            DropDown::new(key, label, names)
                .label_place(LabelPlace::Beside)
                .no_choice(&mixed)
                .show(ui, self.context.kit, shown.unwrap_or(names.len()))
        });
        chosen.inner
    }

    /// Adds a check box, mixed where the objects differ, and returns the state that the user wants.
    pub(super) fn check(
        &self,
        ui: &mut Ui,
        label: MessageId,
        is_on: Option<bool>,
        access: FieldAccess,
    ) -> Option<bool> {
        let state = match is_on {
            Some(true) => CheckState::Checked,
            Some(false) => CheckState::Unchecked,
            None => CheckState::Mixed,
        };
        let text = self.context.translator.text(label);
        let marked = ui.add_enabled_ui(access == FieldAccess::Editable, |ui| {
            CheckBox::new(label.as_str(), &text).show(ui, self.context.kit, state)
        });
        Some(marked.inner? == Marked::Yes)
    }
}

/// The value that all have, or `None` if they differ.
pub(super) fn shared<T: PartialEq>(values: impl IntoIterator<Item = T>) -> Option<T> {
    let mut values = values.into_iter();
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}
