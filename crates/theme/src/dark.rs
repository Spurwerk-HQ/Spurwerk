// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled default theme, Dark.

use crate::error::ThemeError;
use crate::pack::Pack;
use crate::pack::PackSource;
use crate::theme::Theme;
use crate::token_file::TokenFile;

/// Every token with its comment and its value.
pub(crate) const TOKEN_FILES: [TokenFile<'static>; 4] = [
    TokenFile {
        name: "colours.toml",
        text: include_str!("../themes/dark/colours.toml"),
    },
    TokenFile {
        name: "layout.toml",
        text: include_str!("../themes/dark/layout.toml"),
    },
    TokenFile {
        name: "motion.toml",
        text: include_str!("../themes/dark/motion.toml"),
    },
    TokenFile {
        name: "typography.toml",
        text: include_str!("../themes/dark/typography.toml"),
    },
];

const SOURCE: PackSource<'static> = PackSource {
    manifest: include_str!("../themes/dark/theme.toml"),
    token_files: &TOKEN_FILES,
};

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
    Pack::parse(&SOURCE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::check_contrast;
    use crate::token::ColourToken;

    /// The Dark theme with `old` replaced by `new` in its colours.
    fn changed(old: &str, new: &str) -> Result<Theme, ThemeError> {
        let mut token_files = SOURCE.token_files.to_vec();
        let colours = token_files.first_mut().unwrap();
        assert!(colours.text.contains(old), "{old} is not in the theme");
        let text = colours.text.replace(old, new);
        colours.text = &text;
        let source = PackSource {
            manifest: SOURCE.manifest,
            token_files: &token_files,
        };
        resolve(Pack::parse(&source)?)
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
        for file in SOURCE.token_files {
            let mut group = "";
            let mut previous = "";
            for line in file.text.lines() {
                if line.starts_with('[') {
                    group = line;
                } else if line.contains('=') && !line.starts_with('#') && group != "[palette]" {
                    assert!(previous.starts_with("# "), "{}: {line}", file.name);
                }
                previous = line;
            }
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
