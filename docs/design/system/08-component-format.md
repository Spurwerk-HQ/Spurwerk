# Component format and egui deviations

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-28.

The table that specifies every component of the design system, and the register of the places
where egui forces the UI to deviate from it. The components of version 1b use this table in
[10](10-components-actions.md) to [12](12-components-containers.md) and
[15](15-control-panel-and-throttle.md) and [16](16-safety-controls.md); the M0 spikes recorded
the register's first rows, and ADR-0001 names it as the place for every deviation `ui-kit` cannot
avoid. Sources: the [synthesis](../research/05-synthesis.md) §2.8 and §2.9.

## 1. The component table

Every component gets one table before implementation (ADR-0012 rule 4). Components of one
kind share a file, such as [input](11-components-input.md). The egui rows specify the required
behaviour. They make no claim that a released version already supports it.

Follow the [Flieder UI integration rules](../shared-components.md) for all components and
variants, including custom controls for a single view. Check the public API, implement and
test missing behaviour in Flieder UI and document the extension there. In Spurwerk,
`ui-kit` implements the component by composing the reviewed API with product data,
messages and platform settings. Record missing capabilities before preparing the
integration. A local override cannot substitute for a reviewed release.

| Field | Content |
|---|---|
| Purpose | What the component is for, and what it is not for |
| Anatomy | Its parts, each with a name used by the component tokens |
| Variants | Named variants, such as primary and secondary; at most one primary per context ([01](01-principles.md) §6) |
| Sizes | The size tokens it uses ([05](05-layout-and-density.md) §2) |
| States | Rest, hover, pressed, focused, selected, disabled, read-only, error, busy, as they apply; for each, the token of every part |
| Component tokens | `component.<component>.<part>-<state>` and the role each refers to ([02](02-design-tokens.md) §1) |
| Keyboard | Keys, focus order, what Escape and Enter do |
| Pointer and touch | What acts on press and what on release; drag alternatives |
| Accessibility | AccessKit role, where the name comes from, states, value, actions, relations |
| Announcements | What is announced, polite or assertive |
| Platform profile | What differs per platform, read from the profile, never from the operating system in view code |
| Text | Its Fluent messages, how a long text wraps or is cut |
| Motion | Its motion tokens, and its still form under reduced motion ([06](06-motion.md) §4) |
| egui | The required Flieder UI widget or variant, the data supplied by `ui-kit` and any deviations under §2 |
| Tests | Accessibility-tree test, gallery entry, smallest-window test ([05](05-layout-and-density.md) §7) |
| Sources | The sections of the research and of this design system it rests on |

## 2. Register of egui deviations

If neither egui nor a custom Flieder UI widget can meet a design rule with reasonable
effort, record the deviation here before the UI ships with it. A deviation never touches a
safety control, a declared contrast pair or a second cue of a state.

| Component | Rule of the design system | What egui forces | How the UI handles it | Until | Approved |
|---|---|---|---|---|---|
| Every component that shows text | Text starts at the leading edge and runs in its script's direction ([04](04-typography.md) §7); languages in right-to-left scripts ([03](../../plan/03-requirements.md) R-L10N-9) | egui 0.38.0 has no bidirectional algorithm and no paragraph direction: a line that mixes right-to-left text with digits or Latin is laid out in logical order from the left, and a run that one font covers is shaped in one direction, which mirrors Latin words and numbers inside right-to-left text | No language pack in a right-to-left script is offered, and a user pack with right-to-left text installs with a warning; complex scripts that run left to right are supported (O-28) | egui supports bidirectional text ([emilk/egui#1016](https://github.com/emilk/egui/issues/1016)) | @greluc, 2026-12-09 |
| Objects on the plan canvas and the control panel ([14](14-plan-canvas.md) §6) | A selected object exposes the selected state to assistive technology (R-UI-25) | accesskit_windows 0.35.3, with egui 0.38.0, passes the selected state to UI Automation only for radio buttons, list and menu-list options, list items, tabs, tree items and grid cells, so the graphics roles of the canvas and their fallback lose it on Windows. On Linux, accesskit_unix 0.24.2 passes it to AT-SPI, but Orca 48.1 does not speak it for these roles (O-37) | On Windows and Linux the object's description says that it is selected; UI Automation reports it as the full description. The polite announcement of a selection change stays. Orca 48.1 reads the description once when it changes on the focused object, and twice when a selected object takes the focus, because it reads a panel's description also as its text. Whether NVDA and Narrator read it is checked when `ui-kit` builds the canvas | AccessKit passes the selected state for these roles on Windows, and Orca speaks it on Linux | @greluc, 2026-12-09; for Linux 2026-12-18 |
| Floating panel windows, throttle windows and a camera panel's own window ([12](12-components-containers.md) §1) | Every window exposes its tree to assistive technology (R-UI-24, R-UI-25) | eframe 0.38.1 gives only the main window an AccessKit adapter, so any other window exposes nothing below its title bar ([emilk/egui#9342](https://github.com/emilk/egui/issues/9342)) | Every panel works docked in the main window, the accessible way; while the main window's adapter is active, floating a panel shows a notice that the window cannot be read yet, until the user dismisses it; the user guide and the conformance statement name the gap (O-92, ADR-0049) | An egui release carries [emilk/egui#8810](https://github.com/emilk/egui/pull/8810), which a spike found to close the gap on Windows and Linux on 2026-12-22 (O-92), or another fix | @greluc, 2026-12-21 |

The M0 spikes recorded the first row from what they found about egui's text layout (O-28) and
the second from AccessKit on Windows and Orca on Linux (O-37). Each row needs @greluc's approval
and names the egui release it was found in, so that it is checked again when egui is updated.
