// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A choice among values with their names.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::LabelPlace;

/// A field with a choice; its label is also its key.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Choice<'a> {
    label: MessageId,
    hint: Option<&'a str>,
    otherwise: Option<&'a str>,
    place: LabelPlace,
}

impl<'a> Choice<'a> {
    pub(crate) const fn new(label: MessageId) -> Self {
        Self {
            label,
            hint: None,
            otherwise: None,
            place: LabelPlace::Above,
        }
    }

    /// Explains the chosen value below the field.
    pub(crate) const fn hint(self, hint: Option<&'a str>) -> Self {
        Self { hint, ..self }
    }

    /// Puts the label in front of the field, for the narrow head of a panel.
    pub(crate) const fn label_beside(self) -> Self {
        Self {
            place: LabelPlace::Beside,
            ..self
        }
    }

    /// Stands in the field while the value is none of the options.
    pub(crate) const fn no_choice(self, text: &'a str) -> Self {
        Self {
            otherwise: Some(text),
            ..self
        }
    }

    /// Adds the field to `ui`; returns another value once the user chooses it.
    pub(crate) fn show<T: Copy + PartialEq>(
        self,
        ui: &mut Ui,
        (kit, translator): (&Kit, &Translator),
        options: impl IntoIterator<Item = (String, T)>,
        chosen: T,
    ) -> Option<T> {
        let (names, values): (Vec<_>, Vec<_>) = options.into_iter().unzip();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let place = values.iter().position(|value| *value == chosen);
        let place = place.unwrap_or(values.len());
        let text = translator.text(self.label);
        let mut field = DropDown::new(self.label.as_str(), &text, &names).label_place(self.place);
        if let Some(hint) = self.hint {
            field = field.hint(hint);
        }
        if let Some(text) = self.otherwise {
            field = field.no_choice(text);
        }
        let place = field.show(ui, kit, place)?;
        values.get(place).copied()
    }
}
