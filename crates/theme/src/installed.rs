// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The themes that can be chosen.

use crate::contrast;
use crate::contrast::ContrastProblem;
use crate::contrast::SAFETY_TOKENS;
use crate::dark;
use crate::error::ThemeError;
use crate::limit::MAX_BASES;
use crate::manifest::Manifest;
use crate::pack::Pack;
use crate::theme::Theme;
use crate::token::ColourToken;
use crate::token_settings::TokenSettings;

/// A complete theme with what it says about itself.
#[derive(Clone, Debug, PartialEq)]
pub struct InstalledTheme {
    manifest: Manifest,
    /// What the theme and its base themes set.
    settings: TokenSettings,
    theme: Theme,
    /// The themes that this one inherits from, the nearest first.
    bases: Vec<Theme>,
    replaced: Vec<ColourToken>,
}

impl InstalledTheme {
    /// Gives every token the value that `pack` sets, without a theme to inherit from.
    pub(crate) fn root(pack: Pack) -> Result<Self, ThemeError> {
        let (manifest, settings) = pack.into_parts();
        Ok(Self {
            theme: Theme::resolve(manifest.mode, &settings)?,
            manifest,
            settings,
            bases: Vec::new(),
            replaced: Vec::new(),
        })
    }

    /// Gives every token that `pack` does not set the value of `base`.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] when a token has no value, its references do not end, or a safety
    /// colour stays unreadable even with the values of the base themes.
    pub(crate) fn based_on(base: &Self, pack: Pack) -> Result<Self, ThemeError> {
        if base.bases.len() == MAX_BASES {
            return Err(ThemeError::TooManyBases);
        }
        let (manifest, mut settings) = pack.into_parts();
        settings.fill_from(&base.settings);
        let nearest = std::iter::once(&base.theme);
        let bases: Vec<Theme> = nearest.chain(&base.bases).cloned().collect();
        let mut theme = Theme::resolve(manifest.mode, &settings)?;
        let mut replaced = Vec::new();
        for token in SAFETY_TOKENS {
            if contrast::is_readable(&theme, token, theme.colour(token)) {
                continue;
            }
            let mut colours = bases.iter().map(|base| base.colour(token));
            let readable = colours.find(|colour| contrast::is_readable(&theme, token, *colour));
            let colour = readable.ok_or(ThemeError::Unreadable(token.name()))?;
            settings.colours.replace(token, colour);
            theme = Theme::resolve(manifest.mode, &settings)?;
            replaced.push(token);
        }
        // A surface that refers to a safety colour changes with it.
        let spoilt =
            |token: &&ColourToken| !contrast::is_readable(&theme, **token, theme.colour(**token));
        if let Some(token) = SAFETY_TOKENS.iter().find(spoilt) {
            return Err(ThemeError::Unreadable(token.name()));
        }
        Ok(Self {
            manifest,
            settings,
            theme,
            bases,
            replaced,
        })
    }

    /// Whether every safety colour can be read, which holds for every theme that is offered.
    #[must_use]
    pub fn is_safe(&self) -> bool {
        unreadable_safety_token(&self.theme).is_none()
    }

    /// The safety colours that a base theme gives, because those of the theme are unreadable.
    #[must_use]
    pub fn replaced(&self) -> &[ColourToken] {
        &self.replaced
    }

    /// The pairs of colours whose contrast is too low.
    #[must_use]
    pub fn contrast_problems(&self) -> Vec<ContrastProblem> {
        contrast::check_contrast(&self.theme)
    }

    /// The theme's ID.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    /// The theme's name in the language `tag`, or in another one where it has none there.
    #[must_use]
    pub fn name(&self, tag: &str) -> &str {
        let names = &self.manifest.name;
        names
            .get(tag)
            .or_else(|| names.values().next())
            .map_or(self.id(), String::as_str)
    }

    /// The unresolved roles, so component references follow system colours.
    pub(crate) const fn settings(&self) -> &TokenSettings {
        &self.settings
    }

    /// The values of every token.
    #[must_use]
    pub const fn theme(&self) -> &Theme {
        &self.theme
    }
}

/// The default theme, Dark, as it ships with the program.
///
/// # Errors
///
/// Returns [`ThemeError`] when a bundled file is wrong, which the tests of this crate rule out.
pub fn default_theme() -> Result<InstalledTheme, ThemeError> {
    InstalledTheme::root(dark::pack()?)
}

fn unreadable_safety_token(theme: &Theme) -> Option<ColourToken> {
    let is_unreadable =
        |token: &ColourToken| !contrast::is_readable(theme, *token, theme.colour(*token));
    SAFETY_TOKENS.into_iter().find(is_unreadable)
}

/// A theme pack that is not offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedTheme {
    /// The ID in its manifest.
    pub id: String,
    /// Why it is refused.
    pub error: ThemeError,
}

/// Installs user packs that inherit from `default`, the other `bundled` themes or one another.
///
/// Returns the installed user themes in ID order and the refusals, including ID collisions.
/// A pack without a base theme is based on `default`.
#[must_use]
pub fn install(
    default: &InstalledTheme,
    bundled: &[InstalledTheme],
    packs: Vec<Pack>,
) -> (Vec<InstalledTheme>, Vec<RefusedTheme>) {
    let mut installed: Vec<InstalledTheme> = Vec::new();
    let mut refused = Vec::new();
    let mut waiting = packs;
    loop {
        let before = waiting.len();
        let mut later = Vec::new();
        for pack in waiting {
            let id = &pack.manifest().id;
            let mut known = std::iter::once(default).chain(bundled).chain(&installed);
            if known.clone().any(|one| one.id() == id) {
                refused.push(RefusedTheme {
                    id: id.clone(),
                    error: ThemeError::Taken(id.clone()),
                });
                continue;
            }
            let base = pack.manifest().base.as_deref().unwrap_or(default.id());
            let Some(base) = known.find(|one| one.id() == base) else {
                later.push(pack);
                continue;
            };
            let id = id.clone();
            match InstalledTheme::based_on(base, pack) {
                Ok(theme) => installed.push(theme),
                Err(error) => refused.push(RefusedTheme { id, error }),
            }
        }
        waiting = later;
        if waiting.len() == before || waiting.is_empty() {
            break;
        }
    }
    refused.extend(waiting.into_iter().map(|pack| {
        let (manifest, _) = pack.into_parts();
        RefusedTheme {
            id: manifest.id,
            error: ThemeError::NoBase(manifest.base.unwrap_or_default()),
        }
    }));
    installed.sort_by(|first, second| first.id().cmp(second.id()));
    (installed, refused)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled::bundled_themes;
    use crate::colour::Colour;
    use crate::test_pack::pack;

    const RED: Colour = Colour::opaque(0xda, 0x1a, 0x32);

    fn install_all(packs: Vec<Pack>) -> (Vec<InstalledTheme>, Vec<RefusedTheme>) {
        let dark = default_theme().unwrap();
        install(&dark, &bundled_themes(&dark).unwrap(), packs)
    }

    fn only(packs: Vec<Pack>) -> InstalledTheme {
        let (mut themes, refused) = install_all(packs);
        assert_eq!(refused, []);
        themes.pop().unwrap()
    }

    #[test]
    fn a_theme_with_one_token_inherits_the_rest() {
        let dark = default_theme().unwrap();
        let theme = only(vec![pack(
            "own",
            "dark",
            "[surface]\nwindow = \"#010203\"\n",
        )]);
        let changed: Vec<_> = ColourToken::ALL
            .iter()
            .filter(|token| theme.theme().colour(**token) != dark.theme().colour(**token))
            .collect();
        // The header of a panel refers to the surface of the window.
        let expected = [&ColourToken::SurfaceWindow, &ColourToken::PanelHeaderFill];
        assert_eq!(changed, expected);
        assert_eq!(theme.replaced(), []);
    }

    #[test]
    fn tokens_of_a_base_theme_follow_the_one_they_refer_to() {
        let theme = only(vec![pack("own", "dark", "[status]\nerror = \"#FF9090\"\n")]);
        let border = theme.theme().colour(ColourToken::FieldBorderError);
        assert_eq!(border, Colour::opaque(0xff, 0x90, 0x90));
    }

    #[test]
    fn themes_build_on_one_another_in_any_order() {
        let (themes, refused) = install_all(vec![
            pack("a", "b", "[text]\nlink = \"#FFFFFF\"\n"),
            pack("b", "dark", "[surface]\nwindow = \"#010203\"\n"),
        ]);
        assert_eq!(refused, []);
        let ids: Vec<_> = themes.iter().map(InstalledTheme::id).collect();
        assert_eq!(ids, ["a", "b"]);
        let window = |theme: &InstalledTheme| theme.theme().colour(ColourToken::SurfaceWindow);
        assert!(
            themes
                .iter()
                .all(|theme| window(theme) == Colour::opaque(1, 2, 3))
        );
    }

    #[test]
    fn a_safety_colour_that_cannot_be_read_comes_from_the_base() {
        for colour in ["#1A1B1E", "#FFFFFF00"] {
            let tokens = format!("[safety]\nstop-fill = \"{colour}\"\n");
            let theme = only(vec![pack("own", "dark", &tokens)]);
            assert_eq!(theme.theme().colour(ColourToken::SafetyStopFill), RED);
            assert_eq!(theme.replaced(), [ColourToken::SafetyStopFill]);
        }
    }

    #[test]
    fn a_safety_colour_comes_from_the_first_base_where_it_can_be_read() {
        let light = "[canvas]\nbackground = \"#FFFFFF\"\n[control-panel]\noccupied = \"#000000\"\n\
                     short-circuit = \"#B00000\"\nsignal-stop = \"#B00000\"\n";
        let theme = only(vec![
            pack("bright", "dark", light),
            pack("own", "bright", "[control-panel]\noccupied = \"#FEFEFE\"\n"),
        ]);
        let occupied = theme.theme().colour(ColourToken::ControlPanelOccupied);
        assert_eq!(occupied, Colour::opaque(0, 0, 0));
    }

    #[test]
    fn a_theme_whose_surfaces_hide_a_safety_colour_is_refused() {
        for tokens in [
            "[canvas]\nbackground = \"#FFFFFF\"\n",
            "[surface]\npanel = \"safety.stop-fill\"\n",
            "[surface]\npanel = \"#00000080\"\n",
        ] {
            let (themes, refused) = install_all(vec![pack("own", "dark", tokens)]);
            assert!(themes.is_empty(), "{tokens}");
            let error = &refused.first().unwrap().error;
            assert!(matches!(error, ThemeError::Unreadable(_)), "{error}");
        }
    }

    #[test]
    fn a_user_theme_can_inherit_every_colour_from_each_bundled_theme() {
        let dark = default_theme().unwrap();
        for base in bundled_themes(&dark).unwrap() {
            let theme = only(vec![pack("own", base.id(), "")]);
            assert!(theme.replaced().is_empty(), "{}", base.id());
            for token in ColourToken::ALL {
                assert_eq!(
                    theme.theme().colour(*token),
                    base.theme().colour(*token),
                    "{} in {}",
                    token.name(),
                    base.id()
                );
            }
        }
    }

    #[test]
    fn the_first_available_base_can_be_a_bundled_theme() {
        let own = only(vec![pack(
            "own",
            "light",
            "[safety]\nstop-fill = \"#FFFFFF00\"\n",
        )]);
        assert_eq!(
            own.theme().colour(ColourToken::SurfacePanel),
            Colour::opaque(255, 255, 255)
        );
        assert_eq!(own.theme().colour(ColourToken::SafetyStopFill), RED);
        assert_eq!(own.replaced(), [ColourToken::SafetyStopFill]);
    }

    #[test]
    fn a_low_contrast_elsewhere_is_only_a_warning() {
        let theme = only(vec![pack("own", "dark", "[text]\nlink = \"#303030\"\n")]);
        assert_eq!(theme.replaced(), []);
        let problems = theme.contrast_problems();
        assert_ne!(problems, []);
        let is_link = |problem: &ContrastProblem| problem.foreground == [ColourToken::TextLink];
        assert!(problems.iter().all(is_link));
    }

    #[test]
    fn a_theme_that_does_not_end_at_the_default_is_refused() {
        let (themes, mut refused) = install_all(vec![
            pack("a", "b", ""),
            pack("b", "a", ""),
            pack("c", "missing", ""),
            pack("dark", "dark", ""),
            pack(
                "e",
                "dark",
                "[text]\nlink = \"text.primary\"\nprimary = \"text.link\"\n",
            ),
            pack("f", "e", ""),
        ]);
        assert_eq!(themes, []);
        refused.sort_by(|first, second| first.id.cmp(&second.id));
        let errors: Vec<_> = refused.into_iter().map(|one| one.error).collect();
        let no_base = |id: &str| ThemeError::NoBase(id.to_owned());
        let expected = [
            no_base("b"),
            no_base("a"),
            no_base("missing"),
            ThemeError::Taken("dark".to_owned()),
            ThemeError::ReferenceDepth {
                token: "text.primary",
            },
            no_base("e"),
        ];
        assert_eq!(errors, expected);
    }

    #[test]
    fn a_chain_of_themes_has_a_largest_length() {
        let chain = (0..=MAX_BASES).map(|index| {
            let base = index
                .checked_sub(1)
                .map_or("dark".to_owned(), |one| format!("t{one}"));
            pack(&format!("t{index}"), &base, "")
        });
        let (themes, refused) = install_all(chain.collect());
        assert_eq!(themes.len(), MAX_BASES);
        assert_eq!(refused.first().unwrap().error, ThemeError::TooManyBases);
    }

    #[test]
    fn the_default_theme_has_a_name_in_each_language() {
        let theme = default_theme().unwrap();
        assert!(theme.is_safe());
        assert_eq!(theme.id(), "dark");
        assert_eq!(theme.name("en-GB"), "Dark");
        assert_eq!(theme.name("de-DE"), "Dunkel");
        assert_ne!(theme.name("fr-FR"), "");
    }
}
