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
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::Rgb;
use spwk_theme::api::Colour;
use spwk_theme::api::HIGH_CONTRAST_DARK;
use spwk_theme::api::HIGH_CONTRAST_LIGHT;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LIGHT;
use spwk_theme::api::SystemColours;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::DisplayScale;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use crate::preferences::Preferences;
use crate::profile_mode;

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
    fallback: Option<ColourScheme>,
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
            fallback: None,
            display_scale: DisplayScale::default(),
        }
    }

    /// What the platform reports.
    fn platform(&self) -> PlatformLook {
        let mut look = self.reported.unwrap_or_default();
        if self.touch_pending {
            look.input = match look.input {
                InputCapabilities::Unknown | InputCapabilities::Touch => InputCapabilities::Touch,
                InputCapabilities::Precise | InputCapabilities::Hybrid => InputCapabilities::Hybrid,
            };
        }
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
        self.fallback = context.system_theme().map(|theme| match theme {
            eframe::egui::Theme::Light => ColourScheme::Light,
            eframe::egui::Theme::Dark => ColourScheme::Dark,
        });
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

    /// Applies independent accessibility settings even when a fixed palette is selected.
    pub(crate) fn kit(
        &self,
        default: &InstalledTheme,
        others: &[InstalledTheme],
        preferences: &Preferences,
        platform: Platform,
    ) -> Kit {
        let look = self.platform();
        let theme = chosen_theme(default, others, preferences, &look);
        Kit::new(theme, platform)
            .with_system_settings(spwk_ui_kit::api::system_settings(look))
            .with_control_size(preferences.control_size, look.input)
    }
}

fn chosen_theme(
    default: &InstalledTheme,
    others: &[InstalledTheme],
    preferences: &Preferences,
    look: &PlatformLook,
) -> Theme {
    let find = |id: &str| {
        others
            .iter()
            .find(|theme| theme.id() == id)
            .unwrap_or(default)
    };
    if let Some(id) = &preferences.theme {
        let mode = profile_mode::palette(preferences.theme_mode);
        return find(id).theme_for(mode).clone();
    }

    let is_light = spwk_ui_kit::api::prefers_light(*look);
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
