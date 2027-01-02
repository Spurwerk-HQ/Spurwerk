// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog for the price of one article (design system 13 §17).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_prices::api::Amount;
use spwk_prices::api::Currency;
use spwk_prices::api::Price;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceList;
use spwk_shared_kernel::api::ArticleKey;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TextField;

use crate::price_text;

/// What the user has entered so far.
#[derive(Clone, Debug)]
pub(crate) struct PriceForm {
    brand: String,
    number: String,
    /// The article under every brand and number that it ever had.
    keys: Vec<ArticleKey>,
    /// The price that is kept now.
    before: Option<Price>,
    amount: String,
    currency: String,
}

/// What the user does with the price.
#[derive(Clone, Copy, Debug)]
enum Decision {
    Keep,
    Remove,
}

impl PriceForm {
    /// The form for the article with these `names`, each a brand and a number, the present one
    /// first; `None` without any.
    pub(crate) fn new(
        names: &[(&str, &str)],
        prices: &PriceList,
        translator: &Translator,
    ) -> Option<Self> {
        let (brand, number) = *names.first()?;
        let before = prices.price_of(names.iter().copied());
        let amount = before.map(|price| price_text::amount(price.amount, translator));
        // Most users pay in one currency.
        let usual = || prices.entries().next().map(PriceEntry::price);
        let currency = before.or_else(usual).map(|price| price.currency);
        let keys = names.iter();
        let keys = keys.map(|(brand, number)| ArticleKey::new(brand, number));
        Some(Self {
            brand: brand.to_owned(),
            number: number.to_owned(),
            keys: keys.collect(),
            before,
            amount: amount.unwrap_or_default(),
            currency: currency.map_or_else(String::new, |currency| currency.to_string()),
        })
    }

    /// Shows the dialog until the user decides.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<PriceCommand> {
        let text = |id| translator.text(id);
        let name = Arguments::new()
            .text("brand", &self.brand)
            .text("number", &self.number);
        let title = translator.text_with(MessageId::new("price-title"), &name);
        let cancel = text(MessageId::new("dialog-cancel"));
        let keep = text(MessageId::new("price-keep"));
        let remove = text(MessageId::new("prices-remove"));
        let mut dialog = Dialog::new("price", &title, &cancel).action(
            ActionKind::Default,
            &keep,
            Decision::Keep,
        );
        if self.before.is_some() {
            dialog = dialog.action(ActionKind::Destructive, &remove, Decision::Remove);
        }
        let outcome = dialog.show(ui, kit, |ui| self.fields(ui, kit, translator));
        let command = match outcome {
            DialogOutcome::Open => return DialogOutcome::Open,
            DialogOutcome::Cancelled => return DialogOutcome::Cancelled,
            DialogOutcome::Chosen(Decision::Remove) => Some(PriceCommand::default()),
            DialogOutcome::Chosen(Decision::Keep) => self.entry(translator).map(|entry| {
                let keep = vec![entry];
                PriceCommand {
                    keep,
                    ..PriceCommand::default()
                }
            }),
        };
        let Some(command) = command else {
            // A refused price opens the dialog anew, with the focus on its first field.
            ui.request_repaint();
            return DialogOutcome::Open;
        };
        DialogOutcome::Chosen(PriceCommand {
            remove: self.keys.clone(),
            ..command
        })
    }

    fn fields(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let text = |id| translator.text(id);
        let label = text(MessageId::new("price-amount"));
        let largest = price_text::amount(Amount::LARGEST_PRICE, translator);
        let largest = Arguments::new().text("largest", &largest);
        let wrong = translator.text_with(MessageId::new("price-no-amount"), &largest);
        let is_wrong =
            !self.amount.is_empty() && price_text::read_amount(&self.amount, translator).is_none();
        let field = TextField::new("amount", &label).error(is_wrong.then_some(&*wrong));
        if let Some(amount) = field.show(ui, kit, &self.amount) {
            self.amount = amount;
        }
        if let Some(currency) = currency_field(ui, (kit, translator), &self.currency) {
            self.currency = currency;
        }
    }

    fn entry(&self, translator: &Translator) -> Option<PriceEntry> {
        let price = Price {
            amount: price_text::read_amount(&self.amount, translator)?,
            currency: self.currency.parse().ok()?,
        };
        PriceEntry::new(&self.brand, &self.number, price).ok()
    }
}

/// Adds the field for a currency to `ui`; returns another text once the user enters it.
pub(crate) fn currency_field(
    ui: &mut Ui,
    (kit, translator): (&Kit, &Translator),
    currency: &str,
) -> Option<String> {
    let label = translator.text(MessageId::new("price-currency"));
    let hint = translator.text(MessageId::new("price-currency-hint"));
    let wrong = translator.text(MessageId::new("price-no-currency"));
    let is_wrong = !currency.is_empty() && currency.parse::<Currency>().is_err();
    let field = TextField::new("currency", &label).hint(&hint);
    field
        .error(is_wrong.then_some(&*wrong))
        .show(ui, kit, currency)
}
