// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What differs between the platforms (design system 13 §2).

use flieder_egui::Motion;
use flieder_egui::design::{Mode, Preference, SystemMode};
use flieder_egui::system::Settings;
use spwk_ports_platform::api::{ColourScheme, PlatformLook, PlatformMotion, PlatformScheme};

/// The platform whose conventions the components follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Windows.
    Windows,
    /// macOS.
    MacOs,
    /// Linux, after GNOME.
    Linux,
}

impl Platform {
    /// The platform this program was built for.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// The platform's independent accessibility settings and colour preference.
#[must_use]
pub fn system_settings(look: PlatformLook) -> Settings {
    let mut settings = Settings::default()
        .with_text_scale(look.text_scale.factor())
        .unwrap_or_default();
    settings.cursor_width = look.cursor_width;
    settings.mode = match look.scheme {
        PlatformScheme::Unreported => SystemMode::Unreported,
        PlatformScheme::NoPreference => SystemMode::NoPreference,
        PlatformScheme::Prefers(ColourScheme::Light) => SystemMode::Preferred(Mode::Light),
        PlatformScheme::Prefers(ColourScheme::Dark) => SystemMode::Preferred(Mode::Dark),
    };
    settings.with_motion(match look.motion {
        PlatformMotion::Reduced => Motion::Reduced,
        PlatformMotion::Full | PlatformMotion::Unreported => Motion::Standard,
    })
}

/// Whether to use the light variant of a bundled theme when following the platform.
#[must_use]
pub fn prefers_light(look: PlatformLook) -> bool {
    let report = system_settings(look).mode;
    !Preference::System
        .resolve_report(report, Mode::Dark, Mode::Dark)
        .is_dark()
}

#[cfg(test)]
mod tests {
    use super::*;
    use flieder_egui::system::DisplayScale;
    use spwk_ports_platform::api::TextScale;

    #[test]
    fn neutral_and_unreported_are_distinct_even_with_an_independent_text_scale() {
        let look = PlatformLook {
            motion: PlatformMotion::Reduced,
            cursor_width: Some(5),
            text_scale: TextScale::new(1.5),
            ..PlatformLook::default()
        };
        let report = system_settings(look);
        assert_eq!(report.mode, SystemMode::Unreported);
        assert_eq!(report.motion, Motion::Reduced);
        assert_eq!(report.cursor_width, Some(5));
        assert_eq!(report.text_scale(), 1.5);
        let neutral = system_settings(PlatformLook {
            scheme: PlatformScheme::NoPreference,
            ..look
        });
        assert_eq!(neutral.mode, SystemMode::NoPreference);
        let mut scale = DisplayScale::x11();
        scale.observe(None);
        assert_eq!(scale.zoom(1.5), 1.5);
        scale.observe(Some(report));
        scale.observe(Some(Settings::default()));
        assert_eq!(scale.zoom(1.5), 1.0);
    }
}
