// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled default theme, Dark.

use crate::error::ThemeError;
use crate::pack::Pack;
use crate::theme::Theme;

pub(crate) const SOURCE: &str = include_str!("../themes/dark/profile.theme.toml");

/// The default theme, which sets every token.
///
/// # Errors
///
/// Returns [`ThemeError`] when the bundled files are wrong, which the tests of this crate rule out.
pub fn dark() -> Result<Theme, ThemeError> {
    resolve(pack()?)
}

fn resolve(pack: Pack) -> Result<Theme, ThemeError> {
    let (manifest, settings) = pack.into_parts();
    Theme::resolve(manifest.mode, &settings)
}

/// The pack of the default theme.
pub(crate) fn pack() -> Result<Pack, ThemeError> {
    Pack::parse(SOURCE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::check_contrast;
    use crate::token::ColourToken;

    /// The Dark theme with `old` replaced by `new` in its colours.
    fn changed(old: &str, new: &str) -> Result<Theme, ThemeError> {
        assert!(SOURCE.contains(old), "{old} is not in the theme");
        resolve(Pack::parse(&SOURCE.replace(old, new))?)
    }

    #[test]
    fn sets_every_token() {
        assert_eq!(dark().err(), None);
    }

    #[test]
    fn meets_every_contrast_minimum() {
        let problems = check_contrast(&dark().unwrap());
        let lines: Vec<_> = problems.iter().map(ToString::to_string).collect();
        assert!(lines.is_empty(), "{}", lines.join("\n"));
    }

    #[test]
    fn explains_every_token_in_a_comment() {
        let mut group = "";
        let mut previous = "";
        for line in SOURCE.lines() {
            if line.starts_with('[') {
                group = line;
            } else if line.contains('=')
                && !line.starts_with('#')
                && group.contains(".data.tokens.")
                && !group.ends_with(".palette]")
            {
                assert!(previous.starts_with("# "), "{line}");
            }
            previous = line;
        }
    }

    #[test]
    fn a_missing_token_is_found() {
        let theme = changed("window = \"palette.grey-3\"", "");
        assert_eq!(
            theme,
            Err(ThemeError::Missing {
                token: "surface.window"
            })
        );
    }

    #[test]
    fn a_colour_below_its_minimum_is_found() {
        let theme = changed("red-strong = \"#DA1A32\"", "red-strong = \"#5A0A12\"").unwrap();
        let problems = check_contrast(&theme);
        let [problem] = problems.as_slice() else {
            panic!("expected one problem, got {problems:?}");
        };
        assert_eq!(problem.foreground, [ColourToken::SafetyStopFill]);
        assert_eq!(problem.background, ColourToken::SurfacePanel);
    }

    #[test]
    fn dark_matches_the_shared_brand() {
        let theme = dark().unwrap();
        assert_eq!(theme.brand_mode(), Some(flieder_design::Mode::Dark));
    }
}
