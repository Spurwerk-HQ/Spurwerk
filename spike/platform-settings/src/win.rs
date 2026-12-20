// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Windows: WinRT `UISettings` and `AccessibilitySettings` read side by side with the Win32 values
//! they are assumed to equal, their change events counted, and an optional sequence that switches
//! the settings with `SystemParametersInfoW` and restores them.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use windows::Foundation::TypedEventHandler;
use windows::UI::ViewManagement::{
    AccessibilitySettings, UIColorType, UIElementType, UISettings,
    UISettingsAnimationsEnabledChangedEventArgs,
};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
    COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW, HIGHCONTRASTW_FLAGS};
use windows::Win32::UI::Shell::SHLoadIndirectString;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCARETWIDTH, SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SPI_SETCARETWIDTH,
    SPI_SETCLIENTAREAANIMATION, SPI_SETHIGHCONTRAST, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_ACTION, SystemParametersInfoW,
};
use windows::core::{HSTRING, IInspectable, PCWSTR, PWSTR, Ref};

use crate::log::Log;

/// The eight colours of a contrast theme, as `UIElementType` and `GetSysColor` name them.
const COLOURS: [(&str, UIElementType, SYS_COLOR_INDEX); 8] = [
    ("Window", UIElementType::Window, COLOR_WINDOW),
    ("WindowText", UIElementType::WindowText, COLOR_WINDOWTEXT),
    ("Hotlight", UIElementType::Hotlight, COLOR_HOTLIGHT),
    ("GrayText", UIElementType::GrayText, COLOR_GRAYTEXT),
    ("Highlight", UIElementType::Highlight, COLOR_HIGHLIGHT),
    ("HighlightText", UIElementType::HighlightText, COLOR_HIGHLIGHTTEXT),
    ("ButtonFace", UIElementType::ButtonFace, COLOR_BTNFACE),
    ("ButtonText", UIElementType::ButtonText, COLOR_BTNTEXT),
];

/// Number of times each WinRT change event fired.
#[derive(Default)]
struct Counters {
    colour_values: AtomicU32,
    text_scale: AtomicU32,
    animations: AtomicU32,
    high_contrast: AtomicU32,
}

impl Counters {
    fn text(&self) -> String {
        format!(
            "ColorValuesChanged={} TextScaleFactorChanged={} AnimationsEnabledChanged={} \
             HighContrastChanged={}",
            self.colour_values.load(Ordering::SeqCst),
            self.text_scale.load(Ordering::SeqCst),
            self.animations.load(Ordering::SeqCst),
            self.high_contrast.load(Ordering::SeqCst),
        )
    }
}

/// One reading of the WinRT side; colours as `0xRRGGBB`.
#[derive(Debug, PartialEq, Clone)]
struct WinRt {
    high_contrast: Option<bool>,
    scheme: Option<String>,
    colours: [Option<u32>; 8],
    caret_width: Option<u32>,
    animations: Option<bool>,
    text_scale: Option<f64>,
    foreground: Option<u32>,
    background: Option<u32>,
}

/// One reading of the Win32 side; colours converted to `0xRRGGBB`.
#[derive(Debug, PartialEq, Clone)]
struct Win32 {
    high_contrast: Option<bool>,
    flags: Option<u32>,
    scheme: Option<String>,
    colours: [u32; 8],
    caret_width: Option<u32>,
    client_area_animation: Option<bool>,
    text_scale_registry: Option<u32>,
    apps_use_light_theme: Option<u32>,
    current_theme: Option<String>,
}

fn rgb(c: windows::UI::Color) -> u32 {
    (u32::from(c.R) << 16) | (u32::from(c.G) << 8) | u32::from(c.B)
}

fn colorref_to_rgb(c: u32) -> u32 {
    ((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff)
}

fn read_winrt(ui: &UISettings, acc: &AccessibilitySettings) -> WinRt {
    WinRt {
        high_contrast: acc.HighContrast().ok(),
        scheme: acc.HighContrastScheme().ok().map(|s| s.to_string()),
        colours: COLOURS.map(|(_, t, _)| ui.UIElementColor(t).ok().map(rgb)),
        caret_width: ui.CaretWidth().ok(),
        animations: ui.AnimationsEnabled().ok(),
        text_scale: ui.TextScaleFactor().ok(),
        foreground: ui.GetColorValue(UIColorType::Foreground).ok().map(rgb),
        background: ui.GetColorValue(UIColorType::Background).ok().map(rgb),
    }
}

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
            PCWSTR(sk.as_ptr()),
            PCWSTR(vn.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut data).cast()),
            Some(&raw mut size),
        )
    };
    (rc == ERROR_SUCCESS).then_some(data)
}

fn reg_string(subkey: &str, value: &str) -> Option<String> {
    let (sk, vn) = (wide(subkey), wide(value));
    let mut buf = vec![0u16; 1024];
    let mut size = u32::try_from(buf.len() * 2).ok()?;
    // SAFETY: both strings are NUL-terminated; `buf` holds `size` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(sk.as_ptr()),
            PCWSTR(vn.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&raw mut size),
        )
    };
    (rc == ERROR_SUCCESS).then(|| {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    })
}

fn spi_get_u32(action: SYSTEM_PARAMETERS_INFO_ACTION) -> Option<u32> {
    let mut v: u32 = 0;
    // SAFETY: the GET actions used here write one DWORD or BOOL to the pointer.
    unsafe { SystemParametersInfoW(action, 0, Some((&raw mut v).cast()), Default::default()) }
        .ok()
        .map(|()| v)
}

/// Flags and scheme name from `SPI_GETHIGHCONTRAST`.
fn high_contrast_win32() -> Option<(u32, Option<String>)> {
    let mut hc = HIGHCONTRASTW {
        cbSize: u32::try_from(size_of::<HIGHCONTRASTW>()).ok()?,
        ..Default::default()
    };
    // SAFETY: `hc` is a HIGHCONTRASTW with `cbSize` set, as SPI_GETHIGHCONTRAST requires.
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some((&raw mut hc).cast()), Default::default()) }
        .ok()?;
    // SAFETY: the system returns a NUL-terminated wide string that it owns, or null.
    let scheme = (!hc.lpszDefaultScheme.is_null()).then(|| unsafe { hc.lpszDefaultScheme.to_string() }.unwrap_or_default());
    Some((hc.dwFlags.0, scheme))
}

fn read_win32() -> Win32 {
    let hc = high_contrast_win32();
    Win32 {
        high_contrast: hc.as_ref().map(|(f, _)| f & HCF_HIGHCONTRASTON.0 != 0),
        flags: hc.as_ref().map(|(f, _)| *f),
        scheme: hc.and_then(|(_, s)| s),
        // SAFETY: GetSysColor takes a colour index and has no other preconditions.
        colours: COLOURS.map(|(_, _, i)| colorref_to_rgb(unsafe { GetSysColor(i) })),
        caret_width: spi_get_u32(SPI_GETCARETWIDTH),
        client_area_animation: spi_get_u32(SPI_GETCLIENTAREAANIMATION).map(|v| v != 0),
        text_scale_registry: reg_dword(r"Software\Microsoft\Accessibility", "TextScaleFactor"),
        apps_use_light_theme: reg_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "AppsUseLightTheme",
        ),
        current_theme: reg_string(r"Software\Microsoft\Windows\CurrentVersion\Themes", "CurrentTheme"),
    }
}

fn hex(c: Option<u32>) -> String {
    c.map_or_else(|| "--------".to_owned(), |c| format!("#{c:06X}"))
}

fn thread_id() -> u32 {
    // SAFETY: GetCurrentThreadId has no preconditions.
    unsafe { GetCurrentThreadId() }
}

/// Logs a full comparison of the long-lived WinRT objects, fresh ones and Win32.
fn log_comparison(log: &Log, label: &str, long: &WinRt, fresh: &WinRt, w32: &Win32, counters: &Counters) {
    log.line(format!("SNAPSHOT {label}; events so far: {}", counters.text()));
    log.line(format!(
        "  WINRT long : hc={:?} scheme={:?} caret={:?} anim={:?} text={:?} fg={} bg={}",
        long.high_contrast, long.scheme, long.caret_width, long.animations, long.text_scale,
        hex(long.foreground), hex(long.background)
    ));
    log.line(format!(
        "  WINRT fresh: hc={:?} scheme={:?} caret={:?} anim={:?} text={:?} fg={} bg={} (long == fresh: {})",
        fresh.high_contrast, fresh.scheme, fresh.caret_width, fresh.animations, fresh.text_scale,
        hex(fresh.foreground), hex(fresh.background), long == fresh
    ));
    log.line(format!(
        "  WIN32      : hc={:?} flags={:?} scheme={:?} caret={:?} client_area_anim={:?} \
         TextScaleFactor(reg)={:?} AppsUseLightTheme={:?} CurrentTheme={:?}",
        w32.high_contrast, w32.flags, w32.scheme, w32.caret_width, w32.client_area_animation,
        w32.text_scale_registry, w32.apps_use_light_theme, w32.current_theme
    ));
    let mut equal = 0;
    for (i, (name, _, _)) in COLOURS.iter().enumerate() {
        let same = long.colours[i] == Some(w32.colours[i]) && fresh.colours[i] == Some(w32.colours[i]);
        equal += usize::from(same);
        log.line(format!(
            "  COLOUR {name:<13} winrt long={} fresh={} GetSysColor={} {}",
            hex(long.colours[i]),
            hex(fresh.colours[i]),
            hex(Some(w32.colours[i])),
            if same { "equal" } else { "DIFFERENT" }
        ));
    }
    log.line(format!(
        "  CHECK colours equal {equal}/8; caret winrt==win32 {}; animations winrt==client_area_anim {}; \
         high contrast winrt==win32 {}",
        fresh.caret_width == w32.caret_width,
        fresh.animations == w32.client_area_animation,
        fresh.high_contrast == w32.high_contrast,
    ));
}

/// Owns the long-lived WinRT objects, subscribes to their events and logs comparisons.
fn worker(log: Log, rx: Receiver<String>, counters: Arc<Counters>) -> windows::core::Result<()> {
    log.line(format!("WinRT worker on thread {}", thread_id()));
    let ui = UISettings::new()?;
    let acc = AccessibilitySettings::new()?;
    log.line("WinRT UISettings and AccessibilitySettings created");

    let (l, c) = (log.clone(), counters.clone());
    let r = ui.ColorValuesChanged(&TypedEventHandler::<UISettings, IInspectable>::new(
        move |sender: Ref<UISettings>, _| {
            let n = c.colour_values.fetch_add(1, Ordering::SeqCst) + 1;
            let window = sender.ok().ok().and_then(|s| s.UIElementColor(UIElementType::Window).ok()).map(rgb);
            l.line(format!("EVENT ColorValuesChanged #{n} on thread {}; Window now {}", thread_id(), hex(window)));
            Ok(())
        },
    ));
    log.line(format!("subscribe ColorValuesChanged: {r:?}"));
    let (l, c) = (log.clone(), counters.clone());
    let r = ui.TextScaleFactorChanged(&TypedEventHandler::<UISettings, IInspectable>::new(
        move |sender: Ref<UISettings>, _| {
            let n = c.text_scale.fetch_add(1, Ordering::SeqCst) + 1;
            let v = sender.ok().ok().and_then(|s| s.TextScaleFactor().ok());
            l.line(format!("EVENT TextScaleFactorChanged #{n} on thread {}; now {v:?}", thread_id()));
            Ok(())
        },
    ));
    log.line(format!("subscribe TextScaleFactorChanged: {r:?}"));
    let (l, c) = (log.clone(), counters.clone());
    let r = ui.AnimationsEnabledChanged(&TypedEventHandler::<UISettings, UISettingsAnimationsEnabledChangedEventArgs>::new(
        move |sender: Ref<UISettings>, _| {
            let n = c.animations.fetch_add(1, Ordering::SeqCst) + 1;
            let v = sender.ok().ok().and_then(|s| s.AnimationsEnabled().ok());
            l.line(format!("EVENT AnimationsEnabledChanged #{n} on thread {}; now {v:?}", thread_id()));
            Ok(())
        },
    ));
    log.line(format!("subscribe AnimationsEnabledChanged: {r:?}"));
    let (l, c) = (log.clone(), counters.clone());
    let r = acc.HighContrastChanged(&TypedEventHandler::<AccessibilitySettings, IInspectable>::new(
        move |sender: Ref<AccessibilitySettings>, _| {
            let n = c.high_contrast.fetch_add(1, Ordering::SeqCst) + 1;
            let v = sender.ok().ok().and_then(|s| s.HighContrast().ok());
            l.line(format!("EVENT HighContrastChanged #{n} on thread {}; now {v:?}", thread_id()));
            Ok(())
        },
    ));
    log.line(format!("subscribe HighContrastChanged: {r:?}"));

    let mut last: Option<(WinRt, WinRt, Win32)> = None;
    let mut label = String::from("start");
    loop {
        let fresh_ui = UISettings::new()?;
        let fresh_acc = AccessibilitySettings::new()?;
        let now = (read_winrt(&ui, &acc), read_winrt(&fresh_ui, &fresh_acc), read_win32());
        let forced = label != "timer";
        if forced || last.as_ref() != Some(&now) {
            let why = if forced { label.clone() } else { "timer: changed".to_owned() };
            log_comparison(&log, &why, &now.0, &now.1, &now.2, &counters);
            last = Some(now);
        }
        label = match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(l) => l,
            Err(RecvTimeoutError::Timeout) => "timer".to_owned(),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
    }
}

/// The values the sequence changes, as found before it started.
#[derive(Debug, Clone)]
struct Initial {
    hc_flags: u32,
    hc_scheme: String,
    caret_width: u32,
    client_area_animation: bool,
}

/// Values to restore while the sequence has changed them.
static INITIAL: Mutex<Option<Initial>> = Mutex::new(None);

fn update_flags() -> windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
    SPIF_UPDATEINIFILE | SPIF_SENDCHANGE
}

fn set_high_contrast(flags: u32, scheme: &str) -> windows::core::Result<()> {
    let mut name = wide(scheme);
    let mut hc = HIGHCONTRASTW {
        cbSize: u32::try_from(size_of::<HIGHCONTRASTW>()).unwrap_or(0),
        dwFlags: HIGHCONTRASTW_FLAGS(flags),
        lpszDefaultScheme: PWSTR(name.as_mut_ptr()),
    };
    // SAFETY: `hc` is a valid HIGHCONTRASTW whose scheme name outlives the call.
    unsafe { SystemParametersInfoW(SPI_SETHIGHCONTRAST, hc.cbSize, Some((&raw mut hc).cast()), update_flags()) }
}

fn set_by_value(action: SYSTEM_PARAMETERS_INFO_ACTION, value: usize) -> windows::core::Result<()> {
    // SAFETY: SPI_SETCARETWIDTH and SPI_SETCLIENTAREAANIMATION take the value itself in pvParam.
    unsafe { SystemParametersInfoW(action, 0, Some(value as *mut c_void), update_flags()) }
}

fn apply_initial(i: &Initial) -> windows::core::Result<()> {
    set_high_contrast(i.hc_flags, &i.hc_scheme)?;
    set_by_value(SPI_SETCARETWIDTH, i.caret_width as usize)?;
    set_by_value(SPI_SETCLIENTAREAANIMATION, usize::from(i.client_area_animation))
}

/// Restores the values the sequence changed, if it has not finished.
pub fn restore_if_needed(log: &Log) {
    let initial = INITIAL.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(i) = initial {
        log.line(format!("RESTORE on exit: {i:?} -> {:?}", apply_initial(&i)));
    }
}

/// Resolves a localised resource string such as `@%SystemRoot%\System32\themeui.dll,-850`.
fn indirect(source: &str) -> Option<String> {
    let src = HSTRING::from(source);
    let mut buf = [0u16; 256];
    // SAFETY: `src` is NUL-terminated and `buf` is a writable buffer.
    unsafe { SHLoadIndirectString(&src, &mut buf, None) }.ok()?;
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn step(log: &Log, tx: &Sender<String>, counters: &Counters, name: &str, wait: Duration, f: impl FnOnce() -> windows::core::Result<()>) {
    log.line(format!("STEP {name}: events before: {}", counters.text()));
    let r = f();
    log.line(format!("STEP {name}: call returned {r:?}"));
    std::thread::sleep(wait);
    let _ = tx.send(format!("after {name}"));
    std::thread::sleep(Duration::from_millis(500));
}

fn sequence(log: &Log, tx: &Sender<String>, counters: &Counters) {
    let Some((hc_flags, hc_scheme)) = high_contrast_win32() else {
        log.line("SEQUENCE aborted: SPI_GETHIGHCONTRAST failed");
        return;
    };
    let (Some(caret_width), Some(anim)) = (spi_get_u32(SPI_GETCARETWIDTH), spi_get_u32(SPI_GETCLIENTAREAANIMATION)) else {
        log.line("SEQUENCE aborted: SPI_GETCARETWIDTH or SPI_GETCLIENTAREAANIMATION failed");
        return;
    };
    let initial = Initial { hc_flags, hc_scheme: hc_scheme.unwrap_or_default(), caret_width, client_area_animation: anim != 0 };
    if initial.hc_flags & HCF_HIGHCONTRASTON.0 != 0 {
        log.line("SEQUENCE aborted: a contrast theme is already on");
        return;
    }
    log.line(format!("SEQUENCE initial values: {initial:?}"));
    *INITIAL.lock().unwrap_or_else(PoisonError::into_inner) = Some(initial.clone());

    let schemes: Vec<String> = (850..=853)
        .filter_map(|id| indirect(&format!(r"@%SystemRoot%\System32\themeui.dll,-{id}")))
        .collect();
    log.line(format!("SEQUENCE scheme names: {schemes:?}"));
    std::thread::sleep(Duration::from_secs(4));
    let _ = tx.send("baseline".to_owned());
    std::thread::sleep(Duration::from_secs(1));

    let theme_wait = Duration::from_secs(8);
    let on = initial.hc_flags | HCF_HIGHCONTRASTON.0;
    for (i, scheme) in schemes.iter().enumerate() {
        let name = if i == 0 { format!("contrast on with {scheme:?}") } else { format!("contrast switched to {scheme:?}") };
        step(log, tx, counters, &name, theme_wait, || set_high_contrast(on, scheme));
    }
    step(log, tx, counters, "contrast off", theme_wait, || set_high_contrast(initial.hc_flags, &initial.hc_scheme));

    let wide_caret = if initial.caret_width == 4 { 6 } else { 4 };
    let short = Duration::from_secs(4);
    step(log, tx, counters, &format!("caret width {wide_caret}"), short, || set_by_value(SPI_SETCARETWIDTH, wide_caret));
    step(log, tx, counters, &format!("caret width {} (restore)", initial.caret_width), short, || {
        set_by_value(SPI_SETCARETWIDTH, initial.caret_width as usize)
    });
    let toggled = !initial.client_area_animation;
    step(log, tx, counters, &format!("client-area animation {toggled}"), short, || {
        set_by_value(SPI_SETCLIENTAREAANIMATION, usize::from(toggled))
    });
    step(log, tx, counters, &format!("client-area animation {} (restore)", initial.client_area_animation), short, || {
        set_by_value(SPI_SETCLIENTAREAANIMATION, usize::from(initial.client_area_animation))
    });

    let after = read_win32();
    let restored = after.flags == Some(initial.hc_flags)
        && after.scheme.as_deref() == Some(initial.hc_scheme.as_str())
        && after.caret_width == Some(initial.caret_width)
        && after.client_area_animation == Some(initial.client_area_animation);
    *INITIAL.lock().unwrap_or_else(PoisonError::into_inner) = None;
    log.line(format!("SEQUENCE done; restored={restored}; now {after:?}"));
}

/// Starts the WinRT worker and, with `run_sequence`, the switching sequence; returns the sender
/// that asks the worker for a labelled comparison (sent on focus gain).
pub fn start(log: &Log, run_sequence: bool, done: Arc<AtomicBool>) -> Sender<String> {
    let (tx, rx) = mpsc::channel();
    let counters = Arc::new(Counters::default());
    let (l, c) = (log.clone(), counters.clone());
    std::thread::spawn(move || {
        if let Err(e) = worker(l.clone(), rx, c) {
            l.line(format!("WinRT worker failed: {e:?}"));
        }
    });
    if run_sequence {
        let (l, t) = (log.clone(), tx.clone());
        std::thread::spawn(move || {
            sequence(&l, &t, &counters);
            std::thread::sleep(Duration::from_secs(3));
            done.store(true, Ordering::SeqCst);
        });
    }
    tx
}
