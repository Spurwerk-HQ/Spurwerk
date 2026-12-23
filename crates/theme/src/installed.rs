// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The themes that can be chosen.

use crate::dark;
use crate::error::ThemeError;
use crate::pack::Manifest;
use crate::pack::Pack;
use crate::theme::Theme;

/// A complete theme with what it says about itself.
#[derive(Clone, Debug, PartialEq)]
pub struct InstalledTheme {
    manifest: Manifest,
    theme: Theme,
}

impl InstalledTheme {
    /// Gives every token the value that `pack` sets.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] when a token has no value or its references do not end.
    pub fn resolve(pack: &Pack) -> Result<Self, ThemeError> {
        Ok(Self {
            manifest: pack.manifest().clone(),
            theme: Theme::resolve(pack)?,
        })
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
    InstalledTheme::resolve(&dark::pack()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_theme_has_a_name_in_each_language() {
        let theme = default_theme().unwrap();
        assert_eq!(theme.id(), "dark");
        assert_eq!(theme.name("en-GB"), "Dark");
        assert_eq!(theme.name("de-DE"), "Dunkel");
        assert_ne!(theme.name("fr-FR"), "");
    }
}
