// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads of a finding.

use std::borrow::Cow;

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::Severity;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::piece_name::piece_name;

/// The word for how bad a finding is.
#[must_use]
pub fn severity_name(severity: Severity, translator: &Translator) -> Cow<'_, str> {
    translator.text(match severity {
        Severity::Error => MessageId::new("severity-error"),
        Severity::Warning => MessageId::new("severity-warning"),
        Severity::Note => MessageId::new("severity-note"),
    })
}

/// The sentence that says what `finding` is.
#[must_use]
pub fn finding_text(finding: &Finding, translator: &Translator, unit: LengthUnit) -> String {
    let lengths = finding.lengths.iter();
    let lengths: Vec<_> = lengths
        .map(|(name, length)| (*name, translator.length_with_unit(*length, unit)))
        .collect();
    let values = lengths
        .iter()
        .fold(Arguments::new(), |values, (name, length)| {
            values.text(name, length)
        });
    translator.text_with(finding.message, &values)
}

/// The names of the pieces that `finding` is about, as far as `project` still holds them.
#[must_use]
pub fn finding_pieces(finding: &Finding, project: &Project, translator: &Translator) -> String {
    let name = |id| {
        let piece = project.track().piece(id)?;
        Some(piece_name(project, piece, translator))
    };
    let one = name(finding.piece).unwrap_or_default();
    let Some(other) = finding.other.and_then(name) else {
        return one;
    };
    let names = Arguments::new().text("one", &one).text("other", &other);
    translator.text_with(MessageId::new("finding-pieces"), &names)
}

/// The name of the marker of `finding`, such as "Warning: Gap of 2 mm, Straight 3 and Curve 4".
pub(crate) fn marker_name(
    finding: &Finding,
    project: &Project,
    translator: &Translator,
    unit: LengthUnit,
) -> String {
    let severity = severity_name(finding.severity, translator);
    let text = finding_text(finding, translator, unit);
    let pieces = finding_pieces(finding, project, translator);
    let parts = Arguments::new()
        .text("severity", &severity)
        .text("text", &text)
        .text("pieces", &pieces);
    translator.text_with(MessageId::new("finding-marker"), &parts)
}
