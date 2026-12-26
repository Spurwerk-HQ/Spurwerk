// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts of the document in the words of a language.

use spwk_document::api::Argument;
use spwk_document::api::Date;
use spwk_document::api::Text;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_prices::api::Price;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

/// The most decimals of a scale, such as 1:22.5.
const SCALE_DECIMALS: usize = 3;

/// A language with the unit of the user.
#[derive(Clone, Copy, Debug)]
pub struct Wording<'a> {
    translator: &'a Translator,
    unit: LengthUnit,
}

/// The value of a variable before it stands in a sentence.
enum Value<'a> {
    Text(String),
    Borrowed(&'a str),
    Number(Number),
}

impl<'a> Wording<'a> {
    /// The words of `translator` with lengths in `unit`.
    #[must_use]
    pub const fn new(translator: &'a Translator, unit: LengthUnit) -> Self {
        Self { translator, unit }
    }

    /// What `text` says.
    #[must_use]
    pub fn words(&self, text: &Text) -> String {
        match text {
            Text::Plain(words) => words.clone(),
            Text::Message(id, arguments) => self.message(*id, arguments),
            Text::Length(length) => self.length(*length),
            Text::Price(price) => self.price(*price),
        }
    }

    /// The message `id`, whose variables are `$first` and `$second`.
    pub(crate) fn pair(&self, id: MessageId, first: &str, second: &str) -> String {
        let arguments = Arguments::new().text("first", first).text("second", second);
        self.translator.text_with(id, &arguments)
    }

    pub(crate) fn date(&self, date: Date) -> String {
        let Date { year, month, day } = date;
        let date = spwk_l10n::api::Date { year, month, day };
        let arguments = Arguments::new().date("date", date);
        self.translator
            .text_with(MessageId::new("print-date"), &arguments)
    }

    fn length(&self, length: Length) -> String {
        self.translator.length_with_unit(length, self.unit)
    }

    fn price(&self, price: Price) -> String {
        let amount = price.amount.to_string();
        let amount = self.translator.conventions().localise_digits(&amount);
        let currency = price.currency.to_string();
        let arguments = Arguments::new()
            .text("amount", &amount)
            .text("currency", &currency);
        self.translator
            .text_with(MessageId::new("price"), &arguments)
    }

    fn message(&self, id: MessageId, arguments: &[(&'static str, Argument)]) -> String {
        let values: Vec<_> = arguments
            .iter()
            .map(|(name, argument)| {
                let value = match argument {
                    Argument::Text(text) => Value::Borrowed(text),
                    Argument::Count(count) => Value::Number(Number::whole(*count)),
                    Argument::Length(length) => Value::Text(self.length(*length)),
                    Argument::Scale(scale) => Value::Number(ratio(*scale)),
                    Argument::Price(price) => Value::Text(self.price(*price)),
                };
                (*name, value)
            })
            .collect();
        let arguments = values
            .iter()
            .fold(Arguments::new(), |all, (name, value)| match value {
                Value::Text(text) => all.text(name, text),
                Value::Borrowed(text) => all.text(name, text),
                Value::Number(number) => all.number(name, *number),
            });
        self.translator.text_with(id, &arguments)
    }
}

/// The number behind the colon with no more decimals than it needs.
fn ratio(scale: Scale) -> Number {
    let written = format!("{:.*}", SCALE_DECIMALS, scale.ratio());
    let decimals = written.trim_end_matches('0');
    let decimals = decimals.split_once('.').map_or(0, |(_, rest)| rest.len());
    Number {
        value: scale.ratio(),
        decimals,
    }
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;
    use spwk_prices::api::Amount;

    use super::*;

    #[test]
    fn a_price_is_written_as_the_language_does() {
        let price = Text::Price(Price {
            amount: Amount::from_decimal("1234.5").unwrap(),
            currency: "EUR".parse().unwrap(),
        });
        let languages = Languages::bundled().unwrap();
        for (tag, expected) in [
            ("en-GB", "EUR\u{a0}1,234.50"),
            ("de-DE", "1.234,50\u{a0}EUR"),
        ] {
            let translator = Translator::new(&languages, tag).unwrap();
            let words = Wording::new(&translator, LengthUnit::Millimetres).words(&price);
            assert_eq!(words, expected);
        }
    }

    #[test]
    fn a_scale_has_only_the_decimals_that_it_needs() {
        for (value, decimals) in [(10.0, 0), (22.5, 1), (87.1, 1), (30.48, 2)] {
            let expected = Number { value, decimals };
            assert_eq!(ratio(Scale::new(value).unwrap()), expected);
        }
    }
}
