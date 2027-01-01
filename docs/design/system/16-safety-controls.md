# Safety controls

> **Doc type:** Living spec — version 1b. Last reviewed: 2027-01-01.

The reserved controls that act on the whole layout: the emergency stop, track power, the notice
band that reports a stop, and the label that says whether a view drives real hardware. ADR-0011
governs the path behind the emergency stop; this file governs what the user sees and does. The
tables follow [08](08-component-format.md) §1. Sources: R-SAFE-2 to R-SAFE-4, R-SAFE-8 to
R-SAFE-10 and R-SAFE-13, ADR-0011 rules 4 to 6 and 11, O-80, the
[synthesis](../research/05-synthesis.md) §2.10, and parts 01 §8, 02 §7 and §8 and 04 §2.6 and §6
of the research.

In System contrast, follow the [local background rule](03-colour-and-themes.md) §3. Test
custom mid-grey as well as the four Windows presets. On `#7F7F7F` both available stop reds
fall below 3:1. Protect just the affected safety drawing. Keep its position, target, focus,
accessible name and activation on press unchanged.

## 1. Decisions

| Question | Decision, 2026-12-09 (@greluc) |
|---|---|
| Symbol of the emergency stop | An octagon outline with a horizontal bar, a symbol of our own |
| Track power | The power symbol with a label that states the state; "off" adds the warning symbol |
| Place | The trailing end of the toolbar in every window: track power, then the emergency stop |
| Release | One activation of "Release emergency stop" in the notice band; the control itself never releases |
| Shortcut | Shift+Escape on every platform, and Pause on keyboards that have the key |
| Real hardware or virtual layout | A label with a symbol in the header of every operation view and in the status bar |

## 2. Place and size

- Every window that shows or controls operation carries both controls at the trailing end of its
  toolbar (the right end in left-to-right languages): the main window, every undocked panel and
  every throttle window. Track power comes first, the emergency stop last.
- The toolbar row is `size.safety-min` high plus `space.1` above and below, so that both controls
  meet their minimum. They stand `space.4` apart from each other and from the other tools, and the
  menu bar or the title bar always lies between them and the window's own caption buttons.
- The emergency stop is at least three times `size.safety-min` wide and grows with its label;
  track power is as wide as its longest state label.
- Both are drawn in a layer above every dialog, menu, popover and tooltip (ADR-0011 rule 6). A
  modal dialog blocks the rest of the window, never these two controls, and makes way for them and
  for the band of §6: where it would reach them in the middle of the window, it moves below them and
  scrolls what it holds. Where fewer than five times `size.safety-min` are left below them, as at a
  high scale in the smallest window, it takes the whole height, its title and description scroll
  with the rest, and what it holds begins below them. Its buttons scroll too where their rows would
  leave less than one `size.control` for the rest. A menu or popover that
  would overlap them opens beside them. The one exception is an open menu of the macOS menu bar,
  which AppKit draws above every window (ADR-0056 rule 5).
- A dialog of the platform, such as the one for files, takes the keys and may lock the window below it.
  While a command station is connected none opens: a dialog of ours asks in its place
  ([13](13-patterns.md) §13).
- They never scroll away, collapse into an overflow menu or hide. In a narrow window the other
  tools overflow first; below the width both need, track power shows its symbol and the state word
  only, and the emergency stop keeps its full size. Where even that does not fit, as at a high scale
  in the smallest window, the emergency stop goes below track power.

At the largest text settings, if a full row or two full rows would hide a safety
control, show translated short labels at the requested text size. Keep the complete
names and state for assistive technology. Measure the longest state before layout so
a change of state never moves a target. Wrap only at a deliberate break where the
short labels still do not fit. Allow the height to grow with the text. Where a label of a
language pack is wider than the whole row, cut it with an ellipsis, because both controls
always stay in the window; the accessible name keeps it whole. The minimum
stop width is three times the 48 dip target floor, with room for its reserved symbol,
label and padding. Keep the safety gap and the independent activation on press.
Exercise both languages at 400 × 300 dip with 225 % and 300 % text (O-103).

## 3. Emergency-stop control

| Field | Content |
|---|---|
| Purpose | Triggers the emergency stop of ADR-0011 for the whole layout. Not the stop of one locomotive ([15](15-control-panel-and-throttle.md) §5) |
| Anatomy | Container, symbol, label, triggered outline |
| Variants | One. No theme, language pack, setting or extension adds, removes, hides or restyles it ([02](02-design-tokens.md) §7) |
| Sizes | Height at least `size.safety-min`; symbol `size.icon-large`; label `type.safety` |
| States | Idle: fill `safety.stop-fill`, symbol and label `safety.stop-on-fill`. Hover: a 1 dip inner line in `safety.stop-on-fill`. Focused: the focus ring outside the control. Triggered: label "Emergency stop active" and a 3 dip inner outline in `safety.stop-on-fill`; the control stays red and operable. It is never disabled or busy, also when no command station is connected |
| Component tokens | `component.stop.fill-rest` → `safety.stop-fill`; `component.stop.label-rest` → `safety.stop-on-fill`; `component.stop.outline-hover` and `component.stop.outline-triggered` → `safety.stop-on-fill` |
| Keyboard | The shortcut of §5 from anywhere in the app. With focus on the control, Space or Enter triggers on key down |
| Pointer and touch | Fires on press: pointer down or touch start, which WCAG 2.2 SC 2.5.2 allows where that is essential (O-80). No drag, long press or second click is needed; a further press triggers again and changes nothing. A press counts also when its release comes in the same frame, and every finger counts on its own |
| Accessibility | Role `Button`; name "Emergency stop", then "Emergency stop active" while triggered; its shortcuts as the keyboard-shortcut property; action `Click` triggers it |
| Announcements | Assertive on trigger: the title of the band, which names what triggered it; polite once every backend has confirmed it, "Confirmed: all locomotives stopped, track power off."; assertive for every backend that counts as lost (§6) |
| Platform profile | Only the notation of the shortcut: ⇧⎋ on macOS, Shift+Esc elsewhere |
| Text | Fluent messages for the two labels and the announcements; the label never wraps or truncates, the control grows instead up to the width of the row (§2), and the language-pack check flags a label wider than the toolbar allows |
| Motion | None; the triggered state appears at once and never blinks |
| egui | A Flieder UI variant that activates on press, composed in the top layer by `ui-kit`. Spurwerk routes input directly to the latch's own channel (ADR-0011 rule 6), never through the command queue. |
| Tests | Accessibility-tree test; gallery entries for idle, hover, focused and triggered in every theme; smallest-window test; the fault-injection suite of ADR-0011 for the on-screen input |
| Sources | O-80; ADR-0011 rules 5 and 6; R-SAFE-8, R-SAFE-10; part 01 §8; part 04 §2.6 |

The symbol is ours and lives in `ui-kit`, not in the icon set, so that no icon set of a theme pack
replaces it ([09](09-iconography.md) §6): a regular octagon outline with a horizontal bar across
its middle, drawn on the 24-unit grid of [09](09-iconography.md) §2.

## 4. Track-power control

| Field | Content |
|---|---|
| Purpose | Shows the track-power state of all connected command stations and boosters, and switches it. Not the emergency stop |
| Anatomy | Container, power symbol, state label, warning symbol |
| Variants | One; not restyled by themes ([02](02-design-tokens.md) §7) |
| Sizes | Height at least `size.safety-min`; symbols `size.icon`; label `type.safety` |
| States | Off, the state after start (R-SAFE-2): "Track power off", power symbol in `status.warning`, warning symbol. On: "Track power on", power symbol in `text.primary`. Switching: "Switching track power on…" or "Switching track power off…" until the command stations confirm (R-SAFE-4). Partly on: "Track power partly on" with the warning symbol, when backends differ. Unknown: "Track power unknown" with the warning symbol, when a backend does not report it, or does not confirm a switch within 3 s, and none is known to have it on. Disabled, with its label at full contrast, while the connected backends only report the state; the row without the control while none has anything to do with track power (R-HW-1). While the emergency stop is active, activating the control switches nothing and points to the notice band; its label stays readable |
| Component tokens | `component.track-power.fill-rest` → `surface.sunken`; `component.track-power.border-rest` → `border.control`; `component.track-power.label-rest` → `text.primary`; `component.track-power.symbol-off` → `status.warning`; `component.track-power.symbol-on` → `text.primary`; hover and pressed fills → `surface.hover`, `surface.pressed` |
| Keyboard | Space or Enter activates it: from "Track power off" it switches on, from every other state off, so that power never comes on from a state that is not known; no default shortcut, so that track power never comes on by a slip |
| Pointer and touch | Acts on release inside the control; no confirmation, because switching on starts no train after a stop or at start (ADR-0011 rule 5) |
| Accessibility | Role `Button` with the toggled state (a toggle button or check box to the platform); name "Track power"; the state as toggled and in the label |
| Announcements | Polite for a change the user asked for; assertive when power goes off without a request |
| Platform profile | None |
| Text | Fluent messages for every state label; the control shows the reported state, never the requested one |
| Motion | None |
| egui | A Flieder UI toggle that activates on release inside the control. `ui-kit` places it in the same top layer as the emergency stop. |
| Tests | Accessibility-tree test; gallery entries for every state in every theme; smallest-window test |
| Sources | R-SAFE-2, R-SAFE-4, R-SAFE-10; ADR-0011 rule 5; synthesis §2.3 |

The power symbol is the common one: a circle open at the top with a vertical bar through the gap.
It is ours in `ui-kit` for the same reason as the stop symbol. IEC 60417 lists power symbols, but
its database is not public, so no symbol number is claimed.

While track power is on and no stop input outside the UI thread is enabled, the status bar shows a
lasting warning, "No emergency-stop input outside the app is enabled", with a link to the setting
(R-SAFE-10). It cannot be dismissed while the condition holds. A stop device, a handheld throttle,
a Spurwerk Link device that states a stop input a person operates, and a Z21 or a command station
behind JMRI once the user confirms in its connection settings that its stop key is within reach
count as such inputs
([ADR-0032](../../adr/0032-a-stop-the-hardware-latches-stops-the-whole-layout.md) rule 6). A command
station that does not answer does not count while that lasts. The link comes with the connection
settings of the first backend.

## 5. Shortcut

- **Default:** Shift+Escape on every platform, and Pause where the keyboard has the key; both are
  bound from the start. Shift+Escape exists on every keyboard without an Fn layer; Pause is a
  single key on desktop keyboards. The keys were checked against Windows 11, macOS 27, GNOME 51,
  KDE Plasma 6, Narrator, NVDA, JAWS, VoiceOver, Orca, Windows Magnifier and macOS Zoom on
  2026-12-09; no source read reserves either (research part 02 §7.2).
- **Wherever the focus is:** in every window of the app, in text fields, menus and dialogs and
  during a drag. The app reads the shortcut before any widget sees the key (ADR-0011 rule 6).
  Key down triggers; auto-repeat is ignored. Escape alone keeps its meaning ([13](13-patterns.md)
  §3) and Shift+Escape never cancels anything first.
- **Limit on macOS** (ADR-0056 rule 5): while a menu of the menu bar is open, AppKit most probably
  keeps the keys, so ⇧⎋ may first only close the menu, and the next press triggers the stop. Menus
  drawn by egui, context menus among them, are not affected. No menu item ever carries a key of
  the emergency stop. Checked once a Mac is available (O-74).
- **Changed, never unassigned** (R-UI-3, R-SAFE-10): the shortcut editor refuses to remove the
  last binding, a character key without a modifier (WCAG 2.2 SC 2.1.4), a key that part 02 §7.2
  lists as reserved, and a key the app already uses.
- **Checked in M0** (O-37), on Windows with egui 0.38.0 and NVDA 2026.3.2 in
  [Shift+Escape checks for the emergency stop on Windows (O-37)](https://github.com/Spurwerk-HQ/Spurwerk/issues/99):
  - `ui-kit` takes Shift+Escape at the start of each frame, before any widget runs. Taken there,
    it reached the app with the focus in a text field, on a canvas object, in an open menu and in
    a modal dialog, and the menu and the dialog stayed open. Left to egui, Shift+Escape closes a
    modal dialog or a menu and cancels an edit in a number field, and egui aborts a drag on any
    Escape before the app runs (its source).
  - NVDA, which pauses speech when Shift is pressed, spoke the assertive announcement after every
    Shift+Escape, also with Shift held for a second before Escape.
  - Still open: what a Pause key delivers on macOS (O-74). Whether an input method composing text
    swallows the key is not checked: @greluc dropped that check from O-37 on 2026-12-20.
- The web interface gets a binding of its own when it is designed, because Chrome reserves
  Shift+Escape (R-CTL-13).

## 6. Notice band and release

Updated 2026-12-29 (O-103). Where the full band would extend beyond the window,
keep a translated short status with the outcome symbol and an explicit release or
dismiss button fixed below the two safety controls. The complete cause, outcome,
warning and per-station reports share a separate scroll area. Announce them in full.
Support Page Up and Page Down with focus on the reports. The other tools can scroll
below the safety area. No short label can change what an action does.

When the emergency stop is triggered, every window shows the notice band directly below its
toolbar, across the full width, above all content and dialogs but below the two controls:

- a 2 dip border in `status.error` on `surface.panel`, the stop symbol in `status.error`, and the
  title with what triggered the stop, such as "Emergency stop triggered by the keyboard shortcut.",
  in `type.body-strong`;
- below the title, in `type.body-strong` and outside the lines that scroll, what has become of the
  stop: "Not every command station has confirmed the stop. Trains may still run. Use the stop on the
  device itself." with the warning symbol in `status.warning` until every backend has confirmed it,
  then "Confirmed: all locomotives stopped, track power off." with the success symbol. Without a
  connected command station the band says neither;
- one line per backend with its name and its state from the latch (ADR-0011 rule 4): "sending" until
  the stop is written, then "sent", both with a static busy mark; "confirmed", with the success
  symbol; "lost", with the error symbol and the text "No confirmation. Use the stop on the device
  itself.", announced assertively. Without a connected command station one line says so;
- the button "Release emergency stop" at its trailing end, a standard button.

Changed 2026-12-25: the title no longer gives the time of day, because no source of the local time is
decided (04 §10); it names the input instead, as ADR-0011 rule 2 asks. The lines scroll when they
would take more than a quarter of the height of the window, and the button never does.

Corrected 2026-12-25: the title used to say that all locomotives stand and the track power is off
before any command station had confirmed it. No text claims that any more without the confirmation of
every connected command station.

Releasing:

- One activation of the button releases the stop, with no confirmation and no hold (decided by
  @greluc on 2026-12-09). Track power stays off and every throttle is at 0; power and driving
  return only by further actions (ADR-0011 rule 5).
- The emergency-stop control never releases; there is no shortcut for releasing, so a release
  always needs the band.
- The band has tokens of its own, `component.stop-band.fill` → `surface.panel` and
  `component.stop-band.text` → `text.primary`, so that its texts and symbols stay legible when a theme
  hides the text or the surface they refer to. Its outline is `status.error`.
- The band is a region in the F6 order and its button is reachable with Tab. In the accessibility
  tree it is a `Group` named "Emergency stop" whose title is an assertive live node.
- After the release the band closes and a toast says "Emergency stop released. Track power is
  off." ([12](12-components-containers.md) §10). The second sentence appears only when every command
  station has confirmed the stop and says that its track power is off.
- While a command station has not confirmed the stop, a warning band stays after the release:
  "Emergency stop released, but not confirmed by every command station. Trains may still
  run. Use the stop on the device itself.", as an assertive live node, with one line for each such
  command station. It goes when the last of them has confirmed the stop, which a lost one gets as
  soon as it answers again, or with the next stop.
- The standard button "Close warning" at the trailing end of the warning band closes it in every
  window; the second click of a double click on "Release emergency stop" does not count. Closing
  changes nothing about the stop: a command station still gets it once it answers again. The next
  stop shows its band, and after its release the warning, anew. The focus then goes to the
  emergency-stop control.

Changed 2026-12-25 by @greluc: the warning after the release can be closed. The band of a stop that
is not released still cannot.

Added 2026-12-26: the warning band is a region in the F6 order as well, in both directions, and gives
the focus to its button.

The same band, with its cause, reports a stop that a watchdog triggered ("The app stopped
responding. The watchdog triggered the emergency stop.", and the same for "The operation of the
layout"), a stop after a lost connection ("Connection to Z21 lost. This triggered the emergency
stop.", R-SAFE-3) and a stop by disconnecting ("Disconnecting Z21 triggered the emergency stop.",
R-SAFE-13).

Added 2026-12-25: a stop that someone triggered at a command station itself has the title "Emergency
stop triggered at Z21." (ADR-0032), and a stop by quitting "Quitting triggered the emergency stop."
(R-SAFE-13).
## 7. Real hardware or virtual layout

- Every operation view (control panel, throttle, the lists of Operate and Simulate) has a header
  with its backend: "Real hardware: CS3" with the real-hardware symbol, or "Virtual layout" with
  the virtual-layout symbol ([09](09-iconography.md) §5). The status bar shows the same for the
  whole app; with mixed real and simulated hardware it names each.
- No coloured frame marks real hardware (decided by @greluc on 2026-12-09): yellow means an
  abnormal state, and a frame around every live view would wear out.

## 8. Other safety events

- **Short circuit:** the control panel marks the section ([03](03-colour-and-themes.md) §8), the
  status bar shows the error with its symbol, and the event is announced assertively with the
  booster's name.
- **Connection loss:** the emergency stop with the notice band and its cause (§6, R-SAFE-3).
- **Connection watchdog** (ADR-0011 rule 7): the status bar has a segment for every connected command
  station. "Z21: connection watchdog on" means that it stops the layout by itself when the app is
  gone; "Z21: connection watchdog not on", with the warning symbol, that it offers one and does not
  report it as on; "Z21: no connection watchdog" that it goes on. The state is the reported one, never
  the requested one. While the command station does not answer, the segment says "Z21: connection
  lost" with the warning symbol instead (added 2026-12-25).
- **Quitting and disconnecting** while track power is on or unknown at a command station
  (R-SAFE-13, ADR-0011 rule 11): a modal dialog of [12](12-components-containers.md) asks once,
  "Quitting stops the whole layout: all locomotives stop and track power goes off.", with the
  title "Stop the layout and quit?" and the buttons "Stop and quit" and "Cancel"; for a disconnect "Disconnecting Z21 stops the whole
  layout: all locomotives stop and track power goes off.", with "Stop and disconnect" and
  "Cancel", keyboard and focus as [13](13-patterns.md) §3 says. The confirmation triggers the
  emergency stop at once, before anything of the frame is drawn (added 2026-12-26); the window then
  shows the notice band until every backend has confirmed or counts as lost. The question comes before the one about unsaved changes
  ([13](13-patterns.md) §6) and does not wait for a file that is being written; "Cancel" at the
  later question keeps the window open and the layout stopped (added 2026-12-25). While the
  emergency stop is already active, or without track power, no dialog appears. A logoff or
  shutdown of the operating system stops the layout without asking, and on macOS so does a quit
  from the Dock, where winit gives the app no chance to ask (ADR-0056 rule 6).
- Safety events never use system notifications, which focus modes hold back (part 02 §8 item 18).

## 9. What no theme, pack or setting changes

The place, size, symbols, labels and colours of both controls beyond what
[03](03-colour-and-themes.md) §7 and [05](05-layout-and-density.md) §9 allow, the notice band, the default shortcut as the binding that
exists until the user sets another, and the rule that a release needs the band (R-SAFE-8,
ADR-0010 rule 7, ADR-0011).
