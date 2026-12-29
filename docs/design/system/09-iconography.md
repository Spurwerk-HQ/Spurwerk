# Iconography

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-29.

The icon set, how icons are sized, coloured and named, the register of meanings, and the railway
symbols of our own. Sources: R-UI-5, R-UI-14, R-UI-20, ADR-0022 rule 2, ADR-0010, the
[synthesis](../research/05-synthesis.md) §2.8, part 02 §7 of the research, and the licence row of
Tabler Icons in [06](../../plan/06-licence-analysis.md) §7.

## 1. The icon set

- **Tabler Icons** at tag `v3.63.0`, under the MIT licence, cleared in
  [06](../../plan/06-licence-analysis.md) §7 under rule 2 of ADR-0022 (decided by @greluc on
  2026-12-09 in the review of version 1a).
- Only the outline style is used; the filled variants are not, so that every icon has the same
  weight.
- Distribute icons as SVG files in the `theme` crate, in the restricted subset of R-UI-20, and
  name them by symbol tokens ([02](02-design-tokens.md) §3), never by file name in view code.

The desktop kit draws the bundled Tabler paths on its existing painter grid.
The [original outlines](../../../crates/theme/icons/) carry their MIT notice in
every package and the guide. The filled radio indicator and the unknown state
belong to the component. The product and railway symbols remain independent.

## 2. Grid, sizes and stroke

Tabler draws on a grid of 24 units with a stroke of 2 units and round caps and joins, in the
current text colour (checked in the SVG sources at the tag on 2026-12-29).

| Token | dip | Used for |
|---|---|---|
| `size.icon-small` | 16 | Menus, dense rows, inline marks, findings on the canvas |
| `size.icon` | 20 | Toolbars, buttons, tabs, the inspector |
| `size.icon-large` | 24 | The safety controls, empty states, touch use of the control panel |
| `stroke.icon` | 2 | Outline stroke on the 24-unit grid |

- Multiply `stroke.icon` by the displayed size divided by 24. Preserve the approved artwork
  of reserved railway and safety symbols.
- An icon sits centred in a target of at least `size.target-min`; in a toolbar the button is
  `size.control` square.

## 3. Colour

- An icon takes the colour of the text it stands for: `text.primary`, `text.disabled` when its
  control is unavailable, `accent.on-fill` or `selection.on-fill` on those fills.
- Status symbols take the base token of their status ([03](03-colour-and-themes.md) §6); the
  safety symbols take their safety tokens ([16](16-safety-controls.md)).
- No other icon has a colour of its own, and no icon has more than one colour.

## 4. Meaning and names

- An icon never stands without a name: a button's label, or for an icon-only button its tooltip
  and accessible name, both with the shortcut ([10](10-components-actions.md) §1).
- One meaning has one icon across the app, and one icon one meaning (§5).
- A status symbol always comes with its text (R-UI-5); a symbol that marks a state on a canvas
  is listed with its meaning in the legend and named in the accessible name.

## 5. Register of meanings

| Meaning | Symbol | Source |
|---|---|---|
| Emergency stop | Octagon with a bar | Own, reserved ([16](16-safety-controls.md) §3) |
| Track power | Power symbol | Own, reserved ([16](16-safety-controls.md) §4) |
| Error | `alert-circle` | Tabler |
| Warning | `alert-triangle` | Tabler |
| Success, confirmed | `circle-check` | Tabler |
| Information | `info-circle` | Tabler |
| Help | `help-circle` | Tabler |
| Undo, redo | `arrow-back-up`, `arrow-forward-up` | Tabler |
| Save | `device-floppy` | Tabler |
| Delete | `trash` | Tabler |
| Settings | `settings` | Tabler |
| Find, command search | `search` | Tabler |
| Zoom in, out, to fit | `zoom-in`, `zoom-out`, `zoom-scan` | Tabler |
| Select tool | `pointer` | Tabler |
| Pan | `hand-move` | Tabler |
| Measure | `ruler-measure` | Tabler |
| Locomotive, train | `train` | Tabler |
| Route | `route` | Tabler |
| Locked, unlocked | `lock`, `lock-open` | Tabler |
| Show, hide | `eye`, `eye-off` | Tabler |
| Layers | `layers-subtract` | Tabler |
| Real hardware | `plug-connected` | Tabler |
| Decoder | `cpu` | Tabler |
| Stop one locomotive | `hand-stop` | Tabler |
| Light function | `bulb` | Tabler |
| Sound function | `volume` | Tabler |
| Export, print | `file-export`, `printer` | Tabler |
| Keyboard shortcuts | `keyboard` | Tabler |
| Accessibility settings | `accessible` | Tabler |
| Add, remove, close, confirm | `plus`, `minus`, `x`, `check` | Tabler |
| Expand, open submenu | `chevron-down`, `chevron-right` | Tabler |
| More actions | `dots` | Tabler |
| Camera, all cameras | `video`, `layout-grid` | Tabler |
| Snapshot | `camera` | Tabler |
| Record, stop recording | `player-record`, `player-stop` | Tabler |
| Try again | `refresh` | Tabler |
| Own window, full screen, leave full screen | `app-window`, `maximize`, `minimize` | Tabler |
| Virtual layout | A track piece in a dashed outline | Own |
| Turnout left, right, three-way, double slip; crossing | The track figure | Own |
| Main, distant and shunting signal | The signal figure | Own |
| Block, feedback section, isolating gap, feeder | The track mark | Own |
| Uncoupler, turntable, transfer table | The track figure | Own |
| Command station, booster | The device outline | Own |
| Straight, curved and flexible track | The track figure | Own |

Checked the outline filenames at `v3.63.0` on 2026-12-29. The register grows with
the UI; a new meaning gets its row here before it is used.

## 6. Symbols of our own

- Corrected 2026-12-29. Draw ordinary controls on Tabler's grid of 24 units with
  round caps and joins, using the proportional stroke of §2. Keep the approved
  geometry and 1.5 dip stroke of reserved railway and safety marks. A personal
  icon stroke cannot alter them.
- They belong to the project under `GPL-3.0-or-later` and carry its SPDX lines in an XML comment
  (ADR-0022 rule 2); they are not brand assets, which live in `branding/` (O-77).
- The emergency-stop and track-power symbols, and the marks that carry a control-panel state
  ([15](15-control-panel-and-throttle.md) §3 and §4), live in `ui-kit`, not in the icon set, so that
  no icon set replaces them ([02](02-design-tokens.md) §7).

## 7. Icon sets in theme packs

- A theme pack may bring an icon set under a licence that allows redistribution, mapping the same
  symbol tokens (R-UI-20); a token it leaves out falls back to the base theme's icon.
- It cannot replace the symbols that §6 keeps in `ui-kit`.
- Its SVG files are untrusted input: the theme loader parses them with size, count and depth limits
  and has a fuzz target.

## 8. Tests

- Every symbol token resolves to an icon in every bundled theme, and every icon in the theme crate
  is named by a token.
- Every bundled SVG passes the subset check of R-UI-20.
- The gallery shows every icon at every size in every theme.
