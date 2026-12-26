// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog with the prices that the user keeps (design system 13 §17).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEntry;
use spwk_shared_kernel::api::ArticleKey;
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
use crate::price_form::PriceForm;
use crate::price_text;
use crate::project_desk::ProjectState;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("parts-brand"), 1.2),
    DialogColumn::text(MessageId::new("parts-number"), 1.0),
    DialogColumn {
        title: MessageId::new("parts-price"),
        kind: ColumnKind::Number,
        share: 1.0,
    },
];

/// What the user wants to do with the prices.
#[derive(Clone, Debug)]
pub(crate) enum PriceChoice {
    Import,
    /// Asks for another price of an article.
    Change(PriceForm),
    Remove(PriceCommand),
    Undo,
    Redo,
}

/// What a button does, before it is known with which price.
#[derive(Clone, Copy, Debug)]
enum Button {
    Import,
    Change,
    Remove,
    Undo,
    Redo,
}

/// The list of the prices.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PriceDialog {
    /// The current row.
    current: usize,
}

struct Rows<'a> {
    entries: &'a [&'a PriceEntry],
    current: usize,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.entries.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(entry) = self.entries.get(row) else {
            return Cow::default();
        };
        match column {
            0 => entry.brand().into(),
            1 => entry.number().into(),
            _ => price_text::price(entry.price(), self.translator).into(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl PriceDialog {
    /// Shows the prices of `state`; `can_import` tells whether this build reads price lists.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        (kit, translator): (&Kit, &Translator),
        state: &ProjectState,
        can_import: bool,
    ) -> DialogOutcome<PriceChoice> {
        let text = |id| translator.text(id);
        let entries: Vec<_> = state.prices.entries().collect();
        self.current = self.current.min(entries.len().saturating_sub(1));
        let title = text(MessageId::new("prices-title"));
        let close = text(MessageId::new("dialog-close"));
        let labels = [
            (Button::Import, MessageId::new("prices-import")),
            (Button::Change, MessageId::new("prices-change")),
            (Button::Remove, MessageId::new("prices-remove")),
            (Button::Undo, MessageId::new("prices-undo")),
            (Button::Redo, MessageId::new("prices-redo")),
        ]
        .map(|(button, id)| (button, text(id)));
        let mut dialog = Dialog::new("prices", &title, &close).kind(DialogKind::List);
        for (button, label) in &labels {
            let (kind, is_offered) = match button {
                Button::Import => (ActionKind::Default, can_import),
                Button::Change => (ActionKind::Standard, !entries.is_empty()),
                Button::Remove => (ActionKind::Destructive, !entries.is_empty()),
                Button::Undo => (ActionKind::Standard, state.price_history.undo),
                Button::Redo => (ActionKind::Standard, state.price_history.redo),
            };
            if is_offered {
                dialog = dialog.action(kind, label, *button);
            }
        }
        let mut opened = None;
        let outcome = dialog.show(ui, kit, |ui| {
            opened = self.content(ui, (kit, translator), &entries);
        });
        let button = match (outcome, opened) {
            (DialogOutcome::Cancelled, _) => return DialogOutcome::Cancelled,
            (DialogOutcome::Chosen(button), _) => button,
            (DialogOutcome::Open, Some(())) => Button::Change,
            (DialogOutcome::Open, None) => return DialogOutcome::Open,
        };
        let name = entries.get(self.current);
        let name = name.map(|entry| (entry.brand(), entry.number()));
        let choice = match button {
            Button::Import => Some(PriceChoice::Import),
            Button::Undo => Some(PriceChoice::Undo),
            Button::Redo => Some(PriceChoice::Redo),
            Button::Change => name
                .and_then(|name| PriceForm::new(&[name], &state.prices, translator))
                .map(PriceChoice::Change),
            Button::Remove => name.map(|(brand, number)| {
                PriceChoice::Remove(PriceCommand {
                    remove: vec![ArticleKey::new(brand, number)],
                    ..PriceCommand::default()
                })
            }),
        };
        choice.map_or(DialogOutcome::Open, DialogOutcome::Chosen)
    }

    /// Returns something once the user opens the current row.
    fn content(
        &mut self,
        ui: &mut Ui,
        (kit, translator): (&Kit, &Translator),
        entries: &[&PriceEntry],
    ) -> Option<()> {
        if entries.is_empty() {
            let empty = translator.text(MessageId::new("prices-empty"));
            Paragraph::new("empty", &empty).show(ui, kit);
            return None;
        }
        let hint = translator.text(MessageId::new("prices-hint"));
        Paragraph::new("hint", &hint).show(ui, kit);
        let rows = Rows {
            entries,
            current: self.current,
            translator,
        };
        let table = DialogTable {
            id: "prices",
            label: MessageId::new("prices-title"),
            columns: &COLUMNS,
        };
        match table.show(ui, (kit, translator), &rows, self.current)? {
            RowRequest::Select(row) => {
                self.current = row;
                None
            }
            RowRequest::Open(row) => {
                self.current = row;
                Some(())
            }
        }
    }
}
