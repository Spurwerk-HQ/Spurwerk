# Wayland placement and restore of floating panel windows (O-16)

> **Doc type:** Living reference — research findings. Last reviewed: 2026-12-19.

Research for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/135. Every fact below was
read at its source on 2026-12-19 unless another date is named.

## Question

Under Wayland, how can Spurwerk place a floating panel window on the monitor the user chose,
restore it there at the next start, and let a panel be dragged from one of its windows onto
another (R-UI-2: docking layout over one or several monitors, kept per user)? Which Wayland
protocols serve this, in which phase of wayland-protocols, implemented by which compositors, and
what do winit and eframe/egui expose of them? What do GTK 4, Qt 6 and other applications do, and
what does running under Xwayland change?

Starting point, measured by the docking spike (branch `spike/docking`, commit `cc2ae158cb7d`,
`spike/README.md`; GNOME 48.7 on Wayland, eframe 0.38.1, winit 0.30.13): window positions are
always unknown and `ViewportBuilder::with_position` is ignored; GNOME places every new window
itself, centred on the pointer's monitor; a tab released over another of the app's windows cannot
be matched to that window by position; after a restart a float comes back on the primary monitor.
Windows and X11 place and restore exactly.

## Answer

No Wayland protocol in the stable or staging phase lets an application put an ordinary window at
a position or on a monitor of its choice. The only positioning protocol, `xx-zones-v1`, is
experimental (wayland-protocols 1.48), and no compositor found implements it. Two of the three
wishes are served by other protocols, which work differently from positions:

- **Restore after a restart:** `xdg-session-management-v1` (staging since wayland-protocols 1.48,
  2026-04-01). The app gives each window a name; the compositor stores and restores position,
  size and state. It is on by default from Mutter 51.0 (2026-09-14) and KWin 6.7.0 (2026-06-16).
  Mutter 47 to 50 and KWin 6.4 to 6.6 carry only the experimental `xx-` version behind an
  environment variable. wlroots (Sway), Smithay (COSMIC, niri) and Hyprland have neither. None of
  Spurwerk's minimum Linux platforms ships it switched on: Debian 13 has Mutter 48.7 and KWin
  6.3.6, Ubuntu 26.04 Mutter 50.1, Rocky Linux 10 Mutter 49.4. winit has an open feature request
  (#4636) and no code.
- **Drop a panel on another of our windows:** core Wayland drag-and-drop (`wl_data_device`), which
  every compositor has. The window under the pointer receives enter, motion and drop events with
  surface-local coordinates, so the target window and the place in it are known without global
  positions. `xdg-toplevel-drag-v1` (staging since wayland-protocols 1.34, 2024-03-20) adds the
  torn-off window that follows the pointer: Mutter 48.0 and later, KWin 6.0 and later; not wlroots,
  Smithay or Hyprland. winit 0.30.13, which eframe 0.38.1 uses, has no drag-and-drop on Wayland at
  all. winit 0.31.0-beta.3 and later have a drag-and-drop API that starts drags on Wayland, but
  egui's port to winit 0.31 is a draft pull request, and winit has neither code nor an issue for
  `xdg-toplevel-drag`.
- **Place on a chosen monitor:** no protocol. The user moves the window, by dragging it or with
  the compositor's shortcut; the compositor decides where a new window appears. winit reports the
  monitor a window is on (`Window::current_monitor`), but egui does not pass the monitor's identity
  on.

So with eframe 0.38.1 the spike's Wayland results are the ceiling. Running the app through
Xwayland brings positions back, at a cost: GNOME scales Xwayland windows itself unless an
experimental Mutter flag is set, the Flatpak configuration Flatpak recommends gives no X11 access
in a Wayland session, and GNOME 50 and Plasma 6.8 no longer offer an X11 session (Xwayland stays).
R-UI-2 on Wayland can therefore promise the panels per window and the **Move to** menu now; the
monitor and position of a float only where the compositor offers session management and winit
supports it; and docking by drop once eframe runs on a winit with drag-and-drop.

| Protocol | Phase (since) | Mutter (GNOME) | KWin (Plasma) | wlroots / Sway | Others | winit | eframe 0.38.1 |
|---|---|---|---|---|---|---|---|
| Core `xdg_toplevel` (no position request; `move` needs a pointer-focus serial) | stable | yes | yes | yes | all | 0.30.13: `drag_window`; no position | `StartDrag`; `with_position` "Unsupported" on Wayland |
| `wl_data_device` drag-and-drop | core | yes | yes | yes | all | 0.30.13: none on Wayland; 0.31.0-beta.3+: `start_drag` and `DragEntered`/`DragMoved`/`DragDropped`/`DragLeft` | files only, and not on Wayland (egui #1563 open) |
| `xdg-toplevel-drag-v1` | staging (1.34, 2024-03-20) | 48.0+ (unconditional) | 6.0.0+ | not in wlroots `main` | Jay (per wayland.app); not Smithay, Hyprland, Weston | none, no issue found | none |
| `xdg-session-management-v1` | staging (1.48, 2026-04-01) | 51.0+ on by default; 47 to 50 as `xx-` behind `MUTTER_DEBUG_SESSION_MANAGEMENT_PROTOCOL=1` | 6.7.0+ on by default; 6.4 to 6.6 as `xx-` behind `KWIN_WAYLAND_SUPPORT_XX_SESSION_MANAGER=1` | not in wlroots `main` | Jay, Pila (per wayland.app); not Smithay, Hyprland | issue #4636 open, no pull request | none |
| `xx-session-management-v1` | experimental (1.45, 2025-06-13) | see above | see above | no | none per wayland.app | none | none |
| `xx-zones-v1` (position inside a client zone on a chosen output) | experimental (1.48, 2026-04-01) | no | no | no | none per wayland.app | none | none |
| `xdg-toplevel-tag-v1` (stable name for compositor rules) | staging (1.43, 2025-04-08) | 49+ | 6.4.0+; window rules match it | in wlroots `main`; not Sway 1.11 per wayland.app | Hyprland per wayland.app | none | none |

## Findings

### 1. What core Wayland gives a client

- **No global position.** `xdg-shell` (stable, `xdg_wm_base` version 7) has no request to set or
  read a toplevel's position. winit 0.30.13 states it plainly: `outer_position` and
  `inner_position` "Always returns NotSupportedError", `set_outer_position` is "Unsupported", and
  `WindowEvent::Moved` is unsupported on Wayland (`src/platform_impl/linux/wayland/window/mod.rs`
  returns the error and leaves `set_outer_position` empty). egui 0.38.1 documents `inner_rect`
  and `outer_rect` of `ViewportInfo` as always `None` on Wayland and `with_position` as
  "Unsupported".
- **Interactive move needs pointer focus.** `xdg_toplevel.move` must answer a user action and
  carries its serial. Mutter 48.7 honours it only if the serial matches and the window's own
  surface has pointer focus (`meta_wayland_pointer_can_grab_surface` in
  `meta-wayland-pointer.c`). A float created during a drag that started in another window
  therefore cannot be moved this way: the press belongs to the source window. egui's
  `ViewportCommand::StartDrag` maps to winit's `drag_window`, which sends this request.
- **The monitor is known, not choosable.** winit's Wayland `current_monitor` returns the first
  output the surface has entered, and `MonitorHandle::name` the `wl_output` name; there is no
  primary monitor on Wayland (`output.rs`, winit 0.30.13). egui 0.38.1's `ViewportInfo` carries the
  monitor's size and refresh rate only, not its identity. The one way to pick an output is
  fullscreen: egui 0.38.1 has `ViewportBuilder::with_monitor` and `ViewportCommand::SetMonitor`,
  which put the window in borderless fullscreen on that monitor (`egui-winit` `lib.rs`), not a
  floating panel.
- **Popups are not floats.** `xdg_popup` is "a short-lived, temporary surface" for menus and
  tooltips (`xdg-shell.xml`). winit 0.31.0-beta.3 added `WindowType::Popup` with a positioner, but
  on Wayland the positioner applies only to popups (winit changelog 0.31).
- **`wlr-layer-shell`** places surfaces on an output's layer for panels and docks; wayland.app
  lists it as not implemented by Mutter 51. It is not a window protocol for application panels.

### 2. Placing a window on a chosen monitor

- **`xx-zones-v1`** (experimental, added 2026-02-05, first in wayland-protocols 1.48): a client
  asks for a zone, optionally on a given `wl_output`, and asks for positions of its toplevels
  inside the zone's coordinate space; the compositor may refuse (`position_failed`). It is the
  only merged protocol that would let Spurwerk put a float on monitor 2 at a given place.
  wayland.app lists no compositor that implements it; KWin and Smithay `master` have no code for
  it.
- **Draft proposals:** search results name draft merge requests 247 ("ext-placement",
  output-relative placement) and 249 ("xdg-alignment") in wayland-protocols. Their current status
  could not be read (see "Not reached or uncertain").
- **Compositor rules.** `xdg-toplevel-tag-v1` exists so that the compositor can keep "position,
  size, always on top or user defined rules" for a window across restarts (its description). KWin
  6.8.4's window rules match on the tag (`rules.cpp`), so a Plasma user could pin each panel to a
  screen by a rule. Mutter has no user-facing window rules. winit has no tag support.

### 3. Restoring a float after a restart: `xdg-session-management-v1`

**The protocol** (wayland-protocols `main`, staging, interface version 1):

- The client calls `get_session` with a reason (`launch`, `recover`, `session_restore`) and an
  earlier session ID or none. The compositor answers `created` with a new ID, or `restored`.
- Each toplevel is registered with `add_toplevel` or, before its first commit, `restore_toplevel`
  under a name unique in the session; a restored toplevel gets `restored` before its first
  configure.
- The compositor stores what it chooses and may evict sessions; "Clients must account for missing
  sessions and partial session restoration". `remove` deletes a session's stored data; clients
  that track sessions per desktop may key them by `$XDG_CURRENT_DESKTOP`.
- History: the experimental `xx-session-management-v1` was added on 2025-05-05 (first in 1.45);
  the staging `xdg-session-management-v1` on 2026-03-23 (first in 1.48). Latest release 1.50
  (2026-10-29); `main` at 2026-12-10.

**Compositors:**

| Compositor | Since | State stored | Source |
|---|---|---|---|
| Mutter | First implemented 2024-09-14 (commit `74ce36f3`, in 47.0). At 48.7, 49.4 and 50.1 it is `xx_session_manager_v1`, created only with `MUTTER_DEBUG_SESSION_MANAGEMENT_PROTOCOL=1`. From 51.0 `xdg_session_manager_v1`, always created (commits `10043bf5`, `81875dab`) | Window state (floating, maximised, tiled, fullscreen), floating and tiled rectangles, minimised, workspace; the reason is accepted but not used | `meta-wayland-xdg-session-manager.c`, `meta-wayland-xdg-session-state.c`, `meta-debug-control.c` |
| KWin | 6.4.0 (2025-06-17) `xx_session_manager_v1` behind `KWIN_WAYLAND_SUPPORT_XX_SESSION_MANAGER=1`; 6.7.0 `xdg_session_manager_v1`, always created | Position, output layout ID, size, keep above/below, maximise, fullscreen, minimise, virtual desktops, activities and more; the position is applied only if the output layout ID is unchanged | `wayland_server.cpp`, `wayland/xdgsession_v1.cpp`, `xdgshellwindow.cpp` |
| wlroots, Sway | none on `main` (2026-12-18) | — | wlroots tree |
| Smithay (COSMIC, niri), Hyprland | none on default branches | — | repository trees |
| Jay 1.14.0, Pila 0.5.1 | supported per wayland.app | not checked | wayland.app |

**Clients that use it:**

- **GTK:** 4.21.0 (2025-09-29) implemented `xx-session-management` behind `GDK_DEBUG=session-mgmt`;
  4.23.0 moved to `xdg-session-management-v1`; 4.23.3 deferred the session save and restore
  functionality "to 4.26" and dropped the public API, so GTK 4.24 (2026-09-11) offers none (GTK
  `NEWS` at 4.24.0).
- **Qt:** 6.11.0 (2026-03-23) added `xx-session-management-v1` behind an environment variable,
  exposed through `QSessionManager` and `QWidget::setWindowRole`; 6.12.0 (2026-09-30) uses
  `xdg-session-management-v1` without the guard (qtbase commits `0094c73c`, `318a7dba`).
- **Chromium and Firefox** bind `xdg_session_manager_v1` on their default branches
  (`ui/ozone/platform/wayland/host/xdg_session_manager.cc`; `widget/gtk/nsWaylandDisplay.cpp`);
  the first release of each was not determined.

**Rust stack:** the `wayland-protocols` crate added the binding on 2026-10-09 (`wayland-rs`
commit `b9e6f573`), after its latest release 0.32.13 (2026-06-19), so no released binding exists.
winit issue #4636 (opened 2026-07-19, open, no comments) asks for it; no pull request was found.
egui has no issue for it.

**Spurwerk's floor platforms** (platform table, 03 §4.17): Debian 13 ships Mutter
48.7-0+deb13u1 and KWin 6.3.6; Ubuntu 26.04 Mutter 50.1; Rocky Linux 10's current AppStream Mutter
49.4. None of them creates the protocol by default.

### 4. Dragging a panel onto another of our windows

**Why positions cannot do it.** During a press, the pointer stays with the surface where it was
pressed (an implicit grab), so the other window gets no pointer events until release, and the
source window cannot turn its local coordinates into desktop ones. This matches the spike and the
`wl_data_device.start_drag` text, which requires "an active implicit grab" on the origin.

**Core drag-and-drop** (`wayland.xml`, wayland `main`, latest release 1.26.0): the client starts a
drag with a data source, an origin surface and the press serial; whichever surface is under the
pointer receives `enter`, `motion` with "surface-local" coordinates, and `drop` when the grab ends.
With a null source, these events go "only to the client that initiated the drag". This is how
Spurwerk can learn the target window and the place in it on every compositor.

**`xdg-toplevel-drag-v1`** (staging, added 2024-01-30, first in 1.34): the client attaches a
toplevel to the drag; the compositor moves it with the pointer "as if the client called
xdg_toplevel.move", the attached window does not take part in choosing the drop target, and on
drop it stays where it was released. To dock back, the client unmaps the dragged window.

| Compositor | Since | Source |
|---|---|---|
| Mutter | 48.0 (2025-03-16; commit `66cfbf03` of 2024-11-30); created unconditionally at 48.7 | `meta-wayland-toplevel-drag.c`, `meta-wayland-data-device.c` |
| KWin | 6.0.0 (2024-02-28); created unconditionally | `wayland_server.cpp` at v6.0.0 and v6.8.4 |
| wlroots, Sway | none on `main` | wlroots tree |
| Smithay (COSMIC, niri), Hyprland | none on default branches | repository trees |
| Jay 1.14.0, flakewm 3.0.5 | supported per wayland.app; Weston 15.0.1, Mir 2.26, Wayfire 0.9.0, Labwc 0.20.2 not | wayland.app |

**Clients that use it:**

- **Qt:** `QMainWindowLayout::needsPlatformDrag` is true on Wayland, so a `QDockWidget` drag runs as
  a `QDrag` that carries the window; the Wayland plugin attaches that window with
  `xdg_toplevel_drag_v1` when the compositor offers it (qtbase `qmainwindowlayout.cpp` and
  `qwaylanddatadevice.cpp`; in qtwayland 6.6.3 and 6.7.0, from commit `f61e39ac`).
- **KDDockWidgets:** v2.5.1 forces the native title bar on Wayland, which the compositor uses to
  move the window, and keeps its own title bar for drag-and-drop. `Flag_WaylandToplevelDrag`
  ("EXPERIMENTAL", needs Qt 6.8), which drags the window itself "instead of a pixmap", was added on
  `main` on 2026-11-16 and is not released yet (`src/Config.h`, `src/Config.cpp`).
- **Chromium:** its window drag controller uses Wayland drag-and-drop "to keep track of cursor
  location and surface focus" and moves the window with `xdg-toplevel-drag-v1` or its own
  extension (`wayland_window_drag_controller.h`).
- **GTK 4:** no use of `xdg-toplevel-drag` found in the GTK repository.

**winit and egui:**

- winit 0.30.13 has no `wl_data_device` handling in its Wayland backend (no such module in
  `src/platform_impl/linux/wayland`), so no drag-and-drop of any kind on Wayland; egui issue #1563
  ("File drag and drop not working under wayland", 2022) is open, and issue #8805 offers an
  out-of-tree patch for 0.30.x.
- winit pull request #4571 ("New drag and drop API", merged 2026-07-16) added a `DataTransfer` API:
  `ActiveEventLoop::start_drag` and the events `DragEntered`, `DragMoved` (with position),
  `DragDropped` and `DragLeft`; "receiving and initiating a drag" work on Windows, Wayland and
  macOS, X11 only receives. It is in 0.31.0-beta.3 and later (`winit-wayland/src/data_transfer.rs`
  at beta.5, 2026-12-08); 0.30.13 remains the latest stable release.
- No winit code or issue for `xdg-toplevel-drag` was found. The binding exists in the
  `wayland-protocols` crate 0.32.13 (`xdg::toplevel_drag::v1`).
- eframe 0.38.1 requires winit 0.30.13. The winit 0.31 port is draft pull request #7731 (open,
  last updated 2026-10-22); a second attempt, #8767, was closed. egui's `RawInput` knows only
  hovered and dropped files. Its multi-viewport tracking issue #3556 lists "Support drag-dropping
  items between viewports" as open, and `egui_tiles` issue #30 (docking across viewports) is open.
- Driving these protocols beside winit would need Wayland objects winit does not expose, through
  the raw window handle; creating a connection from a foreign `wl_display` is an `unsafe fn` in
  `wayland-backend` 0.3.17, which the workspace's `unsafe_code = forbid` rules out.

### 5. Running through Xwayland

- **Choosing X11:** winit 0.30.13 uses Wayland whenever `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is
  set (`src/platform_impl/linux/mod.rs`); `EventLoopBuilderExtX11::with_x11` forces X11, and eframe
  0.38.1 passes such a setting through `NativeOptions::event_loop_builder`.
- **Positions:** the spike's exact placement and restore were measured in a GNOME X11 session, not
  under Xwayland in a Wayland session; Xwayland was not tested.
- **Scaling:** winit's X11 scale factor comes from `WINIT_X11_SCALE_FACTOR`, else `Xft.dpi`, else
  the monitor sizes XRandR reports (docs of `Window::scale_factor`). Mutter's experimental feature `xwayland-native-scaling` "lets Xwayland clients use
  their native scaling support" and only works together with `scale-monitor-framebuffer` (schema
  `org.gnome.mutter` at 48.7, default: no experimental features). Without it, Xwayland clients do
  not scale themselves and Mutter scales their windows; that this looks blurred at fractional
  scales is an inference, not tested. KWin's handling was not checked.
- **Flatpak:** `--socket=fallback-x11` gives X11 only "if Wayland is not available"; Flatpak
  recommends it with `--socket=wayland` for apps that support Wayland, and Flathub's linter warns
  on `--socket=x11` together with `--socket=wayland`. A Flatpak built as recommended cannot use
  Xwayland in a Wayland session unless the user overrides its permissions.
- **Desktops:** Mutter 49.alpha.0 disabled its X11 backend by default and dropped X11 session
  restore; 50.alpha dropped the X11 backend (Mutter `NEWS`). KDE announced that Plasma 6.8 is
  "Wayland-exclusive" with X11 apps "fully entrusted to Xwayland" (KDE blog, 2025-11-26); KWin
  6.8.0 was tagged on 2026-10-14 and the separate `kwin-x11` stops at 6.7.6. Xwayland stays on
  both. Of Spurwerk's floor platforms only Debian 13 (GNOME 48) still has a GNOME X11 session.

### 6. Options for Spurwerk

| Option | Restores monitor and position | Drop on another window | Works on | Needs |
|---|---|---|---|---|
| A. Today's stack, native Wayland | No; panels per window yes | No; **Move to** menu | every compositor | nothing new |
| B. `xdg-session-management-v1` | Yes, as the compositor stores it | — | Mutter 51+, KWin 6.7+ | winit support (#4636), eframe on that winit, the session ID stored in the layout file per desktop |
| C. Core drag-and-drop for panel drags | — | Yes, target window and point known | every compositor | eframe on winit 0.31, egui events for non-file drags |
| D. C plus `xdg-toplevel-drag-v1` | — | Yes, with the window following the pointer | Mutter 48+, KWin 6.0+ | winit support (none yet) |
| E. Xwayland as an opt-in | Yes (not tested under Xwayland) | Yes, by position | where Xwayland runs | scaling trade-off on GNOME, X11 permission in the Flatpak |

## Differences from the plan

| Document and section | What it states | What the sources state | Suggested correction |
|---|---|---|---|
| 05 M0, docking spike exit criterion | A panel undocked to a second monitor and the layout restored, under Wayland and X11 | On Wayland no protocol places a window; restoring a position needs `xdg-session-management-v1`, which none of the floor platforms enables and winit does not support | Record the monitor and position part under Wayland as not possible with the M0 stack, not as unverified |
| Design system 12, docking containers, "Purpose" | Panels "can float or move to another screen" | On Wayland the user or the compositor moves a window to another screen; the app cannot | Say that on Wayland the move to another screen is the desktop's, and the app offers **Move to** between its own windows |
| R-UI-2 | Docking layout over one or several monitors, kept per user | On Wayland the window positions are kept by the compositor, if at all | @greluc to decide whether R-UI-2 is met on Wayland by panels per window plus compositor-side restore where available |
| 04 §9.3 | Network destinations only | Session management sends a session ID and window names to the compositor over local IPC | None needed unless local IPC is listed (as with the portals) |
| ADR-0015, R-NF-15 (no leftovers) | Everything the app stores lives in the data root | With session management the compositor keeps the window state in its own storage; `remove` deletes it, but only while the app runs | Decide whether compositor-held window state counts as app data |

## Not reached or uncertain

- **GitLab pages:** gitlab.freedesktop.org and gitlab.gnome.org refused the fetch tool with a
  bot-protection page. wayland-protocols, wayland and wlroots were read through `git`; Mutter and
  GTK through their GitHub mirrors. The draft merge requests 247 and 249 are known only by their
  titles in search results; their status, and any open wlroots merge request for the two
  protocols, were not checked.
- **wayland.app** compositor support (Jay, Pila, flakewm, Hyprland's tag support, Weston, Mir and
  others) was not checked at source; wlroots, Smithay, COSMIC, niri, Hyprland, Mutter and KWin
  were.
- **A release-after-drop heuristic:** after a release over another of our windows, the compositor
  should give that window pointer focus, and winit would report `CursorEntered` there with a
  position. winit issue #3908 reports that order (the second window's `CursorEntered` after the
  release) on Windows and macOS. Whether it arrives reliably on Mutter and KWin, and early enough
  for egui to resolve the drop target with eframe 0.38.1, is untested; the spike could check it.
- **Mutter restore after a monitor change:** KWin skips the stored position when the output
  layout changed; what Mutter 51 does then was not read.
- **Xwayland:** placement, restore and mixed-scale behaviour under Xwayland on GNOME 48 to 51 and
  KWin, and KWin's Xwayland scaling options, were not tested or read.
- **Parented windows:** winit 0.31.0-beta.5 sets `xdg_toplevel.set_parent` for a window created
  with a parent. How Mutter and KWin place and stack a float that has a parent was not checked.
- **Releases:** the first Chromium and Firefox releases with session management, and Mutter 47.0's
  interface name for it, were not determined.
- **Questions for @greluc:** whether R-UI-2 accepts compositor-dependent restore on Wayland;
  whether Xwayland should be an opt-in setting despite its costs; whether the project should
  contribute `xdg-session-management-v1` and `xdg-toplevel-drag-v1` to winit and egui's winit 0.31
  port, or wait.

## Sources

All checked 2026-12-19.

| Title | Publisher | Version / date named | URL |
|---|---|---|---|
| wayland-protocols: `README.md`, `staging/xdg-toplevel-drag`, `staging/xdg-session-management`, `staging/xdg-toplevel-tag`, `experimental/xx-session-management`, `experimental/xx-zones`, `stable/xdg-shell` | freedesktop.org | `main` at `18c75ca1` (2026-12-10); tags 1.34, 1.43, 1.45, 1.48, 1.50 | https://gitlab.freedesktop.org/wayland/wayland-protocols |
| wayland core protocol `protocol/wayland.xml` | freedesktop.org | `main` at `f2ecaa61` (2026-10-27); latest tag 1.26.0 | https://gitlab.freedesktop.org/wayland/wayland |
| wlroots tree | freedesktop.org | `main` at `48ccfd64` (2026-12-18); latest tag 0.20.3 | https://gitlab.freedesktop.org/wlroots/wlroots |
| Wayland Explorer protocol pages (compositor support) | wayland.app | as served | https://wayland.app/protocols/xdg-toplevel-drag-v1 ; https://wayland.app/protocols/xdg-session-management-v1 ; https://wayland.app/protocols/xx-session-management-v1 ; https://wayland.app/protocols/xx-zones-v1 ; https://wayland.app/protocols/xdg-toplevel-tag-v1 ; https://wayland.app/protocols/wlr-layer-shell-unstable-v1 |
| Mutter: `meta-wayland-toplevel-drag.c`, `meta-wayland-data-device.c`, `meta-wayland-xdg-session-manager.c`, `meta-wayland-xdg-session-state.c`, `meta-debug-control.c`, `meta-wayland-pointer.c`, `meta-wayland-seat.c`, `meta-wayland-xdg-shell.c`, `org.gnome.mutter.gschema.xml.in`, `NEWS` | GNOME (GitHub mirror) | tags 47.0, 48.0, 48.7, 49.4, 50.1, 51.0, 51.2 | https://github.com/GNOME/mutter |
| KWin: `wayland_server.cpp`, `wayland/xdgsession_v1.cpp`, `wayland/xdgtopleveldrag_v1.cpp`, `wayland/xdgtopleveltag_v1.cpp`, `xdgshellwindow.cpp`, `rules.cpp` | KDE (GitHub mirror) | v6.0.0, v6.4.0, v6.6.0, v6.7.0, v6.8.4 | https://github.com/KDE/kwin |
| kwin-x11 tags | KDE | latest v6.7.6 | https://github.com/KDE/kwin-x11 |
| Going all-in on a Wayland future | KDE Plasma team | 2025-11-26 | https://blogs.kde.org/2025/11/26/going-all-in-on-a-wayland-future/ |
| Smithay, cosmic-comp, niri, Hyprland, Sway trees | respective projects | default branches | https://github.com/Smithay/smithay ; https://github.com/pop-os/cosmic-comp ; https://github.com/YaLTeR/niri ; https://github.com/hyprwm/Hyprland ; https://github.com/swaywm/sway |
| winit: `src/platform_impl/linux/mod.rs`, `wayland/window/mod.rs`, `wayland/output.rs` | rust-windowing | v0.30.13 | https://github.com/rust-windowing/winit/tree/v0.30.13 |
| winit: `winit-core/src/event.rs`, `winit-core/src/event_loop/mod.rs`, `winit-wayland/src/data_transfer.rs`, changelog `v0.31.md` | rust-windowing | v0.31.0-beta.5 (2026-12-08) | https://github.com/rust-windowing/winit/tree/v0.31.0-beta.5 |
| winit `Window`, `WindowEvent`, `EventLoopBuilderExtX11` | docs.rs | 0.30.13 | https://docs.rs/winit/0.30.13/winit/window/struct.Window.html ; https://docs.rs/winit/0.30.13/winit/event/enum.WindowEvent.html ; https://docs.rs/winit/0.30.13/winit/platform/x11/trait.EventLoopBuilderExtX11.html |
| winit pull request #4571 "New drag and drop API"; issues #4636, #3908 | rust-windowing | merged 2026-07-16; open | https://github.com/rust-windowing/winit/pull/4571 ; https://github.com/rust-windowing/winit/issues/4636 ; https://github.com/rust-windowing/winit/issues/3908 |
| crates.io versions of `winit`, `eframe`, `wayland-protocols` | crates.io | winit 0.30.13 / 0.31.0-beta.5; eframe 0.38.1 (2026-12-15); wayland-protocols 0.32.13 | https://crates.io/api/v1/crates/winit ; https://crates.io/api/v1/crates/eframe ; https://crates.io/api/v1/crates/wayland-protocols |
| egui: workspace `Cargo.toml`, `crates/eframe/Cargo.toml`, `crates/eframe/src/epi.rs`, `crates/egui/src/viewport.rs`, `crates/egui/src/data/input/viewport_info.rs`, `raw_input.rs`, `crates/egui-winit/src/lib.rs` | emilk/egui | 0.38.1 | https://github.com/emilk/egui/tree/0.38.1 |
| egui pull requests #7731, #8767; issues #1563, #3556, #8805 | emilk/egui | as served | https://github.com/emilk/egui/pull/7731 ; https://github.com/emilk/egui/pull/8767 ; https://github.com/emilk/egui/issues/1563 ; https://github.com/emilk/egui/issues/3556 ; https://github.com/emilk/egui/issues/8805 |
| egui_tiles issue #30 "Docking of tiles" | rerun-io | open | https://github.com/rerun-io/egui_tiles/issues/30 |
| wayland-rs: `wayland-protocols/src/xdg.rs`, `CHANGELOG.md` | Smithay | `master`; commit `b9e6f573` (2026-10-09) | https://github.com/Smithay/wayland-rs |
| `wayland_protocols::xdg`; `wayland_backend::sys::client::Backend` | docs.rs | wayland-protocols 0.32.13; wayland-backend 0.3.17 | https://docs.rs/wayland-protocols/0.32.13/wayland_protocols/xdg/index.html ; https://docs.rs/wayland-backend/0.3.17/wayland_backend/sys/client/struct.Backend.html |
| smithay-client-toolkit tree | Smithay | default branch | https://github.com/Smithay/client-toolkit |
| GTK: `gdk/wayland/gdkdisplay-wayland.c`, `gtk/gtkapplication-wayland.c`, `gdk/gdkdebugprivate.h`, `NEWS` | GNOME (GitHub mirror) | 4.22.0, 4.24.0, `main` | https://github.com/GNOME/gtk |
| Migrating from GTK 3.x to GTK 4 | GTK | docs for 4.25.2 | https://docs.gtk.org/gtk4/migrating-3to4.html |
| qtbase: `qwaylanddatadevice.cpp`, `qwaylandsessionmanager.cpp`, `qmainwindowlayout.cpp`, commits `0094c73c`, `318a7dba` | Qt (GitHub mirror) | `dev`; v6.6.3, v6.7.0, v6.8.0, v6.11.0, v6.12.0 | https://github.com/qt/qtbase |
| qtwayland: `src/client/qwaylanddatadevice.cpp`, commit `f61e39ac` | Qt (GitHub mirror) | v6.6.0, v6.6.3, v6.7.0 | https://github.com/qt/qtwayland |
| KDDockWidgets: `src/Config.h`, `src/Config.cpp` | KDAB | `main`; latest release v2.5.1 (2026-10-23) | https://github.com/KDAB/KDDockWidgets |
| Chromium `ui/ozone/platform/wayland/host/` (window drag controller, session manager) | Chromium (GitHub mirror) | default branch | https://github.com/chromium/chromium |
| Firefox `widget/gtk/nsWaylandDisplay.cpp` | Mozilla (GitHub mirror) | default branch | https://github.com/mozilla-firefox/firefox |
| Sandbox permissions | Flatpak | latest | https://docs.flatpak.org/en/latest/sandbox-permissions.html |
| Flathub linter; requirements | Flathub | as served | https://docs.flathub.org/docs/for-app-authors/linter ; https://docs.flathub.org/docs/for-app-authors/requirements |
| Package `mutter`, `kwin-wayland` in trixie | Debian | 48.7-0+deb13u1; 4:6.3.6-1+deb13u1 | https://packages.debian.org/trixie/mutter ; https://packages.debian.org/trixie/kwin-wayland |
| `mutter` source package; series "resolute" (26.04) | Launchpad | 50.1-0ubuntu2.6 | https://launchpad.net/ubuntu/+source/mutter ; https://launchpad.net/ubuntu/resolute |
| Rocky Linux 10 AppStream package directory | Rocky Linux | mutter-49.4-6.el10_3.1 | https://dl.rockylinux.org/pub/rocky/10/AppStream/x86_64/os/Packages/m/ |
| Docking spike results | Spurwerk | branch `spike/docking`, commit `cc2ae158cb7d` | https://github.com/Spurwerk-HQ/Spurwerk/blob/spike/docking/spike/README.md |
