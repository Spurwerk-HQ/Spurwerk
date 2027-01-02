# Components: containers and feedback

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-30.

Windows, panels, dialogs, tabs, the inspector, tables, trees, the status bar, tooltips, progress
indicators and toasts, each in the table of [08](08-component-format.md) §1, with the standard
tests of [10](10-components-actions.md). The notice band is in [16](16-safety-controls.md) §6.
Sources: R-UI-1, R-UI-2, the [synthesis](../research/05-synthesis.md) §2.6 to §2.9 and parts 01
§7, 02 §7 and §8 and 03 §3 of the research.

Apply the [density rules](05-layout-and-density.md#2-density-and-targets) to narrow
groups. Keep the menu reachable and let an overflowing strip scroll to the focused tab.
Use the full accessible name and tooltip for an abbreviated tab. A shared overflow
chooser and responsive panes require a compatible Flieder UI release. Preserve the
saved docking arrangement as the window changes size.

## 1. Window and docked panel

| Field | Content |
|---|---|
| Purpose | The main window holds the workbench of five workspaces (R-UI-1); docked panels hold its views and tools and can float or move to another screen (R-UI-2); under Wayland the desktop, not the app, moves a window to another screen (O-88) |
| Anatomy | Native window frame; menu bar; toolbar; workspace switcher; docking area of panels, each with a header (title, a button with the panel's menu) and content, and a line between two of them; status bar. Panels in one place share a header with a tab for each |
| Variants | Main window; floating panel window; throttle window |
| Sizes | Main window at least 800 × 600 dip ([05](05-layout-and-density.md) §7); floating panel window at least 400 × 300 dip, 480 × 360 dip when a panel begins to float; panel headers `size.control`; a separator is drawn `stroke.hairline` wide and is grabbed within `space.1` on both sides; moving it leaves each panel at least 96 dip |
| States | Panel focused (its header title in `type.body-strong`), unfocused, collapsed |
| Component tokens | `component.panel.fill` → `surface.panel`; `component.panel.header-fill` → `surface.window`; `component.panel.separator` → `border.hairline` |
| Keyboard | F6 and Shift+F6 cycle the panels of the window; a panel's menu offers "Move to…", a dialog that asks for the window, the panel there and the position beside it, and "Float", the keyboard way to docking; a separator is a Tab stop after the panels, and the arrow keys across it move it by `space.4`. "Full screen…" and its shortcut ([13](13-patterns.md) §2) act on the window that has the focus |
| Pointer and touch | Drag a header to dock it within its window; release it outside the window to float it there, or over another of the app's windows to dock it into that window's first group (no preview across windows); drag a separator to resize |
| Accessibility | The window is `Window` and each panel a `Group`, each named by its title; the title of a floating window lists its panels. The titles of panels in one place are a `TabList`. A separator is a `Splitter` named after the panel before it, with its orientation and that panel's share in per cent as its value |
| Announcements | None |
| Platform profile | Native decorations and caption buttons; no custom title bar (part 02 §7). Under Wayland the compositor places floating panel windows, and a header released over another of the app's windows docks there only when the compositor reports the pointer's enter within 250 ms, as Mutter does; otherwise it floats, and "Move to…" moves it (O-89, ADR-0040 rule 2). Every window can go full screen on a monitor the user chooses, as the paragraphs below this table say (R-UI-30) |
| Text | Panel titles are nouns |
| Motion | None for docking; `motion.normal` for a collapsing panel, none under reduced motion |
| egui | **Integration target.** Flieder UI panels in eframe windows, each floating panel window a native viewport of its own; `egui_tiles` for the docking layout (ADR-0033). **Current implementation.** eframe windows, each floating panel window a native viewport of its own; `egui_tiles` for the docking layout (ADR-0033); egui 0.38.0 leaves the window's node unnamed, so Orca announces the window only as "frame" ([emilk/egui#9328](https://github.com/emilk/egui/issues/9328)), and exposes its panels as unnamed panes and each resize handle as a focusable separator without a name, so `ui-kit` gives the window and every panel the role and name above (O-37) and draws separators of its own. eframe 0.38.1 gives only the main window an AccessKit adapter, so a floating panel window exposes no node below its title bar ([emilk/egui#9342](https://github.com/emilk/egui/issues/9342)); until an egui release carries the fix, docking is the accessible way, a row of the register of egui deviations ([08](08-component-format.md) §2) records the gap, and while the main window's AccessKit adapter is active, floating a panel shows a notice in the notice band, announced politely, that the window cannot be read yet and that docking brings the panel back, until the user dismisses it (O-92, ADR-0049) |
| Tests | Standard, plus the docking check of ADR-0033 on Windows, X11 and Wayland, under XWayland for the setting of ADR-0040 rule 3, and on macOS once a Mac is available (O-74); under Wayland also on KWin for the drop by the pointer's enter; the tree test checks every window's tree, and once egui gives floating windows an adapter, a test asserts one for every open window (O-92) |
| Sources | R-UI-1, R-UI-2, R-UI-30; part 02 §7 and §8 item 4 |

Floating panel windows and throttle windows that show operation carry the safety controls
([16](16-safety-controls.md) §2).

**Full screen on a chosen monitor** (R-UI-30, ADR-0040 rule 4). "Full screen…" is in the View menu
of the main window and in the menu of every panel in a floating window. With one monitor the window
fills it at once. With several a dialog asks which one, in a drop-down list with the monitor of the
window chosen; its default button "Full screen" follows the list in the Tab order. The list numbers
the monitors from left to right and from top to bottom, gives each its size in pixels and marks the
one that shows the window: "Monitor 2 (2560 × 1440), here". The names that the systems give their
monitors are left out, because on Windows they mean nothing to the user. In full screen the item reads "Leave full screen". Escape
does not leave full screen, as it cancels only what is transient ([13](13-patterns.md) §3). The
window keeps its menu bar, its panel headers and its safety controls. Each window returns to its
full screen after a restart. When the monitor is not recognised again, the window opens as a normal
window, and the choice stays until the user goes into or leaves full screen.

## 2. Tabs

Use the shared Flieder workspace bar with a 3 dip navigation marker.
In Dark this marker is lime. A local view uses a tinted surface and a
separate 3 dip selection marker. Keep full names available on narrow strips.
Use one header for identity, navigation and status where space permits.
Protect the minimum size of safety controls before fitting any other content.
Keep 240 dip for the project summary when sharing the header with navigation.
Where the row cannot fit, keep the full title in the native window frame.
Allow the docking area to occupy the remaining window on wide displays.
The inspector keeps its own splitter and may move to another window.

| Field | Content |
|---|---|
| Purpose | Switches between views of the same level inside a panel or dialog |
| Anatomy | Tab list, tabs with label and optional icon, selection bar, tab panel |
| Variants | Panel tabs; document tabs with a close button; a page list, which stands in a column beside its page, for the pages of a dialog. Where the page would be narrower than 280 dip, the page list becomes a drop-down list above it |
| Sizes | Tabs `size.control` high, `space.3` on each side of the label; `space.2` when the row is too narrow for that |
| States | Selected: label `text.primary` and a bar of `stroke.selection-indicator` in `selection.indicator` at the edge towards the panel, in a page list at its left; unselected: `text.secondary`; hover, focused |
| Component tokens | `component.tab.label-rest` → `text.secondary`; `component.tab.label-selected` → `text.primary`; `component.tab.bar-selected` → `selection.indicator` |
| Keyboard | Arrow keys along the row or the column move between tabs and show their panel; Tab moves into the panel; Delete closes a document tab |
| Pointer and touch | A click selects on release |
| Accessibility | Roles `TabList`, `Tab` with the selected state, `TabPanel` |
| Announcements | None |
| Platform profile | None |
| Text | Short nouns; when the row is still too narrow, the longest labels truncate with an ellipsis and show in full in the tooltip |
| Motion | None |
| egui | The settings pages use `Choices::pages` with vertical tabs or a named selector. Docked panels use shared panel tabs where they fit and retain native windows. |
| Tests | Standard |
| Sources | Part 02 §7 |

## 3. Dialog

| Field | Content |
|---|---|
| Purpose | A decision or input the user must give before going on, or a self-contained task such as export settings |
| Anatomy | Title, content, button row |
| Variants | Modal; confirmation ([13](13-patterns.md) §6); with a preview, whose choices stand beside it, or above it where the window is too narrow for both; with pages, which a page list (§2) names |
| Sizes | Padding `space.6`; width from its content, at least 320 dip, reflowing at that width; with a table 480 dip, with pages 640 dip and with a preview 960 dip where the window has room; a dialog with pages is at least 448 dip high inside where the window has room, so that it keeps its size from page to page; these widths grow with the platform's text scale ([04](04-typography.md) §6); content higher than the window scrolls between the title and the buttons |
| States | Open; busy while its action runs, with the progress of [13](13-patterns.md) §9 |
| Component tokens | `component.dialog.fill` → `surface.raised`; `component.dialog.border` → `border.control`, with `stroke.contrast-border` in the high-contrast and System contrast themes |
| Keyboard | Focus starts on the first field, which in a dialog with pages is their list, or, in a confirmation, on the safe button; Tab stays inside a modal dialog; Escape cancels; Enter activates a safe default; focus returns to the control that opened it |
| Pointer and touch | Buttons as in [10](10-components-actions.md) §1; a click outside does nothing |
| Accessibility | Role `Dialog`, `AlertDialog` for a confirmation; name from the title; the content's first paragraph as description |
| Announcements | The title and description are read when it opens |
| Platform profile | Button order ([13](13-patterns.md) §2) |
| Text | The title asks or names the task; buttons name outcomes, never OK, Yes or No ([07](07-writing-style.md)) |
| Motion | `motion.normal` to open; none under reduced motion |
| egui | **Integration target.** A Flieder UI dialog in a modal layer below the safety controls' layer ([16](16-safety-controls.md) §2). **Current implementation.** A widget of our own in `ui-kit` on egui's modal layer, below the safety controls' layer ([16](16-safety-controls.md) §2); egui 0.38.0's `Modal` is a `Dialog` without a name and without the modal flag ([emilk/egui#9085](https://github.com/emilk/egui/issues/9085)), so `ui-kit` names it from the title, marks it modal and gives it its place on the screen (O-37). egui drops the focus of the widget behind a modal layer; `ui-kit` gives it back in the frame after the dialog closed |
| Tests | Standard, plus focus return and the safety controls staying operable while it is open |
| Sources | Part 02 §7 and §8 item 5; part 03 §3.4 |

## 4. Inspector

| Field | Content |
|---|---|
| Purpose | Shows and edits the exact values of the selection; with the object list, the canvases' accessible alternative (R-UI-25) |
| Anatomy | Header with the selection's name and kind; sections with a heading; rows of label and field |
| Variants | One object; several objects, showing shared values and "Mixed" where they differ. Heights are clearable fields, one for each end, and the grade between two ends is a read-only field in words, "2.5 % up"; what the track lies on and what covers it can be set for several pieces. A drawing object that can stand for something has the section "Meaning" with a drop-down list, and benchwork the fields of its timber under it |
| Sizes | Rows `size.control`; labels in a column of their own, fields aligned |
| States | Empty (nothing selected); read-only values for facets the workspace cannot edit |
| Component tokens | The panel and field tokens |
| Keyboard | Tab moves through the fields; each edit is a command with undo |
| Pointer and touch | As its fields |
| Accessibility | Each section a `Group` named by its heading; fields named by their labels |
| Announcements | None |
| Platform profile | None |
| Text | Labels without colon ([07](07-writing-style.md)); units as in the number field |
| Motion | None |
| egui | A Flieder UI layout composed in `ui-kit`. egui 0.38.0's `heading` is a plain label ([emilk/egui#9086](https://github.com/emilk/egui/issues/9086)), so Flieder UI gives section headings the `Heading` role (O-37) |
| Tests | Standard, plus the multiple-selection states |
| Sources | Part 03 §3.1; R-UI-25 |

## 5. Table and list

Design D uses a 4 dip marker followed by 1 dip of space at the leading
edge of selected rows. Reserve the same space in every row and the header.
Emphasise the first text identifier. Expose both the selection state and
the localised selection description, clearing both on deselection.

| Field | Content |
|---|---|
| Purpose | Rows of objects with their properties: the object list, parts lists, address plans, rolling stock, findings |
| Anatomy | Column headers, rows, cells, selection, sort marks |
| Variants | Table with columns; single-column list; choice table, in which every row is chosen or not and a column says in words what follows from it |
| Sizes | Rows `size.control` when cells hold fields, `size.row-dense` when read-mostly; headers in `type.caption-strong` |
| States | Row rest, hover (`surface.hover`), selected (`selection.fill`, `selection.on-fill` and the indicator bar), focused; column sorted ascending or descending, with the `chevron-down` symbol turned to match |
| Component tokens | `component.table.row-hover` → `surface.hover`; `component.table.row-selected` → `selection.fill`; `component.table.text-selected` → `selection.on-fill`; `component.table.indicator` → `selection.indicator`; `component.table.header` → `text.secondary` |
| Keyboard | Arrows move; Home and End go to the first and last row; Page Up and Page Down by a page; Space selects; Shift extends; the primary modifier adds or removes a row; typing jumps to a match; Enter opens the row; Delete removes the selected rows where the table allows it; Up from the first row leads to the titles, where Enter or Space sorts |
| Pointer and touch | A click selects; a click on a header sorts. In a choice table a click, Space and Enter choose the row or leave it out and change no other row, and Shift chooses the rows on the way as well |
| Accessibility | With selection: `Grid`, `Row`, `GridCell` and `ColumnHeader`, selected on the row and on each of its cells; a list `ListBox` and `ListBoxOption`. Without selection: `Table`, `Row`, `Cell` and `ColumnHeader`; a list `List` and `ListItem`. Rows and cells have a label of their own. The sort direction as property and in words in the header's label. Expose the full row count even when drawing rows on demand. Corrected 2026-12-29: use the same zero-based index for `row_index` and [`position_in_set`](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/accesskit/src/lib.rs#L2308-L2317) in AccessKit 0.25.2. The index must be smaller than `size_of_set`. Windows and Linux pass on the set size and position; on macOS neither reaches VoiceOver. Corrected 2026-12-23: `Table`, `Row` and `Cell` lose the selected state on Windows, and `List` is no selection container (accesskit_windows 0.35.3, accesskit_consumer 0.39.3) |
| Announcements | None |
| Platform profile | The modifier for adding to the selection |
| Text | Numbers in `type.number`, aligned at the end; long text truncates with an ellipsis and shows in full in the tooltip. A panel whose rows open a form with everything leaves out the last columns while the titles do not fit |
| Motion | None |
| egui | Implement the custom table chosen by @greluc on 2026-12-23 (04 §10) in Flieder UI. Share rows, selection and keyboard code with the tree (§6). Rows and cells take their ids from the object, not from the index, so focus stays with the object after sorting. The table holds one focus and names the current cell or row as active descendant, because egui drops the focus of a widget it does not draw. Checked with NVDA, Narrator and Orca once built (O-37). The reviewed egui_extras 0.38.1 table has no table, row or cell nodes, and NVDA reads its focused row as an unnamed group ([emilk/egui#8700](https://github.com/emilk/egui/issues/8700)) |
| Tests | Standard, plus 100 000 rows for speed and the row count |
| Sources | [04](04-typography.md) §4; [05](05-layout-and-density.md) §2 |

## 6. Tree

| Field | Content |
|---|---|
| Purpose | A hierarchy: layers, the Collection's groups, a decoder's CV groups |
| Anatomy | Rows with indentation, an expand symbol, an icon and a label |
| Variants | One |
| Sizes | As the table's rows; indentation `space.4` per level |
| States | As the table's rows; expanded, collapsed |
| Component tokens | The `component.table.*` tokens |
| Keyboard | Right expands or moves to the first child; Left collapses or moves to the parent; otherwise as the table |
| Pointer and touch | A click on the symbol expands; a click on the row selects |
| Accessibility | Roles `Tree` and `TreeItem` with expanded and selected states and the level |
| Announcements | None |
| Platform profile | None |
| Text | As the table |
| Motion | None |
| egui | A custom Flieder UI widget composed in `ui-kit` |
| Tests | Standard |
| Sources | Part 02 §6.2 (the Tree role on each platform) |

## 7. Status bar

| Field | Content |
|---|---|
| Purpose | Lasting states of the whole app: the backend label, warnings such as a missing external stop input, the last message, the pointer's coordinates |
| Anatomy | Segments separated by hairlines |
| Variants | One per window that has a toolbar |
| Sizes | Non-interactive segments use the line height of `type.caption` or `type.number-caption` with `space.1` padding. Keep full targets for actions and scroll the workspace separately from status and safety controls. |
| States | A segment with a warning shows the warning symbol and text |
| Component tokens | `component.status-bar.fill` → `surface.window`; `component.status-bar.text` → `text.secondary`; a warning segment's text → `text.primary` |
| Keyboard | Its links and buttons are in the Tab order of the window's last region |
| Pointer and touch | A segment with more detail opens it on click |
| Accessibility | Role `Status`; its message segment a polite live node |
| Announcements | Polite: new messages |
| Platform profile | None |
| Text | Short; coordinates in the Project's units |
| Motion | None |
| egui | A Flieder UI status bar whose live node keeps a fixed id ([13](13-patterns.md) §10) |
| Tests | Standard |
| Sources | [16](16-safety-controls.md) §4 and §7 |

## 8. Tooltip

| Field | Content |
|---|---|
| Purpose | The name and shortcut of a control, or the full text of a truncated one. Never needed information (part 02 §8 item 16) |
| Anatomy | Text in a small box |
| Variants | One |
| Sizes | Padding `space.1` and `space.2`; text `type.caption`; at most 60 characters a line |
| States | Shown, hidden |
| Component tokens | `component.tooltip.fill` → `surface.raised`; `component.tooltip.border` → `border.control`; `component.tooltip.text` → `text.primary` |
| Keyboard | Shows at once when its control gets keyboard focus; Escape hides it |
| Pointer and touch | Shows after `delay.tooltip`; stays while the pointer is over the control or the tooltip; long press on touch |
| Accessibility | Role `Tooltip`; its text is the control's description; actions `ShowTooltip`, `HideTooltip` |
| Announcements | None beyond the description |
| Platform profile | None |
| Text | Name, then the shortcut in the platform's notation, sentence case |
| Motion | `motion.fast` to appear; none under reduced motion |
| egui | A Flieder UI tooltip |
| Tests | Standard, plus WCAG 2.2 SC 1.4.13 (dismissible, hoverable, persistent) |
| Sources | Part 02 §7 and §8 item 16 |

## 9. Progress indicator

| Field | Content |
|---|---|
| Purpose | Shows that work is running ([13](13-patterns.md) §9) |
| Anatomy | Determinate: track, fill, per-cent figure, Cancel button. Busy: a mark |
| Variants | Determinate; busy |
| Sizes | Bar 4 dip high; busy mark `size.icon-small` |
| States | Running, cancelled, failed (with the error symbol and text) |
| Component tokens | `component.progress.track` → `surface.sunken`; `component.progress.fill` → `text.primary`; `component.progress.border` → `border.control` |
| Keyboard | Cancel is a button |
| Pointer and touch | Cancel is a button |
| Accessibility | Role `ProgressIndicator` with value and value text |
| Announcements | Polite when the work ends or fails |
| Platform profile | None |
| Text | "Exporting… 40 %" |
| Motion | The busy mark turns with `motion.slow` per step; under reduced motion it is a static mark beside the text "Working" ([06](06-motion.md) §4) |
| egui | Flieder `progress::show_task` receives the fraction, task name and localised progress text. |
| Tests | Standard, plus the reduced-motion form |
| Sources | Part 03 §3.5 |

## 10. Toast

| Field | Content |
|---|---|
| Purpose | Reports finished background work or a minor result. Never a safety event, never the only route to a message ([13](13-patterns.md) §10) |
| Anatomy | Box with text, an optional status symbol, at most one action, a close button |
| Variants | Neutral; success; error with its symbol |
| Sizes | Width at most 360 dip; text `type.body` |
| States | Shown, paused while hovered or focused, gone |
| Component tokens | `component.toast.fill` → `surface.raised`; `component.toast.border` → `border.control`; `component.toast.text` → `text.primary` |
| Keyboard | F6 reaches it while it shows; Escape closes it |
| Pointer and touch | The action and the close button act on release |
| Accessibility | Role `Status` as a polite live node |
| Announcements | Polite |
| Platform profile | Stays as long as the platform's message duration where it is reported, otherwise `delay.toast` (part 02 §8 item 18) |
| Text | One sentence; the action a verb |
| Motion | Show immediately, with no transition, at every motion setting |
| egui | A Flieder UI toast placed by `ui-kit` at the trailing bottom corner of the window |
| Tests | Standard, plus pausing and the message log entry |
| Sources | Part 02 §8 item 18 |

## 11. Tool line

| Field | Content |
|---|---|
| Purpose | Names the tool in use below a canvas, says what the pointer does with it and ends it ([13](13-patterns.md) §22) |
| Anatomy | Name, hint, and at the trailing end the button "Done" while there is a tool to end |
| Variants | One |
| Sizes | Height `size.control` plus `space.1` above and below, the same with every tool; name `type.body-strong`, hint `type.body` |
| States | With and without the button; where the room is short, first the hint and then the name is cut with an ellipsis |
| Component tokens | None of its own: `surface.panel`, `border.hairline`, `text.primary` for the name, `text.secondary` for the hint |
| Keyboard | The button follows the canvas in the Tab order; Escape on the canvas does the same |
| Pointer and touch | A cut text shows in full in the tooltip |
| Accessibility | Role `Status`, named after the tool, with the hint as its description; a polite live node |
| Announcements | Polite: another tool |
| Platform profile | None |
| Text | The hint says what to do with the pointer, the most important words first |
| Motion | None |
| egui | A widget of our own in `ui-kit` |
| Tests | Standard, plus places too narrow for the text |
| Sources | [13](13-patterns.md) §22 |
