// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the user wants programs to look and move, as the platform reports it (R-UI-10, R-UI-26).

use std::fmt::Debug;
use std::ops::ControlFlow;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::time::Duration;

/// Which colours to use for a personal profile in one theme field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProfileChoice {
    /// Use the profile's own settings.
    #[default]
    AsProfile,
    /// Use the dark Flieder palette.
    Dark,
    /// Use the light Flieder palette.
    Light,
    /// Use the dark Flieder palette with high contrast.
    DarkContrast,
    /// Use the light Flieder palette with high contrast.
    LightContrast,
}

/// The user's preferred target size, independent of the current input devices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    /// Follow the platform's input capabilities.
    #[default]
    Automatic,
    /// Use the regular desktop size where possible.
    Comfortable,
    /// Allow smaller targets only with exclusively precise input.
    Compact,
    /// Keep touch targets with every input method.
    Touch,
}

/// The capabilities of all attached pointers, independent of the last event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputCapabilities {
    /// No complete report is available.
    #[default]
    Unknown,
    /// Every detected pointer is precise.
    Precise,
    /// Precise and touch input are both available.
    Hybrid,
    /// Only touch input is available.
    Touch,
}

/// Platform preferences with defaults for unreported settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlatformLook {
    /// What the attached pointers support.
    pub input: InputCapabilities,
    /// Whether the user prefers light or dark programs.
    pub scheme: PlatformScheme,
    /// How strong the user wants differences between colours.
    pub contrast: PlatformContrast,
    /// Whether things may move.
    pub motion: PlatformMotion,
    /// The size of text.
    pub text_scale: TextScale,
    /// The width of the text cursor in device-independent pixels, where the user has set one.
    pub cursor_width: Option<u16>,
}

/// Whether the user prefers light or dark programs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlatformScheme {
    /// The platform does not say.
    #[default]
    Unreported,
    /// The user likes both.
    NoPreference,
    /// The user prefers these.
    Prefers(ColourScheme),
}

impl PlatformScheme {
    /// The preferred colour scheme, if the platform reports one.
    #[must_use]
    pub const fn preferred(self) -> Option<ColourScheme> {
        match self {
            Self::Prefers(scheme) => Some(scheme),
            Self::Unreported | Self::NoPreference => None,
        }
    }
}

/// Light or dark programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourScheme {
    /// Dark text on light surfaces.
    Light,
    /// Light text on dark surfaces.
    Dark,
}

/// How strong differences between colours are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlatformContrast {
    /// The platform does not say.
    #[default]
    Unreported,
    /// As strong as the program makes them.
    Normal,
    /// Stronger, in colours of the program.
    High,
    /// In the colours of the user.
    Colours(ContrastColours),
}

/// Red, green and blue in sRGB.
pub type Rgb = [u8; 3];

/// The colours of a contrast theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContrastColours {
    /// The ground of windows.
    pub window: Rgb,
    /// Text in windows.
    pub window_text: Rgb,
    /// Links.
    pub hot_light: Rgb,
    /// Text of what is unavailable.
    pub grey_text: Rgb,
    /// The ground of what is selected.
    pub highlight: Rgb,
    /// Text on what is selected.
    pub highlight_text: Rgb,
    /// The ground of buttons.
    pub button_face: Rgb,
    /// Text on buttons.
    pub button_text: Rgb,
}

/// Whether things may move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlatformMotion {
    /// The platform does not say.
    #[default]
    Unreported,
    /// They may.
    Full,
    /// The user wants as little motion as possible.
    Reduced,
}

/// The size of text as a factor of the normal size.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct TextScale(f32);

impl TextScale {
    /// The normal size.
    pub const NORMAL: Self = Self(1.0);

    /// The smallest and the largest factor that a platform offers, both of GNOME.
    const RANGE: [f32; 2] = [0.5, 3.0];

    /// Clamps the factor to the platform range and treats NaN as the normal size.
    #[must_use]
    pub const fn new(factor: f32) -> Self {
        let [smallest, largest] = Self::RANGE;
        if factor.is_nan() {
            Self::NORMAL
        } else {
            Self(factor.clamp(smallest, largest))
        }
    }

    /// The factor.
    #[must_use]
    pub const fn factor(self) -> f32 {
        self.0
    }
}

impl Default for TextScale {
    fn default() -> Self {
        Self::NORMAL
    }
}

/// Follows what the platform reports.
pub trait LookSource: Debug + Sync {
    /// Hands the present state to `report` and then every change, until `report` breaks or the
    /// platform can report no more.
    ///
    /// Where the platform tells of no change of a setting, it is read again at each of the `asks`.
    /// Blocks the thread.
    fn follow(&self, asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>);
}

/// Asks to read what the platform reports again.
#[derive(Clone, Debug)]
pub struct LookAsker(Sender<()>);

impl LookAsker {
    /// Asks once.
    pub fn ask(&self) {
        // Nobody reads any more once the source has ended.
        let _sent = self.0.send(());
    }
}

/// The asks that wait for a [`LookSource`].
#[derive(Debug)]
pub struct LookAsks {
    asker: LookAsker,
    waiting: Receiver<()>,
}

impl LookAsks {
    /// Asks from [`asker`](Self::asker).
    #[must_use]
    pub fn new() -> Self {
        let (sender, waiting) = mpsc::channel();
        Self {
            asker: LookAsker(sender),
            waiting,
        }
    }

    /// What asks through this channel.
    #[must_use]
    pub fn asker(&self) -> LookAsker {
        self.asker.clone()
    }

    /// Waits up to `patience` for a request and combines queued requests.
    pub fn wait(&self, patience: Duration) {
        match self.waiting.recv_timeout(patience) {
            Ok(()) => self.waiting.try_iter().for_each(drop),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {}
        }
    }
}

impl Default for LookAsks {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_reported_preference_selects_a_colour_scheme() {
        let missing = PlatformLook::default().scheme;
        assert_eq!(missing, PlatformScheme::Unreported);
        assert_ne!(missing, PlatformScheme::NoPreference);
        assert_eq!(missing.preferred(), None);
        assert_eq!(PlatformScheme::NoPreference.preferred(), None);
        for scheme in [ColourScheme::Light, ColourScheme::Dark] {
            assert_eq!(PlatformScheme::Prefers(scheme).preferred(), Some(scheme));
        }
    }

    #[test]
    fn a_text_scale_stays_in_the_range_of_the_platforms() {
        let factors = [0.1, 1.25, 9.0, f32::NAN, f32::INFINITY];
        let scales = factors.map(|factor| TextScale::new(factor).factor());
        assert_eq!(scales, [0.5, 1.25, 3.0, 1.0, 3.0]);
    }

    #[test]
    fn asks_that_wait_together_are_one() {
        let asks = LookAsks::new();
        let asker = asks.asker();
        asker.ask();
        asker.ask();
        asks.wait(Duration::from_secs(60));
        assert_eq!(asks.waiting.try_iter().count(), 0);
    }
}
