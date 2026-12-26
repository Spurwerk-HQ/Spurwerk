# Layout and density

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-26.

Base unit, spacing, sizes, shape, lines and the rules for small windows. Sources: the
[synthesis](../research/05-synthesis.md) §2.6 and §2.7.

## 1. Base unit and spacing

Every position and size is a multiple of the base unit of 4 dip, except stroke widths.

| Token | dip | Used for |
|---|---|---|
| `space.1` | 4 | Between an icon and its label; inside dense rows |
| `space.2` | 8 | Between related controls; padding inside controls |
| `space.3` | 12 | Padding of panels and popovers |
| `space.4` | 16 | Between groups in a panel or dialog |
| `space.6` | 24 | Padding of dialogs; between sections |
| `space.8` | 32 | Between major regions of a page |

## 2. Density and targets

Compact by default, as a desktop workbench needs (decided by @greluc on 2026-12-09).

| Token | dip | Used for |
|---|---|---|
| `size.control` | 28 | Height of buttons, fields, drop-downs and list rows at a UI scale of 100 % |
| `size.row-dense` | 24 | Rows of read-mostly tables and the object list |
| `size.target-min` | 24 | The smallest pointer target anywhere (WCAG 2.2 SC 2.5.8) |
| `size.touch-target` | 40 | Targets of the control panel and the throttles when used by touch |
| `size.safety-min` | 48 | The smallest side of the emergency-stop and track-power controls |
| `size.panel-cell` | 32 | A cell of the control-panel grid at a zoom of 100 % ([15](15-control-panel-and-throttle.md) §2) |
| `size.handle` | 8 | The drawn size of a selection handle on a canvas; it is hit within `size.target-min` |

- A control's height is its text's line height plus padding ([04](04-typography.md) §6); the
  values above are what that gives at 100 %.
- WCAG 2.2 accepts a smaller target when enough space surrounds it; the design system uses no
  target smaller than 24 dip, so the exception is never needed.
- The emergency stop and track power stand apart from the edges of the window and from other
  controls by at least `space.4`; [16](16-safety-controls.md) §2 places them.
- Icon sizes and the icon stroke are in [09](09-iconography.md) §2.

## 3. Shape

| Token | dip | Used for |
|---|---|---|
| `radius.control` | 2 | Buttons, fields, drop-downs, check boxes, chips, tooltips |
| `radius.none` | 0 | Panels, tables, canvases, menus, popovers, docked windows, the selection |

Round shapes only where the shape carries meaning: radio buttons, signal lamps and round knobs.

## 4. Lines and depth

| Token | dip | Used for |
|---|---|---|
| `stroke.hairline` | 1 | Separators between panels, rows and groups (`border.hairline`) |
| `stroke.control` | 1 | Outline of a control (`border.control`) and of the primary button (`accent.edge`) |
| `stroke.hover` | 0 | Outline of what is under the pointer or pressed (`border.hover`); 2 dip in System contrast ([03](03-colour-and-themes.md) §3) |
| `stroke.focus` | 2 | The focus ring (`focus.ring`), with a 1 dip inner line (`focus.inner`) between it and the element |
| `stroke.selection-indicator` | 3 | The bar at the leading edge of a selected row (`selection.indicator`) |
| `stroke.contrast-border` | 2 | Borders of transient surfaces in the high-contrast and System contrast themes |

| Token | Dash and gap (dip) | Used for |
|---|---|---|
| `pattern.dash` | 9, 6 | Shunting routes on the control panel, polarity B on the plan canvas |
| `pattern.dot` | 1, 6, with round caps | The unknown state on the control panel |

- **No shadows, no gradients, no blur.** Depth comes from the surface step and a line: a menu or
  popover is `surface.raised` with a `border.control` outline.
- **The focus indicator** surrounds the whole element, is never covered by another element, and
  always differs from the selection (synthesis §2.7; WCAG 2.2 SC 2.4.7, 2.4.11). Of its two tones,
  at least one meets 3:1 against every colour it can sit on ([03](03-colour-and-themes.md) §11).

## 5. Composition

- Panels align their content to one column grid of `space.2` steps; labels and fields line up.
- Related controls sit `space.2` apart, groups `space.4`.
- A toolbar groups its tools with a hairline between groups, not with boxes.
- Empty space is part of the layout; a panel is not filled to its edges.

## 6. Reflow

Panels, dialogs, lists and forms work at a width of 320 dip with vertical scrolling only; canvases,
data tables and toolbars may scroll in both directions (WCAG 2.2 SC 1.4.10, synthesis §2.6).

## 7. The smallest window

- The main window's smallest size is 800 × 600 dip.
- **Smallest-window test**, from M1 in the UI tests: every view at 800 × 600 dip, and every panel
  and dialog at 320 dip wide, in `en-GB` and `de-DE`, at UI scales of 100 % and 200 %. It passes
  when no text is cut without a tooltip and a full accessible name, no element overlaps another,
  and every function stays reachable.
- German texts are the longest of the two bundled languages, so they find the tight spots first.

## 8. Titles

Every window and dialog names its purpose and, where it belongs to one, the Project (WCAG 2.2
SC 2.4.2, synthesis §2.6).

## 9. Limits for themes

A theme may change the lengths and text styles, but not so far that a safety control shrinks, or
grows or is pushed out of the smallest window. The limits are multiples of the value in Dark, the
default theme. A value outside them falls back as [02](02-design-tokens.md) §6 says.

| Tokens | Smallest | Largest |
|---|---|---|
| What the safety controls are laid out with: `space.1` to `space.4`, `size.safety-min`, `size.icon`, `size.icon-large`, and the font size and line height of `type.safety` | 1 | 1.5 |
| The lines they are drawn with: `stroke.hairline`, `stroke.control`, `stroke.focus`, `stroke.selection-indicator`, `stroke.icon` | 1 | 2 |
| Every other length and text style | 0; a font size at least 12 dip | 2 |
| `radius.control`, `radius.none`, which take up no room | none | none |

`stroke.hover` is 0 in Dark, so its limits are multiples of `stroke.contrast-border`.
