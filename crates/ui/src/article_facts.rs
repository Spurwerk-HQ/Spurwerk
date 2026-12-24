// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the Catalogue knows about an article, in the words of the user.

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::EvidenceStatus;
use spwk_catalogue::api::Measure;
use spwk_catalogue::api::MeasureField;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Value;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Date;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;

use crate::catalogue_filter::TrackSize;
use crate::catalogue_text;
use crate::measure_text::Quantity;
use crate::measure_text::with_unit;

/// What the words depend on.
#[derive(Clone, Copy)]
pub(crate) struct FactContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) unit: LengthUnit,
    pub(crate) catalogue: &'a Catalogue,
}

/// A property of an article.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fact {
    pub(crate) property: String,
    pub(crate) value: String,
    /// Whether the value is confirmed; empty where nothing says so.
    pub(crate) certainty: String,
    /// What the value rests on.
    pub(crate) source: String,
    /// The day on which the value was last compared with the source.
    pub(crate) checked: String,
}

/// Everything about `article`, its numbers and names first.
pub(crate) fn of(article: &Article, context: FactContext<'_>) -> Vec<Fact> {
    let translator = context.translator;
    let plain = |property, value: String| Fact {
        property: translator.text(property).into_owned(),
        value,
        ..Fact::default()
    };
    let numbers = article.numbers.iter().map(|number| {
        let property = match number.status {
            NumberStatus::Former => MessageId::new("article-former-number"),
            NumberStatus::Current => MessageId::new("article-number"),
        };
        plain(property, format!("{} {}", number.brand, number.number))
    });
    let mut facts: Vec<_> = numbers.collect();
    let name = article.name(translator.tag());
    facts.extend(name.map(|name| plain(MessageId::new("article-name"), name.to_owned())));
    let systems = article.track.systems.iter();
    let systems = systems.filter_map(|id| context.catalogue.system(*id));
    let systems = systems.filter_map(|system| system.name(translator.tag()));
    facts.extend(systems.map(|name| plain(MessageId::new("article-system"), name.to_owned())));
    let size = TrackSize {
        scale: article.track.scale,
        gauge: article.track.gauge,
    };
    let size = catalogue_text::size_name(size, translator, context.unit);
    facts.push(plain(MessageId::new("catalogue-size"), size));
    let measures = article.track.measures.list();
    facts.extend(measures.into_iter().map(|(field, measure)| {
        let evidence = measure.evidence();
        let source = evidence.and_then(|evidence| article.source(evidence));
        let day = evidence.and_then(|evidence| day(&evidence.checked));
        Fact {
            property: translator.text(field_name(field)).into_owned(),
            value: measure_text(measure, context),
            certainty: evidence.map_or_else(String::new, |evidence| {
                translator.text(certainty(evidence.status)).into_owned()
            }),
            source: source.map_or_else(String::new, |source| source_text(source, translator)),
            checked: day.map_or_else(String::new, |day| translator.conventions().format_date(day)),
        }
    }));
    facts
}

fn measure_text(measure: Measure<'_>, context: FactContext<'_>) -> String {
    match measure {
        Measure::Length(value) => quantity_text(value, context),
        Measure::Angle(value) => quantity_text(value, context),
        Measure::Count(value) => value_text(value, context.translator, |count| {
            let count = Number::whole(usize::from(*count));
            context.translator.conventions().format_number(count)
        }),
        _ => String::new(),
    }
}

fn quantity_text<Q: Quantity>(value: &Value<Q>, context: FactContext<'_>) -> String {
    let write = |value: &Q| with_unit(*value, context.translator, context.unit);
    value_text(value, context.translator, write)
}

fn value_text<T>(
    value: &Value<T>,
    translator: &Translator,
    write: impl Fn(&T) -> String,
) -> String {
    match value {
        Value::Known {
            value,
            tolerance: Some(tolerance),
            ..
        } => {
            let (value, tolerance) = (write(value), write(tolerance));
            let arguments = Arguments::new();
            let arguments = arguments
                .text("value", &value)
                .text("tolerance", &tolerance);
            translator.text_with(MessageId::new("article-with-tolerance"), &arguments)
        }
        Value::Known { value, .. } => write(value),
        Value::Unknown => translator
            .text(MessageId::new("article-unknown"))
            .into_owned(),
        Value::Inapplicable => translator
            .text(MessageId::new("article-inapplicable"))
            .into_owned(),
    }
}

const fn certainty(status: EvidenceStatus) -> MessageId {
    match status {
        EvidenceStatus::Provisional => MessageId::new("article-provisional"),
        EvidenceStatus::Confirmed => MessageId::new("article-confirmed"),
    }
}

/// The title of `source` with its edition.
fn source_text(source: &DataSource, translator: &Translator) -> String {
    let title = &source.title;
    source.edition.as_ref().map_or_else(
        || title.clone(),
        |edition| {
            let arguments = Arguments::new()
                .text("title", title)
                .text("edition", edition);
            translator.text_with(MessageId::new("article-source-edition"), &arguments)
        },
    )
}

/// The day that RFC 3339 writes as `text`.
fn day(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let date = Date {
        year: parts.next()?.parse().ok()?,
        month: parts.next()?.parse().ok()?,
        day: parts.next()?.parse().ok()?,
    };
    parts.next().is_none().then_some(date)
}

fn field_name(field: MeasureField) -> MessageId {
    match field {
        MeasureField::Length => MessageId::new("measure-length"),
        MeasureField::CrossingLength => MessageId::new("measure-crossing-length"),
        MeasureField::Radius => MessageId::new("measure-radius"),
        MeasureField::InnerRadius => MessageId::new("measure-inner-radius"),
        MeasureField::OuterRadius => MessageId::new("measure-outer-radius"),
        MeasureField::Angle => MessageId::new("measure-angle"),
        MeasureField::InnerAngle => MessageId::new("measure-inner-angle"),
        MeasureField::OuterAngle => MessageId::new("measure-outer-angle"),
        MeasureField::Lead => MessageId::new("measure-lead"),
        MeasureField::Diameter => MessageId::new("measure-diameter"),
        MeasureField::Division => MessageId::new("measure-division"),
        MeasureField::Spacing => MessageId::new("measure-spacing"),
        MeasureField::Tracks => MessageId::new("measure-tracks"),
        MeasureField::Side | _ => MessageId::new("measure-side"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_read_as_rfc_3339_writes_it() {
        let written = Date {
            year: 2026,
            month: 12,
            day: 3,
        };
        assert_eq!(day("2026-12-03"), Some(written));
        for wrong in ["", "2026-12", "2026-12-03-1", "x-1-1"] {
            assert_eq!(day(wrong), None, "{wrong}");
        }
    }
}
