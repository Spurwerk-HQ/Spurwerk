// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How lengths, angles and scales stand in fields.

use std::borrow::Cow;
use std::ops::RangeInclusive;

use eframe::egui::IdSalt;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::NumberField;
use spwk_ui_kit::api::NumberMessages;
use spwk_ui_kit::api::NumberText;

/// How the arrow keys change a length in inches.
const INCH_STEP: Length = Length::from_inches(0.062_5);
const MILLIMETRE_STEP: Length = Length::from_millimetres(1.0);
const DEGREE_STEP: f64 = 1.0;
const RATIO_STEP: f64 = 1.0;
/// The decimals of degrees and of ratios.
const DECIMALS: usize = 3;

/// A quantity whose fields show it with a unit.
pub(crate) trait Quantity: Copy {
    /// How the user reads and types it.
    fn text(translator: &Translator, unit: LengthUnit) -> MeasureText<'_>;
    /// Its number in fields.
    fn to_number(self) -> f64;
    /// The quantity of a number in a field, if it is one.
    fn from_number(number: f64) -> Option<Self>;
}

impl Quantity for Length {
    fn text(translator: &Translator, unit: LengthUnit) -> MeasureText<'_> {
        MeasureText {
            translator,
            symbol: translator.length_symbol(unit),
            unit: MeasureUnit::Length(unit),
        }
    }

    fn to_number(self) -> f64 {
        self.millimetres()
    }

    fn from_number(number: f64) -> Option<Self> {
        Some(Self::from_millimetres(number))
    }
}

impl Quantity for Angle {
    fn text(translator: &Translator, _unit: LengthUnit) -> MeasureText<'_> {
        MeasureText {
            translator,
            symbol: translator.text(MessageId::new("unit-degree")),
            unit: MeasureUnit::Degree,
        }
    }

    fn to_number(self) -> f64 {
        self.degrees()
    }

    fn from_number(number: f64) -> Option<Self> {
        Some(Self::from_degrees(number))
    }
}

impl Quantity for Scale {
    fn text(translator: &Translator, _unit: LengthUnit) -> MeasureText<'_> {
        MeasureText {
            translator,
            symbol: Cow::Borrowed(""),
            unit: MeasureUnit::Ratio,
        }
    }

    fn to_number(self) -> f64 {
        self.ratio()
    }

    fn from_number(number: f64) -> Option<Self> {
        Self::new(number)
    }
}
/// A length in millimetres, an angle in degrees or a scale, as the user reads and types it.
#[derive(Debug)]
pub(crate) struct MeasureText<'a> {
    translator: &'a Translator,
    symbol: Cow<'a, str>,
    unit: MeasureUnit,
}

#[derive(Clone, Copy, Debug)]
enum MeasureUnit {
    Length(LengthUnit),
    Degree,
    /// The number behind the colon of a scale.
    Ratio,
}

/// How the user reads `quantity`, with its unit.
pub(crate) fn with_unit<Q: Quantity>(
    quantity: Q,
    translator: &Translator,
    unit: LengthUnit,
) -> String {
    Q::text(translator, unit).with_unit(quantity.to_number())
}

impl MeasureText<'_> {
    fn with_unit(&self, value: f64) -> String {
        let number = self.write(value);
        match self.unit {
            MeasureUnit::Length(_) => format!("{number}\u{a0}{}", self.symbol),
            MeasureUnit::Degree | MeasureUnit::Ratio => format!("{number}{}", self.symbol),
        }
    }

    const fn step(&self) -> f64 {
        match self.unit {
            MeasureUnit::Length(LengthUnit::Millimetres | LengthUnit::Centimetres) => {
                MILLIMETRE_STEP.millimetres()
            }
            MeasureUnit::Length(LengthUnit::Inches | LengthUnit::InchFractions) => {
                INCH_STEP.millimetres()
            }
            MeasureUnit::Degree => DEGREE_STEP,
            MeasureUnit::Ratio => RATIO_STEP,
        }
    }
}

impl NumberText for MeasureText<'_> {
    fn write(&self, value: f64) -> String {
        match self.unit {
            MeasureUnit::Length(unit) => {
                let length = Length::from_millimetres(value);
                self.translator.length(length, unit)
            }
            MeasureUnit::Degree | MeasureUnit::Ratio => {
                let number = Number {
                    value,
                    decimals: DECIMALS,
                };
                self.translator.conventions().format_shortest(number)
            }
        }
    }

    fn read(&self, typed: &str) -> Option<f64> {
        match self.unit {
            MeasureUnit::Length(unit) => {
                let length = self.translator.read_length(typed, unit)?;
                Some(length.millimetres())
            }
            MeasureUnit::Degree | MeasureUnit::Ratio => {
                let typed = typed.trim();
                let number = typed.strip_suffix(self.symbol.as_ref()).unwrap_or(typed);
                self.translator.conventions().read_number(number)
            }
        }
    }

    fn unit(&self) -> &str {
        &self.symbol
    }
}

/// How the fields of a form show and take quantities.
#[derive(Clone, Copy)]
pub(crate) struct MeasureForm<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) unit: LengthUnit,
    pub(crate) access: FieldAccess,
    /// Stands in a field without a value.
    pub(crate) no_value: MessageId,
}

/// The texts of one field.
#[derive(Clone, Copy)]
pub(crate) struct FieldText<'a> {
    /// Unique among the fields beside it.
    pub(crate) key: IdSalt,
    pub(crate) name: &'a str,
    /// Stands in the field while it has no value.
    pub(crate) no_value: &'a str,
}

impl MeasureForm<'_> {
    /// Adds a field for a quantity in `range` with its label beside it, `None` where there
    /// is none to show. Returns the quantity that the user sets.
    ///
    /// The label is also the key among the fields beside it.
    pub(crate) fn show<Q: Quantity>(
        self,
        ui: &mut Ui,
        label: MessageId,
        value: Option<Q>,
        range: RangeInclusive<Q>,
    ) -> Option<Q> {
        let name = self.translator.text(label);
        let field = FieldText {
            key: IdSalt::new(label.as_str()),
            name: &name,
            no_value: &self.translator.text(self.no_value),
        };
        let number = self.with_field(field, range, |field| {
            field.show(ui, self.kit, value.map(Q::to_number))
        })?;
        Q::from_number(number)
    }

    /// As [`show`](Self::show) for a field that the user can also empty, with texts of its own.
    #[expect(
        clippy::option_option,
        reason = "no change differs from the change to no value"
    )]
    pub(crate) fn show_clearable<Q: Quantity>(
        self,
        ui: &mut Ui,
        field: FieldText<'_>,
        value: Option<Q>,
        range: RangeInclusive<Q>,
    ) -> Option<Option<Q>> {
        let number = self.with_field(field, range, |field| {
            field.show_clearable(ui, self.kit, value.map(Q::to_number))
        })?;
        match number {
            Some(number) => Q::from_number(number).map(Some),
            None => Some(None),
        }
    }

    /// Shows a field for a quantity in `range`.
    fn with_field<Q: Quantity, T>(
        self,
        field: FieldText<'_>,
        range: RangeInclusive<Q>,
        show: impl FnOnce(NumberField<'_>) -> T,
    ) -> T {
        let translator = self.translator;
        let text = Q::text(translator, self.unit);
        let range = range.start().to_number()..=range.end().to_number();
        let (least, most) = (text.with_unit(*range.start()), text.with_unit(*range.end()));
        let limits = Arguments::new().text("least", &least).text("most", &most);
        let out_of_range = translator.text_with(MessageId::new("number-out-of-range"), &limits);
        let messages = NumberMessages {
            no_value: field.no_value,
            unreadable: &translator.text(MessageId::new("number-unreadable")),
            out_of_range: &out_of_range,
        };
        let field = NumberField::new(field.key, field.name, &text, messages)
            .label_place(LabelPlace::Beside)
            .range(range)
            .step(text.step())
            .access(self.access);
        show(field)
    }
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;

    use super::*;

    #[test]
    fn angles_are_read_with_and_without_their_sign() {
        let translator = Translator::new(&Languages::bundled().unwrap(), "de-DE").unwrap();
        let text = Angle::text(&translator, LengthUnit::Millimetres);
        assert_eq!(text.read("22,5°"), Some(22.5));
        assert_eq!(text.read(" 22.5 ° "), Some(22.5));
        assert_eq!(text.read("x"), None);
        assert_eq!(text.write(22.5), "22,5");
    }
}
