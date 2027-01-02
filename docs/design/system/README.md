# Design system

> **Doc type:** Living spec — version 1c. Last reviewed: 2026-12-29.

The design system of Spurwerk (R-UI-23, ADR-0012 rule 4): the one set of principles, design
tokens, components, patterns and writing rules that every part of the UI follows. It is built from
the [research](../research/README.md) and its [synthesis](../research/05-synthesis.md); each rule
names the section of the research it rests on. The `theme` crate holds the values, `ui-kit`
implements the components by composing Flieder UI widgets, and the gallery shows them (R-UI-17).

The [Flieder UI integration rules](../shared-components.md) apply even to a component
used only by Spurwerk (ADR-0071). Specify it here, implement and test its behaviour in
Flieder UI, then integrate the reviewed release. Dimmed, System contrast and safety
controls retain their own rules alongside the four common modes.

## Versions

Version 1 comes in three changes, so that each can be reviewed on its own:

- **Version 1a, the foundations:** principles, the design-token architecture, colour and themes,
  typography, layout and density, motion, the writing style of UI texts, and the format in which
  components are specified.
- **Version 1b:** the components and their tables, the interaction patterns, the
  plan canvas and its overlays with the role-mapping table of the accessible alternative, the
  control-panel and throttle patterns, the reserved safety controls with the emergency-stop
  shortcut and symbol, the iconography, and the print style.
- **Version 1c, this version:** the brand: the symbol, the wordmark, the logo, the app icon, the
  organisation avatar and the social preview (O-77), with their files in
  [`branding/`](../../../branding/README.md).

No UI code beyond the M0a spikes is written before version 1 is complete and @greluc has reviewed
it (ADR-0012 rule 1); version 1 was completed and reviewed on 2026-12-09, and later changes are
reviewed in their pull requests.

## Decisions it rests on

| Point | Decision, 2026-12-09 (@greluc) | Where |
|---|---|---|
| O-78 | Bundled high-contrast themes, plus a System contrast theme built at run time from the colours a platform hands over; text follows the platform's text scaling up to the platform's maximum | [03](03-colour-and-themes.md) §1 to §3, [04](04-typography.md) §6 |
| O-79 | Sentence case for every UI text in every language that has letter case | [07](07-writing-style.md) §2 |
| O-80 | The on-screen emergency stop fires on press and is red with a text label and a symbol, without the yellow of machinery; completed in version 1b: an octagon outline with a bar as its symbol, Shift+Escape on every platform and Pause where the key exists as its shortcut | [03](03-colour-and-themes.md) §7, [16](16-safety-controls.md) §1, §3, §5 |
| O-81 | A neutral set of control-panel states of our own: grey steps for normal states, colour only for a deviation; the accent marks interaction only | [03](03-colour-and-themes.md) §5, §8 |
| O-82 | Noto Sans for text and Noto Sans Mono for numbers, both under the SIL Open Font Licence 1.1, under rule 2 of ADR-0022 | [04](04-typography.md) §1 |

[ADR-0072](../../adr/0072-flieder-brand-and-media.md) sets the current Flieder palettes,
precise and touch sizes, proportional Tabler outlines, motion and document editions. Keep
one primary action per context and test the actual theme profiles. The tables record the
original design reviews. Apply ADR-0072 wherever it supersedes a review choice.

Version 1b rests on these choices of @greluc on 2026-12-09:

| Question | Decision | Where |
|---|---|---|
| Track power | The power symbol with a label that states the state; "off" adds the warning symbol | [16](16-safety-controls.md) §4 |
| Place of the safety controls | The trailing end of the toolbar in every window, at least 48 dip high | [16](16-safety-controls.md) §2 |
| Releasing the emergency stop | One activation in the notice band; track power stays off, throttles at 0 | [16](16-safety-controls.md) §6 |
| Real hardware or virtual layout | A label with a symbol in every operation view and the status bar, no coloured frame | [16](16-safety-controls.md) §7 |
| Control panel | A schematic on a grid at 0°, 45° and 90°, edited only in the Plan workspace | [15](15-control-panel-and-throttle.md) §2 |
| Signal aspects | Lamp colours as on prototype signals, each with a shape of its own | [15](15-control-panel-and-throttle.md) §4 |
| Throttle | A vertical slider, a rotary knob as an option; a direction change brakes to 0; digit keys switch F0 to F9 | [15](15-control-panel-and-throttle.md) §6 |
| Mouse wheel on canvases | Scrolls; Ctrl or ⌘ zooms; a setting swaps them | [14](14-plan-canvas.md) §3 |
| Canvas grid | Dots, switchable | [14](14-plan-canvas.md) §2 |
| Polarity | Orange for A, turquoise and dashed for B | [14](14-plan-canvas.md) §5 |
| Toolbars | Icons only, with name and shortcut in the tooltip | [10](10-components-actions.md) §3 |
| Destructive actions | A standard button with error-coloured label and border; a red fill is the emergency stop's alone | [13](13-patterns.md) §7 |
| Decoder writes | One confirmation per batch, after an automatic backup | [13](13-patterns.md) §8 |
| Print | Four document editions, Light on paper and Dark on screen, with a monochrome proof | [17](17-print-style.md) §1 |

Version 1c rests on the choices of @greluc on 2026-12-09 listed in [18](18-brand.md) §1.

## Files

| File | Contents |
|---|---|
| [`01-principles.md`](01-principles.md) | The principles every rule below serves |
| [`02-design-tokens.md`](02-design-tokens.md) | Token layers, names, kinds, units, declared contrast pairs and the token tests |
| [`03-colour-and-themes.md`](03-colour-and-themes.md) | The six themes, following the platform, the accent, status, safety and control-panel colours, with every value and every measured contrast |
| [`04-typography.md`](04-typography.md) | Typefaces, weights, the type scale, numbers, the text floor and scaling |
| [`05-layout-and-density.md`](05-layout-and-density.md) | Base unit, spacing, density and targets, shape, lines, reflow and the smallest-window test |
| [`06-motion.md`](06-motion.md) | Durations, easing, when motion is used, reduced motion and blinking |
| [`07-writing-style.md`](07-writing-style.md) | Voice, capitalisation, labels, buttons, errors, numbers and units |
| [`08-component-format.md`](08-component-format.md) | The table every component gets, and the register of deviations that egui forces |
| [`09-iconography.md`](09-iconography.md) | The icon set, sizes, colour, the register of meanings and our own railway symbols |
| [`10-components-actions.md`](10-components-actions.md) | Button, toggle button, toolbar, menu bar and menus, context menu |
| [`11-components-input.md`](11-components-input.md) | Text field, number field, check box, radio group, drop-down list, slider, search field, shortcut field, switch |
| [`12-components-containers.md`](12-components-containers.md) | Window and docked panel, tabs, dialog, inspector, table and list, tree, status bar, tooltip, progress indicator, toast |
| [`13-patterns.md`](13-patterns.md) | Platform profile, Escape and Enter, keyboard, selection, undo and confirmation, destructive actions, decoder writes, feedback and messages |
| [`14-plan-canvas.md`](14-plan-canvas.md) | Layers, navigation, tools, selection and snapping, overlays, the accessible alternative with its role table, the 3D view |
| [`15-control-panel-and-throttle.md`](15-control-panel-and-throttle.md) | The control-panel model, its elements and signal aspects, operating it, the throttle with its train camera, and the camera panel |
| [`16-safety-controls.md`](16-safety-controls.md) | Emergency stop and track power: place, look, shortcut, notice band, release, real or virtual hardware |
| [`17-print-style.md`](17-print-style.md) | Prints and exported files: tokens, lines and type, printing without colour, page furniture |
| [`18-brand.md`](18-brand.md) | The symbol, the wordmark, the logo, clear space and minimum size, the app icon, the avatar, the social preview and the README heading |

## Changing the design system

- A UI element that needs something the design system lacks changes the design system first, in
  the same change or before it (ADR-0012 rule 4).
- A new or changed token follows [02](02-design-tokens.md) §8: its comment in the default theme, a
  value in every bundled theme, its declared contrast pairs, and the gallery.
- A rule that egui cannot meet is recorded in the register of [08](08-component-format.md) §2,
  never left silent.
- A changed value updates the tables of [03](03-colour-and-themes.md) with newly measured
  contrasts in the same change.

## Units

Every length is in **dip**, the logical pixel of the platform: the effective pixel of Windows, the
point of Apple and the logical pixel of GNOME and KDE. Whether egui's logical pixel equals it on
each platform is checked in the M0 spike ([research](../research/05-synthesis.md) §4). On
Windows it does: at a display scale of 150 % eframe 0.38.0 reports 1.5 physical pixels per egui
point (checked 2026-12-09); on Linux only the scale of 100 % has been checked so far, and macOS
waits for a Mac. Durations are in milliseconds; colours are sRGB.
