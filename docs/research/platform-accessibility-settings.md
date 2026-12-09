# How the app reads the platform's accessibility settings (O-83)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/96; kept on a research branch, never merged. Last reviewed: 2026-12-09.

## Question

How does `platform-native` (the crate behind the `ports-platform` port, 04 §3, §7.7, §7.8) read the platform accessibility settings that eframe does not pass on, on Windows, Linux and macOS, without `unsafe` code in our own crates? The settings are: high contrast on or off, the colours of a Windows contrast theme, text scaling, the text cursor (caret) width and reduced motion. Which API, portal or registry value carries each? Which crate wraps it safely (licence, native code, maintenance, latest version, MSRV)? How does the app notice a change while it runs?

Starting point (the spike of 2026-12-09 behind O-34, not re-verified here): eframe 0.38.0 with winit 0.30.13 passes on only the light or dark preference, and only on Windows; every Windows contrast theme reports Light. The spike read Windows through `windows-sys` with `unsafe` code (`SPI_GETHIGHCONTRAST`, `GetSysColor`, `SPI_GETCARETWIDTH`, the `TextScaleFactor` registry value), and on GNOME 48 the Settings portal reported `color-scheme` and `contrast`.

## Answer

Every setting that a platform offers can be **read** with safe calls from our own crates: WinRT through the `windows` crate, the XDG Settings portal through `zbus`, and AppKit through `objc2-app-kit` 0.3. **Change notification** is the weak spot:

- **Linux:** fully safe. The portal's `SettingChanged` signal covers everything.
- **Windows:** safe WinRT events cover text scaling, the system colours and reduced motion. High contrast and the caret width have no safe event that fires in a Win32 app.
- **macOS:** registering for the accessibility notification needs `unsafe` in `objc2-foundation` 0.3.2.

Where no safe event exists, the app re-reads the values on the window's focus gain and on a slow timer. The alternative is a dependency that keeps the `unsafe` inside: `mundy` does this for contrast and reduced motion on Windows and macOS.

| Setting | Windows | Linux (XDG Settings portal) | macOS |
|---|---|---|---|
| High contrast on/off | `AccessibilitySettings.HighContrast` (WinRT, safe). Its event `HighContrastChanged` depends on a `CoreWindow` and does not fire in a Win32 app | `org.freedesktop.appearance` `contrast` (`u`, 1 = higher contrast). GNOME portal from 46 (from `org.gnome.desktop.a11y.interface` `high-contrast`). KDE portal: not implemented up to Plasma 6.8.4 | `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` (safe in `objc2-app-kit` 0.3.2) |
| Contrast theme colours | `UISettings.UIElementColor` for `Window`, `WindowText`, `Hotlight`, `GrayText`, `Highlight`, `HighlightText`, `ButtonFace`, `ButtonText` (safe); `ColorValuesChanged` | None. The portal carries only the flag | None |
| Text scaling | `UISettings.TextScaleFactor` (1 to 2.25); `TextScaleFactorChanged` | GNOME: `org.gnome.desktop.interface` `text-scaling-factor` (`d`, 0.5 to 3.0), readable through the GNOME portal backend but not a standardised key. KDE: no factor; the general font (`org.kde.kdeglobals.General` `font`) | The "Text size" setting exists for compatible apps, but no public API for other apps was found. "macOS doesn't support Dynamic Type" (Apple HIG) |
| Caret width | `UISettings.CaretWidth` (pixels, safe); no event | No setting on GNOME (no key in the schemas) or KDE (none found) | No setting on the Accessibility Display page |
| Reduced motion | `UISettings.AnimationsEnabled`; `AnimationsEnabledChanged` (Windows 10 2004 and later) | `org.freedesktop.appearance` `reduced-motion` (`u`, 1 = reduce; in the spec from xdg-desktop-portal 1.21.0). GNOME portal from 50; KDE portal from 6.6 (`AnimationDurationFactor` = 0). Before GNOME 50: `org.gnome.desktop.interface` `enable-animations` through the portal | `NSWorkspace.accessibilityDisplayShouldReduceMotion` |
| Change notification | WinRT events above (safe). No safe route to `WM_SETTINGCHANGE`, `WM_SYSCOLORCHANGE` or `WM_THEMECHANGED` | `SettingChanged` signal (safe) | `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`; registering is `unsafe` in `objc2-foundation` 0.3.2 |

**Recommended crate per platform** (versions checked on crates.io on 2026-12-09):

- **Windows:** `windows` 0.62.2, feature `UI_ViewManagement`.
  - Licence MIT OR Apache-2.0; MSRV 1.82.
  - No compiled native code: imports go through `windows-link` with `raw-dylib`, and there is no build script.
  - It is the version AccessKit's Windows adapter (`accesskit_windows` 0.35.3, through eframe) already pulls in. The newest is 0.101.0 (2026-11-30, MSRV 1.85), which would add a second copy.
- **Linux:** `zbus` 5.19.0, used directly with a small proxy for `org.freedesktop.portal.Settings`.
  - Licence MIT; MSRV 1.87; pure Rust (no libdbus).
  - It is the line `accesskit_unix` 0.24.2 already pulls in.
  - The newest is 6.6.0 (2026-11-30, MSRV 1.89). zbus 5's sub-crates `zvariant`, `zvariant_derive` and `zbus_names` carry RustSec "unmaintained" notices since 2026-10-16, and AccessKit's migration to zbus 6 is open (issue #881). So the version follows AccessKit.
  - `ashpd` adds typed wrappers but no capability we need.
- **macOS:** `objc2-app-kit` 0.3.2 with `objc2` 0.6.5 and `objc2-foundation` 0.3.2.
  - Licences Zlib OR Apache-2.0 OR MIT (app-kit) and MIT; MSRV 1.71.
  - Links the system frameworks; no C is compiled with default features.
  - winit 0.30.13 and `accesskit_macos` use `objc2` 0.5 and `objc2-app-kit` 0.2. In 0.2 the same `NSWorkspace` methods are `unsafe fn`, so safe reading costs a second `objc2` line.
- **Cross-platform:** no crate covers the five settings.
  - `mundy` 0.2.3 (Apache-2.0) covers contrast and reduced motion with change notification, but no text scaling, caret width or contrast colours.
  - `native-theme` 0.8.1 covers more, but it is a whole theming framework that overlaps our design tokens.

## Findings

### 1. Windows

**APIs per setting.** All WinRT members below belong to `Windows.UI.ViewManagement`. They have been in `UniversalApiContract` since Windows 10 10240, unless a later version is named. Both classes are activatable and `Agile`.

| Setting | API | Value | Change event | Source |
|---|---|---|---|---|
| High contrast on/off | `AccessibilitySettings.HighContrast`, `.HighContrastScheme` (scheme name) | `bool`, `HSTRING` | `HighContrastChanged`: "depends on a CoreWindow for the current thread", so it does not fire in Win32 | AccessibilitySettings page (2026-10-21); Windows App SDK spec ThemeSettings.md |
| High contrast (Win32) | `SystemParametersInfoW(SPI_GETHIGHCONTRAST)` | `HIGHCONTRAST` struct | `WM_SETTINGCHANGE` | SystemParametersInfoW page (2026-12-04) |
| Contrast colours | `UISettings.UIElementColor(UIElementType)` with `Window`, `WindowText`, `Hotlight`, `GrayText`, `Highlight`, `HighlightText`, `ButtonFace`, `ButtonText` | `Windows.UI.Color` | `UISettings.ColorValuesChanged` ("Occurs when color values have changed") | UISettings, UIElementType pages (2025-11-21) |
| Contrast colours (Win32) | `GetSysColor` | `COLORREF` | `WM_SYSCOLORCHANGE` | WM_SYSCOLORCHANGE page (2023-06-21) |
| Text scaling | `UISettings.TextScaleFactor` | `double`, "ranges from 1 to 2.25" | `TextScaleFactorChanged` | TextScaleFactor pages (2025-11-21) |
| Caret width | `UISettings.CaretWidth` | `uint32`, "The width of a new caret, in pixels" | none | CaretWidth page (2025-11-21) |
| Caret width (Win32) | `SystemParametersInfoW(SPI_GETCARETWIDTH)` | `DWORD`, "caret width in edit controls, in pixels" | `WM_SETTINGCHANGE` | SystemParametersInfoW page |
| Reduced motion | `UISettings.AnimationsEnabled` | `bool` | `AnimationsEnabledChanged` (Windows 10 2004, 10.0.19041) | AnimationsEnabled pages (2025-11-21) |
| Reduced motion (Win32) | `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` | `BOOL` | `WM_SETTINGCHANGE` | SystemParametersInfoW page |

**What Microsoft says about the APIs:**

- **Contrast colours.** The Contrast themes page (2026-08-29) names the eight `SystemColor…` resources of a contrast theme and their pairings: Window with WindowText; Hotlight and GrayText on Window; HighlightText with Highlight; ButtonText with ButtonFace. It names the four built-in themes Aquatic, Desert, Dusk and Night sky. `UIElementType` has a field for each of the eight colours, but no page says that `UIElementColor` returns the same values as `GetSysColor`.
- **Text scaling.** The Text scaling page (2026-06-25) gives the range "100% … up to 225%". It says "DirectWrite, GDI, and XAML SwapChainPanels do not natively support text scaling". It tells custom frameworks to "Handle the TextScaleFactorChanged UISettings system event".
- **Dark mode in Win32.** Microsoft's guide "Support Dark and Light themes in Win32 apps" (2026-12-02) detects dark mode with `UISettings.GetColorValue(UIColorType::Foreground)`. It subscribes to `ColorValuesChanged` from a plain console app that calls `init_apartment()` and has no message loop. So the `UISettings` events reach a Win32 process without a window.
- **High contrast change in Win32.** The Windows App SDK spec "ThemeSettings" (last changed 2023-05-30) explains the gap. In a Win32 context "**AccessibilitySettings.HighContrastChanged** event never fires", because it relies on the `CoreWindow` to handle `WM_THEMECHANGED`. Its replacement, `Microsoft.UI.System.ThemeSettings`, needs the Windows App SDK runtime and a `WindowId`.
- **Reduced motion.** No Microsoft page says that `UISettings.AnimationsEnabled` and `SPI_GETCLIENTAREAANIMATION` are the same setting.

**Messages.** These messages reach only windows, so a Win32 app sees them only in its window procedure:

- `WM_SETTINGCHANGE` "is sent to all top-level windows when the SystemParametersInfo function changes a system-wide setting". Its `wParam` is the `SPI_SET…` action, and its `lParam` names the area. Page dated 2025-07-16.
- `WM_SYSCOLORCHANGE` "is sent to all top-level windows when a change is made to a system color setting". Page dated 2023-06-21.
- `WM_THEMECHANGED` is "Broadcast to every window following a theme change event". Page dated 2025-07-16.

**What winit 0.30.13 and eframe 0.38.0 let an app see:**

- winit handles `WM_SETTINGCHANGE` only to recompute its light or dark theme. It sends `WindowEvent::ThemeChanged` only when that value changes (`event_loop.rs`). It does not forward `WM_SYSCOLORCHANGE` or `WM_THEMECHANGED`.
- `EventLoopBuilderExtWindows::with_msg_hook` takes `FnMut(*const c_void) -> bool`, "executed before dispatching a win32 message", and eframe 0.38.0 exposes it through `NativeOptions::event_loop_builder`. The message arrives as a raw pointer, so reading it needs `unsafe` in our crate.
- `mundy` gets the three messages with a `WH_CALLWNDPROC` hook (`SetWindowsHookExW`) on the main thread, with `unsafe` inside the crate.

**COM apartments.**

- winit calls `OleInitialize` (an STA) on the UI thread when drag and drop is on. It panics with `RPC_E_CHANGED_MODE` if that thread is already in the multithreaded apartment (`window.rs`).
- `windows-core` activates a WinRT class on a thread without COM by calling `CoIncrementMTAUsage` and retrying. Its `init_mta` does the same. This joins the process's implicit MTA without setting the calling thread's apartment, in 0.62 (`factory_cache.rs`) and in 0.101 (`mta.rs`).
- So `UISettings` and `AccessibilitySettings` can live on a worker thread without touching winit's STA. Microsoft's console sample runs the same way.
- Inference: the workspace rule that only the binary creates threads means the binary hands `platform-native` that worker.

**Safety of the bindings.**

- In `windows` 0.101.0 (tag `101`), the following are `pub fn` returning `windows_core::Result<…>` with the `unsafe` inside the binding:
  - `AccessibilitySettings::new`, `HighContrast`, `HighContrastScheme`, `HighContrastChanged`;
  - `UISettings::new`, `TextScaleFactor`, `TextScaleFactorChanged`, `CaretWidth`, `UIElementColor`, `GetColorValue`, `ColorValuesChanged`, `AnimationsEnabled`, `AnimationsEnabledChanged`;
  - `Foundation::TypedEventHandler::new` (a `Fn + Send + Sync + 'static` closure).
- Both classes are `Send + Sync`.
- `mundy` 0.2.3 calls the same members in `windows` 0.62.2 without `unsafe`.
- Every Win32 function checked is `pub unsafe fn`: `GetSysColor`, `SystemParametersInfoW`, `SetWindowsHookExW`, `RegNotifyChangeKeyValue`. In `Win32::UI::WindowsAndMessaging`, all 416 functions are `unsafe`.
- `winreg` 0.56.0 and `windows-registry` 0.101.0 read values safely (`get_u32`, `get_string`), but neither wraps `RegNotifyChangeKeyValue`.

**Change notification without `unsafe` in our crates:**

| Setting | Safe notification | Gap and safe fallback |
|---|---|---|
| Text scaling | `TextScaleFactorChanged` | none |
| Contrast colours | `ColorValuesChanged` | Whether it fires when a contrast theme is switched on, off or edited is not documented: verify |
| Reduced motion | `AnimationsEnabledChanged` | none from Windows 10 2004 |
| High contrast on/off | none that fires in Win32 | Re-read on `ColorValuesChanged` (if it fires, see above), on winit's `ThemeChanged` (fires only when the computed light or dark value changes, so in dark mode), on window focus gain and on a slow timer. Left Alt + Left Shift + Print Screen toggles contrast without a focus change (Contrast themes page), so the timer is needed |
| Caret width | none | Re-read on focus gain and on the timer; the setting is changed in the Settings app, which takes the focus |

The registry values the spike read stay usable as safe reads through `windows-registry` or `winreg` (for example `TextScaleFactor`). The WinRT getters make them unnecessary.

### 2. Linux

**The portal interface** (`org.freedesktop.portal.Settings.xml` on `main`, "version 2 of this interface", checked 2026-12-09):

- **Standardised keys in `org.freedesktop.appearance`:**
  - `color-scheme` (`u`);
  - `accent-color` (`(ddd)`);
  - `contrast` (`u`: 0 no preference, 1 higher contrast);
  - `reduced-motion` (`u`: 0 no preference, 1 reduced motion);
  - `button-placement` (`(asas)`).
- **Unknown values:** "Unknown values should be treated as `0`".
- **Other keys:** "Implementations can provide keys not listed below; they are entirely implementation details that are undocumented."
- **Methods and signal:**
  - `ReadOne` ("added in version 2");
  - `Read` (deprecated: it returns the value inside two layers of variant);
  - `ReadAll` (namespace globbing);
  - the signal `SettingChanged(namespace, key, value)`.
- **History of the file:**
  - `contrast` was added on 2024-01-25 (commit `7605cb6754`), `reduced-motion` on 2025-10-24 (commit `005f8fc73c`).
  - The first release that contains `reduced-motion` is 1.21.0 (2026-01-21); the stable branch's 1.20.4 does not contain it. The latest release is 1.22.1 (2026-06-17).
  - `button-placement` is on `main` only.
- **Entitlements:** an entitlement system ("`org.freedesktop.portal.Settings` · version 1") is documented on `main` (`doc/entitlements.rst`, 2026-06-25) and is in no release yet. An app without entitlement metadata is "implicitly granted" every entitlement of minimum version 1.

**GNOME** (`xdg-desktop-portal-gnome`, `src/settings.c`):

- **Exposed namespaces:** the backend exposes the GSettings schemas `org.gnome.desktop.a11y`, `org.gnome.desktop.a11y.interface`, `org.gnome.desktop.interface`, `org.gnome.desktop.wm.preferences` and six more. Each key is readable by `ReadOne`, and the backend emits `SettingChanged` for every change. This holds on `main` and at tag `48.0`.
- **`contrast`:** from `org.gnome.desktop.a11y.interface` `high-contrast`. Commit `ffb3d35c` of 2024-02-13 is in 46.0 and later.
- **`reduced-motion`:** from `org.gnome.desktop.a11y.interface` `reduced-motion`. Commit `b2dec2ba` of 2025-10-24 is in 50.alpha and later. Tag 48.0 has no `reduced-motion`, which matches the Debian 13 / GNOME 48 machine of the spike.
- **`enable-animations`:** `org.gnome.desktop.interface` `enable-animations` is answered from GNOME Shell's state, not only from GSettings (`sync_animations_enabled`).

**GSettings schemas** (`gsettings-desktop-schemas` `main`; latest tag 51.0, 2026-09-13):

| Key | Type and range | Since |
|---|---|---|
| `org.gnome.desktop.interface` `text-scaling-factor` | `d`, range 0.5 to 3.0, default 1.0 | long-standing |
| `org.gnome.desktop.interface` `enable-animations` | `b`, default true | long-standing |
| `org.gnome.desktop.interface` `cursor-size` | `i`, default 24 (the pointer, not the caret) | long-standing |
| `org.gnome.desktop.a11y.interface` `high-contrast` | `b` | 2021-09-21 |
| `org.gnome.desktop.a11y.interface` `reduced-motion` | enum `GDesktopReducedMotion` (`no-preference`, `reduce`) | commit `c6c742ea`, in 50.alpha and later |
| `org.gnome.desktop.a11y.interface` `show-status-shapes` | `b` (shapes as well as colour) | 2024-01-11 |

No key in `org.gnome.desktop.interface`, `org.gnome.desktop.a11y.interface` or `org.gnome.desktop.a11y` sets a caret width. The nearest is `org.gnome.desktop.a11y` `always-show-text-caret`, which shows the caret in non-editable text.

**KDE** (`xdg-desktop-portal-kde`, `src/settings.cpp` on `master` and at tag `v6.8.4`, 2026-12-01):

- **`org.freedesktop.appearance`:**
  - `color-scheme` (from the palette's window grey);
  - `accent-color`;
  - `reduced-motion`, which is 1 when `kdeglobals` `[KDE] AnimationDurationFactor` is 0. Commit `5833a4fa` of 2025-11-27 is in v6.6.0 and later.
- **No `contrast` key** on `master` or at v6.8.4.
- **`kdeglobals` groups** are exposed as namespaces `org.kde.kdeglobals.<Group>` with string values. `SettingChanged` is emitted for `General` `font`, `General` `ColorScheme`, `KDE` `widgetStyle` and a few more.
- **Text size:** Plasma's font settings module writes the fonts (`General` `font`, `fixed`, `smallestReadableFont`, …) to `kdeglobals` (`fontssettings.kcfg`). No text scaling factor was found, so text size on KDE is the general font's point size (inference).

**Inside the Flatpak** (Flatpak docs, "Sandbox Permissions"): "D-Bus access is filtered by default". The app may talk to "portal APIs of the form `org.freedesktop.portal.*`". So the portal is the only route there. On the host the same portal works too, as the spike saw. Reading GSettings directly would need GLib's `gio` (C) or dconf access. Neither is needed while the GNOME backend exposes the schemas.

**X11 and text scaling** (inference from two sources, not tested):

- GNOME's `gsd-xsettings` sets `Xft/DPI` to 96 × `text-scaling-factor` × window scale (`get_dpi_from_gsettings`, `gsd-xsettings-manager.c` on `main`).
- winit 0.30.13 computes the X11 scale factor from `Xft/DPI`, read from XSETTINGS first and from `Xft.dpi` in the resource database second (`x11/util/randr.rs`).
- So under GNOME on X11 the text scaling factor may already enlarge the whole egui UI. Applying it again to text would scale text twice.

**Crates.**

- **`zbus` 5.19.0:** `blocking-api` and `async-io` are on by default. AccessKit enables `async-io` without default features. "The internal executor thread … is enabled by default" (`connection::Builder::internal_executor`).
- **`zbus` 6.6.0:** async with its own runtime crate `zruntime` (MIT, pure Rust, optional `libc`, `rustix`, `windows-sys`).
- **`ashpd`:**
  - 0.14.3 (2026-11-21, MIT, MSRV 1.89, needs `zbus` ^6.0.0; default feature `tokio`). Its `desktop::settings::Settings` offers `contrast()`, `reduced_motion()`, `color_scheme()`, `accent_color()` and change streams such as `receive_contrast_changed()` and `receive_reduced_motion_changed()`. It still calls the deprecated `Read`.
  - 0.13.13 (2026-07-17, `zbus` ^5.13) has the same keys.

### 3. macOS

**APIs** (Apple documentation, checked through its JSON endpoints):

- `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` (macOS 10.10): "When this method returns true, present a high-contrast UI". The page points to `accessibilityDisplayOptionsDidChangeNotification` on `notificationCenter` for updates.
- `NSWorkspace.accessibilityDisplayShouldReduceMotion` (macOS 10.12): "avoid large animations". Same notification.
- `NSWorkspace.accessibilityDisplayOptionsDidChangeNotification` (10.10): "posts when any of the accessibility display options change". The object is the shared `NSWorkspace`, with no `userInfo`. "If you use a different notification center to register, you won't receive the notification."
- `accessibilityDisplayShouldDifferentiateWithoutColor` (10.10), for the "Shapes as well as colour" row of the design system.

**Text size and caret.**

- Apple's Mac User Guide (macOS Tahoe 26) describes Accessibility > Display > Text size as "Set your preferred reading size for compatible apps and system features". The slider applies to "the apps listed (if they are set to Use Preferred Reading Size)".
- No public API that would let other apps follow it was found. The HIG says "macOS doesn't support Dynamic Type".
- The Display page has "Pointer size" but no setting for the text insertion point.
- macOS hands over no contrast colours.

**Safety in `objc2`:**

| Call | `objc2-app-kit` / `objc2-foundation` 0.3.2 | `objc2-app-kit` 0.2.2 (winit 0.30.13's line) |
|---|---|---|
| `NSWorkspace::sharedWorkspace()` | `pub fn` | `pub unsafe fn` |
| `accessibilityDisplayShouldIncreaseContrast`, `…ReduceMotion`, `…ReduceTransparency`, `…DifferentiateWithoutColor` | `pub fn` (feature `NSAccessibility`) | `pub unsafe fn` |
| `NSWorkspace::notificationCenter()` | `pub fn` | `pub unsafe fn` |
| `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` | `pub unsafe static` | — |
| `NSNotificationCenter::addObserverForName_object_queue_usingBlock` | `pub unsafe fn` ("`block` block must be sendable") | — |
| `NSNotificationCenter::addObserver_selector_name_object`, `removeObserver` | `pub unsafe fn` | — |

So our own crate can read both settings safely with the 0.3 line, but cannot register for the notification without `unsafe`. Safe fallback: re-read on window focus gain (the setting is changed in System Settings, which takes the focus) and on a slow timer. Alternatively, `mundy` encapsulates the observer (`define_class!`, `addObserver_selector_name_object`, inside its own `unsafe`). `objc2-app-kit` 0.3.2 is from 2025-10-04, and `objc2` 0.6.5 from 2026-10-05.

### 4. Cross-platform crates

| Crate | Latest (date) | Licence | What it reads | Change notification | Notes |
|---|---|---|---|---|---|
| `mundy` | 0.2.3 (2026-04-30) | Apache-2.0 | Colour scheme, contrast, reduced motion, reduced transparency, accent colour, double-click interval, scrollbar visibility. Windows: `AccessibilitySettings.HighContrast`, `UISettings.AnimationsEnabled`. Linux: portal `contrast`, `reduced-motion`, fallback `org.gnome.desktop.interface` `enable-animations`. macOS: the `NSWorkspace` properties | Windows: `WH_CALLWNDPROC` hook for `WM_SETTINGCHANGE`, `WM_SYSCOLORCHANGE`, `WM_THEMECHANGED` on a COM worker thread. Linux: `SettingChanged`. macOS: observer for the workspace notification | No text scaling (issue #11 open), no caret width (#28 open, blink rate), no contrast colours. The stream is deduplicated, so it cannot serve as a generic "re-read now" trigger. Pulls `windows` 0.62.2, `zbus` ^5 and `objc2` 0.6 / `objc2-app-kit` 0.3. Its build dependency `android-build` 0.1.4 (MIT, needs `windows-sys` 0.52) is compiled on every host; its Java step runs only for Android. MSRV 1.80. Last commit 2026-05-02; zbus 6 bump open (#31) |
| `native-theme` | 0.8.1 (2026-12-02) | (MIT OR Apache-2.0 OR 0BSD) AND Apache-2.0 | A whole theming framework: presets, palettes, 27 widget recipes. On Windows: `UISettings.TextScaleFactor`, `SPI_GETHIGHCONTRAST`, the `GetSysColor` contrast colours, `SPI_GETCLIENTAREAANIMATION` | Windows: the `UISettings` events on an STA thread with a message pump; it documents that `HighContrastChanged` does not fire outside UWP | First release 2026-03-14. It overlaps our token system (ADR-0010) and pulls `ashpd`, `zbus`, `notify`, `fontdb` and `objc2` 0.6. Not a fit as a dependency |
| `dark-light` | 3.0.0 (2026-08-12) | MIT/Apache-2.0 | Light or dark only | — | Not enough |
| `system-theme` | 0.3.0 (2026-01-21) | MIT/Apache-2.0 | Theme kind, light or dark, contrast, accent | async | Needs `tokio` and `uuid`; no text scaling, caret or reduced motion |
| `robius-theme` | 0.3.1 (2026-11-13) | MIT | Light or dark (Linux via `zbus`, iOS, Android) | — | Not enough |

Also seen and not evaluated further: `portal-theme` 0.1.0 (Linux light or dark for egui), `telar-preferences-core` 0.2.3 (part of the Telar framework), `tintanum` 0.4.0 (2024).

### 5. Platform crates side by side

All checked on crates.io and in the crates' repositories on 2026-12-09.

| Crate | Version for us (newest) | Licence | MSRV | Native code | `unsafe` at our call site | Maintenance | Already in the eframe 0.38.0 tree |
|---|---|---|---|---|---|---|---|
| `windows` (`UI_ViewManagement`) | 0.62.2 (0.101.0, 2026-11-30) | MIT OR Apache-2.0 | 1.82 (1.85) | None compiled. `windows-link` imports DLL functions with `raw-dylib` (no import libraries, no build script) | None for the WinRT members used | Microsoft; repository pushed 2026-12-09 | 0.62.x through `accesskit_windows` 0.35.3 |
| `windows-registry` | 0.6.1 (0.101.0) | MIT OR Apache-2.0 | 1.82 (1.85) | as above | None for reads; no change notification | Microsoft | no |
| `winreg` | 0.56.0 (2026-03-14) | MIT | 1.60 | `windows-sys` 0.59 to 0.61 | None for reads; no change notification | one maintainer | no |
| `zbus` | 5.19.0 (6.6.0, 2026-11-30) | MIT | 1.87 (1.89) | None; pure Rust D-Bus | None | active; repository pushed 2026-12-09; zbus 5 sub-crates flagged unmaintained (RUSTSEC-2026-0370, -0371, -0372, informational) | 5.x through `accesskit_unix` 0.24.2 |
| `ashpd` (`settings`) | 0.13.13 (0.14.3, 2026-11-21) | MIT | 1.87 (1.89) | None | None | active; pushed 2026-12-06 | no |
| `objc2-app-kit` / `objc2-foundation` / `objc2` | 0.3.2 / 0.3.2 / 0.6.5 | Zlib OR Apache-2.0 OR MIT / MIT / MIT | 1.71 | Links AppKit and the Objective-C runtime. The optional `exception` feature pulls `objc2-exception-helper`, which compiles C through `cc` | None for reading; `unsafe` for notifications | active; pushed 2026-11-21 | no (winit uses 0.5 / 0.2) |
| `mundy` | 0.2.3 | Apache-2.0 | 1.80 | None compiled on desktop targets | None | one maintainer; last commit 2026-05-02 | no |

All licences are permissive and combine with GPL-3.0-or-later (ADR-0004). None is GPL-2.0-only.

### 6. Recommendation per platform

**Windows.** Use `windows` 0.62.2 (feature `UI_ViewManagement`) on a worker thread the binary provides.

- **Read:** `AccessibilitySettings.HighContrast`, `HighContrastScheme`, the eight `UIElementColor` values, `TextScaleFactor`, `CaretWidth` and `AnimationsEnabled`.
- **Subscribe:** `TextScaleFactorChanged`, `ColorValuesChanged` and `AnimationsEnabledChanged`.
- **Re-read everything:** on each of these events, on winit's `ThemeChanged`, on focus gain and on a slow timer, which covers high contrast and the caret width.
- **Pros:** no `unsafe` of ours, no second copy of `windows`, documented APIs.
- **Cons:**
  - High contrast and caret changes are seen with up to one timer period of delay.
  - The version follows AccessKit, as `wgpu` follows egui.
  - Whether `UIElementColor` equals `GetSysColor` under a contrast theme, and whether `ColorValuesChanged` fires on a contrast switch, must be verified.
- **Immediate notification:** this needs `WM_SETTINGCHANGE`. It comes either through a dependency (`mundy`, which brings only contrast and reduced motion) or through an `unsafe` exception, which only @greluc can decide.

**Linux.** Use `zbus` (5.19.0 while AccessKit is on zbus 5; 6.x once AccessKit moves, issue #881) with a small proxy for `org.freedesktop.portal.Settings`.

- **Read with `ReadOne`,** falling back to `Read` with one variant layer removed for portals older than version 2:
  - `org.freedesktop.appearance` `contrast` and `reduced-motion`;
  - `org.gnome.desktop.interface` `enable-animations` as the reduced-motion fallback;
  - `org.gnome.desktop.interface` `text-scaling-factor`.
- **Subscribe:** `SettingChanged`.
- **Pros:** one safe path that works in and outside the Flatpak and on Wayland and X11; already in the tree.
- **Cons:**
  - GNOME-only keys are not standardised and may change.
  - KDE reports no contrast and no text scaling factor.
  - zbus 5's sub-crates are flagged unmaintained.
  - `ashpd` would add typed wrappers but needs zbus 6 now and adds an async runtime choice.

**macOS.** Use `objc2-app-kit` 0.3.2 to read `accessibilityDisplayShouldIncreaseContrast` and `accessibilityDisplayShouldReduceMotion`, and re-read on focus gain and on a slow timer.

- **Pros:** no `unsafe` of ours.
- **Cons:**
  - A second `objc2` line beside winit's.
  - The notification needs `unsafe` (or `mundy`).
  - There is no text scaling to follow and no caret width.
- macOS testing waits for a Mac (O-74).

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| Design system 03 §2, table "Following the platform" | "High contrast, reported as on or off only (macOS "Increase contrast", GNOME and KDE high contrast)" | The KDE portal implements no `contrast` key up to Plasma 6.8.4 (`settings.cpp`); GNOME does from portal 46 | Drop KDE from that row, or note that KDE reports no contrast through the portal (checked 2026-12-09) |
| 04 §3, rows `ports-platform` and `platform-native` | File service, data root, workers, timers (and audio for the port) | 04 §7.8 says `platform-native` reads the accessibility settings and reports their changes | Add "the platform's accessibility settings and their changes (O-83)" to both rows |
| 04 §10 | No rows for the platform bindings of `platform-native` | Candidates: `windows` 0.62.2 (newest 0.101.0), `zbus` 5.19.0 (newest 6.6.0), `objc2-app-kit` 0.3.2 | Add rows. The `windows` and `zbus` versions follow AccessKit's adapters, as `wgpu` follows egui |
| 04 §11, row "System bindings of the UI and platform stack" | `platform-native` (known-folder API, Flatpak portal) | Also WinRT `Windows.UI.ViewManagement` through `windows` (`raw-dylib`, nothing compiled), AppKit through `objc2-app-kit`. `zbus` is pure Rust and not a system binding | Name these in the row |
| O-34 notes; O-37 notes; design system 04 §8 | "Text scaling … do[es] not reach egui" (eframe 0.38.0) | Source reading suggests that under GNOME on X11, `text-scaling-factor` reaches winit's scale factor through XSETTINGS `Xft/DPI` (section 2) | Verify on GNOME/X11 before the text-scaling code applies the factor; amend with a dated note if confirmed |
| R-UI-26 "text scaling up to the platform's maximum" | One maximum per platform | Windows 1 to 2.25; GNOME 0.5 to 3.0 (can shrink text); KDE and macOS: no factor | The design system should say what happens below 1.0 on GNOME (a minimum text size, R-UI-26 with O-78) |
| 04 §9.3 | Network destinations only | The Settings portal is local D-Bus IPC that sends only namespace and key names, like the file-chooser portal (O-49) and AccessKit's AT-SPI | None needed, unless @greluc wants local IPC listed |

## Not reached or uncertain

- **Windows, to verify in a spike** (safe calls only): see the list after this table.
- **Windows Settings app:** that the Settings app's "Animation effects" and "Text cursor thickness" map to `AnimationsEnabled` and `CaretWidth` is an inference; no Microsoft page states it.
- **Windows reduced motion:** no Microsoft page equates `UISettings.AnimationsEnabled` with `SPI_GETCLIENTAREAANIMATION`.
- **`TypedEventHandler::new` in `windows` 0.62.2:** only 0.101.0 was read; the 0.62.2 signature was inferred from `mundy`, which uses it without `unsafe`.
- **GNOME/X11 double scaling:** an inference from `gsd-xsettings-manager.c` and winit's `randr.rs`, not tested.
- **KDE:** whether Plasma has any high-contrast flag outside the portal, and whether a forced font DPI still exists, was not found in the sources read; only `kcms/fonts` was checked.
- **Other portal backends** (`xdg-desktop-portal-gtk`, `-wlr`, `-hyprland`, `-cosmic`): not checked for `contrast` or `reduced-motion`.
- **macOS:**
  - Whether reading the `NSWorkspace` properties is allowed off the main thread is not stated by Apple; `objc2` does not mark `NSWorkspace` main-thread-only. Reading on the UI thread is the safe choice.
  - Whether the Tahoe "Text size" setting has any public API (for example through `NSFont` text styles) was not found.
  - macOS 27 pages were not read; the Mac User Guide pages are for macOS Tahoe 26.
- **zbus thread:** zbus 5 runs an internal executor thread by default. Whether that conflicts with the workspace rule that only the binary creates threads is a design question; AccessKit's adapter already uses zbus on the same terms.
- **cargo-deny:** the RustSec notices for zbus 5's sub-crates are informational. cargo-deny's default `unmaintained = "workspace"` fails only for direct dependencies, so the transitive copies do not fail it.
- **Portal entitlement system:** documented on `main` only. When it is released, the Flatpak may need `entitlement.grant=org.freedesktop.portal.Settings` if the app declares an entitlement version of 1 or higher.

The Windows spike should check:

- whether `UIElementColor` returns the same eight colours as `GetSysColor` under each contrast theme;
- whether `ColorValuesChanged` fires on switching a contrast theme on, off and between themes, and on editing a theme colour;
- whether `UISettings` getters on one instance return live values;
- whether `TextScaleFactor` is 1.0 while the registry value is absent;
- whether `CaretWidth` equals `SPI_GETCARETWIDTH` and changes live.

## Sources

All checked 2026-12-09.

| Title | Publisher | Version / date named | URL |
|---|---|---|---|
| UISettings class | Microsoft | updated 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings |
| UISettings.TextScaleFactor | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.textscalefactor |
| UISettings.TextScaleFactorChanged | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.textscalefactorchanged |
| UISettings.CaretWidth | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.caretwidth |
| UISettings.UIElementColor | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.uielementcolor |
| UIElementType enum | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uielementtype |
| UISettings.ColorValuesChanged | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.colorvalueschanged |
| UISettings.AnimationsEnabled / AnimationsEnabledChanged | Microsoft | 2025-11-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabled ; https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabledchanged |
| AccessibilitySettings class / HighContrastChanged | Microsoft | 2026-10-21 | https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.accessibilitysettings ; https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.accessibilitysettings.highcontrastchanged |
| Support Dark and Light themes in Win32 apps | Microsoft | 2026-12-02 | https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes |
| Contrast themes | Microsoft | 2026-08-29 | https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes |
| Text scaling | Microsoft | 2026-06-25 | https://learn.microsoft.com/en-us/windows/apps/develop/input/text-scaling |
| SystemParametersInfoW | Microsoft | 2026-12-04 | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow |
| WM_SETTINGCHANGE | Microsoft | 2025-07-16 | https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-settingchange |
| WM_SYSCOLORCHANGE | Microsoft | 2023-06-21 | https://learn.microsoft.com/en-us/windows/win32/gdi/wm-syscolorchange |
| WM_THEMECHANGED | Microsoft | 2025-07-16 | https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-themechanged |
| ThemeSettings spec | Microsoft (Windows App SDK) | last changed 2023-05-30 | https://github.com/microsoft/WindowsAppSDK/blob/main/specs/themes/ThemeSettings.md |
| windows-rs release 101 | Microsoft | 2026-11-30 | https://github.com/microsoft/windows-rs/releases/tag/101 |
| windows-rs sources: ViewManagement, Foundation, Win32 Gdi / WindowsAndMessaging / Registry, core `mta.rs` and `imp/factory_cache.rs`, `link`, `registry` | Microsoft | tag `101` (0.101.0); tag `71` (0.62.2) for `link` and `factory_cache.rs` | https://github.com/microsoft/windows-rs/tree/101/crates/libs ; https://github.com/microsoft/windows-rs/tree/71/crates/libs |
| winit sources: `platform/windows.rs`, `platform_impl/windows/event_loop.rs`, `window.rs`, `platform_impl/linux/x11/util/randr.rs` | rust-windowing | v0.30.13 | https://github.com/rust-windowing/winit/tree/v0.30.13/src |
| EventLoopBuilderExtWindows | docs.rs | winit 0.30.13 | https://docs.rs/winit/0.30.13/winit/platform/windows/trait.EventLoopBuilderExtWindows.html |
| eframe `epi.rs` (`event_loop_builder`) | emilk/egui | 0.38.0 | https://github.com/emilk/egui/blob/0.38.0/crates/eframe/src/epi.rs |
| org.freedesktop.portal.Settings XML and its history | xdg-desktop-portal | `main`, interface version 2; tags 1.20.4, 1.21.0, 1.22.1 | https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.portal.Settings.xml |
| Entitlements | xdg-desktop-portal | `main`, 2026-06-25 (unreleased) | https://github.com/flatpak/xdg-desktop-portal/blob/main/doc/entitlements.rst |
| xdg-desktop-portal-gnome `src/settings.c` and commit tags | GNOME | `main`; tag 48.0; commits `ffb3d35c` (46.0+), `b2dec2ba` (50.alpha+) | https://gitlab.gnome.org/GNOME/xdg-desktop-portal-gnome/-/blob/main/src/settings.c |
| gsettings-desktop-schemas: `org.gnome.desktop.interface`, `org.gnome.desktop.a11y.interface`, `org.gnome.desktop.a11y`, `gdesktop-enums.h` | GNOME | `main`; latest tag 51.0; commit `c6c742ea` (50.alpha+) | https://gitlab.gnome.org/GNOME/gsettings-desktop-schemas/-/tree/main/schemas |
| gnome-settings-daemon `gsd-xsettings-manager.c` | GNOME | `main` | https://gitlab.gnome.org/GNOME/gnome-settings-daemon/-/blob/main/plugins/xsettings/gsd-xsettings-manager.c |
| xdg-desktop-portal-kde `src/settings.cpp` | KDE | `master`; tag v6.8.4; commit `5833a4fa` (v6.6.0+) | https://invent.kde.org/plasma/xdg-desktop-portal-kde/-/blob/master/src/settings.cpp |
| plasma-workspace `kcms/fonts/fontssettings.kcfg` | KDE | `master` | https://invent.kde.org/plasma/plasma-workspace/-/blob/master/kcms/fonts/fontssettings.kcfg |
| Sandbox Permissions | Flatpak | latest | https://docs.flatpak.org/en/latest/sandbox-permissions.html |
| NSWorkspace accessibilityDisplayShouldIncreaseContrast / …ShouldReduceMotion / …ShouldDifferentiateWithoutColor / accessibilityDisplayOptionsDidChangeNotification | Apple | macOS 10.10 / 10.12 | https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldincreasecontrast ; https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldreducemotion ; https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayoptionsdidchangenotification |
| Human Interface Guidelines: Typography | Apple | as served 2026-12-09 | https://developer.apple.com/design/human-interface-guidelines/typography |
| Make text and icons bigger on Mac | Apple | macOS Tahoe 26 | https://support.apple.com/guide/mac-help/mchld786f2cd/26/mac/26 |
| Change Display settings for accessibility on Mac | Apple | macOS Tahoe 26 | https://support.apple.com/guide/mac-help/unac089/26/mac |
| NSWorkspace (objc2-app-kit) | docs.rs | 0.3.2 and 0.2.2 | https://docs.rs/objc2-app-kit/0.3.2/objc2_app_kit/struct.NSWorkspace.html ; https://docs.rs/objc2-app-kit/0.2.2/objc2_app_kit/struct.NSWorkspace.html |
| NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification | docs.rs | objc2-app-kit 0.3.2 | https://docs.rs/objc2-app-kit/0.3.2/objc2_app_kit/static.NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification.html |
| NSNotificationCenter (objc2-foundation) | docs.rs | 0.3.2 | https://docs.rs/objc2-foundation/0.3.2/objc2_foundation/struct.NSNotificationCenter.html |
| zbus connection::Builder | docs.rs | 5.19.0 | https://docs.rs/zbus/5.19.0/zbus/connection/struct.Builder.html |
| zbus `Cargo.toml` | z-galaxy | zbus-6.6.0 | https://github.com/z-galaxy/zbus/blob/zbus-6.6.0/zbus/Cargo.toml |
| Post-6.0.0 release steps (zbus issue #2043) | z-galaxy | closed | https://github.com/z-galaxy/zbus/issues/2043 |
| RUSTSEC-2026-0370, -0371, -0372 | RustSec | 2026-10-16 | https://rustsec.org/advisories/RUSTSEC-2026-0370 ; https://rustsec.org/advisories/RUSTSEC-2026-0371 ; https://rustsec.org/advisories/RUSTSEC-2026-0372 |
| `accesskit_unix` dep migration zbus6 (issue #881) | AccessKit | open, 2026-12-01 | https://github.com/AccessKit/accesskit/issues/881 |
| cargo-deny advisories configuration | Embark Studios | as served 2026-12-09 | https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html |
| ashpd `desktop/settings.rs` and `Cargo.toml` | bilelmoussaoui | 0.14.3; 0.13.13 | https://github.com/bilelmoussaoui/ashpd/blob/0.14.3/client/src/desktop/settings.rs |
| mundy: readme, `Cargo.toml`, `build.rs`, `src/windows`, `src/freedesktop`, `src/macos`, changelog, issues #11, #28, #29, #31 | tautropfli | 0.2.3 (`main`) | https://github.com/tautropfli/mundy |
| native-theme: `Cargo.toml`, README, `src/windows.rs`, `src/watch/windows.rs` | tiborgats | 0.8.1 (HEAD) | https://github.com/tiborgats/native-theme |
| dark-light README; system-theme README | rust-dark-light; danielstuart14 | 3.0.0; 0.3.0 | https://github.com/rust-dark-light/dark-light ; https://github.com/danielstuart14/system-theme |
| crates.io API: versions, licences, MSRV, dependencies of `windows`, `windows-registry`, `winreg`, `zbus`, `ashpd`, `objc2`, `objc2-app-kit`, `objc2-foundation`, `objc2-exception-helper`, `mundy`, `android-build`, `native-theme`, `dark-light`, `system-theme`, `robius-theme`, `zruntime`, `eframe`, `egui-winit`, `winit`, `accesskit_winit`, `accesskit_unix`, `accesskit_windows`, `accesskit_macos`, `atspi` | crates.io | as named in the text | https://crates.io/api/v1/crates/ |
