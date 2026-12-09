# ADR-0010 — Themes as token-based theme packs, bundled and installable by users

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-09.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-UI-4, R-UI-5, R-UI-10, R-UI-14 to R-UI-20, R-UI-23, R-UI-26 · R-DOC-8 · R-SEC-2 ·
  R-EXT-5 · R-EXT-17 · R-TRK-10 · O-34 · O-35 · O-55 · O-78 · ADR-0001 · ADR-0006 · ADR-0008 ·
  ADR-0012 · [04](../plan/04-architecture.md) §3.5, §7.7 ·
  [07](../plan/07-modularity-and-extensibility.md) §4.2

## Context

@greluc asked on 2026-12-07 for a theming system: several themes shipped with the app, and themes
that users create themselves and add as packages, like language packs (ADR-0006). The app is used
in very different light: at a desk while planning, in a dimmed layout room during a night session,
on a second screen or a tablet as a control panel, at an exhibition. Some users need high contrast
or cannot tell red from green. The UI already must not show any state by colour alone (R-UI-5), and
the emergency-stop and track-power controls must stay recognisable (ADR-0006 rule 7). egui draws
every widget from its style and visuals, which can be changed at run time; how far that covers our
needs, and whether the operating system's light or dark preference can be followed, is to be
verified (O-34). WCAG 2.2 sets the contrast minimums used below: 4.5:1 for text and 3:1 for large
text, user-interface components and graphical objects (level AA, success criteria 1.4.3 and
1.4.11), and 7:1 for text at level AAA (1.4.6), checked on w3.org on 2026-12-07.

## Decision

We will draw the whole UI from **design tokens** and treat every theme, the bundled ones included,
as a **theme pack** that the app loads at run time:

1. **Design tokens.** Every colour, font, text size, spacing, corner radius, stroke width, shadow,
   pattern, icon and animation duration of the workbench, the plan canvas, the control panel and the
   3D view comes from a named token. Tokens are grouped (workbench, canvas, control panel, 3D view,
   states) and semantic (`surface`, `text`, `accent`, `selection`, `focus`, `polarity-a`,
   `occupied`, `route-locked`, `finding-error`), never named after a colour. View code names tokens
   through typed constants; `cargo xtask check` rejects colour, size and font literals outside the
   `theme` crate. The token set is defined by the design system (R-UI-23, ADR-0012).
2. **Default theme.** The bundled default theme sets every token, each with a comment that says
   where it is used. It is the end of every inheritance chain, so no token is ever missing.
3. **Pack format.** A theme pack is a folder with a manifest `theme.toml` (ID, names, version, base
   theme, mode light, dark or high contrast, author, licence, optional fonts and icon set) and token
   files in TOML. Values are colours in sRGB (`#RRGGBB` or `#RRGGBBAA`), lengths in logical pixels
   scaled by the UI scale (R-UI-4), font references, pattern and icon names, or references to other
   tokens. A pack holds no code and no expressions.
4. **Inheritance.** A theme names a base theme and sets only the tokens it changes; every other
   token resolves along the chain to the default theme. A theme that changes one colour is
   complete. A pack may cover only some groups, for example only the control panel.
5. **Bundled themes.** Dark (the theme the app starts with), Light, High contrast light, High
   contrast dark, and Dimmed for darkened layout rooms (O-35); the design system sets their values
   (R-UI-23, ADR-0012). Their state palettes stay distinguishable for the common forms of
   colour-vision deficiency. Where the platform reports them (O-34), the app follows the operating
   system's light or dark preference between a light and a dark theme the user picks, and its
   high-contrast setting with the matching high-contrast theme. Where the platform hands the app
   its contrast colours, as Windows contrast themes do, the app instead builds a sixth theme from
   them at run time, System contrast, which is no theme pack; the design system maps the tokens
   onto those colours. Amended 2026-12-09 with @greluc's approval (O-78).
6. **Sources of packs.** User themes live in the data root; the user installs, updates and
   removes them from a folder or ZIP file they choose, or as packages (R-EXT-5). The theme changes
   at run time without a restart. The plan canvas and the control panel may each use a theme other
   than the workbench's.
7. **Accessibility guardrails.** Bundled themes meet WCAG 2.2 level AA for every text and
   component token pair, the high-contrast themes level AAA for text; `cargo xtask check` verifies
   it. A user theme is checked when installed and in the theme check: contrast below AA is a
   warning, except for the **safety tokens** (emergency stop, track power, short circuit, occupied,
   signal at danger, error findings). For a safety token below AA the app uses the value of the
   first theme up the inheritance chain whose value passes, ending at the bundled default theme,
   and says so. Patterns, symbols and labels that carry a state cannot be removed by a theme
   (R-UI-5). The emergency-stop and track-power symbols are reserved: no theme replaces them.
8. **Tools for theme authors, in the app:** export a template (all tokens of the default theme
   with their comments and a manifest skeleton); a gallery that shows every widget, state, canvas
   overlay and control panel element; a theme check (syntax, unknown and obsolete tokens, contrast)
   with file and line; reload on request; and a theme editor that derives a user theme from the
   current one, with colour pickers and live preview, and saves it as a theme pack.
9. **Token evolution.** The token set has a schema version. A renamed token keeps an alias, so
   older themes keep working; a removed token is reported as obsolete by the theme check.
10. **Safety and security.** A theme pack is untrusted input: limits on pack and file size, token
    count, reference depth (no cycles), font and icon sizes; a ZIP is read with the archive limits
    and path rules of the Project file (ADR-0005); the loader has a fuzz target. Icons are SVG in a
    restricted subset without scripts, external references or embedded fonts; the renderer is chosen
    and verified at source before icon sets are offered. Fonts and icons need a licence that allows
    redistribution.
11. **What a theme does not change.** Printed plans and exported images use a print style of their
    own, not the screen theme. Colours the user assigns in a Project (layer colours, R-TRK-10) are
    Project data; a theme only provides palettes for defaults. Extensions use theme tokens and
    cannot set colours of their own (08 §8).
12. **Licence.** Bundled themes are part of the project under GPL-3.0-or-later. The template
    the app exports (rule 8: token names, their comments, the manifest skeleton) is licensed
    `MIT OR Apache-2.0` and carries both licence texts (ADR-0004 rule 12). A user theme
    started from the template carries the licence its author states in its manifest; a theme
    the editor derives from another theme carries that theme's licence, which the editor
    enters, so one derived from a bundled theme carries GPL-3.0-or-later (O-55, decided
    2026-12-09). A theme contributed to the project becomes GPL-3.0-or-later and needs a
    signed CLA.
13. **Documentation.** The user guide has a chapter "Creating a theme"; `CONTRIBUTING.md` says how a
    theme becomes a bundled theme (R-DOC-8).

## Consequences

- Users choose a look that fits their room, screen and eyes, and can make their own with a text
  editor or the theme editor, without a Rust toolchain or a release.
- Every widget and drawing routine must take its look from tokens; the `xtask` literal check, the
  typed token IDs and the gallery are work in M0 and M1, and every new UI element needs its tokens
  with comments in the default theme and values in every bundled theme.
- A theme cannot make safety states unreadable or disguise safety controls, but it can make the UI
  ugly; the contrast warnings and the gallery help, and the app can always be started with the
  default theme, also in safe mode (R-EXT-17).
- Following the operating system's preference and the coverage of egui's style depend on O-34.

## Alternatives considered

- **egui's built-in light and dark visuals only** — no work, but no high contrast, no dimmed room
  theme, no user themes, and no tokens for the canvas and the control panel.
- **Hard-coded themes in Rust** — every new theme needs a build and a release; users could not add
  one.
- **CSS-like style sheets with selectors** — very flexible, but needs a selector engine, makes the
  result of a change hard to predict, and does not fit an immediate-mode UI; named tokens with
  inheritance cover the need.
- **Themes as extensions in code** — unnecessary power and risk for what is data (ADR-0008,
  lowest tier first).
