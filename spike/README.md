# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`platform-settings/`](platform-settings/) | Platform accessibility settings checked on a machine (O-83) | O-83, R-UI-26 |

## platform-settings

An eframe 0.38.1 window that logs, whenever one of them changes, the scale egui works with
(`native_pixels_per_point`, `pixels_per_point`, `zoom_factor`), the system theme winit reports,
focus, the inner size and the physical height of 14-point body text, and draws a ruler 200 logical
points wide. Next to it, per platform:

- **Windows** (`src/win.rs`, `windows` 0.62.2): a worker thread holds one `UISettings` and one
  `AccessibilitySettings` for the whole run, subscribes `ColorValuesChanged`,
  `TextScaleFactorChanged`, `AnimationsEnabledChanged` and `HighContrastChanged`, and logs every
  event with its thread. A snapshot compares the long-lived instances, fresh instances and Win32
  (`GetSysColor` for eight colours, `SPI_GETHIGHCONTRAST`, `SPI_GETCARETWIDTH`,
  `SPI_GETCLIENTAREAANIMATION`, the registry's `TextScaleFactor`, `AppsUseLightTheme` and
  `CurrentTheme`). With `--sequence` the probe switches the settings itself through
  `SystemParametersInfoW` (`SPIF_UPDATEINIFILE | SPIF_SENDCHANGE`): high contrast on with each of
  the four contrast themes, off again with the starting scheme, the caret width to 4 and back, the
  client-area animation off and back. It takes a snapshot after each step, restores the starting
  values at the end and on exit, and checks that they were restored.
- **Linux** (`src/portal.rs`, `zbus` 5.19.0): `ReadOne` on the XDG settings portal for
  `text-scaling-factor`, `scaling-factor`, `enable-animations`, `contrast` and `color-scheme`, then
  every `SettingChanged` signal.

```powershell
cargo build --locked --release
```

```powershell
.\target\release\spwk-spike-platform-settings.exe --sequence --log sequence.txt
```

`--log <file>` appends the log to a file, `--sequence` runs the Windows sequence and closes the
window when it is done, `--quit-after <secs>` closes it after that time.

On Linux the probe ran in the Debian 13 test VM, driven by the same job agent as the docking
spike: `host/serve.py` serves a job and the sources on the host's loopback address and takes the
uploads, `linux/agent.sh` polls for the job, `linux/build.sh` builds with `--locked`,
`linux/set-session.sh` picks GNOME on Xorg or on Wayland through AccountsService for the next
login, and `linux/run.sh <label> <wayland|x11> <factor> [<live factor>]` sets
`text-scaling-factor` with `gsettings`, records the session, `Xft.dpi` and the portal's value,
runs the probe (natively on Wayland, or through XWayland with `WAYLAND_DISPLAY` unset) and, with
a live factor, changes the setting while the probe runs.

### Results

`results/windows/sequence.txt` is the sequence on Windows 11 26H2 (build 26300.10253, display
scale 150 %, German locale; the profile path is replaced by `%LOCALAPPDATA%`).
`results/linux/<label>/` holds `session.txt` and `probe-log.txt` of each run on Debian 13 with
GNOME Shell 48.7 (`wl-` native Wayland, `xw-` XWayland in a Wayland session, `x-` a GNOME on
Xorg session; `100`, `125`, `150` the factor at start, `live` 1.0 changed to 1.25 and back while
running); `x-125/screen.png` shows the ruler 250 pixels wide at factor 1.25 under Xorg.

- **Contrast colours:** under no contrast and under each of the four contrast themes,
  `UISettings.UIElementColor` equals `GetSysColor` for all eight colours, and both equal the
  theme files. A long-lived `UISettings` returns the current values, the same as a fresh one.
- **Contrast change:** `ColorValuesChanged` fires two to four times per switch, the first about
  0.7 to 1.4 s after the call, on thread-pool threads. `HighContrastChanged` cannot be subscribed from
  this Win32 process (`0x80070490`, element not found); `AccessibilitySettings.HighContrast`
  equals `SPI_GETHIGHCONTRAST` and is current when read.
- **Text cursor width:** `UISettings.CaretWidth` equals `SPI_GETCARETWIDTH` and is current when
  read; nothing signals its change.
- **Reduced motion:** `UISettings.AnimationsEnabled` follows `SPI_SETCLIENTAREAANIMATION` and is
  current when read, but `AnimationsEnabledChanged` did not fire. The Settings app's "Animation
  effects" switch was not operated.
- **Side effects:** each `SPI_SETHIGHCONTRAST` call blocked for 6 to 16 s; under a contrast theme
  winit reports the light system theme and `AppsUseLightTheme` is 1.
- **GNOME on Xorg and XWayland:** an app started at factor 1.25 or 1.5 gets it as
  `native_pixels_per_point` through `Xft.dpi` (120, 144), so the whole UI is scaled, not only
  text. A change while running arrives as `SettingChanged` but does not change
  `pixels_per_point`; the window's inner size in points changes by the factor instead.
- **GNOME on Wayland:** the factor does not reach egui, at start or while running; the portal
  reports it.
