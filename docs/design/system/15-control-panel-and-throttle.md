# Control panel and throttle

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-30.

How the control panel draws and operates the layout, how a throttle drives one locomotive or
train, and how the camera panel and a throttle show camera pictures. Colours and line styles of
the states are in [03](03-colour-and-themes.md) §8; the safety controls are in
[16](16-safety-controls.md). Sources: R-CTL-1, R-CTL-2, R-CTL-5 to R-CTL-8, R-CTL-22, R-CTL-23,
R-AUT-2, R-AUT-3, R-HW-26 to R-HW-28, R-UI-6, R-UI-25, the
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

The camera views rest on @greluc's choices of 2026-12-20 and 2026-12-21, made on the throwaway
prototype on branch
[`spike/camera-panel`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/camera-panel/spike/camera-panel)
(never merged):

| Question | Decision |
|---|---|
| Form of the camera panel | A toolbar above the picture and a status line below it, with "All cameras" as a second view of the same panel: every camera in a grid beside a list of their states (§7) |
| Place of the train camera | A section of the throttle below the functions, closed at first and remembered open or closed per vehicle (§6) |
| A recording while the picture stalls or the connection is lost | It goes on; the time without a picture is shown and marked as a gap in the file, and after reconnecting the same recording continues |
| States and their times | Connecting, live, stalled, connection lost and not configured, always as text; the times are settings of each camera, with defaults (§7) |
| Accessibility | The picture is a focusable `Image` named after its camera with its state as its description; changes are announced politely only, one after another |
| Safety controls in a camera window | The toolbar with track power and the emergency stop stays in every camera window, also in full screen |
| The record button | A plain button whose label changes between "Record" and "Stop recording", without a toggled state |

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
| egui | A Flieder UI canvas with an AccessKit subtree. Spurwerk supplies layout objects, labels and states. |
| Tests | Accessibility-tree test over a synthetic panel with every element and state; gallery entry per element and state in every theme; keyboard navigation test |
| Sources | R-CTL-1, R-CTL-5 to R-CTL-8, R-CTL-22, R-UI-6, R-UI-25; part 04 §4 and §6; part 03 §3.4 |

## 6. Throttle

| Field | Content |
|---|---|
| Purpose | Driving one locomotive, consist or train by hand (R-CTL-2, R-AUT-2). Not the emergency stop |
| Anatomy | Header (name, address, control mode, backend label), a notice while the locomotive does not drive, speed control, speed readout, choice of the direction, stop button, function grid, the train-camera section when the vehicle, or one in its train, has a train camera, and "Let go" at the foot |
| Variants | Speed control as a vertical slider (default) or a rotary knob, picked in the settings; both have one value and the same keys |
| Narrow panels | Use Flieder’s responsive toolbar. Measure the slider including its outline and reserve space for the translated Stop button. If both cannot fit with their gap, place the readout, Stop and direction below the slider. Keep the same focus order and control sizes. |
| Sizes | Speed readout `type.speed`; function buttons `size.control` with a pointer, `size.touch-target` with touch; the slider's thumb and the knob at least `size.touch-target` |
| States | Manual: operable. Automatic: read-only, labelled "Driven by automation" (R-AUT-3). No vehicle: empty state with "Choose a locomotive". Lost connection: read-only with the error symbol and text |
| Component tokens | `component.throttle.track-rest` → `surface.sunken`; `component.throttle.value-rest` → `accent.edge`; `component.throttle.thumb-rest` → `text.primary`; `component.throttle.readout` → `text.primary`; functions use the toggle button ([10](10-components-actions.md) §2), the direction the radio group ([11](11-components-input.md) §4) |
| Keyboard | Up and Down one speed step; Page Up and Page Down a tenth of the range; Home sets the speed to 0 with the locomotive's momentum; End is not bound, so that full speed is never one key away. Left and Right pick reverse and forward. Space stops this locomotive at once. The digit keys of the main row switch F0 to F9 by physical key, so the keyboard layout does not matter; a momentary function acts while its key is held. The keys work wherever in the throttle the focus is; only on a function button and on "Let go" Space activates that button. Tab order: speed, direction, stop, functions, "Let go" |
| Pointer and touch | Drag the thumb or the knob; a click on the slider's track moves one tenth towards it, never jumps. The mouse wheel changes speed only while the throttle has focus and the pointer is over the speed control; elsewhere it scrolls. Functions toggle on release; momentary functions act while pressed |
| Accessibility | The throttle is a `Group` named after its vehicle. Speed: role `Slider` in both forms, value text "62 km/h, step 56 of 126", actions `Increment`, `Decrement`, `SetValue`. Direction: a `RadioGroup` of two `RadioButton`s. Stop: `Button`. Functions: `Button`s with the toggled state, named by the decoder definition ("F0 Light") |
| Announcements | Polite: direction change, stop, a function switched by key. Assertive: the throttle loses control (automation took over, connection lost) |
| Platform profile | None |
| Text | The readout shows km/h when the vehicle has a speed profile, otherwise per cent, and the speed step beside it in `type.number-caption`; function names come from the decoder definition or the user |
| Motion | None; the value follows the input at once. Momentum is the locomotive's (R-CTL-23), not an animation |
| egui | Flieder UI controls for both speed forms and Flieder UI buttons for the other actions |
| Tests | Accessibility-tree test of both forms and of the open train-camera section; key-map test; gallery entries for every state; smallest-window test at 320 dip with the section open |
| Sources | R-CTL-2, R-CTL-20, R-CTL-23, R-AUT-2, R-AUT-3, R-UI-6; part 03 §3.1; part 04 §2.5 and §6 item 8 |

- **Throttles in the panel:** above them stand a field for the DCC address of a locomotive and the
  button "Drive", which adds its throttle; Enter in the field does the same, leaving the field does
  not. The throttles stand beside and below each other, each ten control heights wide and never
  wider than the panel. A throttle without a vehicle of the Collection is named after its address.
- **Wanted and reported:** the thumb shows the speed that was asked for; the readout and the value
  text show the speed that the command station reported.
- **Notice:** the most important reason why the locomotive does not drive, in this order: connection
  lost (error, read at once), emergency stop not released, state not reported yet, track power off.
  The warnings are not read by themselves, because the control that causes them is; they are the
  description of the group. While the state is not known only "Stop" and "Let go" work.
- **"Let go"** ends driving the locomotive and works only at a standstill, so that no train drives
  unwatched; a hint below the button says so.
- **Mouse wheel:** a line of the wheel is one speed step while the pointer is over the speed control
  and the focus is in the throttle; otherwise the panel scrolls.
- **Direction while moving:** a direction input at a speed above 0 brakes the locomotive with its
  momentum to 0, sets the new direction and leaves the speed control at 0; starting again is a new
  input (decided by @greluc on 2026-12-09).
- **Stop** ("Stop", `hand-stop` symbol) stops this one vehicle at once without momentum. It is a
  standard button: a red fill belongs to the emergency stop alone ([13](13-patterns.md) §7).
- **Physical throttles and game controllers** (R-CTL-3, R-CTL-4, R-CTL-20) send the same commands;
  the on-screen throttle shows their changes as its own.
- **Train camera** (R-HW-27, ADR-0044 rule 5): a section below the functions, opened and closed by
  a toggle button "Train camera" (`video`), closed at first and remembered per vehicle. Open, it
  shows the camera's picture (§7) at the throttle's width, its state as text, "Snapshot",
  "Record" and "Show in camera panel", which opens the camera panel on that camera. The camera
  never changes the throttle's state: a stalled or lost picture leaves the throttle operable, and
  its announcements stay polite.

## 7. Camera panel

| Field | Content |
|---|---|
| Purpose | Watching the layout through third-party cameras and taking snapshots and recordings (R-HW-26, R-HW-28). Never feedback, occupancy or a safety input (ADR-0044 rule 6) |
| Anatomy | Toolbar: camera choice, "Snapshot", "Record", then at its trailing end "All cameras", "Own window" or "Dock" and "Full screen". Picture: 16:9, as large as the panel allows. Status line: state, address, codec, size and frame rate, the recording's time, the last snapshot's age |
| Variants | One camera (default) or "All cameras": every layout camera in a grid, with a list of the cameras and their states beside it, where picking a camera shows its actions; "One camera" returns to the picked camera |
| Sizes | Toolbar and status line `size.control`; the picture fills the rest, letterboxed in `surface.sunken` |
| States | Connecting ("Connecting to …"); live; stalled ("No picture for 4 s", the last picture dimmed and kept); connection lost ("Connection lost. Next attempt in 3 s." with "Try again now"); not configured ("Camera not configured. Choose a camera in the settings.", ADR-0044 rule 5). Stalled uses `status.warning`, lost `status.error`, each with its symbol and text (R-UI-5) |
| Times | Defaults, each a setting of the camera: stalled after 2 s without a frame; the connection closed after 10 s stalled; a new attempt every 5 s after a loss; an attempt given up after 4 s without an answer. Checked against real cameras in M5 |
| Component tokens | `component.camera.picture-background` → `surface.sunken`; `component.camera.picture-dimmed` → `surface.sunken` as a veil over a stalled picture, its opacity a value of the theme; `component.camera.recording` → `status.error-text` |
| Keyboard | Tab order: toolbar, picture, status line. Escape leaves full screen ([13](13-patterns.md) §3); Shift+Escape and Pause stop the layout in every camera window ([16](16-safety-controls.md) §5). Shortcuts for "Snapshot" and "Record" are not chosen yet |
| Pointer and touch | Nothing is drawn over the picture, so controls never cover it |
| Accessibility | The picture is a focusable `Image` named "Camera Station east", with the state sentence and the recording's time as its description. "Record" is a `Button` whose name changes to "Stop recording" while a recording runs, without a toggled state. The list of "All cameras" is a list of selectable items named camera and state |
| Announcements | Polite only: a camera stalls, is lost, is live again or is not configured; a snapshot is saved; a recording starts or stops. A camera's stall and its return are announced at most once in 10 s. Announcements made in the same frame are queued ([13](13-patterns.md) §10) |
| Platform profile | "Full screen" on a chosen monitor as the window of [12](12-components-containers.md) §1 designs it (R-UI-30, ADR-0040) |
| Text | Recording: "Recording 0:12", and while there is no picture "Recording 0:16, 0:04 without picture". A snapshot: "Snapshot 3 of Station east saved." The end of a recording at a limit: "Recording of Station east ended after 60 minutes." or "Recording of Station east ended: less than 2 GiB free." The notice about people: "Camera pictures can show people. Snapshots and recordings stay on this computer." |
| Motion | None; a stalled picture is dimmed at once, not faded |
| egui | A Flieder UI image widget with a texture supplied by Spurwerk from the decoder's frames; the panel is a docked panel ([12](12-components-containers.md) §1). A camera panel in its own window inherits the gap of that section: floating windows expose no accessibility tree in eframe 0.38.1, so docking is the accessible way (O-92, ADR-0049) |
| Tests | Accessibility-tree test of every state and of "All cameras"; announcement test with several changes in one frame; gallery entries for every state; smallest-window test at 320 dip |
| Sources | R-HW-26 to R-HW-28, R-SAFE-12, R-UI-2, R-UI-5, R-UI-30; ADR-0044, ADR-0047, ADR-0048 |

- **Safety controls:** every window that shows a camera keeps the toolbar with track power and the
  emergency stop at its trailing end, also in full screen ([16](16-safety-controls.md) §2,
  R-SAFE-12); a camera picture never covers them.
- **Recording across a gap:** a recording goes on while the picture stalls or the connection is
  lost; the status line counts the time without a picture, the file marks the gap, and after
  reconnecting the same recording continues. How our writer of ADR-0047 marks it in the
  fragmented MP4 is settled when it is built (M5); the camera decoding spike recorded no gap.
- **Snapshot** needs a live picture; with none it is disabled, and its tooltip says why. "Record"
  needs a connected camera to start.
- **Where files go** (ADR-0048): the first "Snapshot" and the first "Record" open the system's
  folder dialog, the `Spurwerk` folder in the user's pictures or videos folder preselected;
  cancelling it saves nothing and starts no recording. The same first action shows the notice
  about people once, where [13](13-patterns.md) §10 places such messages. The folders and the
  recording's length are settings of their own, not of each camera.
- **"Add to Collection" and "Attach to Project"** are offered with the message of a saved
  snapshot and open the ordinary import of a photo or an attachment with that file.

## 8. Accessory control

| Field | Content |
|---|---|
| Purpose | Switches one accessory with two positions by its DCC address and shows how it is set (R-HW-4). For testing and for layouts without a control panel; the control panel (§4) switches the Turnouts of a layout |
| Anatomy | A framed card: name, state line, the buttons "Straight" and "Diverging", below them "Remove" |
| Variants | None |
| Narrow panels | Put each position in a separate Flieder toolbar group. When the measured labels and gap do not fit, move the second button below the first. Keep both targets at full size. |
| Sizes | Ten control heights wide and never wider than the panel, as a throttle in the panel (§6); buttons `size.control` |
| States | Reported: the position in words. Not reported: question mark and "Position unknown". Told and not reported yet: the busy symbol and both positions, "Reported: straight, told: diverging". Connection lost or emergency stop not released: the position buttons are disabled, "Remove" is not |
| Component tokens | None of its own: `border.hairline` for the frame, `text.primary`, `text.secondary` for the symbol |
| Keyboard | Tab order: "Straight", "Diverging", "Remove"; the keys of a button ([10](10-components-actions.md) §1) |
| Pointer and touch | As buttons |
| Accessibility | A `Group` named after the accessory with three `Button`s; the state line is a text of its own |
| Announcements | The state line is polite while the focus is on a position button, so that changes made elsewhere on a large layout stay silent. Connection lost is an error above the controls, read at once |
| Platform profile | None |
| Text | "Accessory 5". "Reported:" stands before every reported position, so that it is never taken for the position that was commanded |
| Motion | None |
| egui | Buttons and texts of `ui-kit` in the card that the throttle uses too |
| Tests | Keyboard test, announcement test, a test that a blocked accessory can only be removed, smallest-window test |
| Sources | R-HW-4, R-UI-5; [03](03-colour-and-themes.md), "Unknown is not occupied" |

- **Two plain buttons, not a choice of one:** a position can be sent again, for a turnout drive that
  stuck, and a selected position would look like a reported one.
- **Field above the controls** as for the throttles in the panel (§6), with the button "Add".
- **Notice above the controls**, the most important one only: connection lost, emergency stop not
  released, track power off.

## 9. Feedback list

| Field | Content |
|---|---|
| Purpose | Shows every feedback input of a command station and every locomotive that RailCom detects, with its state (R-HW-14) |
| Anatomy | Search field with the number of rows shown; table with the columns "Source" and "State" |
| Variants | None |
| Sizes | Fills its panel; the table scrolls by itself, so its header and the search field stay in view |
| States | Input: "Occupied", "Free", "Unknown". Locomotive: "At input 1.3" or "Detected". No row matches the filter; no command station that reports feedback |
| Component tokens | Those of the table ([12](12-components-containers.md) §5) and the search field ([11](11-components-input.md) §7) |
| Keyboard | Those of the table and the search field |
| Pointer and touch | Those of the table; a click on a title sorts by it, a second one reverses the order |
| Accessibility | A table whose rows are named by both columns, "Input 1.3, Occupied" |
| Announcements | None for changes: on a layout in operation they never stop. The row with the focus is read with its state when the focus reaches it |
| Platform profile | None |
| Text | An input is named "Input 1.3", the module before the dot and its input after it. States are words, never a colour alone (R-UI-5) |
| Motion | None; a changed state shows at once |
| egui | `Table` and `SearchField` of `ui-kit`; only the visible rows are laid out |
| Tests | Tests of live changes, filter and order on the accessibility tree; smallest-window test |
| Sources | R-HW-4, R-HW-14, R-UI-5; [03](03-colour-and-themes.md), "Unknown is not occupied" |

- **Order:** by source, locomotives stand first and inputs follow by module and input. By state,
  detected locomotives come first, then occupied, free and unknown inputs.
- **Filter:** every word of the filter has to stand in the source or the state.
- **Unknown** is every input that the command station has not reported since the connection was
  made; a lost connection makes all of them unknown again.

## 10. Protocol monitor

| Field | Content |
|---|---|
| Purpose | Shows what is sent and received on the connections, and saves it on request (R-HW-20) |
| Anatomy | Toggle button "Record", buttons "Save…" and "Clear"; search field with the number of rows shown; table with the columns "Time (s)", "Direction" and "Message"; below it the chosen row in full |
| Variants | With more than one connection, the table also has the column "Connection" |
| Sizes | Fills its panel. "Time (s)", "Direction" and "Connection" have the width of their texts, "Message" takes the rest; the chosen row in full takes four rows, two fifths of the table's place at most, and scrolls. A panel too low for the table scrolls as a whole |
| States | Recording and still without messages; recording off; no row matches the filter; no command station. "Save…" and "Clear" are disabled while nothing is recorded |
| Component tokens | Those of the table ([12](12-components-containers.md) §5), the search field ([11](11-components-input.md) §7) and the buttons ([10](10-components-actions.md)) |
| Keyboard | Those of the table, the search field and the buttons |
| Pointer and touch | Those of the table; a click on a row shows it in full |
| Accessibility | A table whose rows are named by their columns, "12.398, Received, Track power is on"; an empty cell is left out of the name |
| Announcements | None for new messages: they never stop |
| Platform profile | None |
| Text | Direction is a word, "Sent" or "Received", never a colour or an arrow alone (R-UI-5). A gap names the number of missing messages |
| Motion | None |
| egui | `Table`, `SearchField`, `ToggleButton` and `Dialog` of `ui-kit`; only the visible rows are laid out |
| Tests | Tests of messages, gaps, filter, recording and saving on the accessibility tree; smallest-window test; reference image |
| Sources | R-HW-20, R-UI-5; [04](../../plan/04-architecture.md) §5.4 |

- **Order:** the newest message stands at the top. The current row keeps its message while new ones
  arrive, so the view does not move under the user.
- **Recording** runs only while the panel is in view and "Record" is on. The panel keeps the last 5,000
  rows.
- **Saving** writes every recorded row, also those that the filter hides. A dialog first says what the
  file will hold, then the user chooses the file ([13](13-patterns.md) §13).
