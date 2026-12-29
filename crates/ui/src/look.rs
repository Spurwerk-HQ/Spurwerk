// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The look of the window, made of what the user chose and what the platform reports (design
//! system 03 §2).

use std::fmt::Debug;

use eframe::egui::Context;
use eframe::egui::Event;
use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::Rgb;
use spwk_ports_platform::api::TextScale;
use spwk_theme::api::Colour;
use spwk_theme::api::HIGH_CONTRAST_DARK;
use spwk_theme::api::HIGH_CONTRAST_LIGHT;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LIGHT;
use spwk_theme::api::SystemColours;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

/// Tells what the platform reports without waiting for it.
pub trait PlatformLooks: Debug {
    /// Has `notify` called, on any thread, after every change from now on.
    fn on_change(&mut self, notify: Box<dyn Fn() + Send + Sync>);

    /// What the platform reported last; `None` until it reports for the first time.
    fn latest(&mut self) -> Option<PlatformLook>;

    /// Asks to read again what the platform does not tell by itself.
    fn ask(&mut self);
}

/// The look of the window.
#[derive(Debug)]
pub(crate) struct Look {
    source: Box<dyn PlatformLooks>,
    reported: Option<PlatformLook>,
    fallback: Option<ColourScheme>,
    /// The part of the platform's text scale that everything in the window has already.
    display_scale: DisplayScale,
}

/// What the scale of the display holds of the text scale.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DisplayScale {
    /// Nothing.
    Plain,
    /// The text scale that the platform reports first (design system 04 §6).
    #[cfg_attr(
        not(any(target_os = "linux", test)),
        expect(dead_code, reason = "only X11 puts the text scale into the display")
    )]
    WithText(TextScale),
}

impl Look {
    pub(crate) fn new(mut source: Box<dyn PlatformLooks>) -> Self {
        let reported = source.latest();
        Self {
            source,
            reported,
            fallback: None,
            display_scale: DisplayScale::Plain,
        }
    }

    /// What the platform reports.
    fn platform(&self) -> PlatformLook {
        let mut look = self.reported.unwrap_or_default();
        if look.scheme == PlatformScheme::Unreported
            && let Some(scheme) = self.fallback
        {
            look.scheme = PlatformScheme::Prefers(scheme);
        }
        look
    }

    /// Takes the present text scale of the platform out of the scale of the display, as an X11
    /// client has to.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn take_text_out_of_display(&mut self) {
        self.display_scale = DisplayScale::WithText(self.platform().text_scale);
    }

    /// Has the window drawn again whenever the platform reports a change.
    pub(crate) fn wake(&mut self, context: &Context) {
        let context = context.clone();
        self.source
            .on_change(Box::new(move || context.request_repaint()));
    }

    /// Takes a new report; returns whether the look may have changed.
    pub(crate) fn follow(&mut self, context: &Context) -> bool {
        let has_focus_event =
            |event: &Event| matches!(event, Event::WindowFocused(is_focused) if *is_focused);
        if context.input(|input| input.events.iter().any(has_focus_event)) {
            self.source.ask();
        }
        let before = self.platform();
        self.fallback = context.system_theme().map(|theme| match theme {
            eframe::egui::Theme::Light => ColourScheme::Light,
            eframe::egui::Theme::Dark => ColourScheme::Dark,
        });
        if let Some(latest) = self.source.latest() {
            if self.reported.is_none()
                && let DisplayScale::WithText(scale) = &mut self.display_scale
            {
                *scale = latest.text_scale;
            }
            self.reported = Some(latest);
        }
        before != self.platform()
    }

    /// The factor that keeps everything but the text at its size.
    pub(crate) const fn zoom(&self) -> f32 {
        match self.display_scale {
            DisplayScale::Plain => 1.0,
            DisplayScale::WithText(scale) => 1.0 / scale.factor(),
        }
    }

    /// Applies independent accessibility settings even when a fixed palette is selected.
    pub(crate) fn kit(
        &self,
        default: &InstalledTheme,
        others: &[InstalledTheme],
        fixed: Option<&str>,
        platform: Platform,
    ) -> Kit {
        let look = self.platform();
        let mut theme = chosen_theme(default, others, fixed, &look);
        if look.motion == PlatformMotion::Reduced {
            theme = theme.without_motion();
        }
        Kit::new(theme, platform)
            .with_text_scale(look.text_scale.factor())
            .with_cursor_width(look.cursor_width.map_or(0.0, f32::from))
    }
}

fn chosen_theme(
    default: &InstalledTheme,
    others: &[InstalledTheme],
    fixed: Option<&str>,
    look: &PlatformLook,
) -> Theme {
    let find = |id: &str| {
        others
            .iter()
            .find(|theme| theme.id() == id)
            .unwrap_or(default)
    };
    if let Some(id) = fixed {
        return find(id).theme().clone();
    }

    let is_light = look.scheme.preferred() == Some(ColourScheme::Light);
    match look.contrast {
        PlatformContrast::Colours(_) | PlatformContrast::High => {
            let dark = find(HIGH_CONTRAST_DARK);
            let light = find(HIGH_CONTRAST_LIGHT);
            if let PlatformContrast::Colours(colours) = look.contrast
                && let Ok(built) =
                    spwk_theme::api::system_contrast(&system_colours(colours), dark, light)
            {
                return built.theme;
            }
            if is_light { light } else { dark }
        }
        PlatformContrast::Normal | PlatformContrast::Unreported => {
            if is_light {
                find(LIGHT)
            } else {
                default
            }
        }
    }
    .theme()
    .clone()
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
