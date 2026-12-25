// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The field in which the user enters a DCC address (design system 15 §6 and §8).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TextField;

/// What the user enters and has not taken yet.
#[derive(Debug, Default)]
pub(crate) struct AddressEntry {
    typed: String,
    error: Option<AddressError>,
}

/// Which addresses the field takes and what it says.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AddressKind {
    pub(crate) first: u16,
    pub(crate) last: u16,
    pub(crate) label: MessageId,
    /// Below the field, with `$first` and `$last`.
    pub(crate) hint: MessageId,
    /// For an address that there is not, with `$first` and `$last`.
    pub(crate) invalid: MessageId,
    /// For an address that is taken already, with `$address`.
    pub(crate) taken: MessageId,
    /// On the button that takes the address.
    pub(crate) take: MessageId,
}

/// Why an address is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressError {
    /// Nothing can have it.
    Invalid,
    /// It is taken already.
    Taken(u16),
}

impl AddressEntry {
    /// Adds the field with its button to `ui` and returns the address that the user takes.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        kind: &AddressKind,
        is_taken: impl Fn(u16) -> bool,
    ) -> Option<u16> {
        let error = self.error.map(|error| match error {
            AddressError::Invalid => kind.range(translator, kind.invalid),
            AddressError::Taken(address) => with_address(translator, kind.taken, address),
        });
        let label = translator.text(kind.label);
        let hint = kind.range(translator, kind.hint);
        let field = TextField::new("address", &label)
            .hint(&hint)
            .error(error.as_deref());
        let is_entered = field.is_entered(ui);
        if let Some(typed) = field.show(ui, kit, &self.typed) {
            self.typed = typed;
            self.error = None;
        }
        let take = translator.text(kind.take);
        let is_clicked = Button::new("take", &take).show(ui, kit).clicked();
        if !is_entered && !is_clicked {
            return None;
        }
        let number = self.typed.trim().parse().ok();
        let number = number.filter(|number| (kind.first..=kind.last).contains(number));
        self.error = match number {
            None => Some(AddressError::Invalid),
            Some(address) => is_taken(address).then_some(AddressError::Taken(address)),
        };
        if self.error.is_some() {
            return None;
        }
        self.typed.clear();
        number
    }
}

impl AddressKind {
    fn range(&self, translator: &Translator, id: MessageId) -> String {
        let [first, last] = [self.first, self.last].map(|address| address.to_string());
        let range = Arguments::new().text("first", &first).text("last", &last);
        translator.text_with(id, &range)
    }
}

/// A message about `address`, which is written without separators.
pub(crate) fn with_address(translator: &Translator, id: MessageId, address: u16) -> String {
    let address = address.to_string();
    translator.text_with(id, &Arguments::new().text("address", &address))
}
