# Design system

> **Doc type:** Living spec — version 1a. Last reviewed: 2026-12-09.

The design system of Spurwerk (R-UI-23, ADR-0012 rule 4): the one set of principles, design
tokens, components, patterns and writing rules that every part of the UI follows. It is built from
the [research](../research/README.md) and its [synthesis](../research/05-synthesis.md); each rule
names the section of the research it rests on. The `theme` crate holds the values, `ui-kit`
implements the components, and the gallery shows them (R-UI-17).

## Versions

Version 1 comes in two changes, so that each can be reviewed on its own:

- **Version 1a, the foundations (this version):** principles, the design-token architecture,
  colour and themes, typography, layout and density, motion, the writing style of UI texts, and
  the format in which components are specified.
- **Version 1b:** the components and their tables, the interaction patterns, the plan canvas and
  its overlays with the role-mapping table of the accessible alternative, the control-panel and
  throttle patterns, the reserved safety controls with the emergency-stop shortcut and symbol,
  the iconography, and the print style.

The brand, the logo and the app icon with their colours and wordmark (O-77), follows version 1 in
`branding/`. No UI code beyond the M0 spike is written before version 1 is complete and @greluc
has reviewed it (ADR-0012 rule 1).

## Decisions it rests on

| Point | Decision, 2026-12-09 (@greluc) | Where |
|---|---|---|
| O-78 | Bundled high-contrast themes, plus a System contrast theme built at run time from the colours a platform hands over; text follows the platform's text scaling up to the platform's maximum | [03](03-colour-and-themes.md) §1 to §3, [04](04-typography.md) §6 |
| O-79 | Sentence case for every UI text in every language that has letter case | [07](07-writing-style.md) §2 |
| O-80 | The on-screen emergency stop fires on press and is red with a text label and a symbol, without the yellow of machinery; its shortcut and symbol follow in version 1b | [03](03-colour-and-themes.md) §7 |
| O-81 | A neutral set of control-panel states of our own: grey steps for normal states, colour only for a deviation; the accent marks interaction only | [03](03-colour-and-themes.md) §5, §8 |
| O-82 | Noto Sans for text and Noto Sans Mono for numbers, both under the SIL Open Font Licence 1.1, under rule 11 of ADR-0004 | [04](04-typography.md) §1 |

Further choices of the same review: the deep violet `#3C1F66` as the accent in every theme, Tabler
Icons with our own railway symbols as the icon set (version 1b), small radii, compact density, one
primary action per context, and tests over the real token files.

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
each platform is checked in the M0 spike ([research](../research/05-synthesis.md) §4). Durations
are in milliseconds; colours are sRGB.
