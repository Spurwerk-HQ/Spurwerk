// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The look of the window, made of what the user chose and what the platform reports (design
//! system 03 §2).

use std::fmt::Debug;

use eframe::egui::Context;
use eframe::egui::Event;
use eframe::egui::TouchPhase;
use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::Rgb;
use spwk_theme::api::Colour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::HIGH_CONTRAST_DARK;
use spwk_theme::api::HIGH_CONTRAST_LIGHT;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LIGHT;
use spwk_theme::api::SystemColours;
use spwk_theme::api::SystemContrast;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::DisplayScale;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

/// What the user chose about the look; no theme leaves the choice to the program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LookPreferences {
    /// Whether the look follows the platform.
    pub following: Following,
    /// The ID of the theme where the look does not follow the platform, or the platform has no
    /// preference.
    pub theme: Option<String>,
    /// The ID of the theme for a platform that prefers light programs.
    pub light_theme: Option<String>,
    /// The ID of the theme for a platform that prefers dark programs.
    pub dark_theme: Option<String>,
    /// The saved size of controls before accounting for the input devices.
    pub control_size: ControlSize,
    /// Whether things move.
    pub motion: Motion,
}

/// Whether the look follows the platform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Following {
    /// Light or dark and high contrast are those of the platform.
    #[default]
    On,
    /// The user picks one theme.
    Off,
}

/// Whether things move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    /// As the platform reports it.
    #[default]
    AsPlatform,
    /// As little as possible.
    Reduced,
}

/// Tells what the platform reports without waiting for it.
pub trait PlatformLooks: Debug {
    /// Has `notify` called, on any thread, after every change from now on.
    fn on_change(&mut self, notify: Box<dyn Fn() + Send + Sync>);

    /// What the platform reported last; `None` until it reports for the first time.
    fn latest(&mut self) -> Option<PlatformLook>;

    /// Visits the available reports in order without waiting, including intermediate device changes.
    fn for_each_report(&mut self, visit: &mut dyn FnMut(PlatformLook)) {
        if let Some(report) = self.latest() {
            visit(report);
        }
    }

    /// Asks to read again what the platform does not tell by itself.
    fn ask(&mut self);
}

/// A first contact in any viewport drawn during this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TouchStart;

impl TouchStart {
    /// Reads the current viewport while its own input is available.
    pub(crate) fn in_viewport(context: &Context) -> Option<Self> {
        let starts = |event: &Event| {
            matches!(
                event,
                Event::Touch {
                    phase: TouchPhase::Start,
                    ..
                }
            )
        };
        context
            .input(|input| input.raw.events.iter().any(starts))
            .then_some(Self)
    }
}

/// The look of the window.
#[derive(Debug)]
pub(crate) struct Look {
    source: Box<dyn PlatformLooks>,
    reported: Option<PlatformLook>,
    touch_pending: bool,
    /// The part of the platform's text scale that everything in the window has already.
    display_scale: DisplayScale,
}

impl Look {
    pub(crate) fn new(mut source: Box<dyn PlatformLooks>) -> Self {
        let reported = source.latest();
        Self {
            source,
            reported,
            touch_pending: false,
            display_scale: DisplayScale::default(),
        }
    }

    /// What the platform reports.
    pub(crate) fn platform(&self) -> PlatformLook {
        let mut look = self.reported.unwrap_or_default();
        if self.touch_pending && look.input == InputCapabilities::Precise {
            look.input = InputCapabilities::Hybrid;
        }
        look
    }

    /// Takes the present text scale of the platform out of the scale of the display, as an X11
    /// client has to.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn take_text_out_of_display(&mut self) {
        self.display_scale = DisplayScale::x11();
        self.display_scale
            .observe(self.reported.map(spwk_ui_kit::api::system_settings));
    }

    /// Has the window drawn again whenever the platform reports a change.
    pub(crate) fn wake(&mut self, context: &Context) {
        let context = context.clone();
        self.source
            .on_change(Box::new(move || context.request_repaint()));
    }

    /// Processes the available reports in order once the frame's input is known.
    pub(crate) fn follow(&mut self, context: &Context, touch: Option<TouchStart>) -> bool {
        let before = self.platform();
        self.source.for_each_report(&mut |latest| {
            self.display_scale
                .observe(Some(spwk_ui_kit::api::system_settings(latest)));
            if matches!(
                latest.input,
                InputCapabilities::Touch | InputCapabilities::Hybrid
            ) {
                self.touch_pending = false;
            }
            self.reported = Some(latest);
        });
        let first_touch = touch.is_some()
            && !self.touch_pending
            && matches!(
                self.platform().input,
                InputCapabilities::Unknown | InputCapabilities::Precise
            );
        if first_touch {
            self.touch_pending = true;
        }
        let has_focus_event =
            |event: &Event| matches!(event, Event::WindowFocused(is_focused) if *is_focused);
        if first_touch || context.input(|input| input.raw.events.iter().any(has_focus_event)) {
            self.source.ask();
        }
        let changed = before != self.platform();
        if changed {
            context.request_repaint();
        }
        changed
    }

    /// Corrects the saved zoom for text scaling already included in display DPI.
    pub(crate) fn zoom(&self, saved: f32) -> f32 {
        self.display_scale.zoom(saved)
    }

    /// The ID of the theme in use, unless it is made of the platform's colours.
    pub(crate) fn theme_id<'a>(
        &self,
        default: &'a InstalledTheme,
        themes: &'a [InstalledTheme],
        preferences: &LookPreferences,
    ) -> Option<&'a str> {
        match chosen_theme(default, themes, preferences, &self.platform()) {
            ChosenTheme::Installed(theme) => Some(theme.id()),
            ChosenTheme::System(_) => None,
        }
    }

    /// The safety colours that differ because they would be too hard to see on the platform's
    /// colours.
    pub(crate) fn replaced(
        &self,
        default: &InstalledTheme,
        themes: &[InstalledTheme],
        preferences: &LookPreferences,
    ) -> Vec<ColourToken> {
        match chosen_theme(default, themes, preferences, &self.platform()) {
            ChosenTheme::Installed(_) => Vec::new(),
            ChosenTheme::System(built) => built.replaced,
        }
    }
    /// What the components draw with; the first of `themes` is the default one.
    pub(crate) fn kit(
        &self,
        default: &InstalledTheme,
        themes: &[InstalledTheme],
        preferences: &LookPreferences,
        platform: Platform,
    ) -> Kit {
        let look = self.platform();
        let theme = chosen_theme(default, themes, preferences, &look).into_theme();
        let mut settings = spwk_ui_kit::api::system_settings(look);
        if preferences.motion == Motion::Reduced {
            settings = settings.with_motion(spwk_ui_kit::api::Motion::Reduced);
        }
        Kit::new(theme, platform)
            .with_system_settings(settings)
            .with_control_size(preferences.control_size, look.input)
    }
}

/// The theme in use.
enum ChosenTheme<'a> {
    Installed(&'a InstalledTheme),
    /// The contrast colours of the platform.
    System(Box<SystemContrast>),
}

impl ChosenTheme<'_> {
    fn into_theme(self) -> Theme {
        match self {
            Self::Installed(theme) => theme.theme().clone(),
            Self::System(built) => built.theme,
        }
    }
}

/// The theme for `look`, or the one that the user picks for every look.
fn chosen_theme<'a>(
    default: &'a InstalledTheme,
    others: &'a [InstalledTheme],
    preferences: &LookPreferences,
    look: &PlatformLook,
) -> ChosenTheme<'a> {
    let find = |id: &str| {
        std::iter::once(default)
            .chain(others)
            .find(|theme| theme.id() == id)
    };
    let find_or_default = |id: &str| find(id).unwrap_or(default);
    let chosen = |id: Option<&String>, usual: &str| {
        let chosen = id.and_then(|id| find(id));
        chosen.unwrap_or_else(|| find_or_default(usual))
    };
    let always = chosen(preferences.theme.as_ref(), default.id());
    if preferences.following == Following::Off {
        return ChosenTheme::Installed(always);
    }

    let [dark, light] = [HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT].map(find_or_default);
    let scheme = look.scheme.preferred();
    let high = if spwk_ui_kit::api::prefers_light(*look) {
        light
    } else {
        dark
    };
    let theme = match (look.contrast, scheme) {
        (PlatformContrast::Colours(colours), _) => {
            let theme = spwk_theme::api::system_contrast(&system_colours(colours), dark, light);
            return theme.map_or(ChosenTheme::Installed(high), |theme| {
                ChosenTheme::System(Box::new(theme))
            });
        }
        (PlatformContrast::High, _) => high,
        (_, Some(ColourScheme::Light)) => chosen(preferences.light_theme.as_ref(), LIGHT),
        (_, Some(ColourScheme::Dark)) => chosen(preferences.dark_theme.as_ref(), default.id()),
        (_, None) => always,
    };
    ChosenTheme::Installed(theme)
}

fn system_colours(colours: ContrastColours) -> SystemColours {
    let colour = |[red, green, blue]: Rgb| Colour::opaque(red, green, blue);
    SystemColours {
        window: colour(colours.window),
        window_text: colour(colours.window_text),
        hot_light: colour(colours.hot_light),
        grey_text: colour(colours.grey_text),
        highlight: colour(colours.highlight),
        highlight_text: colour(colours.highlight_text),
        button_face: colour(colours.button_face),
        button_text: colour(colours.button_text),
    }
}

#[cfg(test)]
mod tests {
    use spwk_ports_platform::api::PlatformScheme;

    use super::*;

    const COLOURS: ContrastColours = ContrastColours {
        window: [0x20, 0x20, 0x20],
        window_text: [0xFF, 0xFF, 0xFF],
        hot_light: [0x75, 0xE9, 0xFC],
        grey_text: [0xA6, 0xA6, 0xA6],
        highlight: [0x8E, 0xE3, 0xF0],
        highlight_text: [0x26, 0x3B, 0x50],
        button_face: [0x20, 0x20, 0x20],
        button_text: [0xFF, 0xFF, 0xFF],
    };

    /// The ID of the bundled theme with these values, or `None` for a theme of its own.
    fn chosen(preferences: &LookPreferences, look: PlatformLook) -> Option<String> {
        let default = spwk_theme::api::default_theme().unwrap();
        let others = spwk_theme::api::bundled_themes(&default).unwrap();
        let theme = chosen_theme(&default, &others, preferences, &look).into_theme();
        let mut all = std::iter::once(&default).chain(&others);
        let found = all.find(|one| *one.theme() == theme)?;
        Some(found.id().to_owned())
    }

    fn reporting(scheme: Option<ColourScheme>, contrast: PlatformContrast) -> PlatformLook {
        PlatformLook {
            scheme: scheme.map_or(PlatformScheme::NoPreference, PlatformScheme::Prefers),
            contrast,
            ..PlatformLook::default()
        }
    }

    #[test]
    fn the_theme_follows_the_platform() {
        let light = Some(ColourScheme::Light);
        let dark = Some(ColourScheme::Dark);
        let preferences = LookPreferences {
            theme: Some("dimmed".to_owned()),
            ..LookPreferences::default()
        };
        for (scheme, contrast, expected) in [
            (light, PlatformContrast::Normal, Some("light")),
            (dark, PlatformContrast::Normal, Some("dark")),
            (None, PlatformContrast::Normal, Some("dimmed")),
            (light, PlatformContrast::High, Some("high-contrast-light")),
            (dark, PlatformContrast::High, Some("high-contrast-dark")),
            (None, PlatformContrast::High, Some("high-contrast-dark")),
            (light, PlatformContrast::Colours(COLOURS), None),
        ] {
            let chosen = chosen(&preferences, reporting(scheme, contrast));
            assert_eq!(chosen.as_deref(), expected, "{scheme:?} {contrast:?}");
        }
    }

    #[test]
    fn the_user_picks_the_light_and_the_dark_theme_or_one_for_always() {
        let preferences = LookPreferences {
            theme: Some("high-contrast-light".to_owned()),
            light_theme: Some("not there".to_owned()),
            dark_theme: Some("dimmed".to_owned()),
            ..LookPreferences::default()
        };
        let choose = |preferences, scheme| {
            chosen(
                preferences,
                reporting(Some(scheme), PlatformContrast::Normal),
            )
        };
        let dark = choose(&preferences, ColourScheme::Dark);
        assert_eq!(dark.as_deref(), Some("dimmed"));
        let light = choose(&preferences, ColourScheme::Light);
        assert_eq!(light.as_deref(), Some("light"));

        let always = LookPreferences {
            following: Following::Off,
            ..preferences
        };
        let look = reporting(Some(ColourScheme::Dark), PlatformContrast::Colours(COLOURS));
        assert_eq!(
            chosen(&always, look).as_deref(),
            Some("high-contrast-light")
        );
    }

    #[test]
    fn a_contrast_theme_gives_its_colours() {
        let default = spwk_theme::api::default_theme().unwrap();
        let others = spwk_theme::api::bundled_themes(&default).unwrap();
        let look = reporting(None, PlatformContrast::Colours(COLOURS));
        let theme =
            chosen_theme(&default, &others, &LookPreferences::default(), &look).into_theme();
        let window = theme.colour(ColourToken::SurfacePanel);
        assert_eq!(window, Colour::opaque(0x20, 0x20, 0x20));
    }
}
