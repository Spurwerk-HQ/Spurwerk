// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about prices.

use spwk_document::api::Text;
use spwk_document_layout::api::Wording;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_list_import::api::PriceOutcome;
use spwk_list_import::api::PriceProblem;
use spwk_list_import::api::PriceRow;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::catalogue_desk::ImportFailure;
use crate::catalogue_text;
use crate::project_desk::SaveProblem;

/// The price with its currency, such as "EUR 12.50".
pub(crate) fn price(price: Price, translator: &Translator) -> String {
    Wording::new(translator, LengthUnit::Millimetres).words(&Text::Price(price))
}

/// The amount alone, as the user writes it.
pub(crate) fn amount(amount: Amount, translator: &Translator) -> String {
    let conventions = translator.conventions();
    conventions.localise_digits(&amount.to_string())
}

/// The price of one article that the user writes, or `None` if it cannot be one.
pub(crate) fn read_amount(text: &str, translator: &Translator) -> Option<Amount> {
    let value = translator.conventions().read_number(text)?;
    let amount = Amount::from_decimal(&format!("{value:.4}"))?;
    (amount <= Amount::LARGEST_PRICE).then_some(amount)
}

/// Says what becomes of a row of a price list.
pub(crate) fn outcome(row: &PriceRow, translator: &Translator) -> String {
    let id = match row.outcome {
        PriceOutcome::Replaces(before) => {
            let before = price(before, translator);
            let arguments = Arguments::new().text("price", &before);
            return translator.text_with(MessageId::new("price-row-replaces"), &arguments);
        }
        PriceOutcome::Unreadable(problem) => match problem {
            PriceProblem::Fields => MessageId::new("price-row-fields"),
            PriceProblem::Brand => MessageId::new("price-row-brand"),
            PriceProblem::Number => MessageId::new("price-row-number"),
            PriceProblem::Price => MessageId::new("price-row-price"),
            PriceProblem::Currency => MessageId::new("price-row-currency"),
            PriceProblem::Formula => MessageId::new("price-row-formula"),
            PriceProblem::LongText => MessageId::new("price-row-long-text"),
        },
        PriceOutcome::Unknown => MessageId::new("price-row-unknown"),
        PriceOutcome::UnknownKept => MessageId::new("price-row-unknown-kept"),
        PriceOutcome::New => MessageId::new("price-row-new"),
        PriceOutcome::Same => MessageId::new("price-row-same"),
        PriceOutcome::Repeated => MessageId::new("price-row-repeated"),
    };
    let arguments = Arguments::new().number("line", Number::whole(row.line));
    translator.text_with(id, &arguments)
}

/// Says why the list in `file` is not read.
pub(crate) fn not_imported(file: &str, failure: &ImportFailure, translator: &Translator) -> String {
    if *failure == ImportFailure::OtherKind {
        let arguments = Arguments::new().text("file", file);
        return translator.text_with(MessageId::new("list-other-kind"), &arguments);
    }
    catalogue_text::not_imported(file, failure, translator)
}

/// Says why the prices stay as they were.
pub(crate) fn not_changed(problem: SaveProblem, translator: &Translator) -> String {
    let id = match problem {
        SaveProblem::NoSpace => MessageId::new("prices-no-space"),
        SaveProblem::TooLarge => MessageId::new("prices-too-many"),
        SaveProblem::NoFolder
        | SaveProblem::Denied
        | SaveProblem::OwnFile
        | SaveProblem::OtherProject
        | SaveProblem::NotWritten => MessageId::new("prices-not-written"),
    };
    translator.text(id).into_owned()
}
