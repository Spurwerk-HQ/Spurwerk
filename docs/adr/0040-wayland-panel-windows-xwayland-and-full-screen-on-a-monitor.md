# ADR-0040 — Floating panel windows under Wayland, an XWayland setting and full screen on a chosen monitor

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-20.

- **Status:** Proposed. Decided by @greluc on 2026-12-20 (O-89); he accepts it once
  [XWayland, the drop heuristic and full screen on a chosen monitor in the docking spike (O-89)](https://github.com/Spurwerk-HQ/Spurwerk/issues/164)
  is resolved, without rule 3 if XWayland fails there. Once accepted, it supersedes ADR-0033
  rule 7, adds to ADR-0033 rule 6 and supersedes "X11 as fallback" in ADR-0014 rule 3
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-UI-2, R-UI-30, R-NF-4, R-NF-14, R-NF-15 · O-16, O-49, O-74, O-88, O-89 ·
  ADR-0001 · ADR-0011 · ADR-0014 · ADR-0015 · ADR-0033 · [04](../plan/04-architecture.md) §7.1,
  §8, §9.3 · design system [12](../design/system/12-components-containers.md) §1,
  [16](../design/system/16-safety-controls.md) §2 · [05](../plan/05-roadmap.md) M0b, M9 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/wayland-floating-windows/docs/research/wayland-floating-windows.md)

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

## Decision

We will:

1. **Meet R-UI-2 under Wayland with what the stack gives:** each window keeps its panels, groups,
   splits and size; the compositor places every window, and the user moves a window to another
   monitor with the desktop's means; "Move to…" moves a panel between windows; the user guide
   names the limits. Release 1.0 waits for nothing beyond this.
2. **Take over more once the stack offers it, without promising it for 1.0:**
   - a header released over another of the app's windows docks the panel there through
     drag-and-drop, once egui and eframe run on a winit release that has it on Wayland;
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
   X11 (`NativeOptions::event_loop_builder` with winit's `with_x11`). If no X11 connection comes
   about, the app starts natively on Wayland and says so, so that the window and its safety controls
   always appear (ADR-0011). The Flatpak gets `--socket=x11` beside `--socket=wayland` in every
   installation. The docking check of the design system (12 §1) and the screen-reader check also
   run under XWayland.
4. **Put any window in full screen on a chosen monitor (R-UI-30):** the workbench and every
   floating panel window, on every platform, through `with_monitor` and `SetMonitor`. A restore that
   finds no monitor at the stored position, or one of another size or refresh rate, opens the window
   as a normal window. A window in full screen keeps its safety controls (design system 16 §2). How
   the user chooses the monitor is designed in the design system (12 §1) before M0b.
5. **Extend the layout model** of ADR-0033 rule 6: per window also its full-screen monitor (the
   position in winit's list with the size and refresh rate) and, under Wayland, the session ID of
   rule 2.

## Consequences

- Under Wayland, release 1.0 restores no window to its monitor and drops no panel onto another
  window, unless the compositor offers session management and winit supports it, or the user
  switches the XWayland setting on.
- Every Flatpak installation can reach the X server of a Wayland session, also with the setting
  off. X11 clients there can read each other's input; the app's native Wayland windows are not
  exposed to it.
- Linux has a second display path to test, and docking and screen-reader checks run on it too.
- Under XWayland on GNOME, Mutter scales the app's windows itself unless `xwayland-native-scaling`
  is on, which may blur them at a fractional scale (not tested).
- The compositor's session store lies outside the data root. The packages' own uninstallers cannot
  remove it; the app's removal of its data root does, while it runs under that compositor.
- The data-flow inventory names no local connection inside the user's desktop session (display
  server, compositor, portals, accessibility bus), as nothing leaves the computer
  ([04](../plan/04-architecture.md) §9.3).
- A restore by the monitor's position cannot tell two monitors of the same size and refresh rate
  apart, and after a change of monitors may open full screen on the other one.
- [#164](https://github.com/Spurwerk-HQ/Spurwerk/issues/164) measures XWayland, full screen on a
  chosen monitor, and whether the pointer's enter after a release resolves a drop between windows
  with eframe 0.38.1 on Mutter; @greluc decides then whether `ui` uses that until drag-and-drop
  arrives. If positions, restore or the drop fail under XWayland, rule 3 leaves this ADR before
  it is accepted.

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
- **The compositor's window state as app data, or behind a setting of its own** — rejected: it
  counts as written by the system, like the window state of macOS.
- **A row in the data-flow inventory for the compositor** — rejected: nothing leaves the
  computer; §9.3 says so instead.
- **Restore of full screen by the monitor's position alone** — rejected: after a change of
  monitors the window would open full screen on another one without notice.
- **Full screen for floating panel windows only** — rejected: the same mechanism serves the
  workbench.
