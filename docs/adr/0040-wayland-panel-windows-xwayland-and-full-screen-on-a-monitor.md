# ADR-0040 — Floating panel windows under Wayland, an XWayland setting and full screen on a chosen monitor

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc (O-89), on the results of
  [XWayland, the drop heuristic and full screen on a chosen monitor in the docking spike (O-89)](https://github.com/Spurwerk-HQ/Spurwerk/issues/164),
  which keep rule 3 and add the X11 probe to it, the drop by the pointer's enter to rule 2 and
  the tolerances to rule 4. It supersedes ADR-0033 rule 7, adds to ADR-0033 rule 6 and supersedes
  "X11 as fallback" in ADR-0014 rule 3
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-UI-2, R-UI-30, R-NF-4, R-NF-14, R-NF-15 · O-16, O-49, O-74, O-88, O-89 ·
  ADR-0001 · ADR-0011 · ADR-0014 · ADR-0015 · ADR-0033 · [04](../plan/04-architecture.md) §7.1,
  §8, §9.3 · design system [12](../design/system/12-components-containers.md) §1,
  [16](../design/system/16-safety-controls.md) §2 · [05](../plan/05-roadmap.md) M0b, M9 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/wayland-floating-windows/docs/research/wayland-floating-windows.md) ·
  [spike results](https://github.com/Spurwerk-HQ/Spurwerk/blob/spike/docking/spike/README.md)

## Context

R-UI-2 asks for a docking layout over one or several monitors, kept per user. ADR-0033 makes
floating panel windows the app's own eframe viewports; its rule 7 lets the compositor place them
under Wayland while O-89 decides what R-UI-2 promises there.

The research of O-88 (branch `research/wayland-floating-windows`, never merged, read at the
sources on 2026-12-19) found:

- **Placement:** no stable or staging Wayland protocol lets an app place an ordinary window;
  `xx-zones-v1` is experimental and implemented by no compositor found.
- **Restore:** `xdg-session-management-v1` (staging since wayland-protocols 1.48). The app names
  each window; the compositor stores its state, restores it and may evict it; only a running client
  can delete a session (`remove`). It is on by default from Mutter 51.0 and KWin 6.7.0, so on none
  of the minimum Linux platforms (03 §4.17), and winit has no code for it.
- **Drop on another window:** core drag-and-drop, on every compositor. winit 0.30.13, which eframe
  0.38.1 requires, has none on Wayland; winit 0.31 brings it, so far in betas, and egui's port to it
  is a draft. `xdg-toplevel-drag-v1` would let the torn-off window follow the pointer (Mutter 48
  and later, KWin 6.0 and later); winit has no code for it.
- **XWayland:** running as an X11 client brings positions back (not tested under XWayland). GNOME
  then scales XWayland windows itself unless its experimental `xwayland-native-scaling` is on, and
  a Flatpak with `--socket=fallback-x11` gets no X11 in a Wayland session. The app stays a native
  X11 program there (R-NF-4).
- **Beside winit**, these protocols would need `unsafe` code, which `unsafe_code = forbid` rules
  out.

Read in the source of egui and egui-winit 0.38.1 on 2026-12-20: `ViewportBuilder::with_monitor`
and `ViewportCommand::SetMonitor` put a window in borderless full screen on a chosen monitor on
every platform, Wayland included. They name the monitor only by its position in winit's
`available_monitors()` order and ignore a position out of range; egui gives the app no list of
monitors, and `ViewportInfo` carries only the current monitor's size and refresh rate.

Measured in the docking spike on 2026-12-20 (branch `spike/docking`, never merged; eframe 0.38.1,
Debian 13 with GNOME Shell 48.7 in a virtual machine with two displays):

- **XWayland:** a floating window opens exactly at the release point on either display, a header
  released over another of the app's windows docks there by position, every window returns to its
  position after a restart, Shift+Escape stops from a floating window, and Orca 48.1 reads the
  window as it reads the native one. At 150 % the text is sharp with `xwayland-native-scaling` and
  blurred without it; Mutter applies a change of that feature only when Xwayland restarts.
  Xwayland reports refresh rates up to 0.23 Hz below the display mode's (59.775 to 59.889 Hz for
  59.998 Hz).
- **The fallback:** winit 0.30.13 creates one event loop per process, also after a failed attempt,
  so a second `run_native` after a failed X11 start fails. A probe connection to the X server
  before the event loop is built falls back correctly.
- **The pointer's enter natively under Wayland (Mutter 48.7):** after a header was released
  outside its window, the other window reported the pointer's enter in the same frame in 10 of 10
  drops; over the desktop and the top bar no enter came. Other compositors are not measured.
- **Full screen on a chosen monitor,** the same under Wayland, XWayland and X11: `SetMonitor` and
  `with_monitor` put the workbench in full screen on the second display, and a restart returns it
  there with size and refresh rate matching. Without that display the position is ignored and a
  normal window opens; with a display of another size the window first opens full screen there,
  and the app sees the difference once the window reports its monitor (0.56 s after start under
  Wayland). When a display goes away, the compositor moves a full-screen window to another one and
  keeps it full screen; egui then reports that monitor's size, not its position in winit's list.
  Full screen of a floating panel window and at a fractional scale are not measured.

## Decision

We will:

1. **Meet R-UI-2 under Wayland with what the stack gives:** each window keeps its panels, groups,
   splits and size; the compositor places every window, and the user moves a window to another
   monitor with the desktop's means; "Move to…" moves a panel between windows; the user guide
   names the limits. Release 1.0 waits for nothing beyond this.
2. **Take over more once the stack offers it, without promising it for 1.0:**
   - a header released over another of the app's windows docks the panel there through
     drag-and-drop, once egui and eframe run on a winit release that has it on Wayland. Until
     then, under Wayland, `ui` docks a header released outside its window into the first group of
     the app's window that reports the pointer's enter within 250 ms of the release; without an
     enter the panel floats. This rests on the compositor's behaviour, measured on Mutter, and is
     checked on KWin before release 1.0 (05 M9);
   - the compositor restores floating windows through `xdg-session-management-v1` where it offers
     the protocol and winit supports it. The layout model keeps the session ID per desktop
     (`XDG_CURRENT_DESKTOP`) and names each window by its stable ID. The window state the
     compositor keeps counts as written by the system (R-NF-14, ADR-0015 rule 2): the app's removal
     of its data root asks the compositor to `remove` the app's sessions where it runs under one,
     and the user guide lists the rest;
   - what winit and egui support is checked at every egui update and before release 1.0 (05 M9);
     the project contributes no code for it to winit or egui.
3. **Offer running as an X11 client under XWayland as a setting** on Linux, off by default, which
   takes effect in a Wayland session from the next start: `ui` then builds eframe's event loop for
   X11 (`NativeOptions::event_loop_builder` with winit's `with_x11`) after a probe connection to
   the X server. If the probe fails, the app builds the event loop natively for Wayland and says
   so, so that the window and its safety controls always appear (ADR-0011). The Flatpak gets
   `--socket=x11` beside `--socket=wayland` in every installation. The docking check of the design
   system (12 §1) and the screen-reader check also run under XWayland.
4. **Put any window in full screen on a chosen monitor (R-UI-30):** the workbench and every
   floating panel window, on every platform, through `with_monitor` and `SetMonitor`. A restore that
   finds no monitor at the stored position, or one whose size differs by more than 0.5 dip or whose
   refresh rate differs by more than 0.5 Hz, opens the window as a normal window; the window
   leaves full screen as soon as it reports its monitor. A window keeps the monitor the user chose
   when the compositor moves it to another one. A window in full screen keeps its safety controls
   (design system 16 §2). How the user chooses the monitor is designed in the design system (12 §1)
   before M0b.
5. **Extend the layout model** of ADR-0033 rule 6: per window also its full-screen monitor (the
   position in winit's list with the size and refresh rate) and, under Wayland, the session ID of
   rule 2.

## Consequences

- Under Wayland, release 1.0 restores no window to its monitor, unless the compositor offers
  session management and winit supports it, or the user switches the XWayland setting on. A drop
  onto another window works where the compositor reports the pointer's enter after the release,
  as Mutter does; elsewhere the panel floats, and "Move to…" remains the way.
- A header released over the desktop under Wayland floats 250 ms later than it would without the
  wait for an enter.
- Every Flatpak installation can reach the X server of a Wayland session, also with the setting
  off. X11 clients there can read each other's input; the app's native Wayland windows are not
  exposed to it.
- Linux has a second display path to test, and docking and screen-reader checks run on it too.
- Under XWayland on GNOME at a fractional scale, the app's windows are blurred unless the user
  switches Mutter's experimental `xwayland-native-scaling` on, which takes effect at the next
  login; the user guide says so beside the setting.
- The compositor's session store lies outside the data root. The packages' own uninstallers cannot
  remove it; the app's removal of its data root does, while it runs under that compositor.
- The data-flow inventory names no local connection inside the user's desktop session (display
  server, compositor, portals, accessibility bus), as nothing leaves the computer
  ([04](../plan/04-architecture.md) §9.3).
- A restore by the monitor's position cannot tell two monitors of the same size and refresh rate
  apart, and after a change of monitors may open full screen on the other one.
- A restore onto a monitor of another size shows the window in full screen there for a moment,
  until it reports its monitor, as egui gives the app no list of monitors before a window exists.
- The tolerance of 0.5 Hz keeps the full-screen restore when the user switches the XWayland
  setting, and still tells 60, 75, 120 and 144 Hz apart.

## Alternatives considered

- **Release 1.0 waits for placement and restore under Wayland** — rejected by @greluc: it depends
  on winit, egui and compositors newer than every minimum platform.
- **Contributing session management, toplevel drag or the port to winit 0.31 upstream** — rejected
  for now: work before 1.0 on code we do not own; the stack is checked instead.
- **No XWayland, or only as an undocumented start with an empty `WAYLAND_DISPLAY`** — rejected:
  @greluc wants positions back for the users who need them.
- **X11 in the Flatpak only through the user's own `flatpak override`** — a narrower sandbox for
  everyone else, but a terminal command for those who need it; @greluc chose the manifest.
- **No fallback when X11 fails** — rejected: the window and its safety controls must always appear.
- **A fallback that retries natively after a failed X11 start** — not possible: winit 0.30.13
  refuses a second event loop in the process, so the probe decides before the first.
- **No drop between windows under Wayland until drag-and-drop arrives** — rejected by @greluc: the
  pointer's enter resolves the drop on Mutter now. **A wait of 500 ms**, as in the spike, was not
  chosen: the enter came in the release frame, and a release over the desktop would float later.
- **The compositor's window state as app data, or behind a setting of its own** — rejected: it
  counts as written by the system, like the window state of macOS.
- **A row in the data-flow inventory for the compositor** — rejected: nothing leaves the
  computer; §9.3 says so instead.
- **Restore of full screen by the monitor's position alone** — rejected: after a change of
  monitors the window would open full screen on another one without notice.
- **Size and refresh rate compared exactly** — rejected by @greluc: Xwayland reports a monitor's
  refresh rate up to 0.23 Hz off, so switching the XWayland setting would lose the restore.
- **Full screen for floating panel windows only** — rejected: the same mechanism serves the
  workbench.
