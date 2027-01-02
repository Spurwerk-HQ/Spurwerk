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
use spwk_theme::api::FindingMode;
use spwk_theme::api::ThemeError;
use spwk_theme::api::ThemeFinding;
use spwk_theme::api::ThemePlace;

use crate::pack_desk::PackFinding;
use crate::pack_desk::PackKind;
use crate::profile_mode;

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
        | PackFinding::Language(LanguageFinding::Refused(_) | LanguageFinding::TooLarge { .. }) => {
            MessageId::new("pack-error")
        }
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
        | LanguageFinding::TooLarge { place, .. }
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

const fn mode_name(mode: FindingMode) -> MessageId {
    match mode {
        FindingMode::ProfileDefault => profile_mode::name(None),
        FindingMode::Explicit(palette) => profile_mode::name(Some(palette)),
        FindingMode::DefaultAndDark => MessageId::new("pack-default-and-dark"),
    }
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
        ThemeFinding::Replaced { mode, token, .. } => {
            let mode = translator.text(mode_name(*mode));
            let arguments = Arguments::new()
                .text("mode", &mode)
                .text("token", token.name());
            translator.text_with(MessageId::new("pack-mode-value-replaced"), &arguments)
        }
        ThemeFinding::More => more(translator),
        ThemeFinding::Contrast { mode, problem, .. } => {
            let mode = translator.text(mode_name(*mode));
            let foreground: Vec<_> = problem.foreground.iter().map(|one| one.name()).collect();
            let foreground = foreground.join(", ");
            let ratio = |value| Number {
                value,
                decimals: RATIO_DECIMALS,
            };
            let arguments = Arguments::new()
                .text("mode", &mode)
                .text("foreground", &foreground)
                .text("background", problem.background.name())
                .number("minimum", ratio(problem.minimum));
            let format = |value| translator.conventions().format_number(ratio(value));
            if format(problem.ratio) == format(problem.minimum) {
                return translator
                    .text_with(MessageId::new("pack-mode-just-below-contrast"), &arguments);
            }
            let arguments = arguments.number("ratio", ratio(problem.ratio));
            translator.text_with(MessageId::new("pack-mode-low-contrast"), &arguments)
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
        LanguageFinding::TooLarge { message, bytes, .. } => {
            let count = bytes.to_string();
            let arguments = Arguments::new()
                .text("message", message)
                .text("bytes", &count);
            translator.text_with(MessageId::new("pack-expansion-limit"), &arguments)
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

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;
    use spwk_theme::api::ColourToken;
    use spwk_theme::api::ContrastProblem;
    use spwk_theme::api::ProfileMode;

    use super::*;

    #[test]
    fn expansion_failure_identifies_the_pattern_and_blocks_import() {
        let languages = Languages::bundled().unwrap();
        let problem = PackFinding::Language(LanguageFinding::TooLarge {
            message: "dialog-close".to_owned(),
            bytes: 20_068,
            place: MessagePlace {
                file: "dialog.ftl".to_owned(),
                line: 3,
            },
        });
        assert_eq!(weight(&problem), MessageId::new("pack-error"));
        for (locale, refusal) in [
            ("en-GB", "cannot be imported"),
            ("de-DE", "nicht importiert"),
        ] {
            let translator = Translator::new(&languages, locale).unwrap();
            let text = finding(&problem, &translator);
            let location = place(&problem, &translator).unwrap();
            assert!(
                location.contains("dialog.ftl") && location.contains('3'),
                "{location}"
            );
            for part in ["dialog-close", "20068", refusal] {
                assert!(text.contains(part), "{text}");
            }
        }
    }

    #[test]
    fn rounding_cannot_hide_a_contrast_shortfall() {
        let languages = Languages::bundled().unwrap();
        for (locale, default, contrast, near, clear) in [
            (
                "en-GB",
                "Profile default",
                "High contrast light",
                "just below 4.50",
                "4.49",
            ),
            (
                "de-DE",
                "Profilvorgabe",
                "Hoher Kontrast, hell",
                "knapp unter 4,50",
                "4,49",
            ),
        ] {
            let translator = Translator::new(&languages, locale).unwrap();
            let message = |mode, ratio| {
                let finding = ThemeFinding::Contrast {
                    mode,
                    problem: ContrastProblem {
                        foreground: &[ColourToken::TextLink],
                        background: ColourToken::SurfaceWindow,
                        ratio,
                        minimum: 4.5,
                    },
                    place: None,
                };
                theme_finding(&finding, &translator)
            };
            for (mode, label) in [
                (FindingMode::ProfileDefault, default),
                (FindingMode::Explicit(ProfileMode::LightContrast), contrast),
            ] {
                for (value, expected) in [(4.499, near), (4.494, clear)] {
                    let text = message(mode, value);
                    assert!(text.starts_with(label), "{text}");
                    assert!(text.contains(expected), "{text}");
                }
            }
        }
    }
}
