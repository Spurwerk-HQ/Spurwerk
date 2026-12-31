// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looking a theme pack through for its author (R-UI-17).

use std::collections::BTreeMap;

use flieder_design::Mode as ProfileMode;
use spwk_shared_kernel::api::BoundedList;

use crate::alias::FormerName;
use crate::contrast::ContrastProblem;
use crate::error::ThemeError;
use crate::fallback::GuardedToken;
use crate::installed::InstalledTheme;
use crate::pack::Reading;
use crate::token_file::ThemePlace;

/// What the look at a theme pack found.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeCheck {
    /// Everything that is wrong, the reasons to refuse the theme first.
    pub findings: Vec<ThemeFinding>,
    /// The complete theme, unless it is refused.
    pub theme: Option<InstalledTheme>,
}

/// The selectable appearances affected by a theme warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FindingMode {
    /// The author's Spurwerk settings.
    ProfileDefault,
    /// One independently selected Flieder palette.
    Explicit(ProfileMode),
    /// Dark also supplies the default when there is no Spurwerk extension.
    DefaultAndDark,
}

/// Something that the author of a theme has to know.
#[derive(Clone, Debug, PartialEq)]
pub enum ThemeFinding {
    /// The theme cannot be used.
    Refused(ThemeError),
    /// A base theme gives this token its value, because that of the theme would hide a safety control
    /// or a safety state.
    Replaced {
        /// Where Spurwerk uses the value of a base theme.
        mode: FindingMode,
        /// The token.
        token: GuardedToken,
        /// Where the theme sets it.
        place: Option<ThemePlace>,
    },
    /// A token has another name now; the theme works all the same.
    Renamed(FormerName),
    /// There is more than is listed.
    More,
    /// Two colours are too hard to tell apart.
    Contrast {
        /// Where the pair falls below its minimum.
        mode: FindingMode,
        /// The pair with its ratio.
        problem: ContrastProblem,
        /// Where the theme sets one of the two.
        place: Option<ThemePlace>,
    },
}

/// Looks for everything that is wrong with the pack in `source`.
///
/// Its base theme may be the `default` one, one of the other `bundled` ones or one of `users`.
#[must_use]
pub fn check(
    source: &str,
    default: &InstalledTheme,
    bundled: &[InstalledTheme],
    users: &[InstalledTheme],
) -> ThemeCheck {
    let Reading {
        pack,
        mut problems,
        places,
        former_names,
    } = match Reading::of(source) {
        Ok(reading) => reading,
        Err(problem) => {
            return ThemeCheck {
                findings: vec![ThemeFinding::Refused(problem)],
                theme: None,
            };
        }
    };
    let manifest = pack.manifest();
    let mut own = std::iter::once(default).chain(bundled);
    if crate::bundled::reserved(&manifest.id)
        || users
            .iter()
            .any(|theme| theme.id() != manifest.id && theme.id().eq_ignore_ascii_case(&manifest.id))
    {
        problems.push(ThemeError::Taken(manifest.id.clone()));
    }
    let base = manifest.base.as_deref().unwrap_or(default.id());
    let other_users = users.iter().filter(|theme| theme.id() != manifest.id);
    let Some(base) = own
        .by_ref()
        .chain(other_users)
        .find(|one| one.id() == base && !one.inherits(&manifest.id, users))
    else {
        problems.push(ThemeError::NoBase(base.to_owned()));
        return refused(problems);
    };
    let default_mode = if pack.extended {
        FindingMode::ProfileDefault
    } else {
        FindingMode::DefaultAndDark
    };
    match InstalledTheme::personal(default, bundled, base, pack) {
        Ok(theme) if problems.items().is_empty() => ThemeCheck {
            findings: warnings(&theme, &places, default_mode)
                .into_iter()
                .chain(former_names.into_iter().map(ThemeFinding::Renamed))
                .collect(),
            theme: Some(theme),
        },
        Ok(_) => refused(problems),
        Err(problem) => {
            problems.push(problem);
            refused(problems)
        }
    }
}

fn refused(problems: BoundedList<ThemeError>) -> ThemeCheck {
    let more = problems.is_cut().then_some(ThemeFinding::More);
    let problems = problems.into_items().into_iter();
    ThemeCheck {
        findings: problems.map(ThemeFinding::Refused).chain(more).collect(),
        theme: None,
    }
}

fn warnings(
    theme: &InstalledTheme,
    places: &BTreeMap<String, ThemePlace>,
    default_mode: FindingMode,
) -> Vec<ThemeFinding> {
    let explicit = ProfileMode::ALL
        .into_iter()
        .filter(|&mode| default_mode != FindingMode::DefaultAndDark || mode != ProfileMode::Dark)
        .map(FindingMode::Explicit);
    let mut findings = Vec::new();
    for mode in std::iter::once(default_mode).chain(explicit) {
        let palette = match mode {
            FindingMode::ProfileDefault | FindingMode::DefaultAndDark => None,
            FindingMode::Explicit(palette) => Some(palette),
        };
        let place = |token: &str| {
            if mode != FindingMode::ProfileDefault {
                return None;
            }
            places.get(token).cloned()
        };
        for &token in theme.replaced_for(palette) {
            findings.push(ThemeFinding::Replaced {
                mode,
                token,
                place: place(token.name()),
            });
        }
        for problem in theme.contrast_problems_for(palette) {
            let foreground = problem.foreground.iter().copied();
            let mut tokens = foreground.chain([problem.background]);
            findings.push(ThemeFinding::Contrast {
                mode,
                place: tokens.find_map(|token| place(token.name())),
                problem,
            });
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled::bundled_themes;
    use crate::error::ThemeProblem;
    use crate::installed::default_theme;
    use crate::limit::MAX_PROBLEMS;
    use crate::manifest::MANIFEST_NAME;
    use crate::test_pack::MANIFEST;
    use crate::test_pack::source;
    use crate::token::ColourToken;

    fn checked(manifest: &str, tokens: &str) -> ThemeCheck {
        let dark = default_theme().unwrap();
        let bundled = bundled_themes(&dark).unwrap();
        let source = source(manifest, tokens);
        check(&source, &dark, &bundled, &[])
    }

    fn place(line: usize) -> ThemePlace {
        let file = MANIFEST_NAME.to_owned();
        let line = MANIFEST.lines().count() + line;
        ThemePlace { file, line }
    }

    #[test]
    fn every_problem_is_found_at_once() {
        let check = checked(
            MANIFEST,
            "[text]\nprimry = \"#FFFFFF\"\nlink = \"blue\"\n[space]\n1 = \"wide\"\n",
        );
        let lines: Vec<_> = check
            .findings
            .iter()
            .filter_map(|finding| match finding {
                ThemeFinding::Refused(ThemeError::At { line, .. }) => Some(*line),
                ThemeFinding::Refused(_)
                | ThemeFinding::Replaced { .. }
                | ThemeFinding::Renamed(_)
                | ThemeFinding::More
                | ThemeFinding::Contrast { .. } => None,
            })
            .collect();
        assert_eq!(lines, [2, 3, 5].map(|n| place(n).line));
        assert_eq!(check.theme, None);
    }

    #[test]
    fn a_long_list_of_problems_is_cut_and_says_so() {
        let line = |number| format!("a{number} = 1\n");
        let lines = |count: usize| (0..count).map(line).collect::<Vec<_>>().concat();
        let all = checked(MANIFEST, &lines(MAX_PROBLEMS)).findings;
        assert_eq!(all.len(), MAX_PROBLEMS);
        assert!(!all.contains(&ThemeFinding::More));
        let cut = checked(MANIFEST, &lines(MAX_PROBLEMS + 1)).findings;
        assert_eq!(cut.len(), MAX_PROBLEMS + 1);
        assert_eq!(cut.last(), Some(&ThemeFinding::More));
    }

    #[test]
    fn a_syntax_error_has_its_file_and_line() {
        let check = checked(MANIFEST, "[text]\nprimary = \n");
        let [
            ThemeFinding::Refused(ThemeError::At {
                file,
                line,
                problem,
            }),
        ] = &check.findings[..]
        else {
            panic!("{:?}", check.findings);
        };
        assert_eq!((file.as_str(), *line), (MANIFEST_NAME, place(2).line));
        assert!(matches!(problem, ThemeProblem::Syntax(_)));
    }

    #[test]
    fn an_unreadable_safety_colour_and_a_weak_text_are_warnings() {
        let check = checked(
            MANIFEST,
            "[status]\nerror = \"surface.panel\"\n[text]\nsecondary = \"#404040\"\n",
        );
        assert!(check.theme.is_some());
        let replaced = ThemeFinding::Replaced {
            mode: FindingMode::ProfileDefault,
            token: GuardedToken::Colour(ColourToken::StatusError),
            place: Some(place(2)),
        };
        assert_eq!(check.findings[0], replaced);
        let weak = check.findings[1..].iter().find(|finding| {
            let foreground: &[_] = &[ColourToken::TextSecondary];
            matches!(finding, ThemeFinding::Contrast { problem, .. } if problem.foreground == foreground)
        });
        let Some(ThemeFinding::Contrast { place: found, .. }) = weak else {
            panic!("{:?}", check.findings);
        };
        assert_eq!(*found, Some(place(4)));
    }

    #[test]
    fn an_id_that_is_taken_and_a_missing_base_are_told() {
        let taken = checked(&MANIFEST.replace("\"test\"", "\"light\""), "");
        let error = ThemeError::Taken("light".to_owned());
        assert_eq!(taken.findings, [ThemeFinding::Refused(error)]);
        let manifest = MANIFEST.replace("mode", "base = \"gone\"\nmode");
        let error = ThemeError::NoBase("gone".to_owned());
        assert_eq!(
            checked(&manifest, "").findings,
            [ThemeFinding::Refused(error)]
        );
    }
}
