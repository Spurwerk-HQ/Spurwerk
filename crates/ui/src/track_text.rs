// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What kind of track an article is, in a few words.

use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackArticle;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::measure_text::with_unit;

/// The kind of `track` with its measures, such as "Straight, 200 mm".
pub(crate) fn summary(track: &TrackArticle, translator: &Translator, unit: LengthUnit) -> String {
    if let Measures::Straight { length } = &track.measures
        && let Some(length) = length.known()
    {
        let length = with_unit(*length, translator, unit);
        let arguments = Arguments::new().text("length", &length);
        return translator.text_with(MessageId::new("track-straight"), &arguments);
    }
    if let Measures::Curve { radius, angle } = &track.measures
        && let (Some(radius), Some(angle)) = (radius.known(), angle.known())
    {
        let radius = with_unit(*radius, translator, unit);
        let angle = with_unit(*angle, translator, unit);
        let arguments = Arguments::new()
            .text("radius", &radius)
            .text("angle", &angle);
        return translator.text_with(MessageId::new("track-curve"), &arguments);
    }
    let ends = Number::whole(track.geometry.endpoints().len());
    let length = with_unit(track.geometry.length(), translator, unit);
    let arguments = Arguments::new()
        .number("ends", ends)
        .text("length", &length);
    translator.text_with(MessageId::new("track-other"), &arguments)
}
