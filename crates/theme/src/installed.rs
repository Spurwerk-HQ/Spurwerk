// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The themes that can be chosen.

use flieder_design::Mode as ProfileMode;

use crate::bundled;
use crate::contrast;
use crate::contrast::ContrastProblem;
use crate::contrast::SAFETY_TOKENS;
use crate::dark;
use crate::error::ThemeError;
use crate::limit::MAX_BASES;
use crate::manifest::Manifest;
use crate::pack::Pack;
use crate::profile::Modes;
use crate::profile::Resolved;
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
    modes: Option<Box<Modes<Resolved>>>,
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
            modes: None,
        })
    }

    pub(crate) fn lineage(&self) -> impl Iterator<Item = &Theme> {
        std::iter::once(&self.theme).chain(&self.bases)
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
        let bases: Vec<Theme> = base.lineage().cloned().collect();
        let Resolved { theme, replaced } =
            Resolved::checked(manifest.mode, &mut settings, base, None)?;
        Ok(Self {
            manifest,
            settings,
            theme,
            bases,
            replaced,
            modes: None,
        })
    }

    pub(crate) fn personal(
        default: &Self,
        bundled: &[Self],
        base: &Self,
        pack: Pack,
    ) -> Result<Self, ThemeError> {
        let (modes, settings) = pack.common.resolve(default, bundled)?;
        if pack.extended {
            let mut installed = Self::based_on(base, pack)?;
            installed.modes = Some(Box::new(modes));
            return Ok(installed);
        }
        let (manifest, _) = pack.into_parts();
        let dark = modes.get(ProfileMode::Dark);
        Ok(Self {
            manifest,
            settings,
            theme: dark.theme.clone(),
            bases: vec![default.theme.clone()],
            replaced: dark.replaced.clone(),
            modes: Some(Box::new(modes)),
        })
    }

    /// Whether a new base would refer back to the profile being replaced.
    pub(crate) fn inherits(&self, id: &str, users: &[Self]) -> bool {
        let mut next = self.manifest.base.as_deref();
        for _ in &self.bases {
            let Some(parent) = next else {
                return false;
            };
            if parent == id {
                return true;
            }
            next = users
                .iter()
                .find(|user| user.id() == parent)
                .and_then(|user| user.manifest.base.as_deref());
        }
        false
    }

    /// Whether this is one of the themes supplied by Spurwerk.
    #[must_use]
    pub const fn is_bundled(&self) -> bool {
        self.modes.is_none()
    }

    fn selected(&self, mode: Option<ProfileMode>) -> Option<&Resolved> {
        Some(self.modes.as_ref()?.get(mode?))
    }

    /// The chosen common mode or the profile default for no selection and built-in themes.
    #[must_use]
    pub fn theme_for(&self, mode: Option<ProfileMode>) -> &Theme {
        self.selected(mode)
            .map_or(&self.theme, |variant| &variant.theme)
    }

    /// Safety substitutions in the selected mode or profile default.
    #[must_use]
    pub fn replaced_for(&self, mode: Option<ProfileMode>) -> &[ColourToken] {
        self.selected(mode)
            .map_or(&self.replaced, |variant| &variant.replaced)
    }

    /// Contrast warnings in the selected mode or profile default.
    #[must_use]
    pub fn contrast_problems_for(&self, mode: Option<ProfileMode>) -> Vec<ContrastProblem> {
        contrast::check_contrast(self.theme_for(mode))
    }

    /// Whether every safety colour can be read, which holds for every theme that is offered.
    #[must_use]
    pub fn is_safe(&self) -> bool {
        unreadable_safety_token(&self.theme).is_none()
            && self.modes.as_ref().is_none_or(|modes| {
                ProfileMode::ALL
                    .into_iter()
                    .all(|mode| unreadable_safety_token(&modes.get(mode).theme).is_none())
            })
    }

    /// The safety colours that a base theme gives, because those of the theme are unreadable.
    #[must_use]
    pub fn replaced(&self) -> &[ColourToken] {
        &self.replaced
    }

    /// The pairs of colours whose contrast is too low.
    #[must_use]
    pub fn contrast_problems(&self) -> Vec<ContrastProblem> {
        self.contrast_problems_for(None)
    }

    /// The metadata of the validated profile.
    #[must_use]
    pub const fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The theme's ID.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    /// The theme's name in the language `tag`, or in another one where it has none there.
    #[must_use]
    pub fn name(&self, tag: &str) -> &str {
        self.manifest
            .names
            .get(tag)
            .map_or(&self.manifest.name, String::as_str)
    }

    /// What the theme and its base themes set.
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

/// Completes the theme packs of the user from their base themes, which end at `default` and may be
/// among the other `bundled` ones, and returns those that can be chosen, in the order of their IDs,
/// and those that cannot.
///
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
            if bundled::reserved(id) || known.clone().any(|one| one.id().eq_ignore_ascii_case(id)) {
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
            match InstalledTheme::personal(default, bundled, base, pack) {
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
mod tests;
