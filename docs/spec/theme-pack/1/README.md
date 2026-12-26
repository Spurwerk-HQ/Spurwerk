# Theme packs

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-26.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A theme pack gives design tokens of Spurwerk new values. It holds data only, no code. Until Spurwerk
1.0 the format may change without a new version. The rules behind it are those of
[ADR-0010](../../../adr/0010-themes-as-token-based-theme-packs.md).

Example: [a theme with one colour](examples/night/theme.toml).

## The pack

A pack is a folder, or a ZIP file that holds the same files at its top or in one folder. Every file is
at most 256 KiB of UTF-8 text in TOML 1.0, and files with other endings than these are left alone:

| File | Content |
|---|---|
| `theme.toml` | The manifest, required |
| Every other `.toml` file, at most 16 | Token files |
| `.txt` and `.md`, at most 1 MiB each | Licences and notes for people |

All files together have at most 8 MiB. A ZIP file has at most 64 MiB and 1,024 entries, which are
stored or compressed with Deflate, not encrypted, and hold plain relative names that differ in more
than their capitals. The name of a file of the pack works on every platform and holds no control
character and no mark that changes the direction of text. The folder of an installed theme has the name
of its ID.

## The manifest

An unknown key is an error.

| Key | Value |
|---|---|
| `schema` | The version of the token set, 1 |
| `id` | 1 to 64 lower-case letters, digits and hyphens; not the ID of a bundled theme, and not a name such as `con` that Windows keeps for devices |
| `version` | The version of the theme, for people, at most 64 characters |
| `base` | The ID of the theme that gives every token this one does not set; `dark` if it is missing. At most 8 themes follow one another this way |
| `mode` | `light`, `dark` or `high-contrast` |
| `author` | Who made the theme, at most 256 characters |
| `licence` | An SPDX licence expression, at most 256 characters |
| Table `name` | Names of the theme by BCP 47 language tag, each 1 to 64 characters |

Each text is one line without control characters and marks that change the direction of text. The
tables and arrays of a file lie at most 64 deep in one another.

## Token files

The name of a token is the name of its table and its key: `window` in the table `[surface]` is the
token `surface.window`. Tokens of components stand in tables such as `[component.button]`. Which
tokens there are, and what each is for, is in the template that Spurwerk writes. All token files
together set at most 4,096 values, and each token once.

| Kind | Value |
|---|---|
| Colour | `"#RRGGBB"` or `"#RRGGBBAA"` in sRGB |
| Length | A number from 0 to 1000, in pixels at a UI scale of 100 % |
| Text style | `{ face, weight, size, line-height }`: the face `"sans"` or `"mono"`, the weight 400 or 600, a size of at least 12, a line height of at least the size |
| Line pattern | `[dash, gap]`, both above 0 |
| Duration | A whole number from 0 to 10000, in milliseconds |
| Curve | `[x1, y1, x2, y2]`, the inner points of a cubic curve, each from 0 to 1 |
| Any | The name of another token of the same kind; at most 8 names follow one another |

The table `[palette]` gives colours names of their own. A colour token refers to one as
`"palette.<name>"`.

A token that was renamed keeps its former name as an alias with the same meaning.

## What a program does with it

A theme with an error is refused as a whole. A token that neither the theme nor its base themes set
comes from the theme `dark`. The first base theme where it fits gives the value of

- a safety token whose contrast is below WCAG 2.2 level AA;
- a colour that is too like the one of an opposite state, such as occupied and free track;
- a length or a text style outside the limits that keep the safety controls legible and inside the
  window.

If one of these colours fits with the value of no base theme, the theme is refused. The tokens and
the limits are in the design system, [02](../../../design/system/02-design-tokens.md) §6,
[03](../../../design/system/03-colour-and-themes.md) §7 and
[05](../../../design/system/05-layout-and-density.md) §9.

The check of a theme lists the first 1,000 problems and says when there are more.
