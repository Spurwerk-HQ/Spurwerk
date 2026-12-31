// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projection of a common Flieder mode onto the corresponding railway theme.

use flieder_design::ControlColours;
use flieder_design::ControlSurfaces;
use flieder_design::Mode;
use flieder_design::Palette;
use flieder_design::Rgb;
use flieder_design::ThemeFile;

use crate::bundled;
use crate::colour::Colour;
use crate::error::ThemeError;
use crate::fallback;
use crate::fallback::GuardedToken;
use crate::installed::InstalledTheme;
use crate::manifest;
use crate::theme::Theme;
use crate::token::ColourToken as C;
use crate::token_settings::TokenSettings;

type Shared = (Palette, ControlColours);

/// The independent common colour and control roles in a portable document.
pub(crate) type Common = Modes<Shared>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Modes<T> {
    dark: T,
    light: T,
    dark_contrast: T,
    light_contrast: T,
}

impl<T> Modes<T> {
    pub(crate) fn get(&self, mode: Mode) -> &T {
        match mode {
            Mode::Dark => &self.dark,
            Mode::Light => &self.light,
            Mode::DarkContrast => &self.dark_contrast,
            Mode::LightContrast => &self.light_contrast,
        }
    }
}

impl Common {
    pub(crate) fn new(file: &ThemeFile) -> Self {
        let read = |mode| (*file.palette(mode), file.controls(mode));
        Self {
            dark: read(Mode::Dark),
            light: read(Mode::Light),
            dark_contrast: read(Mode::DarkContrast),
            light_contrast: read(Mode::LightContrast),
        }
    }

    fn apply(&self, mode: Mode, settings: &mut TokenSettings) {
        let (p, controls) = *self.get(mode);
        let surfaces =
            controls
                .surfaces
                .unwrap_or(ControlSurfaces::new(p.control, p.control, p.selection));
        for (role, colour) in [
            (C::SurfaceWindow, p.canvas),
            (C::SurfacePanel, p.panel),
            (C::SurfaceRaised, surfaces.raised),
            (C::SurfaceHover, surfaces.hovered),
            (C::SurfacePressed, surfaces.pressed),
            (C::SurfaceSunken, p.control),
            (C::TextPrimary, p.text),
            (C::TextSecondary, p.secondary),
            (C::TextDisabled, p.secondary),
            (C::TextLink, controls.link),
            (C::BorderControl, p.border),
            (C::BorderHover, p.accent),
            (C::AccentEdge, controls.edge),
            (C::AccentFill, p.accent_fill),
            (C::AccentOnFill, p.on_accent),
            (C::SelectionFill, controls.selection.fill),
            (C::SelectionOnFill, controls.selection.ink),
            (C::SelectionIndicator, controls.selection.indicator),
            (C::FocusRing, controls.focus.ring),
            (C::FocusInner, controls.focus.inner),
            (C::StatusError, p.error),
            (C::StatusErrorText, p.error),
            (C::StatusSuccess, p.success),
            (C::StatusSuccessText, p.success),
            (C::StatusWarning, p.warning),
            (C::StatusWarningText, p.warning),
        ] {
            settings
                .colours
                .replace(role, Colour::opaque(colour.red, colour.green, colour.blue));
        }
    }

    pub(crate) fn resolve(
        &self,
        default: &InstalledTheme,
        bundled: &[InstalledTheme],
    ) -> Result<(Modes<Resolved>, TokenSettings), ThemeError> {
        let mode = |mode, base: &InstalledTheme| {
            let mut settings = base.settings().clone();
            self.apply(mode, &mut settings);
            let mut resolved =
                Resolved::checked(base.theme().mode(), &mut settings, base, Some(mode))?;
            let (mut palette, controls) = *self.get(mode);
            // Spurwerk also draws error text over hover and pressed surfaces.
            let checked = |token: C| {
                let ink = resolved.theme.colour(token).opaque_rgb();
                ink.ok_or_else(|| ThemeError::Unreadable(token.name()))
            };
            palette.error = checked(C::StatusErrorText)?;
            palette.success = checked(C::StatusSuccessText)?;
            resolved.theme.set_portable((palette, controls));
            Ok::<_, ThemeError>((resolved, settings))
        };
        let other = |choice, id| {
            let (resolved, _) = if let Some(base) = bundled.iter().find(|base| base.id() == id) {
                mode(choice, base)?
            } else {
                mode(choice, &bundled::base(default, id)?)?
            };
            Ok::<_, ThemeError>(resolved)
        };
        let (dark, settings) = mode(Mode::Dark, default)?;
        let modes = Modes {
            dark,
            light: other(Mode::Light, bundled::LIGHT)?,
            dark_contrast: other(Mode::DarkContrast, bundled::HIGH_CONTRAST_DARK)?,
            light_contrast: other(Mode::LightContrast, bundled::HIGH_CONTRAST_LIGHT)?,
        };
        Ok((modes, settings))
    }
}

/// A complete palette and any required safety substitutions.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Resolved {
    pub(crate) theme: Theme,
    pub(crate) replaced: Vec<GuardedToken>,
}

impl Resolved {
    /// The theme that `settings` lead to, with values of `base` and the themes below it where its own
    /// would hide a safety control or a safety state.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] when a token has no value, its references do not end, or a safety colour
    /// fits with the value of no base theme.
    pub(crate) fn checked(
        mode: manifest::Mode,
        settings: &mut TokenSettings,
        base: &InstalledTheme,
        portable: Option<Mode>,
    ) -> Result<Self, ThemeError> {
        let theme = Theme::resolve(mode, settings)?;
        let bases: Vec<&Theme> = base.lineage().collect();
        let error_ink = portable.map(|mode| {
            let ink = Palette::new(mode, Rgb::VIOLET).error;
            Colour::opaque(ink.red, ink.green, ink.blue)
        });
        let (theme, replaced) = fallback::guard(settings, theme, &bases, error_ink)?;
        Ok(Self { theme, replaced })
    }
}
