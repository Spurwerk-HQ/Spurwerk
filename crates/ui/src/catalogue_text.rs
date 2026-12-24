// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the Catalogue and imports into it.

use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

use crate::catalogue_desk::ImportFailure;
use crate::catalogue_desk::KnownImport;
use crate::catalogue_desk::MissingCollection;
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
pub(crate) fn not_imported(file: &str, failure: ImportFailure, translator: &Translator) -> String {
    let id = match failure {
        ImportFailure::Missing => MessageId::new("import-missing"),
        ImportFailure::Denied => MessageId::new("import-denied"),
        ImportFailure::OtherKind => MessageId::new("import-other-kind"),
        ImportFailure::TooLarge => MessageId::new("import-too-large"),
        ImportFailure::Unreadable => MessageId::new("import-unreadable"),
    };
    translator.text_with(id, &Arguments::new().text("file", file))
}

/// Says why the Catalogue stays as it was.
pub(crate) fn not_changed(problem: SaveProblem, translator: &Translator) -> String {
    let id = match problem {
        SaveProblem::NoSpace => MessageId::new("catalogue-no-space"),
        SaveProblem::TooLarge => MessageId::new("catalogue-too-large"),
        SaveProblem::NoFolder
        | SaveProblem::Denied
        | SaveProblem::OwnFile
        | SaveProblem::NotWritten => MessageId::new("catalogue-not-written"),
    };
    translator.text(id).into_owned()
}

/// Says how many data sets cannot be used.
pub(crate) fn unread(count: usize, translator: &Translator) -> String {
    let arguments = Arguments::new().number("count", Number::whole(count));
    translator.text_with(MessageId::new("catalogue-unread"), &arguments)
}
