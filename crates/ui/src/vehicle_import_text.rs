// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the vehicles in a file of another program.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::UnusedPart;
use spwk_ports_interchange::api::VehicleProblemKind;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::catalogue_desk::ImportFailure;
use crate::catalogue_text;

/// Says why the vehicles in `file` are not imported.
pub(crate) fn not_imported(file: &str, failure: &ImportFailure, translator: &Translator) -> String {
    if *failure == ImportFailure::OtherKind {
        let arguments = Arguments::new().text("file", file);
        return translator.text_with(MessageId::new("vehicle-foreign-file"), &arguments);
    }
    catalogue_text::not_imported(file, failure, translator)
}

/// Says that so many vehicles are in the Collection now.
pub(crate) fn added(count: usize, translator: &Translator) -> String {
    let count = Arguments::new().number("count", Number::whole(count));
    translator.text_with(MessageId::new("vehicle-import-done"), &count)
}

/// Says what is wrong at one place of the file and what becomes of it.
pub(crate) fn problem(
    kind: &VehicleProblemKind,
    translator: &Translator,
    unit: LengthUnit,
) -> String {
    let none = Arguments::new();
    let (id, arguments) = match kind {
        VehicleProblemKind::CutOff => (MessageId::new("layout-cut-off"), none),
        VehicleProblemKind::NoVehicles => (MessageId::new("vehicle-import-no-entries"), none),
        VehicleProblemKind::OddLength(length) => {
            let length = translator.length_with_unit(*length, unit);
            let arguments = Arguments::new().text("length", &length);
            return translator.text_with(MessageId::new("vehicle-import-odd-length"), &arguments);
        }
        VehicleProblemKind::UnknownKind(kind) => (
            MessageId::new("layout-unknown-kind"),
            none.text("kind", kind),
        ),
        VehicleProblemKind::Unusable | _ => (MessageId::new("vehicle-import-unusable"), none),
    };
    translator.text_with(id, &arguments)
}

/// The name of something that Spurwerk has no place for yet.
pub(crate) const fn unused(part: UnusedPart) -> MessageId {
    match part {
        UnusedPart::Panel => MessageId::new("unused-panel"),
        UnusedPart::Blocks => MessageId::new("unused-blocks"),
        UnusedPart::Turnouts => MessageId::new("unused-turnouts"),
        UnusedPart::Signals => MessageId::new("unused-signals"),
        UnusedPart::Sensors => MessageId::new("unused-sensors"),
        UnusedPart::Outputs => MessageId::new("unused-outputs"),
        UnusedPart::Routes => MessageId::new("unused-routes"),
        UnusedPart::Schedules => MessageId::new("unused-schedules"),
        UnusedPart::Actions => MessageId::new("unused-actions"),
        UnusedPart::Devices => MessageId::new("unused-devices"),
        UnusedPart::Modules => MessageId::new("unused-modules"),
        UnusedPart::Trains => MessageId::new("unused-trains"),
        UnusedPart::Addresses => MessageId::new("unused-addresses"),
        UnusedPart::Functions => MessageId::new("unused-functions"),
        UnusedPart::DecoderValues => MessageId::new("unused-decoder-values"),
        UnusedPart::Speeds => MessageId::new("unused-speeds"),
        UnusedPart::Pictures => MessageId::new("unused-pictures"),
        UnusedPart::VehicleData => MessageId::new("unused-vehicle-data"),
        UnusedPart::MoreVehicles => MessageId::new("unused-more-vehicles"),
        _ => MessageId::new("layout-other"),
    }
}
