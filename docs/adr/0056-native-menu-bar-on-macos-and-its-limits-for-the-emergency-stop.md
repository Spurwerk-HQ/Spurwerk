# ADR-0056 — The native menu bar on macOS with `muda`, and its limits for the emergency stop

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc; supersedes, on macOS only, ADR-0011 rules 1 and 6
  while a menu of the menu bar is open (rule 5) and the question of ADR-0011 rule 11 for a quit
  that winit does not let the app ask about (rule 6)
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** R-SAFE-8, R-SAFE-10, R-SAFE-11, R-SAFE-13 · R-UI-3, R-UI-21, R-UI-23 · R-L10N-1 ·
  O-36, O-37, O-45, O-74 · ADR-0001 · ADR-0011 · ADR-0012 ·
  [04](../plan/04-architecture.md) §3.3, §3.5, §10, §11 ·
  [design system 10](../design/system/10-components-actions.md) §4 ·
  [design system 16](../design/system/16-safety-controls.md) §2, §5, §8

## Context

The design system puts every command into a menu bar: in the window on Windows and Linux, and in the
global menu bar on macOS, as Apple's guidelines ask (R-UI-21). It left the crate for macOS open. egui
0.38.1 and eframe 0.38.1 have no native menu bar, and winit's default menu is an App menu in English
whose Quit ends the app without asking.

Read at the source on 2026-12-23
([research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/menu-bar-table-223/docs/research/macos-menu-bar.md)),
with nothing built and no Mac at hand (O-74):

- **`muda` 0.22.3** (Apache-2.0 OR MIT) wraps AppKit's menus through the generation of `objc2` that
  eframe brings already. Its calls for a menu bar are safe, it compiles no native code, and it
  starts no thread and opens no connection on macOS. It cannot remove a shortcut from an item.
- **Keys go to the menu first.** AppKit offers a key press with a modifier to the views of the key
  window and then to the menu bar; winit's view takes no part in that. A shortcut shown in the menu
  therefore never reaches egui.
- **An open menu keeps the keys.** Apple's documentation of event monitors says that menu tracking
  consumes events before the app dispatches them, and winit takes its keys from that dispatch. So
  the emergency-stop shortcut most probably does not reach the app while a menu is open. This is an
  inference, not yet seen on a Mac. It holds for every native menu, whichever crate makes it.
- **An open menu lies above the app's windows.** It can cover the on-screen control, and a click
  outside an open menu may do no more than close it.
- **Quit past the app.** winit 0.30.13 does not let the app answer AppKit's question whether it may
  terminate ([rust-windowing/winit#4925](https://github.com/rust-windowing/winit/issues/4925)). A
  quit from the Dock therefore gives the app no chance to ask, with or without `muda`.

ADR-0011 rules 1 and 6 allow no exception, so the global menu bar needs a decision of its own.

## Decision

1. **`muda` on macOS only.** The app takes `muda` 0.22.3 without default features as a dependency of
   the macOS build. On Windows and Linux the menu bar stays in the window, built in `ui-kit`.
2. **One description, two menu bars.** `ports-platform` gets a port for the native menu bar. It takes
   a description of the menus (command IDs, texts from the Fluent catalogues, enabled and checked
   states, shortcuts) and reports the chosen command ID through a callback that `app` passes in.
   `platform-native` implements it with `muda` on the main thread; no type of `muda` crosses the
   crate boundary. `ui-kit` draws the menu bar in the window from the same description, so the test
   that every command of the key map is in a menu runs on every platform.
3. **Contents.**
   - winit's default menu is switched off, and the app installs its own when eframe creates it, the
     App menu first.
   - Quit and all commands of the Edit menu are items of our own. The predefined ones end the app
     without the question of ADR-0011 rule 11, or find no receiver in winit's view.
   - The App menu leaves out Services until a Mac shows that its crash
     ([tauri-apps/muda#365](https://github.com/tauri-apps/muda/issues/365)) is gone.
   - Radio items are check items whose group the app keeps. Removing a shortcut rebuilds the item.
4. **Shortcuts.** On macOS a shortcut shown in the menu triggers its command through the menu alone,
   elsewhere through the key map. No menu item ever carries a key bound to the emergency stop; the
   description refuses it, and a test proves it.
5. **The limit of an open menu.** While a menu of the macOS menu bar is open, the emergency-stop
   shortcut and the on-screen control may first only close that menu, and the next press then
   triggers the stop.
   - This is the only exception to ADR-0011 rules 1 and 6. It covers these two inputs, on macOS, for
     as long as the menu is open. Stop devices, handheld throttles, the stops that hardware reports,
     the watchdogs and every other input work as before, and nothing in the path behind the inputs
     changes.
   - Context menus and all other menus are drawn by egui on macOS too, so the limit does not reach
     them.
   - The UI watchdog keeps its limit of 3 s (O-45). If an open menu holds up the UI thread for
     longer during operation, the layout stops, which is the safe failure.
   - The user guide and the release notes for macOS state the limit and advise to press the shortcut
     again until the app shows the stop, and to keep a stop device within reach.
   - The exception ends, by a new ADR, once a check on a Mac shows that the inputs work with a menu
     open, or that a way around it does.
6. **Quitting where the app cannot ask.** On macOS a quit that does not come through the app's own
   command, such as one from the Dock, triggers the emergency stop without asking under the
   conditions of ADR-0011 rule 11, as a logoff or shutdown does. This ends once winit lets the app
   answer; then such a quit asks too.
7. **Checks on a Mac** (O-74): the stop inputs and the UI heartbeat with a menu open; whether winit's
   exit event leaves the stop enough time; each shortcut fires once, in text fields and floating
   windows too; the Services menu; what VoiceOver reads. Release 1.0 does not wait for them.

## Consequences

- The macOS app has the menu bar its users expect, and VoiceOver meets a native one.
- On macOS the emergency stop can need a second press. R-SAFE-8, R-SAFE-10 and the design system
  state it, and it weighs more there because no Mac has confirmed how an open menu behaves.
- A quit from the Dock stops a running layout at once, also when it was a slip.
- The Mac checks of O-74 grow, and the shortcut handling of macOS stays unproven until then.
- One more dependency with `unsafe` code of its own, about 48 places on the macOS path, and with an
  event handler that is global inside the crate; `platform-native` sets it once.
- `muda` falls under the system-bindings row of 04 §11 and needs no row of its own.

## Alternatives considered

- **The menu bar in the window on macOS too, until a Mac proves the native one** — keeps ADR-0011
  without exception, but leaves Apple's convention; @greluc chose the native menu bar with its limit.
- **`muda`, but no macOS release before the check on a Mac** — keeps ADR-0011 too, but makes the
  macOS version of 1.0 wait for a Mac, against O-74.
- **Reading the state of the keys in every frame while a menu is open** — a safe call for it exists,
  but it can miss a short press, may need a permission of macOS and cannot be tried without a Mac.
  It is the first way around the limit to check there.
- **A module of our own on `objc2-app-kit`** — about 500 to 600 lines (estimate) that could remove a
  shortcut, but needs `unsafe` in our code, which the workspace forbids.
- **`waterkit-menu` 0.4.0** — no global state, but it cannot change a title, has no Help menu and
  fixed English texts.
- **winit's default menu** — English only, and its Quit ends the app without the stop's question.
- **Leaving the quit from the Dock open until a Mac is there** — the trains would drive on with
  nothing watching them.
