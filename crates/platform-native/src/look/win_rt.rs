// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings of Windows, from `UISettings` and `AccessibilitySettings` of the Windows Runtime.

use std::ops::ControlFlow;
use std::time::Duration;

use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::LookAsker;
use spwk_ports_platform::api::LookAsks;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::Rgb;
use spwk_ports_platform::api::TextScale;
use windows::Devices::Input::PointerDevice;
use windows::Devices::Input::PointerDeviceType;
use windows::Foundation::TypedEventHandler;
use windows::UI::Color;
use windows::UI::ViewManagement::AccessibilitySettings;
use windows::UI::ViewManagement::UIColorType;
use windows::UI::ViewManagement::UIElementType;
use windows::UI::ViewManagement::UISettings;
use windows::core::IInspectable;
use windows::core::Result;

/// Refresh interval for pointer capabilities, caret width and motion without notifications.
const SLOW_READ: Duration = Duration::from_secs(30);

pub(super) fn follow(asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) {
    let settings = Settings::new(&asks.asker());
    loop {
        let look = settings
            .as_ref()
            .map_or_else(|_| PlatformLook::default(), Settings::read);
        if report(look).is_break() || settings.is_err() {
            return;
        }
        asks.wait(SLOW_READ);
    }
}

struct Settings {
    interface: UISettings,
    accessibility: AccessibilitySettings,
}

impl Settings {
    /// Asks through `asker` whenever Windows tells of a change.
    fn new(asker: &LookAsker) -> Result<Self> {
        let interface = UISettings::new()?;
        let handler = || {
            let asker = asker.clone();
            TypedEventHandler::<UISettings, IInspectable>::new(move |_, _| {
                asker.ask();
                Ok(())
            })
        };
        interface.ColorValuesChanged(&handler())?;
        interface.TextScaleFactorChanged(&handler())?;
        Ok(Self {
            interface,
            accessibility: AccessibilitySettings::new()?,
        })
    }

    fn read(&self) -> PlatformLook {
        let settings = &self.interface;
        let contrast = match self.accessibility.HighContrast() {
            Ok(true) => self
                .contrast_colours()
                .map_or(PlatformContrast::High, PlatformContrast::Colours),
            Ok(false) => PlatformContrast::Normal,
            Err(_) => PlatformContrast::Unreported,
        };
        let motion = match settings.AnimationsEnabled() {
            Ok(true) => PlatformMotion::Full,
            Ok(false) => PlatformMotion::Reduced,
            Err(_) => PlatformMotion::Unreported,
        };
        let foreground = settings.GetColorValue(UIColorType::Foreground);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the factor has few decimals"
        )]
        let text_scale = settings
            .TextScaleFactor()
            .map_or(TextScale::NORMAL, |factor| TextScale::new(factor as f32));
        let cursor_width = settings.CaretWidth().ok();
        PlatformLook {
            input: pointers().unwrap_or_default(),
            scheme: foreground.map_or(PlatformScheme::Unreported, |colour| {
                PlatformScheme::Prefers(scheme(rgb(colour)))
            }),
            contrast,
            motion,
            text_scale,
            cursor_width: cursor_width.and_then(|width| u16::try_from(width).ok()),
        }
    }

    fn contrast_colours(&self) -> Result<ContrastColours> {
        let colour = |element| self.interface.UIElementColor(element).map(rgb);
        Ok(ContrastColours {
            window: colour(UIElementType::Window)?,
            window_text: colour(UIElementType::WindowText)?,
            hot_light: colour(UIElementType::Hotlight)?,
            grey_text: colour(UIElementType::GrayText)?,
            highlight: colour(UIElementType::Highlight)?,
            highlight_text: colour(UIElementType::HighlightText)?,
            button_face: colour(UIElementType::ButtonFace)?,
            button_text: colour(UIElementType::ButtonText)?,
        })
    }
}

fn pointers() -> Result<InputCapabilities> {
    let devices = PointerDevice::GetPointerDevices()?;
    let kinds = (0..devices.Size()?).map(|i| devices.GetAt(i)?.PointerDeviceType());
    capabilities(kinds)
}

fn capabilities(
    devices: impl IntoIterator<Item = Result<PointerDeviceType>>,
) -> Result<InputCapabilities> {
    let mut precise = false;
    let mut touch = false;
    for device in devices {
        match device? {
            PointerDeviceType::Mouse | PointerDeviceType::Pen => precise = true,
            PointerDeviceType::Touch => touch = true,
            _ => return Ok(InputCapabilities::Unknown),
        }
    }
    Ok(match (precise, touch) {
        (true, true) => InputCapabilities::Hybrid,
        (true, false) => InputCapabilities::Precise,
        (false, true) => InputCapabilities::Touch,
        (false, false) => InputCapabilities::Unknown,
    })
}

const fn rgb(colour: Color) -> Rgb {
    [colour.R, colour.G, colour.B]
}

/// Dark where text is light. The weights are those that Microsoft gives for this question.
const fn scheme(foreground: Rgb) -> ColourScheme {
    let [red, green, blue] = foreground;
    let brightness = 5 * green as u32 + 2 * red as u32 + blue as u32;
    if brightness > 8 * 128 {
        ColourScheme::Dark
    } else {
        ColourScheme::Light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_text_means_dark_programs() {
        assert_eq!(scheme([255, 255, 255]), ColourScheme::Dark);
        assert_eq!(scheme([0, 0, 0]), ColourScheme::Light);
    }

    #[test]
    fn target_size_uses_the_complete_pointer_set() {
        let mouse = PointerDeviceType::Mouse;
        let pen = PointerDeviceType::Pen;
        let touch = PointerDeviceType::Touch;
        let unknown = PointerDeviceType(i32::MAX);
        for (devices, expected) in [
            (&[][..], InputCapabilities::Unknown),
            (&[mouse], InputCapabilities::Precise),
            (&[pen, mouse], InputCapabilities::Precise),
            (&[touch, touch], InputCapabilities::Touch),
            (&[mouse, touch], InputCapabilities::Hybrid),
            (&[touch, pen], InputCapabilities::Hybrid),
            (&[mouse, unknown], InputCapabilities::Unknown),
            (&[unknown, mouse], InputCapabilities::Unknown),
        ] {
            assert_eq!(
                capabilities(devices.iter().copied().map(Ok)).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn a_partial_device_list_is_never_precise() {
        let devices = [
            Ok(PointerDeviceType::Mouse),
            Err(windows::core::Error::empty()),
        ];
        assert!(capabilities(devices).is_err());
    }
}
