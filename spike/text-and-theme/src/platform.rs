// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Settings read directly from the platform, to compare with what eframe passes on.

/// One reading of the platform's display and accessibility settings.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Snapshot {
    /// `AppsUseLightTheme` under `HKCU\...\Themes\Personalize` (1 light, 0 dark).
    pub apps_use_light_theme: Option<u32>,
    /// `SPI_GETHIGHCONTRAST`: whether a contrast theme is on.
    pub high_contrast_on: Option<bool>,
    /// `SPI_GETHIGHCONTRAST`: the name of the active contrast scheme.
    pub high_contrast_scheme: Option<String>,
    /// `GetSysColor` for the colours a contrast theme sets, as `0x00BBGGRR`.
    pub sys_colours: Vec<(&'static str, u32)>,
    /// `SPI_GETCARETWIDTH` in pixels.
    pub caret_width: Option<u32>,
    /// `TextScaleFactor` under `HKCU\Software\Microsoft\Accessibility`, in percent.
    pub text_scale_factor: Option<u32>,
    /// `CursorBaseSize` under `HKCU\Control Panel\Cursors`, in pixels.
    pub cursor_base_size: Option<u32>,
}

/// Reads the platform settings; empty on platforms without a reader.
pub fn read() -> Snapshot {
    #[cfg(windows)]
    {
        win::read()
    }
    #[cfg(not(windows))]
    {
        Snapshot::default()
    }
}

#[cfg(windows)]
mod win {
    use super::Snapshot;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
        COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
    };
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCARETWIDTH, SPI_GETHIGHCONTRAST, SystemParametersInfoW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn reg_dword(subkey: &str, value: &str) -> Option<u32> {
        let (sk, vn) = (wide(subkey), wide(value));
        let mut data: u32 = 0;
        let mut size = u32::try_from(size_of::<u32>()).ok()?;
        // SAFETY: both strings are NUL-terminated; `data` is a DWORD buffer of `size` bytes.
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                sk.as_ptr(),
                vn.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&raw mut data).cast(),
                &raw mut size,
            )
        };
        (rc == ERROR_SUCCESS).then_some(data)
    }

    fn high_contrast() -> (Option<bool>, Option<String>) {
        let mut hc = HIGHCONTRASTW {
            cbSize: u32::try_from(size_of::<HIGHCONTRASTW>()).unwrap_or(0),
            dwFlags: 0,
            lpszDefaultScheme: std::ptr::null_mut(),
        };
        // SAFETY: `hc` is a HIGHCONTRASTW with `cbSize` set, as SPI_GETHIGHCONTRAST requires.
        let ok = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, (&raw mut hc).cast(), 0) };
        if ok == 0 {
            return (None, None);
        }
        let scheme = (!hc.lpszDefaultScheme.is_null()).then(|| {
            let mut len = 0;
            // SAFETY: the system returns a NUL-terminated wide string that it owns.
            unsafe {
                while *hc.lpszDefaultScheme.add(len) != 0 {
                    len += 1;
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(hc.lpszDefaultScheme, len))
            }
        });
        (Some(hc.dwFlags & HCF_HIGHCONTRASTON != 0), scheme)
    }

    fn caret_width() -> Option<u32> {
        let mut w: u32 = 0;
        // SAFETY: SPI_GETCARETWIDTH writes one DWORD to the pointer.
        let ok = unsafe { SystemParametersInfoW(SPI_GETCARETWIDTH, 0, (&raw mut w).cast(), 0) };
        (ok != 0).then_some(w)
    }

    pub fn read() -> Snapshot {
        let (high_contrast_on, high_contrast_scheme) = high_contrast();
        let colours = [
            ("Window", COLOR_WINDOW),
            ("WindowText", COLOR_WINDOWTEXT),
            ("Highlight", COLOR_HIGHLIGHT),
            ("HighlightText", COLOR_HIGHLIGHTTEXT),
            ("ButtonFace", COLOR_BTNFACE),
            ("ButtonText", COLOR_BTNTEXT),
            ("GrayText", COLOR_GRAYTEXT),
            ("HotLight", COLOR_HOTLIGHT),
        ];
        Snapshot {
            apps_use_light_theme: reg_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "AppsUseLightTheme",
            ),
            high_contrast_on,
            high_contrast_scheme,
            // SAFETY: GetSysColor takes a colour index and has no other preconditions.
            sys_colours: colours.iter().map(|(n, i)| (*n, unsafe { GetSysColor(*i) })).collect(),
            caret_width: caret_width(),
            text_scale_factor: reg_dword(r"Software\Microsoft\Accessibility", "TextScaleFactor"),
            cursor_base_size: reg_dword(r"Control Panel\Cursors", "CursorBaseSize"),
        }
    }
}
