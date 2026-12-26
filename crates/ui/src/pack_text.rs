// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about packs and what is wrong with them.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::LanguageFinding;
use spwk_l10n::api::MessagePlace;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ThemeError;
use spwk_theme::api::ThemeFinding;
use spwk_theme::api::ThemePlace;

use crate::pack_desk::PackFinding;
use crate::pack_desk::PackKind;

/// The decimals of a contrast ratio.
const RATIO_DECIMALS: usize = 2;

pub(crate) const fn kind(kind: PackKind) -> MessageId {
    match kind {
        PackKind::Theme => MessageId::new("pack-theme"),
        PackKind::Language => MessageId::new("pack-language"),
    }
}

/// How much a finding matters.
pub(crate) const fn weight(finding: &PackFinding) -> MessageId {
    match finding {
        PackFinding::Unreadable(_)
        | PackFinding::Theme(ThemeFinding::Refused(_))
        | PackFinding::Language(LanguageFinding::Refused(_)) => MessageId::new("pack-error"),
        PackFinding::Theme(ThemeFinding::More) | PackFinding::Language(LanguageFinding::More) => {
            MessageId::new("pack-note")
        }
        PackFinding::NoFont(_)
        | PackFinding::Theme(ThemeFinding::Replaced { .. } | ThemeFinding::Contrast { .. })
        | PackFinding::Language(
            LanguageFinding::RightToLeft(_)
            | LanguageFinding::UnknownVariable { .. }
            | LanguageFinding::MissingVariable { .. },
        ) => MessageId::new("pack-warning"),
        PackFinding::Theme(ThemeFinding::Renamed(_))
        | PackFinding::Language(
            LanguageFinding::Obsolete { .. } | LanguageFinding::Missing { .. },
        ) => MessageId::new("pack-note"),
    }
}

/// The file and the line of a finding.
pub(crate) fn place(finding: &PackFinding, translator: &Translator) -> Option<String> {
    let (file, line) = match finding {
        PackFinding::Unreadable(_) | PackFinding::NoFont(_) => return None,
        PackFinding::Theme(finding) => theme_place(finding)?,
        PackFinding::Language(finding) => language_place(finding)?,
    };
    let arguments = Arguments::new()
        .text("file", file)
        .number("line", Number::whole(line));
    Some(translator.text_with(MessageId::new("pack-place"), &arguments))
}

fn theme_place(finding: &ThemeFinding) -> Option<(&str, usize)> {
    match finding {
        ThemeFinding::Refused(ThemeError::At { file, line, .. }) => Some((file, *line)),
        ThemeFinding::Refused(_) | ThemeFinding::More => None,
        ThemeFinding::Renamed(name) => Some((&name.place.file, name.place.line)),
        ThemeFinding::Replaced { place, .. } | ThemeFinding::Contrast { place, .. } => {
            let ThemePlace { file, line } = place.as_ref()?;
            Some((file, *line))
        }
    }
}

fn language_place(finding: &LanguageFinding) -> Option<(&str, usize)> {
    let MessagePlace { file, line } = match finding {
        LanguageFinding::Refused(LanguageError::At { file, line, .. }) => {
            return Some((file, *line));
        }
        LanguageFinding::Refused(_) | LanguageFinding::More => return None,
        LanguageFinding::RightToLeft(place)
        | LanguageFinding::UnknownVariable { place, .. }
        | LanguageFinding::MissingVariable { place, .. }
        | LanguageFinding::Obsolete { place, .. }
        | LanguageFinding::Missing { source: place, .. } => place,
    };
    Some((file, *line))
}

/// What was found, without its place.
pub(crate) fn finding(finding: &PackFinding, translator: &Translator) -> String {
    match finding {
        PackFinding::Unreadable(cause) => cause.clone(),
        PackFinding::Theme(finding) => theme_finding(finding, translator),
        PackFinding::Language(finding) => language_finding(finding, translator),
        PackFinding::NoFont(family) => {
            let arguments = Arguments::new().text("family", family);
            translator.text_with(MessageId::new("pack-no-font"), &arguments)
        }
    }
}

fn more(translator: &Translator) -> String {
    translator
        .text(MessageId::new("pack-more-findings"))
        .into_owned()
}

fn theme_finding(finding: &ThemeFinding, translator: &Translator) -> String {
    match finding {
        ThemeFinding::Refused(ThemeError::At { problem, .. }) => problem.to_string(),
        ThemeFinding::Refused(error) => error.to_string(),
        ThemeFinding::Renamed(name) => {
            let arguments = Arguments::new()
                .text("former", name.former)
                .text("token", name.present);
            translator.text_with(MessageId::new("pack-renamed-token"), &arguments)
        }
        ThemeFinding::Replaced { token, .. } => {
            let arguments = Arguments::new().text("token", token.name());
            translator.text_with(MessageId::new("pack-value-replaced"), &arguments)
        }
        ThemeFinding::More => more(translator),
        ThemeFinding::Contrast { problem, .. } => {
            let foreground: Vec<_> = problem.foreground.iter().map(|one| one.name()).collect();
            let foreground = foreground.join(", ");
            let ratio = |value| Number {
                value,
                decimals: RATIO_DECIMALS,
            };
            let arguments = Arguments::new()
                .text("foreground", &foreground)
                .text("background", problem.background.name())
                .number("ratio", ratio(problem.ratio))
                .number("minimum", ratio(problem.minimum));
            translator.text_with(MessageId::new("pack-low-contrast"), &arguments)
        }
    }
}

fn language_finding(finding: &LanguageFinding, translator: &Translator) -> String {
    let about = |id, message: &str, variable: &str| {
        let arguments = Arguments::new()
            .text("message", message)
            .text("variable", variable);
        translator.text_with(id, &arguments)
    };
    match finding {
        LanguageFinding::Refused(LanguageError::At { problem, .. }) => problem.to_string(),
        LanguageFinding::Refused(error) => error.to_string(),
        LanguageFinding::RightToLeft(_) => translator
            .text(MessageId::new("pack-right-to-left"))
            .into_owned(),
        LanguageFinding::UnknownVariable { name, message, .. } => {
            about(MessageId::new("pack-unknown-variable"), message, name)
        }
        LanguageFinding::MissingVariable { name, message, .. } => {
            about(MessageId::new("pack-missing-variable"), message, name)
        }
        LanguageFinding::Obsolete { message, .. } => {
            about(MessageId::new("pack-obsolete-message"), message, "")
        }
        LanguageFinding::Missing { message, .. } => {
            about(MessageId::new("pack-missing-message"), message, "")
        }
        LanguageFinding::More => more(translator),
    }
}
