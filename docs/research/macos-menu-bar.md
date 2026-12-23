# macOS menu bar at source

> **Doc type:** Historical record — research findings for
> [macOS menu bar and table widget at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/223).
> Last reviewed: 2026-12-23.

## Question

Which crate, if any, provides the global menu bar on macOS for the app, which runs on eframe and
egui 0.38.1 (wgpu), winit 0.30.13 and AccessKit? On Windows and Linux the menu bar stays inside the
window and is built in `ui-kit`; only macOS needs a native one (design system 10 §4, research part
02 §9 item 4).

## Method

- Read on 2026-12-23: the source of each crate at its release tag or as published on crates.io, the
  crates.io API, the GitHub API, the RustSec advisory database at commit `6c06395c`, and Apple's
  developer documentation.
- Nothing was built or run, and no Mac was available (O-74). Every statement about behaviour is read
  from source or from Apple's documentation. What rests on an inference says so, and what no primary
  source confirms is marked **unverified**.
- Comments in issues are reports of users. They are named as such and not treated as documentation.
- Counts of `unsafe` are occurrences of the word in the source files, comments included.

## Answer

**Take `muda` 0.22.3, for macOS only, with `default-features = false`, behind a small interface of
our own.** It covers every need of the design system except a radio item type, which check items
replace. Its menu-bar API is safe to call, so our crates keep `unsafe_code = forbid`. It uses the
same `objc2` generation that eframe already brings, compiles no C code, and starts neither threads
nor connections on the path read. A module of our own on `objc2-app-kit` would be about 500 lines,
but it cannot be written without `unsafe`.

The crate is the easy part. Five rules decide whether the menu bar is correct, and they would hold
for any NSMenu:

1. Switch winit's default menu off and install ours in eframe's app creator.
2. Use our own items, not the predefined ones, for Quit and for all Edit commands. The predefined
   Edit items find no receiver in winit's view, and the predefined Quit ends the app without asking.
3. Never give a menu item a key bound to the emergency stop (⇧⎋ or what the user bound instead).
   The shortcut editor already refuses a key that is in use; the menu needs the same check.
4. A key equivalent in the menu takes the key press away from egui. Each command has therefore one
   route per press: on macOS the menu, elsewhere the key map in egui.
5. Rebuild the menu when a shortcut is removed, because `muda` cannot clear one.

**Open risks**

- **Emergency stop while a menu is open.** Apple documents that menu tracking consumes events before
  the app dispatches them. ⇧⎋ then probably does not reach egui, against design system 16 §5
  ("in text fields, menus and dialogs"). No crate changes that, since it is a property of NSMenu.
  This needs a decision by @greluc: see [The emergency stop](#the-emergency-stop-and-an-open-menu).
- **UI heartbeat while a menu is open.** The sources indicate that frames continue. If they do not,
  a menu held open for longer than the limit of 3 s (O-45) stops the layout during operation.
- **Quit from the Dock, logout and shutdown** bypass every menu item. winit 0.30.13 gives the app no
  chance to ask, which touches ADR-0011 rule 11 with or without `muda`.
- **Services submenu.** An open report says that it crashes the app (muda#365, seen with 0.19).

**Decided by @greluc on 2026-12-23:** `muda` on macOS, with the limit of an open menu accepted
(option A below), and a quit from the Dock triggers the emergency stop without asking. The
resolution is in [the ticket](https://github.com/Spurwerk-HQ/Spurwerk/issues/223).

## Findings

### Candidates

| Candidate | Version, date | Licence | Verdict |
|---|---|---|---|
| [`muda`](https://crates.io/crates/muda) | 0.22.3, 2026-12-17 | Apache-2.0 OR MIT | **In.** Complete, maintained, safe API for the menu bar |
| [`waterkit-menu`](https://crates.io/crates/waterkit-menu) | 0.4.0, 2026-12-10 | MIT OR Apache-2.0 | Second choice. No global state, but no change of titles, no Help menu, very young |
| Own module on [`objc2-app-kit`](https://crates.io/crates/objc2-app-kit) | 0.3.2, 2025-10-04 | Zlib OR Apache-2.0 OR MIT | Fallback. Needs `unsafe` in our code |
| winit's default menu | 0.30.13, 2026-03-02 | Apache-2.0 | Out. App menu only, English only, Quit calls `terminate:` |
| eframe and egui | 0.38.1, 2026-12-15 | MIT OR Apache-2.0 | Out. No support; [egui#3411](https://github.com/emilk/egui/issues/3411) is open since 2023-09-28 without a pull request |
| [`menubar`](https://crates.io/crates/menubar) | 0.0.2, 2021-11-22 | — | Out. Abandoned, built on an alpha of `objc2` |
| [`muri`](https://crates.io/crates/muri) | 0.14.7 | — | Out. Draws tray and pop-up menus itself; not the NSMenu bar |
| [`egui-desktop`](https://crates.io/crates/egui-desktop), [`egui-macview`](https://crates.io/crates/egui-macview) | 0.2.5, 0.6.11 | — | Out. Drawn in egui and tied to egui 0.33 and 0.37 |
| `leptoskit_plugin_menu`, `ashlar-native`, `frust-shell-macos`, `preset-app-kit` | 0.5.1, 0.2.0, 0.6.10, 0.1.9 | — | Out. The first three wrap an older `muda` for another framework; the fourth is for Tauri |
| [`nativeapi`](https://crates.io/crates/nativeapi) | 0.6.3 | — | Out. Binds a C++ library |
| [`appkit-rs`](https://crates.io/crates/appkit-rs) | 0.2.5, 2026-10-28 | MIT OR Apache-2.0 | Out. A second set of AppKit bindings beside `objc2`, little used |

A dash means that the licence was not examined, because the crate is out for another reason.

### `muda` 0.22.3

Line links are to the tag [`muda-v0.22.3`](https://github.com/tauri-apps/muda/tree/muda-v0.22.3)
(commit `855ec930`).

| Point | Finding |
|---|---|
| Licence | `Apache-2.0 OR MIT`, confirmed in `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE.spdx` and the SPDX lines of the source files. Can be combined with `GPL-3.0-or-later` |
| `rust-version`, edition | 1.92, edition 2021; below our 1.101 |
| Features | Default is `gtk3` (Linux). Others: `gtk4`, `common-controls-v6`, `snapshot`, `serde`. None is needed on macOS, so `default-features = false` |
| Dependencies on macOS | `objc2` 0.6.1, `objc2-app-kit` 0.3, `objc2-foundation` 0.3, `objc2-core-foundation` 0.3, `png` 0.18, `crossbeam-channel` 0.5, `keyboard-types` 0.8, `dpi` 0.1, `thiserror` 2 |
| `build.rs` | 18 lines: prints rerun lines and a warning when both GTK features are on. Compiles and downloads nothing |
| Native code | None compiled; links AppKit through `objc2` |
| Threads, network | None on the macOS path. The only `thread::spawn` is in `snapshot.rs`, behind a feature that stays off |
| `unsafe` | About 48 on the macOS path: 27 in `platform_impl/macos` (`mod.rs` 23, `ns_menu_item.rs` 4), the rest in the shared `items`, `icon.rs` and `context_menu.rs` |
| Calls we need | All safe: `Menu::new`, `append`, `init_for_nsapp`, `set_text`, `set_enabled`, `set_checked`, `set_as_windows_menu_for_nsapp`, `set_as_help_menu_for_nsapp`, `MenuEvent::set_event_handler`. Only context menus on an `NSView` are `unsafe`, and ours are drawn by egui |
| Upkeep | Six releases between 2026-10-07 and 2026-12-17; last push 2026-12-23; not archived; 23 open issues (38 with pull requests); several maintainers of the Tauri project |
| RustSec | No entry for `muda`, `keyboard-types`, `png`, `dpi`, `objc2`, `objc2-app-kit` or `objc2-foundation`. `crossbeam-channel` has three entries, all fixed by 0.5.15; the current version is 0.5.17 |

[muda#445](https://github.com/tauri-apps/muda/issues/445) names RUSTSEC-2026-0486. It concerns
`rustix` 1.1.4, which is not among `muda`'s dependencies on macOS.

**Duplicates.** Two generations of `objc2` are in the tree already, with or without `muda`:

| Crate | `objc2` | `objc2-app-kit` |
|---|---|---|
| winit 0.30.13 | 0.5.2 | 0.2.2 |
| accesskit_macos 0.27.3 | 0.5.1 | 0.2.0 |
| eframe 0.38.1, egui-winit 0.38.1 | 0.6.5 | 0.3.2 |
| `muda` 0.22.3 | 0.6.1 | 0.3 |

`muda` shares the newer generation with eframe and adds no third one. `png` comes with eframe's
`image`, and `dpi` with winit. New are `muda`, `keyboard-types` 0.8.3 (MIT OR Apache-2.0) and
`crossbeam-channel` 0.5.17 with `crossbeam-utils` (MIT OR Apache-2.0; its `build.rs` only sets
`cfg` flags), unless another dependency brings them. The resolved tree was not computed, because
there is no manifest yet.

**Weak points in the source**

- **State of its own is global.** An unbounded channel and the event handler are `static`
  ([`menu_event.rs` L24-L25](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/menu_event.rs#L24-L25)).
  That is state inside a dependency, not in our code. The interface must set the handler exactly
  once: with a handler set, nothing goes into the channel.
- **A shortcut cannot be cleared.** `set_accelerator(None)` changes nothing on macOS
  ([`mod.rs` L329-L353](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/platform_impl/macos/mod.rs#L329-L353)).
  The development branch had no commits after the release on the day of the check.
- **Panics.** Creating a menu off the main thread panics
  ([L123-L125](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/platform_impl/macos/mod.rs#L123-L125)),
  and the click callback holds an `expect` and an `unreachable!`
  ([L847-L871](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/platform_impl/macos/mod.rs#L847-L871)).
- **Click or shortcut** cannot be told apart
  ([muda#393](https://github.com/tauri-apps/muda/issues/393), open).

### `waterkit-menu` 0.4.0

It fits our rules better in one respect: each bar has its own event stream, with no global state.
Its macOS file has 504 lines and 12 occurrences of `unsafe`
([source](https://github.com/water-rs/waterkit/blob/waterkit-menu-v0.4.0/platform/menu/src/sys/macos.rs)).
Against it:

- After construction only `set_enabled` and `set_checked` exist
  ([`lib.rs` L120-L148](https://github.com/water-rs/waterkit/blob/waterkit-menu-v0.4.0/platform/menu/src/lib.rs#L120-L148)).
  A new title for Undo would rebuild the whole bar.
- There is no Help menu, and the titles of standard items such as Services, Hide Others and Show All
  are fixed in English, which R-L10N-1 rules out.
- The first release is of 2026-10-16. One person wrote nearly all of the repository, and
  the crate states no `rust-version`.

### winit and eframe

**winit's default menu.** winit installs an App menu with About, Services, Hide, Hide Others, Show
All and Quit, in English
([`menu.rs` L12-L87](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/menu.rs#L12-L87)).
`EventLoopBuilderExtMacOS::with_default_menu(false)` switches it off
([`platform/macos.rs`](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform/macos.rs)).
An eframe app reaches the builder through `NativeOptions::event_loop_builder`
([`epi.rs` L373-L380](https://github.com/emilk/egui/blob/0.38.1/crates/eframe/src/epi.rs#L373-L380)).

**When to install.** winit sets its default menu in `applicationDidFinishLaunching`, before it sends
the first events, so that an app can replace it
([`app_state.rs` L107-L148](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/app_state.rs#L107-L148)).
eframe creates the app in `resumed`, which is later and on the main thread. The app creator is thus
the right place. `init_for_nsapp` comes first, then the registration of the Window and Help menus,
which look the submenu up in the installed main menu
([`mod.rs` L600-L644](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/platform_impl/macos/mod.rs#L600-L644)).

**How a click reaches a frame.** `muda` calls the handler on the thread that calls the action, which
is the main thread. The handler needs no thread and no global state of ours: it owns the sender of a
channel and a clone of `egui::Context`, sends the ID and calls `request_repaint`. eframe turns that
into a user event through winit's event-loop proxy
([`wgpu_integration.rs` L291-L306](https://github.com/emilk/egui/blob/0.38.1/crates/eframe/src/native/wgpu_integration.rs#L291-L306)).
The next frame drains the channel.

**App menu title.** eframe sets the title of the first menu to the app's title once
([`app_icon.rs` L277-L284](https://github.com/emilk/egui/blob/0.38.1/crates/eframe/src/native/app_icon.rs#L277-L284)).
The first submenu must therefore be the App menu.

### Key equivalents

- **Order.** Apple describes it so: the application object first offers a potential key equivalent to
  the views of the key window (`performKeyEquivalent:`), then to the menu bar. Only a key that nobody
  takes arrives as an ordinary `keyDown:` ([Handling Key Events][apple-keys]).
- **winit does not take part.** Neither winit, accesskit_macos, egui-winit nor eframe implements
  `performKeyEquivalent:` (searched in their sources). The menu therefore gets a matching key first,
  and egui receives no press.
- **No double firing, by this reading.** A press goes to the menu or to egui, not to both. winit does
  forward the release of a key while ⌘ is held
  ([`app.rs` L22-L51](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/app.rs#L22-L51)),
  so egui may see a release without a press. Users report the same: menu shortcuts take priority over
  egui's text fields (comments in egui#3411 and
  [egui#7115](https://github.com/emilk/egui/issues/7115)).
- **Shortcuts without ⌘.** Apple says that the presence of modifier keys makes an event a potential
  key equivalent. Whether an item with a bare letter, Delete or Space takes that key from a text
  field is **unverified**. Until it is checked, such commands show no key equivalent in the menu and
  stay in egui's key map.

**Text fields.** egui-winit builds Cut, Copy and Paste from winit's key events, and egui's text field
reads ⌘Z, ⇧⌘Z and ⌘A as keys. An Edit menu that shows these shortcuts takes them all. The predefined
items of `muda` send `copy:`, `cut:`, `paste:`, `selectAll:`, `undo:` and `redo:` up the responder
chain, and winit's view implements none of them. ⌘C would then do nothing in a text field. With our
own items the route is complete:

| Command | Route from the menu into egui |
|---|---|
| Cut, Copy, Paste | `ViewportCommand::RequestCut`, `RequestCopy`, `RequestPaste` ([`viewport.rs` L1207-L1220](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/viewport.rs#L1207-L1220)); eframe turns them into the same events as the keys |
| Undo, Redo in a text field | A key event for ⌘Z or ⇧⌘Z, added in `App::raw_input_hook` ([`epi.rs` L278-L294](https://github.com/emilk/egui/blob/0.38.1/crates/eframe/src/epi.rs#L278-L294)); the text field reads it ([`builder.rs` L1362-L1399](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/widgets/text_edit/builder.rs#L1362-L1399)) |
| Undo, Redo elsewhere | The command itself |
| Select All | A key event for ⌘A, in the same way |

### The emergency stop and an open menu

**Menu closed.** ⇧⎋ is safe as long as no item carries it. `muda` could assign it, since it maps
Escape to a key equivalent. Rule 3 in the answer therefore needs a check and a test.
A key equivalent that nobody recognises goes on to the first responder as `keyDown:`
([Handling Key Events][apple-keys]).

**Menu open, keys.** Apple states for local event monitors that they are not called for events
consumed by nested loops such as "control tracking, menu tracking, or window dragging", and that only
events going through `sendEvent:` are passed on
([addLocalMonitorForEvents][apple-monitor]). winit receives its keys through the same dispatch. It
follows that a key pressed in an open menu most probably reaches neither winit nor egui; Escape
would only close the menu, and a second ⇧⎋ would be needed. A local event monitor is no way around
it. That this holds for ⇧⎋ is an inference, **unverified**.

**Menu open, frames.** The sources indicate that the app keeps running:

- Apple: menu tracking runs in `NSEventTrackingRunLoopMode` ([Views in Menu Items][apple-views]),
  and Cocoa's common modes include that mode by default ([Run Loops][apple-runloop]).
- winit adds its observers, its wake-up timer and its proxy source in the common modes
  ([`observer.rs` L115-L133 and L270](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/observer.rs#L115-L133)).
- Redraws, user events and `AboutToWait` run from there unless a winit handler is active
  ([`app_state.rs` L369-L412](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/app_state.rs#L369-L412)).
  A click in the menu bar starts outside a handler.
- Events that winit queues while a handler is active wait for the default mode
  ([L168-L202](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/observer.rs#L168-L202)),
  thus until the menu closes.

Drawing, status and heartbeat should therefore continue. Whether they really do is **unverified**.

**Options for the decision**

| Option | Effect | Open |
|---|---|---|
| A. Accept and state the limit | On macOS a first ⇧⎋ closes an open menu, a second one stops. Stop devices do not depend on the menu | Contradicts design system 16 §5 (it must work in menus and never cancel anything first), so that text and the user guide's statement of limits change |
| B. Read the key state in each frame while a menu is open | `CGEventSource::key_state` in `objc2-core-graphics` 0.3.2 is a safe function that returns whether a key is down | Whether frames continue, whether macOS asks for a permission, and how short a press is missed. A read once per frame is weaker than an event |
| C. Menu bar in the window on macOS too | egui keeps every key; ⇧⎋ behaves as on the other platforms | Gives up the platform's convention and a decision of the design system |

This research recommends A until a Mac is available, then a test of B. The choice belongs to
@greluc, because it touches the emergency stop.

### Quit

The predefined Quit sends `terminate:`. Apple asks the app delegate through
`applicationShouldTerminate:` whether the app may end ([documentation][apple-terminate]), but winit's
delegate does not implement it
([`app_state.rs` L69-L72, L166-L172](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/app_state.rs#L69-L72)).
ADR-0011 rule 11 wants the question "Stop and quit" or "Cancel". An item of our own with ⌘Q asks it.
Quit from the Dock, logout and shutdown still go past it
([winit#4925](https://github.com/rust-windowing/winit/issues/4925), open;
[pull request 4692](https://github.com/rust-windowing/winit/pull/4692), open, for the 0.30 branch).
For logout and shutdown the rule wants a stop without a question, which has to hang on winit's exit
event. For the Dock there is no way to ask with winit 0.30.13.

### Needs of the design system

| Need | `muda` 0.22.3 on macOS |
|---|---|
| Check items | `CheckMenuItem`. A click toggles the state before the event is sent, so the app sets the state again from its model |
| Radio items | No type of its own ([muda#260](https://github.com/tauri-apps/muda/issues/260), open). A group of check items with `set_checked`, which shows a check mark. The mixed state is not offered |
| Submenus, separators | Yes |
| Disabled items, kept visible | `set_enabled`. `muda` turns the automatic enabling of NSMenu off, so the app alone decides |
| Titles at run time (Undo names the action, change of language) | `set_text` on items and submenus ([`mod.rs` L278-L290](https://github.com/tauri-apps/muda/blob/muda-v0.22.3/src/platform_impl/macos/mod.rs#L278-L290)). `&` marks an access key and is written `&&` in a title |
| Shortcuts at run time | `set_accelerator` changes one but cannot remove it; removing needs a new item |
| App menu | Predefined About, Services, Hide, Hide Others and Show All, each with a text of ours. "Settings…" is an ordinary item with ⌘, and Quit an item of ours |
| Window and Help menu | `set_as_windows_menu_for_nsapp`, `set_as_help_menu_for_nsapp`. AppKit adds a search to the Help menu ([helpMenu][apple-help]) |
| Full screen | Predefined item, `toggleFullScreen:` with ⌃⌘F, default text "Toggle Full Screen". `muda` does not switch the title between "Enter" and "Exit"; the app does it with `set_text`. Whether AppKit changes it as well is **unverified** |
| VoiceOver | Apple: AppKit controls and views come with built-in accessibility by default ([Accessibility for AppKit][apple-a11y]). Apple's accessibility model describes a screen reader reading the menu bar's children by their titles ([OS X Accessibility Model][apple-axmodel]). A label that differs from the title cannot be set ([muda#356](https://github.com/tauri-apps/muda/issues/356), open) |

The window tiling items of newer macOS versions are missing from the predefined set
([muda#262](https://github.com/tauri-apps/muda/issues/262), open). Whether AppKit adds them to a
registered Window menu by itself is **unverified**.

### A module of our own

**Size.** `waterkit-menu` needs 504 lines for a smaller set of functions than ours, and `muda` 1,218
lines in `platform_impl/macos` with icons and context menus. About 500 to 600 lines with tests kept
apart is a fair estimate.

**`unsafe`.** Most calls are safe in `objc2-app-kit` 0.3.2: `setTitle`, `setState`, `setEnabled`,
`setKeyEquivalent`, `addItem`, `setMainMenu`, `setWindowsMenu`, `setHelpMenu`, `setServicesMenu`. A
working item still needs `setTarget`, `setAction` or `initWithTitle_action_keyEquivalent`, all
`unsafe` (`src/generated/NSMenuItem.rs` L87, L358, L371), and an Objective-C class for the callback.
A dozen places would be enough, but `forbid` cannot be lifted for a single place. It would need a
crate of its own with its own lint setting, an exception and an ADR.

**Verdict.** It would give us clearing of shortcuts, events without global state and no panics. That
does not outweigh owning `unsafe` code for AppKit that nobody can test without a Mac. It stays the
fallback, and the interface of our own keeps the exchange small.

### Place in the architecture and register

- **Interface.** A description of the menu (IDs, titles from Fluent, state, shortcut) goes in, and
  command IDs come out. The in-window menu bar of `ui-kit` reads the same description, so that the
  test "every command of the key map is in a menu" runs without a Mac. Which crate holds the macOS
  implementation is a decision for 04; it must run on the main thread.
- **Native-code register (04 §11).** `muda` compiles no native code and reaches AppKit through
  `objc2`, like eframe. It falls under the row "System bindings of the UI and platform stack", as
  `async-hid`, `nusb` and `serialport` do, and needs no row of its own. The row lists its crates by
  name, so `muda` is added there, which needs @greluc's approval.

## Not verifiable without a Mac

All of this waits for O-74:

1. Whether ⇧⎋, or any key, reaches winit while a menu is open, and whether Escape alone closes it.
2. Whether frames, status and the UI heartbeat continue while a menu is open for longer than 3 s,
   also when the menu is opened by keyboard, by VoiceOver or by holding the mouse button.
3. Whether each shortcut fires once, in the main window, in floating panel windows and in full
   screen, and what ⌘C, ⌘V, ⌘X, ⌘A and ⌘Z do in text fields with our own Edit items.
4. Whether a disabled item swallows its shortcut or passes it on to egui.
5. Whether items without ⌘ (a letter, Delete, Space, function keys) take keys from text fields.
6. Whether the Services submenu crashes with 0.22.3 (muda#365).
7. What AppKit adds to the registered Window and Help menus, and whether the search in the Help menu
   finds our items.
8. What VoiceOver says for titles, check marks, disabled items and shortcuts, and after a change of a
   title.
9. The change of language at run time, including the title of the App menu.
10. Shortcuts while an input method composes text, and on keyboard layouts other than US.
11. Quit from the Dock, logout and shutdown: whether winit's exit event arrives in time for the
    emergency stop.
12. Whether reading the key state (option B) works and whether macOS asks for a permission.
13. The full screen item: its title and state after a change.

## Sources

All checked on 2026-12-23.

| Source | Version or date |
|---|---|
| [tauri-apps/muda](https://github.com/tauri-apps/muda/tree/muda-v0.22.3): source, licence files, changelog | tag `muda-v0.22.3`, 2026-12-17 |
| muda issues [260](https://github.com/tauri-apps/muda/issues/260), [262](https://github.com/tauri-apps/muda/issues/262), [356](https://github.com/tauri-apps/muda/issues/356), [365](https://github.com/tauri-apps/muda/issues/365), [393](https://github.com/tauri-apps/muda/issues/393), [445](https://github.com/tauri-apps/muda/issues/445) | open |
| [water-rs/waterkit, `platform/menu`](https://github.com/water-rs/waterkit/tree/waterkit-menu-v0.4.0/platform/menu) | tag `waterkit-menu-v0.4.0`, 2026-12-10 |
| [rust-windowing/winit](https://github.com/rust-windowing/winit/tree/v0.30.13) | tag `v0.30.13`, 2026-03-02 |
| winit [issue 4925](https://github.com/rust-windowing/winit/issues/4925), [pull request 4692](https://github.com/rust-windowing/winit/pull/4692) | open, 2026-12-18 and 2026-09-14 |
| [emilk/egui](https://github.com/emilk/egui/tree/0.38.1): eframe, egui, egui-winit | tag `0.38.1`, 2026-12-15 |
| egui issues [3411](https://github.com/emilk/egui/issues/3411), [7115](https://github.com/emilk/egui/issues/7115) | open |
| [accesskit_macos](https://crates.io/crates/accesskit_macos/0.27.3) | 0.27.3, 2026-12-06 |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.3.2), [objc2-core-graphics](https://crates.io/crates/objc2-core-graphics/0.3.2) | 0.3.2 |
| [keyboard-types](https://crates.io/crates/keyboard-types/0.8.3), [crossbeam-channel](https://crates.io/crates/crossbeam-channel/0.5.17) | 0.8.3, 2025-10-02; 0.5.17, 2026-09-05 |
| [crates.io](https://crates.io/) API: versions, dates and dependencies of all candidates | 2026-12-23 |
| [RustSec advisory database](https://github.com/rustsec/advisory-db/tree/6c06395c4661f1b5e775137d274fe4a5b7bab578) | commit of 2026-12-23 |
| Apple, [Handling Key Events][apple-keys] | archive, undated |
| Apple, [Views in Menu Items][apple-views] | archive, undated |
| Apple, [Run Loops][apple-runloop] | archive, undated |
| Apple, [OS X Accessibility Model][apple-axmodel] | archive, undated |
| Apple, [Accessibility for AppKit][apple-a11y] | current page |
| Apple, [addLocalMonitorForEvents][apple-monitor] | current page |
| Apple, [applicationShouldTerminate][apple-terminate] | current page |
| Apple, [helpMenu][apple-help] | current page |

[apple-keys]: https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/HandlingKeyEvents/HandlingKeyEvents.html
[apple-views]: https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/MenuList/Articles/ViewsInMenuItems.html
[apple-runloop]: https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/RunLoopManagement/RunLoopManagement.html
[apple-axmodel]: https://developer.apple.com/library/archive/documentation/Accessibility/Conceptual/AccessibilityMacOSX/OSXAXmodel.html
[apple-a11y]: https://developer.apple.com/documentation/appkit/accessibility-for-appkit
[apple-monitor]: https://developer.apple.com/documentation/appkit/nsevent/addlocalmonitorforevents(matching:handler:)
[apple-terminate]: https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminate(_:)
[apple-help]: https://developer.apple.com/documentation/appkit/nsapplication/helpmenu
