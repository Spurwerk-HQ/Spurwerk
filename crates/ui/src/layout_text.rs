// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about a layout of another program.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_layout_import::api::PieceGroup;
use spwk_layout_import::api::Recognition;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::catalogue_desk::ImportFailure;
use crate::catalogue_text;

/// Says why the layout in `file` is not opened.
pub(crate) fn not_imported(file: &str, failure: &ImportFailure, translator: &Translator) -> String {
    if *failure == ImportFailure::OtherKind {
        let arguments = Arguments::new().text("file", file);
        return translator.text_with(MessageId::new("layout-foreign-file"), &arguments);
    }
    catalogue_text::not_imported(file, failure, translator)
}

/// Where something is in the file.
pub(crate) fn place(places: Places, line: Option<usize>, translator: &Translator) -> String {
    let Some(line) = line else {
        return translator.text(MessageId::new("layout-whole-file")).into();
    };
    let (id, name) = match places {
        Places::Lines => (MessageId::new("layout-line"), "line"),
        Places::Objects => (MessageId::new("layout-object"), "number"),
    };
    let arguments = Arguments::new().number(name, Number::whole(line));
    translator.text_with(id, &arguments)
}

/// Says what is wrong at one place of the file and what becomes of it.
pub(crate) fn problem(
    kind: &LayoutProblemKind,
    translator: &Translator,
    unit: LengthUnit,
) -> String {
    let none = Arguments::new();
    let (id, arguments) = match kind {
        LayoutProblemKind::CutOff => (MessageId::new("layout-cut-off"), none),
        LayoutProblemKind::UnknownScale(name) => (
            MessageId::new("layout-unknown-scale"),
            none.text("scale", name),
        ),
        LayoutProblemKind::NoScale => (MessageId::new("layout-no-scale"), none),
        LayoutProblemKind::NoGauge => (MessageId::new("layout-no-gauge"), none),
        LayoutProblemKind::CutText => (MessageId::new("layout-cut-text"), none),
        LayoutProblemKind::LongLabel => (MessageId::new("layout-long-label"), none),
        LayoutProblemKind::MissingEnds(count) => (
            MessageId::new("layout-missing-ends"),
            none.number("count", Number::whole(*count)),
        ),
        LayoutProblemKind::UnknownKind(kind) => (
            MessageId::new("layout-unknown-kind"),
            none.text("kind", kind),
        ),
        LayoutProblemKind::LooseEnd => (MessageId::new("layout-loose-end"), none),
        LayoutProblemKind::Gap(gap) => {
            let gap = translator.length_with_unit(*gap, unit);
            let arguments = Arguments::new().text("gap", &gap);
            return translator.text_with(MessageId::new("layout-gap"), &arguments);
        }
        LayoutProblemKind::BrokenWays => (MessageId::new("layout-broken-ways"), none),
        LayoutProblemKind::MissingDocument(name) => (
            MessageId::new("layout-missing-document"),
            none.text("name", name),
        ),
        LayoutProblemKind::Damaged | _ => (MessageId::new("layout-damaged"), none),
    };
    translator.text_with(id, &arguments)
}

/// What the file calls the pieces of `group`, with the article that they probably are.
pub(crate) fn piece(group: &PieceGroup, translator: &Translator) -> String {
    let piece = name(group, translator);
    let Some(suggestion) = &group.suggestion else {
        return piece;
    };
    let arguments = Arguments::new()
        .text("piece", &piece)
        .text("brand", &suggestion.brand)
        .text("number", &suggestion.number);
    translator.text_with(MessageId::new("layout-suggested"), &arguments)
}

fn name(group: &PieceGroup, translator: &Translator) -> String {
    let nameless = || translator.text(MessageId::new("layout-nameless")).into();
    let Some(label) = &group.label else {
        return nameless();
    };
    match (label.number.as_str(), label.name.as_str()) {
        ("", "") => nameless(),
        ("", name) => name.to_owned(),
        (number, "") => number.to_owned(),
        (number, name) => {
            let arguments = Arguments::new().text("number", number).text("name", name);
            translator.text_with(MessageId::new("layout-piece"), &arguments)
        }
    }
}

/// What becomes of the pieces of `group`.
pub(crate) const fn result(group: &PieceGroup) -> MessageId {
    match group.recognition {
        Recognition::Article(_) => MessageId::new("layout-recognised"),
        _ if group.is_derived => MessageId::new("layout-derived"),
        Recognition::OtherShape => MessageId::new("layout-other-shape"),
        Recognition::Unknown => MessageId::new("layout-unknown"),
        Recognition::Nameless => MessageId::new("layout-free"),
    }
}

/// The name of something that is left out.
pub(crate) const fn left_out(kind: LeftOut) -> MessageId {
    match kind {
        LeftOut::Heights => MessageId::new("layout-heights"),
        LeftOut::VehicleValues => MessageId::new("layout-vehicle-values"),
        LeftOut::MoreVehicles => MessageId::new("unused-more-vehicles"),
        LeftOut::Controls => MessageId::new("layout-controls"),
        LeftOut::Drawings => MessageId::new("layout-unseen-drawings"),
        LeftOut::Timber => MessageId::new("layout-timber"),
        LeftOut::TextFrames => MessageId::new("layout-text-frames"),
        LeftOut::TextLook => MessageId::new("layout-text-look"),
        LeftOut::Transparency => MessageId::new("layout-transparency"),
        LeftOut::TrackLook => MessageId::new("layout-track-look"),
        LeftOut::LayerSettings => MessageId::new("layout-layer-settings"),
        LeftOut::Attachments => MessageId::new("layout-attachments"),
        LeftOut::Room => MessageId::new("layout-room"),
        LeftOut::View => MessageId::new("layout-view"),
        _ => MessageId::new("layout-other"),
    }
}
