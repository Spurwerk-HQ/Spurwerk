// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the Catalogue and imports into it.

use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::NominalSize;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

use crate::catalogue_desk::ImportFailure;
use crate::catalogue_desk::KnownImport;
use crate::catalogue_desk::MissingCollection;
use crate::catalogue_desk::UnreadSets;
use crate::catalogue_filter::TrackSize;
use crate::project_desk::SaveProblem;

/// Says that the import of `set` is done.
pub(crate) fn imported(set: &ImportedSet, translator: &Translator) -> String {
    let arguments = Arguments::new().text("name", &set.source().collection);
    translator.text_with(MessageId::new("import-done"), &arguments)
}

/// Names the data sets that pieces of the Project lack, and says what to do.
pub(crate) fn missing(missing: &[MissingCollection], translator: &Translator) -> Vec<String> {
    let names = missing.iter().map(|one| {
        let id = match one.known {
            KnownImport::None => MessageId::new("missing-data-set"),
            KnownImport::OtherVersion | KnownImport::SameVersion => {
                MessageId::new("missing-data-set-version")
            }
        };
        let arguments = Arguments::new()
            .text("name", &one.source.collection)
            .text("program", &one.source.tool);
        translator.text_with(id, &arguments)
    });
    let text = |id| translator.text(id).into_owned();
    [text(MessageId::new("missing-articles"))]
        .into_iter()
        .chain(names)
        .chain([text(MessageId::new("missing-articles-advice"))])
        .collect()
}

/// Says why `file` is not imported.
pub(crate) fn not_imported(file: &str, failure: &ImportFailure, translator: &Translator) -> String {
    let mut arguments = Arguments::new().text("file", file);
    let id = match failure {
        ImportFailure::Missing => MessageId::new("import-missing"),
        ImportFailure::Denied => MessageId::new("import-denied"),
        ImportFailure::OtherKind => MessageId::new("import-foreign-file"),
        ImportFailure::OtherVersion(version) => {
            arguments = arguments.text("version", version);
            MessageId::new("import-unread-version")
        }
        ImportFailure::Damaged => MessageId::new("import-damaged"),
        ImportFailure::TooLarge => MessageId::new("import-too-large"),
        ImportFailure::Unreadable => MessageId::new("import-unreadable"),
    };
    translator.text_with(id, &arguments)
}

/// Says why the Catalogue stays as it was.
pub(crate) fn not_changed(problem: SaveProblem, translator: &Translator) -> String {
    let id = match problem {
        SaveProblem::NoSpace => MessageId::new("catalogue-no-space"),
        SaveProblem::TooLarge => MessageId::new("catalogue-too-large"),
        SaveProblem::NoFolder
        | SaveProblem::Denied
        | SaveProblem::OwnFile
        | SaveProblem::OtherProject
        | SaveProblem::NotWritten => MessageId::new("catalogue-not-written"),
    };
    translator.text(id).into_owned()
}

/// Says how many data sets cannot be used.
pub(crate) fn unread(sets: UnreadSets, translator: &Translator) -> Vec<String> {
    let kinds = [
        (sets.imported, MessageId::new("catalogue-unread")),
        (sets.shipped, MessageId::new("catalogue-shipped-unread")),
    ];
    let found = kinds.into_iter().filter(|(count, _)| *count > 0);
    let text = |(count, id)| {
        let arguments = Arguments::new().number("count", Number::whole(count));
        translator.text_with(id, &arguments)
    };
    found.map(text).collect()
}

/// The usual name of a scale, or its ratio, such as "H0", "HO (1:87.1)" or "1:76".
pub(crate) fn scale_name(scale: Scale, translator: &Translator) -> String {
    let ratio = Number {
        value: scale.ratio(),
        decimals: 1,
    };
    let values = Arguments::new().number("ratio", ratio);
    match NominalSize::of(scale) {
        Some(size) if size.is_american() => {
            let values = values.text("name", size.name());
            translator.text_with(MessageId::new("catalogue-scale-name"), &values)
        }
        Some(size) => size.name().to_owned(),
        None => translator.text_with(MessageId::new("catalogue-scale"), &values),
    }
}

/// The size with its usual name, such as "H0, 16.5 mm".
pub(crate) fn size_name(size: TrackSize, translator: &Translator, unit: LengthUnit) -> String {
    let scale = scale_name(size.scale, translator);
    let gauge = translator.length_with_unit(size.gauge, unit);
    let values = Arguments::new().text("scale", &scale).text("gauge", &gauge);
    translator.text_with(MessageId::new("catalogue-size-name"), &values)
}
