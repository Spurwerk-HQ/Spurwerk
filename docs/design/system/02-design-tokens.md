# Design tokens

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-26.

How the look of the UI is named and stored, building on ADR-0010 and 04 §7.7. The values are in
[03](03-colour-and-themes.md) to [06](06-motion.md). Sources: the
[synthesis](../research/05-synthesis.md) §2.2 and part 04 §5 of the research.

## 1. Three layers

| Layer | What it holds | Who names it |
|---|---|---|
| Palette | The raw values of one theme, named by hue and step, for example `palette.violet-deep` | Only the role tokens of the same theme |
| Role | What a value is for, by role, rank and state, for example `surface.panel`, `text.secondary`, `status.error` | View code, drawing code and component tokens |
| Component | A value of one part of one component in one state, for example `component.button.primary-fill-hover` | Only that component in `ui-kit` |

- A role token refers to a palette entry or to another role; a component token refers to a role.
- Two roles share a palette entry only when they must change together; otherwise each has its own.
- View code never names a palette entry. It names role tokens, and `ui-kit` names component
  tokens, through the typed constants of ADR-0010 rule 1.
- The component tokens are set in each component's table ([08](08-component-format.md) §1).

## 2. Names

- A role token is `<group>.<role>`, a component token `component.<component>.<part>-<state>`;
  lower-case ASCII, words joined by a hyphen, group and role by a full stop.
- Names say what a value is for, never what it looks like: `status.error`, not `red`.
- A text or symbol colour that sits on a fill is named after the fill: `accent.on-fill`.
- The groups of version 1:

| Group | Contents | Values |
|---|---|---|
| `surface` | Window, panel, raised and sunken surfaces; hover and pressed fills | [03](03-colour-and-themes.md) §4 |
| `border` | Hairlines and control borders | [03](03-colour-and-themes.md) §4 |
| `text` | Text ranks and links | [03](03-colour-and-themes.md) §4 |
| `accent` | The accent: fill, content on the fill, edge | [03](03-colour-and-themes.md) §5 |
| `selection` | Selected items | [03](03-colour-and-themes.md) §5 |
| `focus` | The two-tone focus indicator | [03](03-colour-and-themes.md) §5 |
| `status` | Error, warning and success, each in two forms | [03](03-colour-and-themes.md) §6 |
| `safety` | Emergency stop | [03](03-colour-and-themes.md) §7, [16](16-safety-controls.md) |
| `control-panel` | Control-panel states and signal lamps | [03](03-colour-and-themes.md) §8, [15](15-control-panel-and-throttle.md) |
| `canvas` | Canvas background, grid and polarity overlay | [03](03-colour-and-themes.md) §9, [14](14-plan-canvas.md) |
| `scene` | Background, ground and grid of the 3D view | [03](03-colour-and-themes.md) §9 |
| `print` | The print style, outside every theme | [17](17-print-style.md) §2 |
| `symbol` | Icons by meaning | [09](09-iconography.md) §5 |
| `pattern` | Line patterns | [05](05-layout-and-density.md) §4 |
| `type` | Text styles | [04](04-typography.md) §3 |
| `space`, `size`, `radius`, `stroke` | Lengths | [05](05-layout-and-density.md) |
| `motion`, `easing`, `delay` | Durations, curves and delays | [06](06-motion.md) |

## 3. Kinds of value

| Kind | Form |
|---|---|
| Colour | sRGB, `#RRGGBB` or `#RRGGBBAA` (ADR-0010 rule 3); version 1 uses opaque colours only |
| Length | dip, a multiple of the base unit of 4 dip unless it is a stroke width |
| Text style | Family, weight, size and line height in dip, and OpenType features |
| Duration | Milliseconds |
| Easing | A cubic Bézier curve given by its two inner control points |
| Pattern | A dash sequence in dip, or a named hatch |
| Symbol | The name of an icon in the icon set |

Lengths scale with the UI scale (R-UI-4); text styles also scale with the platform's text
scaling (R-UI-26, [04](04-typography.md) §6).

## 4. Declared contrast pairs

The token schema lists which tokens meet, so that contrast is tested on the pairs that the UI
really draws (synthesis §2.2):

| Kind of pair | Minimum | Bundled high-contrast themes |
|---|---|---|
| Text on its background | 4.5:1 | 7:1 |
| Non-text: a border, edge, symbol, line or indicator that identifies a control or a state | 3:1 | 3:1 |
| Focus: the better of the two tones of the focus indicator against each colour it can sit on | 3:1 | 3:1 |
| Step: two neighbouring states of one element that also differ in pattern or symbol | measured, no minimum | measured |

No text style counts as large text, so every text pair is held to 4.5:1. The pairs of version 1
and their measured ratios are in [03](03-colour-and-themes.md) §11, those of the print style in
[17](17-print-style.md) §2.

## 5. Tests

`cargo xtask check` runs these tests on the real theme files, never on copies of their values:
literals, completeness and contrast from the first theme file on, the others with the light and
dimmed themes, the theme editor and the gallery that they need:

1. **Literals.** No colour, size or font literal outside the `theme` crate (ADR-0010 rule 1).
2. **Completeness.** Dark, the default theme, sets every token with a comment; every bundled theme
   resolves every token along its base chain (ADR-0010 rules 2 and 4).
3. **Round trip.** Reading a bundled theme file and writing it again gives the same file, and
   reading that gives the same token values.
4. **Contrast.** Every declared pair in every bundled theme meets its minimum of §4, measured with
   the relative luminance of WCAG 2.2.
5. **Colour vision.** The check simulates protan, deutan and tritan vision with the published
   matrices that part 03 §5.2 of the research names, over the status and control-panel state
   tokens; a pair that falls below 3:1 under simulation fails unless the two states also differ
   in pattern or symbol.
6. **Second cue.** Every state and status token has a pattern or symbol token beside its colour
   (R-UI-5).
7. **Gallery.** Every token is used by at least one entry of the gallery (R-UI-17). Its page of tokens
   goes through the token IDs themselves, so that none can be missing; that each component has an
   entry is a check of its own (`gallery`).

The theme files under `crates/theme/themes/` are the source of the values, and a change to them
updates the tables in [03](03-colour-and-themes.md) in the same change.

*Corrected 2026-12-23: this section placed the tests and the theme files in M1; the files of Dark
and tests 1, 2 and 4 come with M0b. Corrected 2026-12-24: every bundled theme has its files, and the
tests of `theme` compare them with the tables in part 03. Corrected 2026-12-25: tests 5 and 6 look at
what the components draw, not at tokens, and are tests of `ui-kit`: two states whose shapes, line
widths and symbols are the same need 3:1 between their colours in every simulated vision and every
bundled theme. A symbol is no token, so test 6 asks for shapes and not for a token beside each
colour.*

## 6. Themes and inheritance

A theme sets values for role tokens and, where a component needs it, for component tokens; every
token it does not set resolves along its base chain to the default theme (ADR-0010 rule 4). The
bundled themes of [03](03-colour-and-themes.md) §1 set every colour role. A user theme may set any
token; a safety token below its minimum falls back as ADR-0010 rule 7 says. The safety tokens are
`safety.stop-fill`, `safety.stop-on-fill`, `status.warning`, `status.error`, `status.error-text`,
`control-panel.occupied`, `control-panel.short-circuit`, `control-panel.signal-stop` and
`component.track-power.*`. Two more kinds of value fall back in the same way, to the first theme up
the chain where they fit:

- a colour that is too like the one of an opposite state ([03](03-colour-and-themes.md) §7);
- a length or a text style outside its limits ([05](05-layout-and-density.md) §9).

The settings name every token that fell back. A theme is refused when one of these colours fits with
the value of no base theme, for example because the theme gives the surface below it that colour.

## 7. What a theme cannot change

The patterns, symbols and labels that carry a state, the shapes of the signal aspects, the
emergency-stop and track-power symbols and controls ([16](16-safety-controls.md) §9), the print
group, the declared contrast pairs and the minimums of §4 (R-UI-5, R-UI-16, ADR-0010 rules 7 and
11).

## 8. Adding, changing and removing a token

- **Add:** the token with its comment in the default theme, a value in every bundled theme, its
  declared pairs, an entry in the gallery, and its row in the tables of this design system.
- **Change a value:** the contrast of every pair it is part of, measured again and recorded.
- **Rename:** the old name stays as an alias (ADR-0010 rule 9).
- **Remove:** the theme check reports the old name as obsolete (ADR-0010 rule 9).
