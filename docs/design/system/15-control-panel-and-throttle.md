# Control panel and throttle

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-09.

How the control panel draws and operates the layout, and how a throttle drives one locomotive or
train. Colours and line styles of the states are in [03](03-colour-and-themes.md) §8; the safety
controls are in [16](16-safety-controls.md). Sources: R-CTL-1, R-CTL-2, R-CTL-5 to R-CTL-8,
R-CTL-22, R-CTL-23, R-AUT-2, R-AUT-3, R-UI-6, R-UI-25, the
[synthesis](../research/05-synthesis.md) §2.3 and parts 03 §3 and §4 and 04 §2 and §4 of the
research.

## 1. Decisions

| Question | Decision, 2026-12-09 (@greluc) |
|---|---|
| How the control panel draws the layout | A schematic on a square grid with lines at 0°, 45° and 90° only |
| Where a control panel is edited | Only in the Plan workspace; in Simulate and Operate it is operated, never edited |
| Signal aspects | Lamp colours as on prototype signals, each with a shape of its own |
| Speed control of a throttle | A vertical slider; a rotary knob as a form the user can pick in the settings |
| Changing direction while moving | The locomotive brakes to 0, the direction changes, the speed control stays at 0 |
| Digit keys in a focused throttle | They switch the functions F0 to F9 |

## 2. The control-panel model

- A control panel is a schematic on a square grid of `size.panel-cell` cells. Track runs between
  cell centres at 0°, 45°, 90° and 135°; an element fills one cell.
- It is generated from the track plan (R-CTL-1): the topology is kept and the geometry is
  straightened onto the grid. Each element keeps the stable ID of its layout object, so the panel
  is a facet of the one layout model and holds no copy of it.
- It is edited only in the Plan workspace, where the grid shows as dots at the cell corners in
  `canvas.grid-minor`. In Simulate and Operate the grid is hidden; elements are operated, never
  moved, and the panel has no edit switch.
- The view zooms in steps; with touch input the smallest zoom keeps a cell at least
  `size.touch-target` (R-UI-6), with a pointer at least `size.target-min`.

## 3. Elements

| Element | Drawing | States and marks |
|---|---|---|
| Track | A line between cell centres | The track states of [03](03-colour-and-themes.md) §8 |
| Turnout, crossing, slip | The lines of each leg | The leg that is set continues the line; the other leg stops one stroke width short of the switch point, in `control-panel.track-free`. A turnout with feedback that differs from its command shows both legs short with the unknown pattern and its question mark until the feedback agrees (R-SAFE-4); one without feedback shows its command |
| Signal | A mast foot on the track and a square head beside it in `control-panel.route` | One lamp shape per aspect (§4) |
| Block | The track of the block with a label | Block name; the train number in a box of `surface.raised` with `border.control` in `type.number-caption`, with an arrow for the direction (R-CTL-22) |
| Feedback section | A short tick across the track at each end | Occupancy draws the track state; the tick has no state of its own |
| Isolating gap | A short bar across the track in `text.primary` | None |
| Route button, push button | A small square with `radius.control` and `border.control` | Pressed while the user enters a route: `accent.fill` ([03](03-colour-and-themes.md) §5) |
| Indicator | A circle with a label | On: filled; off: outline; the label names the state |
| Turntable, transfer table | The pit outline and the bridge | Bridge position; moving shows the busy mark |
| Label | Text in `type.caption` | None |

- **Locked** elements, such as the turnouts of a set route, show the `lock` symbol in the colour
  of their track's state.
- **Flank protection** shows a short bar across the averted leg of the protecting turnout.
- Nothing blinks: a state that prototype panels show by blinking gets its static mark here
  ([06](06-motion.md) §5).

## 4. Signal aspects

Signals are lamps, so they keep the lamp colours of prototype signals; this is the one exception
to the neutral control-panel states of O-81 (decided by @greluc on 2026-12-09). Each aspect also
has a shape, which a theme cannot change:

| Meaning of the aspect | Colour token | Shape in the head |
|---|---|---|
| Stop | `control-panel.signal-stop` | A filled square |
| Proceed | `control-panel.signal-proceed` | A filled triangle pointing in the direction of travel |
| Caution: expect stop or a lower speed | `control-panel.signal-caution` | A filled diamond |
| Shunting allowed | `control-panel.signal-proceed` | The triangle in outline |
| Dark, or aspect unknown | `control-panel.unknown` | A question mark |

- The signal system (R-CTL-8) maps every aspect it defines onto one of these meanings; a speed
  indication adds its figure beside the head in `type.number-caption`, such as "6" for 60 km/h.
- The accessible name gives the signal and its aspect in the words of its signal system, such as
  "Signal N1, Hp0, stop".

## 5. Operating the control panel

| Field | Content |
|---|---|
| Purpose | Operating the layout from its schematic: switching turnouts, setting routes, operating signals, buttons and turntables, and watching occupancy and train numbers |
| Anatomy | Header with the backend label ([16](16-safety-controls.md) §7), the schematic, the object list beside it on request |
| Variants | One; regional looks come as theme packs for the `control-panel` group (O-81) |
| Sizes | `size.panel-cell`; line widths and patterns of [03](03-colour-and-themes.md) §8; marks `size.icon-small` |
| States | Per element (§3, §4); the focused element has the focus ring; elements of a route being entered use `accent.edge` |
| Component tokens | The `control-panel` group directly; no component tokens |
| Keyboard | Arrow keys move the focus to the nearest element in that direction along the drawing; Enter or Space operates the focused element (switches a turnout, picks a route's entry or exit); Shift+F10 or the Menu key opens its actions; Escape cancels a route being entered; F6 moves to the object list |
| Pointer and touch | A click or tap operates an element on release; a route is the entry, then the exit (R-CTL-6); a secondary click or long press opens the element's actions. No confirmation per action (part 03 §3.4) |
| Accessibility | The schematic exposes every element as a focusable node with name, kind, state and actions ([14](14-plan-canvas.md) §6); the object list lists the same elements (R-UI-25) |
| Announcements | Polite: state changes of the focused element and of routes the user asked for. Assertive: short circuit, unexpected occupancy (R-AUT-7), a turnout that does not reach its position |
| Platform profile | None |
| Text | Element names come from the Project; kinds, states and aspects from Fluent messages |
| Motion | None; a turnout changes leg at once when its feedback arrives |
| egui | A canvas widget of our own in `ui-kit` with an AccessKit subtree |
| Tests | Accessibility-tree test over a synthetic panel with every element and state; gallery entry per element and state in every theme; keyboard navigation test |
| Sources | R-CTL-1, R-CTL-5 to R-CTL-8, R-CTL-22, R-UI-6, R-UI-25; part 04 §4 and §6; part 03 §3.4 |

## 6. Throttle

| Field | Content |
|---|---|
| Purpose | Driving one locomotive, consist or train by hand (R-CTL-2, R-AUT-2). Not the emergency stop |
| Anatomy | Header (name, address, control mode, backend label), speed control, speed readout, direction buttons, stop button, function grid |
| Variants | Speed control as a vertical slider (default) or a rotary knob, picked in the settings; both have one value and the same keys |
| Sizes | Speed readout `type.speed`; function buttons `size.control` with a pointer, `size.touch-target` with touch; the slider's thumb and the knob at least `size.touch-target` |
| States | Manual: operable. Automatic: read-only, labelled "Driven by automation" (R-AUT-3). No vehicle: empty state with "Choose a locomotive". Lost connection: read-only with the error symbol and text |
| Component tokens | `component.throttle.track-rest` → `surface.sunken`; `component.throttle.value-rest` → `accent.edge`; `component.throttle.thumb-rest` → `text.primary`; `component.throttle.readout` → `text.primary`; functions and direction use the toggle button ([10](10-components-actions.md) §2) |
| Keyboard | Up and Down one speed step; Page Up and Page Down a tenth of the range; Home sets the speed to 0 with the locomotive's momentum; End is not bound, so that full speed is never one key away. Left and Right pick reverse and forward. Space stops this locomotive at once. The digit keys of the main row switch F0 to F9 by physical key, so the keyboard layout does not matter; a momentary function acts while its key is held. Tab order: speed, direction, stop, functions |
| Pointer and touch | Drag the thumb or the knob; a click on the slider's track moves one tenth towards it, never jumps. The mouse wheel changes speed only while the throttle has focus and the pointer is over the speed control; elsewhere it scrolls. Functions toggle on release; momentary functions act while pressed |
| Accessibility | The throttle is a `Group` named after its vehicle. Speed: role `Slider` in both forms, value text "62 km/h, step 56 of 126", actions `Increment`, `Decrement`, `SetValue`. Direction: a `RadioGroup` of two `RadioButton`s. Stop: `Button`. Functions: `Button`s with the toggled state, named by the decoder definition ("F0 Light") |
| Announcements | Polite: direction change, stop, a function switched by key. Assertive: the throttle loses control (automation took over, connection lost) |
| Platform profile | None |
| Text | The readout shows km/h when the vehicle has a speed profile, otherwise per cent, and the speed step beside it in `type.number-caption`; function names come from the decoder definition or the user |
| Motion | None; the value follows the input at once. Momentum is the locomotive's (R-CTL-23), not an animation |
| egui | Widgets of our own in `ui-kit` for both speed forms; styled egui buttons for the rest |
| Tests | Accessibility-tree test of both forms; key-map test; gallery entries for every state; smallest-window test at 320 dip |
| Sources | R-CTL-2, R-CTL-20, R-CTL-23, R-AUT-2, R-AUT-3, R-UI-6; part 03 §3.1; part 04 §2.5 and §6 item 8 |

- **Direction while moving:** a direction input at a speed above 0 brakes the locomotive with its
  momentum to 0, sets the new direction and leaves the speed control at 0; starting again is a new
  input (decided by @greluc on 2026-12-09).
- **Stop** ("Stop", `hand-stop` symbol) stops this one vehicle at once without momentum. It is a
  standard button: a red fill belongs to the emergency stop alone ([13](13-patterns.md) §7).
- **Physical throttles and game controllers** (R-CTL-3, R-CTL-4, R-CTL-20) send the same commands;
  the on-screen throttle shows their changes as its own.
