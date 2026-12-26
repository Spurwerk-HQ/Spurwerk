# Colour and themes

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-26.

The themes of Spurwerk and the colour role tokens of version 1, with every value and every
measured contrast. Token names follow [02](02-design-tokens.md) §2. Sources: the
[synthesis](../research/05-synthesis.md) §2.2 to §2.4 and parts 02 §6.1, 03 §4 and §5 and 04 §4 to
§6 of the research.

## 1. Themes

| Theme | Kind | For | Text minimum |
|---|---|---|---|
| Dark | Bundled; the default theme, which sets every token, and the theme the app starts with | Most work, at a desk or in the layout room | 4.5:1 |
| Light | Bundled | Bright rooms, print preview, users who prefer it | 4.5:1 |
| Dimmed | Bundled | Darkened layout rooms during a night session: lower luminance, no glare | 4.5:1 |
| High contrast dark | Bundled | The platform's high-contrast setting with a dark preference | 7:1 |
| High contrast light | Bundled | The platform's high-contrast setting with a light preference | 7:1 |
| System contrast | Built at run time from the platform's contrast colours (O-78) | Windows contrast themes | The user's colours |

The five bundled themes are those of R-UI-10 and O-35; System contrast is no theme pack and is
never written to disk.

## 2. Following the platform

Where the platform reports a setting (part 02 §6.1 of the research), the app follows it. eframe
passes on only the light or dark preference, and only on Windows; the app reads the other settings
itself (O-34, O-83).

| Setting | What the app does |
|---|---|
| Light or dark | Switches between a light and a dark theme that the user picks; Light and Dark unless changed |
| High contrast, with the colours handed over (Windows contrast themes) | Uses System contrast (§3) |
| High contrast, reported as on or off only (macOS "Increase contrast", GNOME high contrast). Corrected 2026-12-09: KDE was listed here, but its settings portal does not report high contrast (O-83) | Uses High contrast dark or High contrast light, after the light or dark preference |
| Shapes as well as colour (macOS, GNOME) | Nothing to switch: every state already has its shape (R-UI-5) |
| Reduce transparency (macOS) | Nothing to switch: version 1 has no translucent token |
| Accent colour | Not taken: the accent has a fixed meaning here (§5); a user theme may change its value |

The user can turn off following the platform and pick a theme by hand. Where the platform reports no
preference for light or dark, the app shows the theme that the user picked, Dark on the first start.
A platform that has no preference is not the same as one that does not report the setting at all:
the settings page says which of light or dark, high contrast and reduced motion the platform does
not report, also while the app does not follow it. Reduced motion and text scaling are covered in
[06](06-motion.md) §4 and [04](04-typography.md) §6.

## 3. System contrast

A Windows contrast theme hands the app the user's own colours, and an app that follows it draws
only with those colour pairs (part 02 §2 of the research). System contrast maps the roles onto
them:

| Role tokens | System colour |
|---|---|
| `surface.*`, `canvas.background`, `scene.background`, `scene.ground` | Window |
| `text.primary`, `text.secondary`, `border.*` except `border.hover`, `canvas.grid-*`, `scene.grid`, `focus.ring`, `accent.edge`, `selection.indicator` | Window text |
| `text.disabled` | Grey text |
| `text.link` | Hot light |
| `accent.fill`, `selection.fill`, `border.hover` | Highlight |
| `accent.on-fill`, `selection.on-fill`, `focus.inner` | Highlight text |
| Component tokens of buttons ([10](10-components-actions.md) §1) | Button face, button text; label and border of a disabled button: grey text |

- `status.*`, `safety.*`, `control-panel.*` and `canvas.polarity-*` take the values of High
  contrast dark when the window colour is darker than mid grey, and of High contrast light
  otherwise. Where such a value falls below its minimum against the window colour, the value of
  the other high-contrast theme is used, and the settings page names every safety token that this
  changes.
- The app does not check or change the user's other colours.
- Transient surfaces (menus, popovers, tooltips) get a border of 2 dip in Window text.
- Hover and pressed show a border of 2 dip in Highlight, because every surface is Window: the tokens
  `border.hover` and `stroke.hover` carry it, and the other themes set its width to 0.
- A button that destroys something shows Button text like the others; its label says what it does.

## 4. Surfaces, borders and text

- **Surfaces** step from `surface.window` (the frame) to `surface.panel` (docked panels) to
  `surface.raised` (menus, popovers, tooltips); `surface.sunken` is the inside of input fields and
  wells. Neighbouring surfaces differ by a small lightness step and a hairline, never by a shadow.
- **Hover and pressed:** `surface.hover` fills a control or row under the pointer and
  `surface.pressed` one being pressed; text on both meets the text minimum. The high-contrast
  themes keep these steps small, so that the error text keeps 7:1 on them.
- **Borders:** `border.hairline` separates panels and rows and carries no meaning;
  `border.control` outlines a control and meets 3:1, so that controls are found without their text
  (WCAG 2.2 SC 1.4.11).
- **Text:** `text.primary` for content and labels, `text.secondary` for supporting text, both at
  least 4.5:1 on every surface; `text.disabled` marks unavailable controls and is exempt from the
  minimum (SC 1.4.3), so it never carries information that is needed.
- **Links** (`text.link`) are always underlined, so that they never rely on colour (§5).

## 5. The accent

The accent is the deep violet `#3C1F66` in every theme (decided by @greluc on 2026-12-09).

| Token | Role | In the dark themes | In the light themes |
|---|---|---|---|
| `accent.fill` | Fill of the primary action and of the active tool | Deep violet | Deep violet |
| `accent.on-fill` | Text and symbols on the fill | White, or light grey in Dimmed | White |
| `accent.edge` | Lines in accent colour: the edge of the primary button, the marker of the active tool | A lighter violet that meets 3:1 | Deep violet |
| `selection.fill` | Background of selected rows and items | Deep violet | A violet tint, `#E6DFF2` |
| `selection.indicator` | A 3 dip bar at the leading edge of a selected row | Lighter violet | Deep violet |
| `focus.ring`, `focus.inner` | The two-tone focus indicator ([05](05-layout-and-density.md) §4) | Lighter violet and white | Deep violet and white |
| `text.link` | Links, underlined | Primary text colour | Deep violet |

- **Why one violet in every theme.** The deep violet has no text contrast on dark surfaces, and the
  lighter violet tints that do read as pink, which @greluc rejected; so in the dark themes the
  violet is a fill behind white text, a lighter violet draws only lines, and links are underlined
  primary text.
- **Uses:** the primary action, the selection, the focus, the active tool, a toggle button, check
  box or radio button that the user switched on, links, and on the control panel the elements of a
  route being entered.
- **Never:** a state of the layout or of operation, a status, a finding, a large surface,
  decoration, or a control-panel state (O-81). Violet has no meaning in indicator or safety
  standards, but colour-blind viewers see it as blue (part 03 §5.1), so no state in version 1 is
  blue. The one blue-green, polarity B on the plan canvas, is always dashed and never marks a
  selection ([14](14-plan-canvas.md) §5; decided by @greluc on 2026-12-09).
- **Selection and primary action** share the fill in the dark themes and differ in shape: the
  primary button has a 1 dip `accent.edge` outline, a selected row the 3 dip indicator bar. An
  element is never both.

## 6. Status

| Status | Base token, for symbols, borders and bars (3:1) | Text token, for words (4.5:1) | Symbol |
|---|---|---|---|
| Error | `status.error` | `status.error-text` | `alert-circle` ([09](09-iconography.md) §5) |
| Warning | `status.warning` | `status.warning-text` | `alert-triangle` |
| Success | `status.success` | `status.success-text` | `circle-check` |
| Information | none: `text.primary` | none: `text.primary` | `info-circle` |

- Red means danger or failure, yellow an abnormal condition, green normal (part 03 §4.3 to §4.5,
  **unverified** in detail). These meanings hold in every view and theme.
- Each status has two forms because one value cannot meet 4.5:1 as text and stay a strong
  colour on every surface: the base for symbols and bars, the text form for words.
- Information has no colour of its own: a blue would collide with the accent for colour-blind
  viewers (§5).
- A status always shows its symbol and its text; the colour is never the only cue.

## 7. Safety colours

- **Emergency stop** (O-80): `safety.stop-fill` with its label in `safety.stop-on-fill`, a text
  label and a symbol, firing on press. It does not borrow the red on yellow that machinery
  reserves for emergency-stop devices (part 03 §4.4, **unverified** in detail), because the
  software is no safety device (R-SAFE-6). Dark, Light and Dimmed share one strong red,
  `#DA1A32`, with a white label (decided by @greluc on 2026-12-09): a darker red falls below 3:1
  against the dark panels, where protan viewers see it as almost black (part 03 §5.1), and a
  lighter red with a dark label looks pale. The control's size, place, symbol and shortcut are in
  [16](16-safety-controls.md).
- **Track power** is shown by symbol and label, never by red or green alone (synthesis §2.3): off
  uses the warning symbol and `status.warning`, on a neutral symbol. The control has tokens of its
  own, `component.track-power.*` ([16](16-safety-controls.md) §4), so that it stays legible when a
  theme hides the text or the surfaces they refer to.
- **Short circuit** uses `status.error` and `control-panel.short-circuit` with its symbol, and is
  announced at once ([16](16-safety-controls.md) §8).
- These are safety tokens under R-UI-16 and ADR-0010 rule 7: a user theme cannot push them below
  their minimum.
- **Opposite states look different.** The distance of their colours in Oklab, measured as they show on
  `canvas.background` or, for a status, on `surface.panel`, has a minimum in every theme. It is a
  measure for the colours alone; pattern, width, shape and symbol still tell the states apart
  (R-UI-5). Oklab runs from 0 for the same colour to 1 from black to white.

| Pair | Least distance | Dark | Light | Dimmed | HC dark | HC light |
|---|---|---|---|---|---|---|
| `control-panel.occupied` and `control-panel.track-free` | 0.2 | 0.46 | 0.65 | 0.34 | 0.34 | 0.48 |
| `control-panel.signal-stop` and `control-panel.signal-proceed` | 0.2 | 0.30 | 0.27 | 0.26 | 0.33 | 0.25 |
| `status.error` and `status.success` | 0.2 | 0.30 | 0.27 | 0.26 | 0.33 | 0.25 |
| `status.error-text` and `status.success-text` | 0.2 | 0.23 | 0.25 | 0.22 | 0.28 | 0.23 |
| `control-panel.unknown` and `control-panel.track-free` | 0.1 | 0.25 | 0.13 | 0.21 | 0.27 | 0.10 |
| `control-panel.short-circuit` and `control-panel.track-free` | 0.1 | 0.21 | 0.22 | 0.19 | 0.19 | 0.17 |
| `control-panel.signal-stop` and `control-panel.signal-caution` | 0.1 | 0.20 | 0.15 | 0.17 | 0.25 | 0.13 |
| `control-panel.signal-caution` and `control-panel.signal-proceed` | 0.1 | 0.18 | 0.17 | 0.16 | 0.17 | 0.12 |
| `status.warning` and `status.success` | 0.1 | 0.18 | 0.17 | 0.16 | 0.17 | 0.12 |

Measured on 2026-12-26 with the values of §10 and rounded down to two decimals.

## 8. Control-panel states

A neutral set of our own (O-81, decided by @greluc on 2026-12-09): normal states are grey steps
that grow brighter and wider as they matter more, and only a deviation has a colour. No convention
of a prototype railway is copied; a theme pack that covers only the control-panel group can bring
regional colours.

| State | Colour token | Line | Second cue |
|---|---|---|---|
| Free | `control-panel.track-free` | Solid, 3 dip | none needed: the base state |
| Train route set | `control-panel.route` | Solid, 3 dip | Chevrons in the direction of travel |
| Shunting route set | `control-panel.route` | `pattern.dash`, 3 dip | The dash |
| Occupied | `control-panel.occupied` | Solid, 7 dip | Width; the train number where known |
| Unknown (missing feedback, failed detector, power error) | `control-panel.unknown` | `pattern.dot`, 5 dip | A question-mark symbol |
| Short circuit | `control-panel.short-circuit` | Solid, 5 dip | An exclamation-mark symbol |

- Flank protection, locked elements and the train position take the colour of their track's state
  and add marks or labels of their own ([15](15-control-panel-and-throttle.md) §3).
- Signals are lamps and keep the lamp colours of prototype signals, each aspect with a shape of
  its own: `control-panel.signal-stop`, `control-panel.signal-proceed` and
  `control-panel.signal-caution` ([15](15-control-panel-and-throttle.md) §4). They are the one
  exception to the neutral set (decided by @greluc on 2026-12-09).
- Unknown is never drawn as occupied (synthesis §2.3).
- In the high-contrast themes route and occupied share one colour and differ by width and symbol.
- The accent appears on the control panel only for focus, for the selection while editing, and
  for the elements of a route being entered.

## 9. Canvas

`canvas.background` is the ground of the plan canvas and the control panel; `canvas.grid-minor`
and `canvas.grid-major` draw the grid, which is an aid without a contrast minimum. The overlays of
the plan canvas are in [14](14-plan-canvas.md) §5: selection and focus use their role tokens, snap
targets `accent.edge`, and the two polarities `canvas.polarity-a` (orange, solid) and
`canvas.polarity-b` (turquoise, dashed). Layer colours that the user assigns are Project data,
not tokens (ADR-0010 rule 11).

The 3D view has `scene.background`, which refers to `canvas.background`, `scene.grid`, which
refers to `canvas.grid-major`, and `scene.ground` of its own, without a contrast minimum, because
the 3D view carries no information of its own ([14](14-plan-canvas.md) §7).

## 10. Values

| Token | Dark | Light | Dimmed | HC dark | HC light |
|---|---|---|---|---|---|
| `surface.window` | `#17181A` | `#ECEDEF` | `#0D0E0F` | `#000000` | `#FFFFFF` |
| `surface.panel` | `#1D1F22` | `#F7F8F9` | `#121314` | `#000000` | `#FFFFFF` |
| `surface.raised` | `#26292D` | `#FFFFFF` | `#191A1C` | `#000000` | `#FFFFFF` |
| `surface.sunken` | `#121315` | `#FFFFFF` | `#0A0B0C` | `#000000` | `#FFFFFF` |
| `surface.hover` | `#2E3136` | `#EEF0F2` | `#1D1F22` | `#141414` | `#EBEBEB` |
| `surface.pressed` | `#373A40` | `#E2E5E8` | `#232528` | `#1F1F1F` | `#DCDCDC` |
| `border.hairline` | `#2F3237` | `#D9DCE0` | `#24262A` | `#FFFFFF` | `#000000` |
| `border.control` | `#767B83` | `#7A7F87` | `#62666C` | `#FFFFFF` | `#000000` |
| `border.hover` | `#8E63DB` | `#3C1F66` | `#7E58C8` | `#FFFFFF` | `#3C1F66` |
| `text.primary` | `#E8E9EB` | `#1A1C1F` | `#B9BCC1` | `#FFFFFF` | `#000000` |
| `text.secondary` | `#A8ACB2` | `#53585F` | `#8A8E94` | `#FFFFFF` | `#000000` |
| `text.disabled` | `#6A6F76` | `#9A9EA5` | `#55595F` | `#A0A0A0` | `#6E6E6E` |
| `text.link` | `#E8E9EB` | `#3C1F66` | `#B9BCC1` | `#FFFFFF` | `#3C1F66` |
| `accent.fill` | `#3C1F66` | `#3C1F66` | `#3C1F66` | `#3C1F66` | `#3C1F66` |
| `accent.on-fill` | `#FFFFFF` | `#FFFFFF` | `#C9CCD0` | `#FFFFFF` | `#FFFFFF` |
| `accent.edge` | `#8E63DB` | `#3C1F66` | `#7E58C8` | `#FFFFFF` | `#3C1F66` |
| `selection.fill` | `#3C1F66` | `#E6DFF2` | `#3C1F66` | `#3C1F66` | `#3C1F66` |
| `selection.on-fill` | `#FFFFFF` | `#1A1C1F` | `#C9CCD0` | `#FFFFFF` | `#FFFFFF` |
| `selection.indicator` | `#8E63DB` | `#3C1F66` | `#7E58C8` | `#FFFFFF` | `#000000` |
| `focus.ring` | `#8E63DB` | `#3C1F66` | `#7E58C8` | `#FFFFFF` | `#000000` |
| `focus.inner` | `#FFFFFF` | `#FFFFFF` | `#C9CCD0` | `#000000` | `#FFFFFF` |
| `status.error` | `#E5484D` | `#C9302C` | `#C8444A` | `#FF6B6B` | `#A4161A` |
| `status.error-text` | `#FF9592` | `#B42318` | `#E07D7A` | `#FF8C8C` | `#8B0A0E` |
| `status.warning` | `#D6A11F` | `#B7791F` | `#B88A1C` | `#FFD24D` | `#6B4500` |
| `status.warning-text` | `#F2C94C` | `#7E5300` | `#CFAA45` | `#FFD24D` | `#6B4500` |
| `status.success` | `#3DA35D` | `#2F855A` | `#358C51` | `#5BE38A` | `#0B5D2C` |
| `status.success-text` | `#7BD88F` | `#1F6B43` | `#66B878` | `#5BE38A` | `#0B5D2C` |
| `safety.stop-fill` | `#DA1A32` | `#DA1A32` | `#DA1A32` | `#FF7070` | `#B00020` |
| `safety.stop-on-fill` | `#FFFFFF` | `#FFFFFF` | `#FFFFFF` | `#000000` | `#FFFFFF` |
| `canvas.background` | `#141518` | `#FAFAFB` | `#0F1011` | `#000000` | `#FFFFFF` |
| `canvas.grid-minor` | `#2F3237` | `#D9DCE0` | `#24262A` | `#3A3A3A` | `#C8C8C8` |
| `canvas.grid-major` | `#3A3E44` | `#C4C8CD` | `#2C2F33` | `#6E6E6E` | `#8A8A8A` |
| `canvas.polarity-a` | `#E8833A` | `#B4560F` | `#C46F31` | `#FF9F55` | `#8F3F00` |
| `canvas.polarity-b` | `#2BB3C0` | `#0B7A84` | `#23949F` | `#4FE3F0` | `#005C63` |
| `control-panel.track-free` | `#6A6F76` | `#8C9198` | `#5E6268` | `#909090` | `#5F5F5F` |
| `control-panel.route` | `#B0B5BC` | `#53585F` | `#9EA2A8` | `#FFFFFF` | `#000000` |
| `control-panel.occupied` | `#FFFFFF` | `#000000` | `#C9CCD0` | `#FFFFFF` | `#000000` |
| `control-panel.unknown` | `#D6A11F` | `#B7791F` | `#B88A1C` | `#FFD24D` | `#6B4500` |
| `control-panel.short-circuit` | `#E5484D` | `#C9302C` | `#C8444A` | `#FF6B6B` | `#A4161A` |
| `control-panel.signal-stop` | `#E5484D` | `#C9302C` | `#C8444A` | `#FF6B6B` | `#A4161A` |
| `control-panel.signal-proceed` | `#3DA35D` | `#2F855A` | `#358C51` | `#5BE38A` | `#0B5D2C` |
| `control-panel.signal-caution` | `#D6A11F` | `#B7791F` | `#B88A1C` | `#FFD24D` | `#6B4500` |
| `scene.background` | `#141518` | `#FAFAFB` | `#0F1011` | `#000000` | `#FFFFFF` |
| `scene.ground` | `#1E2023` | `#E4E6E9` | `#16171A` | `#000000` | `#FFFFFF` |
| `scene.grid` | `#3A3E44` | `#C4C8CD` | `#2C2F33` | `#6E6E6E` | `#8A8A8A` |

## 11. Measured contrast

Every declared pair of version 1 ([02](02-design-tokens.md) §4), measured on 2026-12-09 with the
relative luminance and contrast ratio of WCAG 2.2 and rounded down to one decimal. Every pair
meets its minimum. Added 2026-12-23: `border.control`, `selection.indicator` and `status.error` on
`surface.raised`, which menus and dialogs use. Added 2026-12-24: `accent.edge` on
`surface.sunken`, the filled part of a slider on its track. Added 2026-12-26: the pairs of the
track-power control. Its yellow symbol has no minimum on the fill that shows only while the control
is pressed, because the value of Light, 2.8, is below 3.

| Foreground | Background | Minimum | Dark | Light | Dimmed | HC dark | HC light |
|---|---|---|---|---|---|---|---|
| `text.primary` | `surface.window` | 4.5 (HC 7) | 14.6 | 14.5 | 10.1 | 21.0 | 21.0 |
| `text.secondary` | `surface.window` | 4.5 (HC 7) | 7.7 | 6.1 | 5.8 | 21.0 | 21.0 |
| `text.link` | `surface.window` | 4.5 (HC 7) | 14.6 | 11.3 | 10.1 | 21.0 | 13.2 |
| `text.primary` | `surface.panel` | 4.5 (HC 7) | 13.5 | 16.0 | 9.7 | 21.0 | 21.0 |
| `text.secondary` | `surface.panel` | 4.5 (HC 7) | 7.2 | 6.7 | 5.6 | 21.0 | 21.0 |
| `text.link` | `surface.panel` | 4.5 (HC 7) | 13.5 | 12.4 | 9.7 | 21.0 | 13.2 |
| `text.primary` | `surface.raised` | 4.5 (HC 7) | 12.0 | 17.0 | 9.1 | 21.0 | 21.0 |
| `text.secondary` | `surface.raised` | 4.5 (HC 7) | 6.4 | 7.1 | 5.2 | 21.0 | 21.0 |
| `text.link` | `surface.raised` | 4.5 (HC 7) | 12.0 | 13.2 | 9.1 | 21.0 | 13.2 |
| `text.primary` | `surface.sunken` | 4.5 (HC 7) | 15.3 | 17.0 | 10.3 | 21.0 | 21.0 |
| `text.secondary` | `surface.sunken` | 4.5 (HC 7) | 8.1 | 7.1 | 5.9 | 21.0 | 21.0 |
| `text.link` | `surface.sunken` | 4.5 (HC 7) | 15.3 | 13.2 | 10.3 | 21.0 | 13.2 |
| `text.primary` | `surface.hover` | 4.5 (HC 7) | 10.7 | 14.9 | 8.6 | 18.4 | 17.6 |
| `text.secondary` | `surface.hover` | 4.5 (HC 7) | 5.7 | 6.2 | 5.0 | 18.4 | 17.6 |
| `text.primary` | `surface.pressed` | 4.5 (HC 7) | 9.3 | 13.5 | 8.0 | 16.4 | 15.3 |
| `text.secondary` | `surface.pressed` | 4.5 (HC 7) | 5.0 | 5.6 | 4.6 | 16.4 | 15.3 |
| `text.primary` | `canvas.background` | 4.5 (HC 7) | 15.0 | 16.3 | 10.0 | 21.0 | 21.0 |
| `accent.on-fill` | `accent.fill` | 4.5 (HC 7) | 13.2 | 13.2 | 8.2 | 13.2 | 13.2 |
| `selection.on-fill` | `selection.fill` | 4.5 (HC 7) | 13.2 | 13.1 | 8.2 | 13.2 | 13.2 |
| `status.error-text` | `surface.panel` | 4.5 (HC 7) | 7.8 | 6.1 | 6.5 | 9.3 | 9.7 |
| `status.error-text` | `surface.raised` | 4.5 (HC 7) | 6.9 | 6.5 | 6.1 | 9.3 | 9.7 |
| `status.error-text` | `surface.hover` | 4.5 (HC 7) | 6.1 | 5.7 | 5.8 | 8.2 | 8.2 |
| `status.error-text` | `surface.pressed` | 4.5 (HC 7) | 5.4 | 5.1 | 5.4 | 7.3 | 7.1 |
| `status.warning-text` | `surface.panel` | 4.5 (HC 7) | 10.4 | 6.3 | 8.4 | 14.5 | 8.4 |
| `status.success-text` | `surface.panel` | 4.5 (HC 7) | 9.4 | 6.0 | 7.6 | 12.7 | 8.0 |
| `safety.stop-on-fill` | `safety.stop-fill` | 4.5 (HC 7) | 5.0 | 5.0 | 5.0 | 7.8 | 7.3 |
| `border.control` | `surface.panel` | 3 | 3.8 | 3.7 | 3.2 | 21.0 | 21.0 |
| `border.control` | `surface.raised` | 3 | 3.4 | 4.0 | 3.0 | 21.0 | 21.0 |
| `border.control` | `surface.sunken` | 3 | 4.3 | 4.0 | 3.4 | 21.0 | 21.0 |
| `accent.edge` | `surface.panel` | 3 | 3.8 | 12.4 | 3.6 | 21.0 | 13.2 |
| `accent.edge` | `surface.raised` | 3 | 3.4 | 13.2 | 3.4 | 21.0 | 13.2 |
| `accent.edge` | `surface.sunken` | 3 | 4.3 | 13.2 | 3.8 | 21.0 | 13.2 |
| `selection.indicator` | `surface.panel` | 3 | 3.8 | 12.4 | 3.6 | 21.0 | 21.0 |
| `selection.indicator` | `surface.raised` | 3 | 3.4 | 13.2 | 3.4 | 21.0 | 21.0 |
| `focus.ring` or `focus.inner` | `surface.panel` | 3 | 16.5 | 12.4 | 11.5 | 21.0 | 21.0 |
| `focus.ring` or `focus.inner` | `surface.raised` | 3 | 14.6 | 13.2 | 10.8 | 21.0 | 21.0 |
| `focus.ring` or `focus.inner` | `accent.fill` | 3 | 13.2 | 13.2 | 8.2 | 13.2 | 13.2 |
| `focus.ring` or `focus.inner` | `selection.fill` | 3 | 13.2 | 10.2 | 8.2 | 13.2 | 13.2 |
| `status.error` | `surface.panel` | 3 | 4.2 | 5.0 | 3.8 | 7.5 | 7.7 |
| `status.error` | `surface.raised` | 3 | 3.7 | 5.3 | 3.6 | 7.5 | 7.7 |
| `status.warning` | `surface.panel` | 3 | 7.0 | 3.4 | 5.9 | 14.5 | 8.4 |
| `status.success` | `surface.panel` | 3 | 5.1 | 4.2 | 4.4 | 12.7 | 8.0 |
| `safety.stop-fill` | `surface.panel` | 3 | 3.2 | 4.7 | 3.6 | 7.8 | 7.3 |
| `status.warning` | `surface.sunken` | 3 | 7.9 | 3.6 | 6.2 | 14.5 | 8.4 |
| `accent.edge` | `canvas.background` | 3 | 4.3 | 12.7 | 3.7 | 21.0 | 13.2 |
| `selection.indicator` | `canvas.background` | 3 | 4.3 | 12.7 | 3.7 | 21.0 | 21.0 |
| `focus.ring` or `focus.inner` | `canvas.background` | 3 | 18.2 | 12.7 | 11.8 | 21.0 | 21.0 |
| `canvas.polarity-a` | `canvas.background` | 3 | 6.7 | 4.7 | 5.1 | 10.3 | 7.2 |
| `canvas.polarity-b` | `canvas.background` | 3 | 7.2 | 4.8 | 5.2 | 13.5 | 7.7 |
| `control-panel.track-free` | `canvas.background` | 3 | 3.6 | 3.0 | 3.1 | 6.5 | 6.3 |
| `control-panel.route` | `canvas.background` | 3 | 8.8 | 6.8 | 7.4 | 21.0 | 21.0 |
| `control-panel.occupied` | `canvas.background` | 3 | 18.2 | 20.1 | 11.8 | 21.0 | 21.0 |
| `control-panel.unknown` | `canvas.background` | 3 | 7.8 | 3.4 | 6.0 | 14.5 | 8.4 |
| `control-panel.short-circuit` | `canvas.background` | 3 | 4.6 | 5.1 | 3.9 | 7.5 | 7.7 |
| `control-panel.signal-stop` | `canvas.background` | 3 | 4.6 | 5.1 | 3.9 | 7.5 | 7.7 |
| `control-panel.signal-proceed` | `canvas.background` | 3 | 5.7 | 4.3 | 4.5 | 12.7 | 8.0 |
| `control-panel.signal-caution` | `canvas.background` | 3 | 7.8 | 3.4 | 6.0 | 14.5 | 8.4 |
| `component.track-power.label-rest` and `component.track-power.symbol-on` | `component.track-power.fill-rest` | 4.5 (HC 7) | 15.3 | 17.0 | 10.3 | 21.0 | 21.0 |
| `component.track-power.label-rest` and `component.track-power.symbol-on` | `component.track-power.fill-hover` | 4.5 (HC 7) | 10.7 | 14.9 | 8.6 | 18.4 | 17.6 |
| `component.track-power.label-rest` and `component.track-power.symbol-on` | `component.track-power.fill-pressed` | 4.5 (HC 7) | 9.3 | 13.5 | 8.0 | 16.4 | 15.3 |
| `component.track-power.symbol-off` | `component.track-power.fill-rest` | 3 | 7.9 | 3.6 | 6.2 | 14.5 | 8.4 |
| `component.track-power.symbol-off` | `component.track-power.fill-hover` | 3 | 5.5 | 3.1 | 5.2 | 12.7 | 7.1 |
| `component.track-power.symbol-off` | `component.track-power.fill-pressed` | none | 4.8 | 2.8 | 4.8 | 11.4 | 6.1 |
| `component.track-power.border-rest` | `component.track-power.fill-rest` | 3 | 4.3 | 4.0 | 3.4 | 21.0 | 21.0 |
| `component.track-power.border-rest` | `surface.panel` | 3 | 3.8 | 3.7 | 3.2 | 21.0 | 21.0 |
| `control-panel.route` | `control-panel.track-free` | none | 2.4 | 2.2 | 2.3 | 3.1 | 3.2 |
| `control-panel.occupied` | `control-panel.route` | none | 2.0 | 2.9 | 1.5 | 1.0 | 1.0 |
| `canvas.polarity-a` | `canvas.polarity-b` | none | 1.0 | 1.0 | 1.0 | 1.3 | 1.0 |

## 12. Colour vision

- The normal control-panel states differ in lightness, line width and pattern, not in hue, so
  they stay apart in protan, deutan and tritan vision.
- Unknown (yellow) and short circuit (red) can look alike to protan and deutan viewers; they
  differ in pattern (dotted against solid) and in symbol.
- Red is weakest on dark surfaces for protan viewers (part 03 §5.1): every red token meets at least
  3:1 against its surface in Dark, and every red state has a symbol.
- The signal lamps red and green can look alike to protan and deutan viewers; their shapes, a
  square and a triangle, tell them apart ([15](15-control-panel-and-throttle.md) §4).
- The two polarities have the same lightness, so they look alike in greyscale and wherever their
  hues merge; polarity B is always dashed ([14](14-plan-canvas.md) §5).
- The simulation of [02](02-design-tokens.md) §5 test 5 applies the matrices to linear and to
  encoded sRGB values, because their source does not say which of the two they are for, and both
  have to pass. In High contrast dark, free track was too close to occupied track (2.6:1), from
  which it differs only in width; its grey became darker on 2026-12-25. Simulations do not replace
  tests with colour-blind people, which come with the usability tests after release 1.0 (R-UI-28,
  O-66).
