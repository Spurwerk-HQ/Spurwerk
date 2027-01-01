// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The themes that ship with the program beside the default one.

use crate::error::ThemeError;
use crate::installed::InstalledTheme;
use crate::pack::Pack;

/// The ID of the bundled theme Light.
pub const LIGHT: &str = "light";

/// The ID of the bundled theme High contrast dark.
pub const HIGH_CONTRAST_DARK: &str = "high-contrast-dark";

/// The ID of the bundled theme High contrast light.
pub const HIGH_CONTRAST_LIGHT: &str = "high-contrast-light";

const SOURCES: [(&str, &str); 4] = [
    (LIGHT, include_str!("../themes/light/profile.theme.toml")),
    (
        "dimmed",
        include_str!("../themes/dimmed/profile.theme.toml"),
    ),
    (
        HIGH_CONTRAST_DARK,
        include_str!("../themes/high-contrast-dark/profile.theme.toml"),
    ),
    (
        HIGH_CONTRAST_LIGHT,
        include_str!("../themes/high-contrast-light/profile.theme.toml"),
    ),
];

pub(crate) fn reserved(id: &str) -> bool {
    id.eq_ignore_ascii_case("dark") || SOURCES.iter().any(|(key, _)| id.eq_ignore_ascii_case(key))
}

pub(crate) fn base(default: &InstalledTheme, id: &str) -> Result<InstalledTheme, ThemeError> {
    let (_, source) = SOURCES
        .iter()
        .find(|(key, _)| *key == id)
        .ok_or_else(|| ThemeError::NoBase(id.to_owned()))?;
    InstalledTheme::based_on(default, Pack::parse(source)?)
}

/// The bundled themes that inherit from `default`, the theme Dark.
///
/// # Errors
///
/// Returns [`ThemeError`] when a bundled file is wrong, which the tests of this crate rule out.
pub fn bundled_themes(default: &InstalledTheme) -> Result<Vec<InstalledTheme>, ThemeError> {
    SOURCES.iter().map(|(id, _)| base(default, id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colour::Colour;
    use crate::installed::default_theme;
    use crate::installed::install;
    use crate::opposites::PAIRS;
    use crate::test_pack::pack;
    use crate::token::ColourToken;

    /// The values of the design system, which has one column per theme.
    const DESIGN_SYSTEM: &str = include_str!("../../../docs/design/system/03-colour-and-themes.md");

    /// Dark and the others in the order of the columns.
    fn all() -> Vec<InstalledTheme> {
        let dark = default_theme().unwrap();
        let others = bundled_themes(&dark).unwrap();
        [dark].into_iter().chain(others).collect()
    }

    /// The cells of the rows of the table below the heading `title`.
    fn table(title: &str) -> Vec<Vec<&'static str>> {
        let (_, rest) = DESIGN_SYSTEM.split_once(title).unwrap();
        let section = rest.split("\n## ").next().unwrap();
        let rows = section.lines().filter(|line| line.starts_with("| `"));
        let cells = |row: &'static str| row.trim_matches('|').split('|').map(str::trim).collect();
        rows.map(cells).collect()
    }

    #[test]
    fn the_bundled_ids_cannot_be_shadowed() {
        let dark = default_theme().unwrap();
        let bundled = bundled_themes(&dark).unwrap();
        let ids = [
            "dark",
            LIGHT,
            "dimmed",
            HIGH_CONTRAST_DARK,
            HIGH_CONTRAST_LIGHT,
        ];
        let available = std::iter::once(&dark).chain(&bundled);
        assert!(available.map(InstalledTheme::id).eq(ids));
        for id in ids {
            let (themes, refused) = install(&dark, &bundled, vec![pack(id, dark.id(), "")]);
            assert!(themes.is_empty(), "{id}");
            assert_eq!(refused.len(), 1);
            assert_eq!(refused[0].error, ThemeError::Taken(id.to_owned()));
        }
    }

    #[test]
    fn every_bundled_theme_meets_every_contrast_minimum() {
        for theme in all() {
            assert!(theme.is_safe(), "{}", theme.id());
            let problems = theme.contrast_problems();
            let lines: Vec<_> = problems.iter().map(ToString::to_string).collect();
            assert!(lines.is_empty(), "{}: {}", theme.id(), lines.join("\n"));
            assert_eq!(theme.replaced(), [], "{}", theme.id());
        }
    }

    #[test]
    fn the_design_system_lists_the_values_of_every_role() {
        let themes = all();
        let rows = table("## 10. Values");
        let roles = ColourToken::ALL.iter().map(|token| token.name());
        let roles: Vec<_> = roles
            .filter(|name| !name.starts_with("component."))
            .collect();
        let listed: Vec<_> = rows.iter().map(|row| row[0].trim_matches('`')).collect();
        assert_eq!(listed, roles);
        for (row, token) in rows.iter().zip(ColourToken::ALL) {
            assert_eq!(row.len(), themes.len() + 1);
            for (cell, theme) in row[1..].iter().zip(&themes) {
                let expected = Colour::from_hex(cell.trim_matches('`')).unwrap();
                let colour = theme.theme().colour(*token);
                assert_eq!(colour, expected, "{} in {}", token.name(), theme.id());
            }
        }
    }

    #[test]
    fn the_names_say_which_theme_is_which() {
        let names: Vec<_> = all()
            .iter()
            .map(|one| one.name("en-GB").to_owned())
            .collect();
        let expected = [
            "Dark",
            "Light",
            "Dimmed",
            "High contrast dark",
            "High contrast light",
        ];
        assert_eq!(names, expected);
        assert!(
            all()
                .iter()
                .all(|one| one.name("de-DE") != one.name("en-GB"))
        );
    }

    /// The tokens that a cell names, with `word` between them.
    fn tokens(cell: &str, word: &str) -> Vec<ColourToken> {
        let token = |name: &str| {
            let name = name.trim_matches('`');
            *ColourToken::ALL
                .iter()
                .find(|one| one.name() == name)
                .unwrap()
        };
        cell.split(word).map(token).collect()
    }

    /// The better one of the colours joined by "or" counts and the worse one of those joined by
    /// "and".
    #[test]
    fn the_design_system_lists_the_measured_contrast() {
        let themes = all();
        for row in table("## 11. Measured contrast") {
            let [ground] = tokens(row[1], " ")[..] else {
                panic!("{row:?}");
            };
            assert_eq!(row.len(), themes.len() + 3);
            for (cell, theme) in row[3..].iter().zip(&themes) {
                let colour = |token| theme.theme().colour(token);
                let ratio = |token: &ColourToken| {
                    let behind = theme.theme().safety_surface(*token);
                    colour(*token).contrast_on(behind.unwrap_or(colour(ground)))
                };
                let ratio = if row[0].contains(" and ") {
                    let all = tokens(row[0], " and ");
                    all.iter().map(ratio).fold(f64::INFINITY, f64::min)
                } else {
                    let all = tokens(row[0], " or ");
                    all.iter().map(ratio).fold(0.0, f64::max)
                };
                let ratio = (ratio * 10.0).floor() / 10.0;
                assert_eq!(format!("{ratio:.1}"), *cell, "{row:?} in {}", theme.id());
            }
        }
    }

    #[test]
    fn light_surfaces_have_darker_text_in_both_contrast_modes() {
        let light: Vec<_> = all().iter().map(|one| one.theme().is_light()).collect();
        assert_eq!(light, [false, true, false, false, true]);
    }

    #[test]
    fn the_design_system_lists_the_measured_distances() {
        let themes = all();
        let rows = table("## 7. Safety colours");
        assert_eq!(rows.len(), PAIRS.len());
        for row in rows {
            let states = tokens(row[0], " and ");
            let pair = PAIRS.iter().find(|pair| states == pair.states).unwrap();
            assert_eq!(pair.least.to_string(), row[1], "{row:?}");
            for (cell, theme) in row[2..].iter().zip(&themes) {
                let distance = (pair.distance_in(theme.theme()) * 100.0).floor() / 100.0;
                assert_eq!(format!("{distance:.2}"), *cell, "{row:?} in {}", theme.id());
            }
        }
    }

    #[test]
    fn only_the_four_standard_palettes_use_the_brand_adapter() {
        use flieder_design::Mode;
        let actual: Vec<_> = all().iter().map(|pack| pack.theme().brand_mode()).collect();
        assert_eq!(
            actual,
            [
                Some(Mode::Dark),
                Some(Mode::Light),
                None,
                Some(Mode::DarkContrast),
                Some(Mode::LightContrast),
            ]
        );
    }
}
