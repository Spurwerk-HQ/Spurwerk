// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the standards behind a value are named (R-LIB-3, ADR-0021 rule 2).

use spwk_catalogue::api::Standard;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Date;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

/// The standard that a value comes from, with its edition and the day on which it was read.
pub(crate) fn origin(standard: Standard, translator: &Translator) -> String {
    with_origin(MessageId::new("standard-origin"), standard, translator)
}

/// The message `id` with the variables of [`origin`].
pub(crate) fn with_origin(id: MessageId, standard: Standard, translator: &Translator) -> String {
    let conventions = translator.conventions();
    let written = |text: &str| {
        day(text).map_or_else(|| text.to_owned(), |date| conventions.format_date(date))
    };
    let (edition, checked) = (written(standard.edition), written(standard.checked));
    let arguments = Arguments::new()
        .text("standard", standard.name)
        .text("edition", &edition)
        .text("date", &checked);
    translator.text_with(id, &arguments)
}
/// The day that RFC 3339 writes as `text`.
pub(crate) fn day(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let date = Date {
        year: parts.next()?.parse().ok()?,
        month: parts.next()?.parse().ok()?,
        day: parts.next()?.parse().ok()?,
    };
    parts.next().is_none().then_some(date)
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
