# Components: input

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-29.

Fields, choices and sliders, each in the table of [08](08-component-format.md) §1, with the
standard tests of [10](10-components-actions.md). Sources: R-UI-8, the
[synthesis](../research/05-synthesis.md) §2.8 and parts 01 §7, 02 §7 and 03 §3.4 of the research.

All input components share these rules:

- A visible label names every field; a placeholder never replaces it. A hint below the field is
  `text.secondary` in `type.caption` and is the field's description.
- A value is checked when the field is left or the form is committed, never while typing; an error
  shows below the field with the error symbol, and the field's border turns `status.error`
  ([13](13-patterns.md) §10).
- Escape reverts the field's edit; changes in the inspector are commands with undo.
- Fields are `size.control` high with `radius.control`, on `surface.sunken` with `border.control`.

## 1. Text field

| Field | Content |
|---|---|
| Purpose | One line of free text, such as a name or a label |
| Anatomy | Label, field, text, hint, error message |
| Variants | Single line; multi-line for notes, which grows to a set number of lines and then scrolls |
| Sizes | Height `size.control`; width from the layout, at least the expected length |
| States | Rest, hover (border `text.secondary`), focused (focus ring), disabled, read-only (no border, text selectable), error |
| Component tokens | `component.field.fill-rest` → `surface.sunken`; `component.field.border-rest` → `border.control`; `component.field.border-hover` → `text.secondary`; `component.field.border-error` → `status.error`; `component.field.text` → `text.primary`; `component.field.hint` → `text.secondary` |
| Keyboard | The platform's text editing keys; Enter commits a single-line field; Escape reverts |
| Pointer and touch | A click places the caret; a double click selects a word |
| Accessibility | Role `TextInput`, `MultilineTextInput` for notes; name from the label; the hint and an error as its description; read-only and invalid states |
| Announcements | An error is announced politely when it appears |
| Platform profile | Text editing keys come from the platform through egui |
| Text | Label and hint from Fluent; user text as typed |
| Motion | None |
| egui | **Integration target.** A Flieder UI text field. **Current implementation.** egui's text edit without its frame, in a field of our own in `ui-kit` that draws the label, the states and the error; the error symbol is drawn by `ui-kit` until the icon set of [09](09-iconography.md) is bundled |
| Tests | Standard, plus input through an input method in the M0 spike |
| Sources | Part 01 §7; part 03 §3.4 |

## 2. Number field

| Field | Content |
|---|---|
| Purpose | A number with its unit: a length, a radius, a grade, an address, a CV value |
| Anatomy | Label, field, value, unit, hint, error message |
| Variants | With unit; plain integer for addresses and CVs; clearable: an emptied field has no value, and the text in its place says what holds instead, "12.5 (worked out)" |
| Sizes | As the text field; the value in `type.number`, the unit in `text.secondary` |
| States | As the text field |
| Component tokens | The `component.field.*` tokens; `component.field.unit` → `text.secondary` |
| Keyboard | Up and Down change by one step, Page Up and Page Down by ten; typed units are accepted and converted ("1 in", "25,4 mm", "3/4 in") (R-UI-8) |
| Pointer and touch | No drag-to-change on the label, so that a value never changes by a slip |
| Accessibility | Role `SpinButton` with numeric value, minimum, maximum and step; actions `Increment`, `Decrement`, `SetValue`; the unit in the value text |
| Announcements | As the text field |
| Platform profile | Decimal separator from the language pack, never from the operating system alone |
| Text | The unit symbol from the language pack; the value aligns at the end of the field |
| Motion | None |
| egui | A Flieder UI number field built on egui's text edit; egui 0.38.0's `DragValue` drops its unit from the value while it is edited, so NVDA reads the bare number. On Linux, accesskit_unix 0.24.2 passes no value text to AT-SPI, so Orca reads the bare number until an AccessKit release carries `Value.Text` ([AccessKit/accesskit#891](https://github.com/AccessKit/accesskit/pull/891)) (O-37) |
| Tests | Standard, plus parsing tests for every unit format of R-UI-8 |
| Sources | R-UI-8; part 03 §3.4 (forgiving formats); [04](04-typography.md) §4 |

## 3. Check box

| Field | Content |
|---|---|
| Purpose | An option that is on or off and counts when its form is confirmed, or a property of the selected objects, which can be mixed. Not for a setting that takes effect at once (switch, §9) or an immediate action (toggle button) |
| Anatomy | Box, check mark, label, hint below |
| Variants | Two states; mixed for a parent of several boxes |
| Sizes | Box `size.icon-small` inside a target of `size.target-min`; the label is part of the target |
| States | Unchecked, checked (`accent.fill` with the `check` symbol in `accent.on-fill`), mixed (a bar), hover, focused, disabled |
| Component tokens | `component.check.box-rest` → `border.control`; `component.check.fill-checked` → `accent.fill`; `component.check.mark` → `accent.on-fill` |
| Keyboard | Space toggles |
| Pointer and touch | A click on the box or the label toggles on release |
| Accessibility | Role `CheckBox` with the toggled state, mixed included; name from the label |
| Announcements | None |
| Platform profile | None |
| Text | The label states the option positively ("Show grid", not "Hide grid") |
| Motion | None |
| egui | **Integration target.** A Flieder UI check box. **Current implementation.** A widget of our own in `ui-kit`: the outline stays when the box is on, so that the state does not rest on the fill alone |
| Tests | Standard |
| Sources | Part 02 §7 |

## 4. Radio group

| Field | Content |
|---|---|
| Purpose | One choice among two to five options that should all be visible. More options use a drop-down list |
| Anatomy | Group label, options each with a circle and a label |
| Variants | Vertical; horizontal for two or three short options |
| Sizes | Circle `size.icon-small` inside a target of `size.target-min` |
| States | Selected (a filled dot in `accent.edge` inside the circle), unselected, hover, focused, disabled |
| Component tokens | `component.radio.circle-rest` → `border.control`; `component.radio.dot` → `accent.edge` |
| Keyboard | Tab enters at the selected option; arrow keys move and select |
| Pointer and touch | A click on the circle or the label selects on release |
| Accessibility | Role `RadioGroup` named by the group label, `RadioButton` per option with the selected state |
| Announcements | None |
| Platform profile | None |
| Text | Options are parallel phrases |
| Motion | None |
| egui | **Integration target.** A Flieder UI radio group. **Current implementation.** A widget of our own in `ui-kit`, whose arrow keys move and select as egui's radio buttons do not |
| Tests | Standard |
| Sources | Part 02 §7; [05](05-layout-and-density.md) §3 (round only where the shape means something) |

*Corrected 2026-12-24: the dot was `accent.fill`, which reaches only 1.2:1 on `surface.panel` in
Dark, below the 3:1 of [02](02-design-tokens.md) §4.*

## 5. Drop-down list

| Field | Content |
|---|---|
| Purpose | One choice among many, or where space is short |
| Anatomy | Field showing the choice, `chevron-down`, list of options |
| Variants | Plain; with a search line for long lists |
| Sizes | Height `size.control`; the list shows at most 12 rows and scrolls |
| States | As a field; the open list as a menu |
| Component tokens | The `component.field.*` tokens for the field; the `component.menu.*` tokens for the list |
| Keyboard | Space, Enter or Alt+Down opens the list with the focus on the current choice; arrows move; typing jumps to a match; Enter chooses; Escape closes without change; when the list closes, the focus returns to the field |
| Pointer and touch | A click opens; a click on an option chooses |
| Accessibility | Role `ComboBox` with expanded state; the list `ListBox`, named by the field's label, with `ListBoxOption`s; the focused option is selected, which is the current choice when the list opens |
| Announcements | None |
| Platform profile | None |
| Text | Options from Fluent or from data. The list of languages gives each language its name in itself and its completeness in percent, "Deutsch (Deutschland), 100 %" (R-L10N-6) |
| Motion | `motion.fast` to open; none under reduced motion |
| egui | **Integration target.** A Flieder UI combo box. **Current implementation.** A widget of our own in `ui-kit`, on egui's popup layer, which shares its list with the menus; the check mark and the arrow are drawn by `ui-kit` until the icon set of [09](09-iconography.md) is bundled. Tab closes the list and leaves the focus on the field. egui 0.38.0's combo box leaves the list unnamed, makes its options toggle buttons and sets no expanded state ([emilk/egui#9339](https://github.com/emilk/egui/issues/9339)), so `ui-kit` sets the list's name, the options' role and selected state and the field's expanded state. egui opens the list on Space or Enter but not on Alt+Down, leaves the focus on the field until Down enters the list at its first option, drops the focus when Escape closes the list, and closes the list on a choice only by pointer; `ui-kit` also opens it on Alt+Down, focuses the current choice in the frame after the list opens, closes it when Enter chooses, and returns the focus to the field. On Linux, accesskit_unix 0.24.2 passes the field's value and expanded state to no AT-SPI interface ([AccessKit/accesskit#824](https://github.com/AccessKit/accesskit/issues/824)). So while the list is closed, `ui-kit` gives the field one selected `MenuListOption` child holding the choice, under an id of its own for each choice: Orca 48.1 then reads "Article combo box 24611 left" and speaks a new choice, because AccessKit reports the replaced child as a selection change. The child exists on Linux only and goes once an AccessKit release passes the value. The expanded state reaches Orca only once a release maps it, but with the focus on the current choice Orca 48.1 announces the opened list as "Article List with 3 items, 24611 left" in GNOME on Wayland and on Xorg, reads only each option's name while the selected state follows the focus, and reads "Article combo box" with the choice when the list closes (O-37) |
| Tests | Standard, plus a tree test that on Linux the closed field has exactly one selected child with the current choice, and none while the list is open; and a keyboard test that Space, Enter and Alt+Down open the list with the focus and the selected state on the current choice, that the selected state follows the focus, and that Enter and Escape close the list with the focus on the field, Escape without changing the choice |
| Sources | Part 02 §7; the [select-only combo box](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/examples/combobox-select-only/) of the WAI-ARIA Authoring Practices (page of 2025-08-12, read 2026-12-20): the highlighted option carries the selected state, and Escape keeps the value |

## 6. Slider

| Field | Content |
|---|---|
| Purpose | A value in a range where the position matters more than the exact number, always with a number field or readout beside it. The throttle's speed control is specified in [15](15-control-panel-and-throttle.md) §6 |
| Anatomy | Track, filled part, thumb, value readout |
| Variants | Horizontal; vertical |
| Sizes | Thumb at least `size.target-min`, `size.touch-target` with touch |
| States | Rest, hover, dragging, focused, disabled |
| Component tokens | `component.slider.track` → `surface.sunken`; `component.slider.fill` → `accent.edge`; `component.slider.thumb` → `text.primary`; `component.slider.border` → `border.control` |
| Keyboard | Arrows one step; Page Up and Page Down a tenth; Home and End to the ends |
| Pointer and touch | Drag the thumb; a click on the track moves one tenth towards it, and a drag that begins on the track moves nothing |
| Accessibility | Role `Slider` with value, minimum, maximum and value text; actions `Increment`, `Decrement`, `SetValue` |
| Announcements | None; the platform reads value changes of the focused slider |
| Platform profile | None |
| Text | Value text with its unit |
| Motion | None |
| egui | **Integration target.** A Flieder UI slider. **Current implementation.** A widget of our own in `ui-kit`; egui 0.38.0's slider jumps to a click, has no value text, and its value field is a second focusable `SpinButton` of the same name. `ui-kit` sets the value text with the unit on the slider. On Linux, that value text reaches Orca only with an AccessKit release that carries `Value.Text` ([AccessKit/accesskit#891](https://github.com/AccessKit/accesskit/pull/891)); until then Orca 48.1 reads the number and a percentage (O-37) |
| Tests | Standard |
| Sources | Part 03 §3.1 |

## 7. Search field

| Field | Content |
|---|---|
| Purpose | Filters a list or finds a command (command search) |
| Anatomy | Field, `search` symbol, text, clear button, result count |
| Variants | List filter; command search, which opens a list of commands with their shortcuts |
| Sizes | As the text field |
| States | As the text field; with text, the clear button shows |
| Component tokens | The `component.field.*` tokens |
| Keyboard | Typing filters at once; Escape clears the text, a second Escape leaves the field; Down moves into the results |
| Pointer and touch | The clear button clears on release |
| Accessibility | Role `SearchInput`; the result count as a polite live node |
| Announcements | Polite: the number of results after typing pauses |
| Platform profile | The shortcut of find ([13](13-patterns.md) §2) |
| Text | Hint text inside the empty field is allowed here, because the symbol and the accessible name label it |
| Motion | None |
| egui | A Flieder UI search field |
| Tests | Standard |
| Sources | Part 03 §3.3 |

## 8. Shortcut field

| Field | Content |
|---|---|
| Purpose | Shows the shortcut of a command and records a new one ([13](13-patterns.md) §4) |
| Anatomy | Label with the command's name, box with the keys, error message |
| Variants | None |
| Sizes | As the text field; in the list of all commands the name stands before the box over 60 % of the width, and above it where the name or the keys would be cut |
| States | As the text field; recording, in which the box asks for the new keys; without a shortcut the box is empty |
| Component tokens | The `component.field.*` tokens |
| Keyboard | Enter or Space starts recording; the next keys become the shortcut; while recording, Escape keeps the old one, Tab leaves the field, and Delete or Backspace removes the shortcut, which they also do outside recording |
| Pointer and touch | A click starts recording |
| Accessibility | Role `Button`; name from the label; the keys, or the request for new ones, as its value; an error as its description, with the invalid state |
| Announcements | An error is announced politely when it appears |
| Platform profile | The notation of shortcuts ([13](13-patterns.md) §2) |
| Text | An error says why the keys cannot be taken and names the command that has them |
| Motion | None |
| egui | A widget of our own in `ui-kit` |
| Tests | Standard, plus the refusal of the emergency-stop keys |
| Sources | R-UI-3; [16](16-safety-controls.md) §5 |

## 9. Switch

| Field | Content |
|---|---|
| Purpose | A setting that is on or off and takes effect at once. Not for a choice inside a form that is confirmed (check box, §3) or a tool that is on (toggle button) |
| Anatomy | Track with a thumb, label, hint below |
| Variants | None |
| Sizes | Track `size.icon-small` high and twice as wide, inside a target of `size.target-min`; the label is part of the target |
| States | Off: an empty track with the thumb at its left end; on: `accent.fill` with the thumb in `accent.on-fill` at its right end, so that the place of the thumb tells the state without colour; hover, focused; disabled, with the reason in the hint |
| Component tokens | The `component.check.*` tokens: a switch and a check box say the same in two situations |
| Keyboard | Space toggles |
| Pointer and touch | A click on the track or the label toggles on release; the thumb is not dragged |
| Accessibility | Role `Switch` with the toggled state; name from the label |
| Announcements | None |
| Platform profile | None |
| Text | The label says what is so while the switch is on ("Follow the system"), never "On" or "Off" |
| Motion | None |
| egui | A widget of our own in `ui-kit` that shares its row with the check box |
| Tests | Standard |
| Sources | Read 2026-12-24: Microsoft, "Guidelines for app settings" (2026-12-16); GNOME Human Interface Guidelines, "Switches"; Nielsen Norman Group, "Toggle-Switch Guidelines" (2018-07-29) |
