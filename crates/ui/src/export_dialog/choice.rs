// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A choice among values with their names.

use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DropDown;

use crate::export_dialog::ExportContext;

/// A field with a choice; its label is also its key.
#[derive(Clone, Copy, Debug)]
pub(super) struct Choice<'a> {
    label: MessageId,
    hint: Option<&'a str>,
}

impl<'a> Choice<'a> {
    pub(super) const fn new(label: MessageId) -> Self {
        Self { label, hint: None }
    }

    /// Explains the chosen value below the field.
    pub(super) const fn hint(self, hint: Option<&'a str>) -> Self {
        Self { hint, ..self }
    }

    /// Adds the field to `ui`; returns another value once the user chooses it.
    pub(super) fn show<T: Copy + PartialEq>(
        self,
        ui: &mut Ui,
        context: ExportContext<'_>,
        options: impl IntoIterator<Item = (String, T)>,
        chosen: T,
    ) -> Option<T> {
        let (names, values): (Vec<_>, Vec<_>) = options.into_iter().unzip();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let place = values.iter().position(|value| *value == chosen);
        let place = place.unwrap_or(values.len());
        let text = context.translator.text(self.label);
        let mut field = DropDown::new(self.label.as_str(), &text, &names);
        if let Some(hint) = self.hint {
            field = field.hint(hint);
        }
        let place = field.show(ui, context.kit, place)?;
        values.get(place).copied()
    }
}
