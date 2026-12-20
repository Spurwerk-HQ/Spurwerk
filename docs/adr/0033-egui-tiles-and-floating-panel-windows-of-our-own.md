# ADR-0033 — `egui_tiles` for the docking layout, floating panel windows of our own

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, together with ADR-0001 (O-7); the choices were
  made on 2026-12-19 (O-16). Rule 7 applies until ADR-0040 (Proposed, O-89 decided on
  2026-12-20) is accepted, which supersedes it and adds to rule 6
- **Date:** 2026-12-19
- **Deciders:** @greluc
- **Related:** R-UI-1, R-UI-2, R-UI-3, R-NF-16 · O-7, O-16, O-74, O-88, O-89 · ADR-0001 ·
  ADR-0012 · ADR-0015 · [04](../plan/04-architecture.md) §2, §7.1, §10 · design system
  [12](../design/system/12-components-containers.md) §1,
  [16](../design/system/16-safety-controls.md) §2 · [05](../plan/05-roadmap.md) M0a

## Context

R-UI-2 asks for a docking layout over one or several monitors, kept per user. The design system
lets a docked panel float or move to another screen, with "Move to…" and "Float" in the panel's
menu as the keyboard way to docking (12 §1), and every floating panel window carries the safety
controls and the emergency-stop shortcut (16 §2). The window layout is part of the settings, TOML
in the data root ([04](../plan/04-architecture.md) §2), and an update takes over every part of
the data root through forward-only migrations tested from every released version (R-NF-16,
ADR-0015 rule 5).

O-16 left two candidates for egui 0.38: `egui_dock` 0.23.0 and `egui_tiles` 0.19.0, both still
the latest stable versions on crates.io on 2026-12-19. The
[docking spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/35) (branch `spike/docking`, never
merged) built one app with eframe 0.38.1 twice, once with each crate behind the same small trait,
and ran it on 2026-12-18 and 2026-12-19 on Windows 11 on the reference desktop with two monitors
(03 §4.17), and under GNOME 48.7 on X11 and on Wayland in the Debian 13 test virtual machine with
a second display:

- **Neither crate opens a native window.** `egui_dock` floats a tab as an egui window inside the
  host window; `egui_tiles` does not float at all. Undocking to another monitor was the spike's
  own code on eframe's immediate viewports, the same for both crates, and both behaved alike.
- **Windows and X11:** a tab dragged out of its window opens a native window at the release
  point, also on the second monitor; Shift+Escape there stops; a tab released over another of
  the app's windows docks into it; after a restart every window comes back exactly where it was,
  for example at (1799, 399) on the second display under X11.
- **Wayland:** the app learns no window position, and a requested position is ignored. GNOME
  places each new window itself, centred on the pointer's monitor; a tab released over another
  of the app's windows cannot be matched to it; after a restart the panels come back in their
  windows, but a floating window opens on the primary monitor.
- **Release outside the window:** X11 and Wayland deliver the release together with the
  pointer's leave in one frame. egui then clears `latest_pos` but keeps `interact_pos`, which
  holds the release point.
- **macOS:** not verified, no Mac available (O-74).

| | `egui_dock` 0.23.0 | `egui_tiles` 0.19.0 |
|---|---|---|
| Authors and repository | lain-dono, Adam Gąsior; `anhosh/egui_dock` | Emil Ernerfeldt (egui's author), rerun.io; `rerun-io/egui_crates` |
| Licence | MIT | MIT OR Apache-2.0 |
| Floating | Egui windows inside the host window, the tab menu entry "Eject" | None |
| A tab released outside the window | Ignored | Docked at the nearest place inside |
| Size of `src/` | 7,379 lines | 4,683 lines |
| Lines with `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` or `unreachable!` | 92, two of them `todo!` in the drag code | 31 |
| `forbid(unsafe_code)` | Yes | Yes |

## Decision

We will:

1. **Use `egui_tiles` for the docking layout** of every window, its version moving in step with
   egui (ADR-0001).
2. **Make floating panel windows ourselves:** `ui` shows each floating group of panels as a
   native eframe viewport with an `egui_tiles` tree of its own. A panel floats through "Float" in
   its menu, or when its header is dragged out of its window and released outside it; the window
   opens at the release point where the platform reports positions, and where the compositor
   puts it elsewhere.
3. **Dock back through the menu, a drop or closing:** "Move to…" moves a panel to another window;
   a header released over another of the app's windows docks the panel as a tab of that window's
   first group, without a preview; closing a floating window docks its panels back into the main
   window, and a floating window left without panels closes. Inside a window `egui_tiles` places
   a panel with its own drag and preview.
4. **Read the drop as the spike did:** the panel being dragged is found with `Tree::dragged_id`
   and taken out of its tree before the tree is drawn, and a release outside the window is read
   from `interact_pos`, not `latest_pos`.
5. **Give every floating window the safety controls** and the emergency-stop shortcut (design
   system 16 §2), and a title that names its panels and the Project.
6. **Keep the layout in a model of our own:** panels by their stable ID, groups with their active
   tab, splits with their shares, and per window its outer position where the platform reports
   it, its inner size and its scale. It is stored with the settings
   ([04](../plan/04-architecture.md) §2) under their schema version and migrated with them
   (R-NF-16, ADR-0015 rule 5); `ui` builds the `egui_tiles` trees from it and reads them back.
   The crate's own serialised form is never stored.
7. **Under Wayland, let the compositor place floating windows** and restore the panels of each
   window without its position; "Move to…" is the way to move a panel between windows there, and
   the user guide names the limit. No stable or staging Wayland protocol places a window, and the
   winit release eframe 0.38.1 uses has neither drag-and-drop nor session management there
   (O-88); what R-UI-2 promises under Wayland beyond this rule is O-89.

## Consequences

- Floating windows, the drop between windows and the layout model are our own code in `ui`, with
  tests, but they do not depend on the crate: a later change of crate keeps the users' layouts, and
  a crate update needs a migration only when our own model changes.
- `egui_tiles` is the smaller crate with fewer panic sites; they are read like every dependency's
  in the M0 crate check (05 M0a), and its version follows egui.
- A panel dropped on another window lands in its first group; placing it elsewhere there takes a
  second drag inside that window.
- On Wayland there is no drop onto another window and no restore to a monitor with eframe
  0.38.1. The research ticket
  [Wayland window placement and session restore for floating panels (O-16)](https://github.com/Spurwerk-HQ/Spurwerk/issues/135)
  found that a drop needs drag-and-drop, which winit brings with 0.31, and a restore needs
  `xdg-session-management-v1`, which Mutter 51 and KWin 6.7 offer and winit does not support yet
  (O-88). The ticket
  [What R-UI-2 promises for floating panels under Wayland (O-89)](https://github.com/Spurwerk-HQ/Spurwerk/issues/137)
  decides what 1.0 promises there.
- The spike read each window's position from its last frame. Whether a window the system moved
  without a repaint reports an old position was not tested, so `ui` repaints every window before
  it saves the layout.
- The docking check of the design system (12 §1) runs on Windows, X11 and Wayland, and on macOS
  once a Mac is available (O-74).

## Alternatives considered

- **`egui_dock`** — more built in (floating egui windows, a tab menu, translations of its own
  texts), but its floating stays inside the main window, which R-UI-2 does not ask for, and had to
  be turned into native windows anyway; three times the panic sites, two `todo!` among them in
  the drag code.
- **Floating inside the main window only** — reaches no second monitor (R-UI-2).
- **Storing the crate's serialised form** — less code, but a crate update that changes it would
  need migrations of a format we do not own, or would drop the user's layout against R-NF-16;
  rejected by @greluc on 2026-12-19.
- **A drop preview across windows** — neither crate offers one, and it would be much more code of
  our own; the first group is the drop target instead (@greluc, 2026-12-19).
- **Running as an X11 client under XWayland** to learn positions on Wayland — brings positions
  back, but GNOME then scales XWayland windows itself unless an experimental Mutter feature is
  on, and a Flatpak built as Flatpak recommends gets no X11 access in a Wayland session (O-88);
  whether it becomes a setting the user opts into is O-89.
