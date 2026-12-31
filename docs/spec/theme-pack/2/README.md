# Portable theme profiles

> **Doc type:** Living spec — draft of version 2. Last reviewed: 2026-12-31.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A theme supplies colours and design tokens as data. Spurwerk reads and writes
[Flieder schema 2](https://github.com/greluc/flieder/blob/v0.11.1/docs/portable-themes.md)
with the optional Spurwerk extension defined here. The decisions are
[ADR-0074](../../../adr/0074-portable-theme-profiles.md) and
[ADR-0010](../../../adr/0010-themes-as-token-based-theme-packs.md).
See [Night](examples/night/profile.theme.toml) for a complete example.

## One file per profile

A profile is one UTF-8 TOML 1.1.0 document called `profile.theme.toml`, at
most 524,288 bytes including comments. An installed profile lives in a folder
with exactly its ID as the name. A ZIP pack uses the same layout at the archive
root or in a single enclosing folder. Use stored or Deflate entries, plain
relative paths and no encryption. A ZIP file has at most 64 MiB and 1,024 entries,
and its names differ in more than their capitals. Licence texts and notes
in `.txt` and `.md` files of at most 1 MiB each may accompany the profile.
They supply no tokens. The Spurwerk template includes `LICENSE-MIT` and
`LICENSE-APACHE`. All files together have at most 8 MiB. The name of a file
works on every platform and holds no control character and no mark that
changes the direction of text.

A complete shared profile needs only these four fields.

```toml
schema = 2
id = "Harbour_1.blue"
name = "Harbour"
accent = "#008478"
```

| Key | Contract |
|---|---|
| `schema` | Integer 2. Reject any other value, including 1. |
| `id` | Stable, non-empty ASCII letters, digits, dot, underscore or hyphen in any combination except `.` and `..`. Preserve case. Spurwerk accepts at most 64 characters and no name such as `con` that Windows keeps for devices. |
| `name` | Shared display name. It must contain a visible character and no control characters. Spurwerk accepts at most 64 characters. |
| `accent` | Opaque sRGB seed in `#RRGGBB` form. |
| `dark`, `light`, `dark-contrast`, `light-contrast` | Optional tables of opaque colour overrides. Each mode resolves independently from the seed. |
| `extensions` | Optional table of application envelopes, keyed by quoted qualified names. |

Check the ID as a portable folder component before writing. Reject collisions
even when only ASCII letter case differs. The five reserved IDs are `dark`,
`light`, `dimmed`, `high-contrast-dark` and `high-contrast-light`. An explicit
replacement of a personal profile keeps the exact ID. Never derive an ID
from a display name or a selected colour.

The common mode keys are `canvas`, `panel`, `control`, `selection`, `text`,
`secondary`, `border`, `accent`, `accent-fill`, `on-accent`, `warning`, `error`
and `success`. The control keys are `link`, `edge`, `focus-ring`, `focus-inner`,
`item-fill`, `item-ink`, `indicator`, `raised`, `hovered` and `pressed`.
Text selection and item selection stay independent, as do the accent,
link and outline. All four palettes must pass Flieder's contrast checks.

## Application data

Each extension envelope has an integer `version` from 1 to 4,294,967,295,
a `data` table and an optional boolean `required` defaulting to false.
Spurwerk registers `org.spurwerk.spurwerk` at version 1. For a profile that
other applications can also display, leave `required` false. Reject an
unrecognised version of the registered namespace or an unknown required
extension. Keep every unknown optional extension intact, including its
version and required flag.

Append these tables to the shared example to give it a Spurwerk default.

```toml
[extensions."org.spurwerk.spurwerk"]
version = 1
required = false

[extensions."org.spurwerk.spurwerk".data]
version = "1.0.0"
base = "dimmed"
mode = "dark"

[extensions."org.spurwerk.spurwerk".data.tokens.text]
link = "text.primary"
```

The product data table accepts only these optional fields.

| Field | Contract |
|---|---|
| `version` | Single-line profile version as text, default `"1"`. Distinct from the integer envelope version. |
| `names` | Localised, single-line names by language tag. Use the shared `name` for any missing tag. |
| `base` | Exact ID of a bundled or installed profile. The default is `dark`. |
| `mode` | Intended contrast of the product default, one of `dark` (default), `light` or `high-contrast`. |
| `author` | Author text of at most 256 characters, empty when omitted. |
| `licence` | SPDX licence expression as text of at most 256 characters, empty when omitted. |
| `tokens` | Tables of product roles, empty when omitted. |

A version, a language tag and a localised name have 1 to 64 characters. The
texts of a profile are single lines without control characters and marks that
change the direction of text.

The default without this extension uses the common dark palette. With the
extension, resolve the product default from the base and the supplied
overrides. This preserves a dimmed workspace or personal token values
independently of the four common modes. Selecting a common mode uses that
mode's resolved interface colours and the corresponding built-in railway
roles. Store the choice separately from the profile ID. A change of mode
must leave the source document untouched.

## Product token schema

Below `extensions."org.spurwerk.spurwerk".data.tokens`, a table such as
`surface` with a key `window` sets `surface.window`. Component groups have
one more level, for example `component.button.fill-rest`. The bundled
[Dark profile](../../../../crates/theme/themes/dark/profile.theme.toml)
lists the token names and their meanings. The `palette` table names raw
colours. A colour token can refer to one as `"palette.night"`.

| Kind | Value |
|---|---|
| Colour | An sRGB string `#RRGGBB` or `#RRGGBBAA` with straight alpha |
| Length | Number from 0 to 1,000 in logical pixels |
| Text style | Table with `face` (`"sans"` or `"mono"`), `weight` (400 or 600), `size` (at least 12) and `line-height` (at least the size) |
| Line pattern | Two positive numbers `[dash, gap]` |
| Duration | Integer milliseconds from 0 to 10,000 |
| Easing curve | Four numbers `[x1, y1, x2, y2]` from 0 to 1 for the two inner control points |
| Any token | Quoted name of a token of the same kind |

Resolve inherited references after applying overrides. A renamed token
keeps its former name as an alias. Reject cycles, unknown references,
unknown roles or two definitions of the same token, including aliases.

## Conformance checks

1. Check size before parsing. Reject duplicate keys, unknown contract
   fields, non-finite numbers and unquoted dates or times. Apply the
   Flieder bounds of 32 extensions, 16 levels, 16,384 nodes and 1 to 128
   UTF-8 bytes per key.
2. Resolve and validate all four common modes and every known extension.
   Reject the complete profile on any error. Require at most 4,096 product
   token and palette entries, eight base themes and eight reference steps.
   An absent named base is an error.
3. For each selectable appearance, apply the railway safety checks. Take
   the first value that fits from the bases for a safety role below the
   level AA minimum, for a colour too like the one of an opposite state,
   such as occupied and free track, and for a length or a text style
   outside the limits that keep the safety controls legible and inside the
   window. Report the replacement. Reject the profile if one of these
   colours fits with the value of no base. Keep protected symbols, patterns
   and state labels. Low contrast elsewhere produces a warning. The tokens
   and the limits are in the design system,
   [02](../../../design/system/02-design-tokens.md) §6,
   [03](../../../design/system/03-colour-and-themes.md) §7 and
   [05](../../../design/system/05-layout-and-density.md) §9.
4. Before installation, report safety replacements and contrast warnings
   for the profile default and all four common modes. Identify the affected
   choice in each finding. Without the Spurwerk extension, the default is
   Dark. List each finding for these two choices once, naming both. Cite
   a source line only for a definition that contributed to the finding.
   A product override cannot supply the source line for a common mode.
   After selection, show only the warnings for the chosen appearance.
   Of the errors, list the first 1,000 and say when there are more.
5. Verify the default and explicit choices separately. Reload the example,
   check the localised names, and ensure the default window colour is
   `#121314`. Test a required unknown extension, a case collision and an
   oversized document as rejection cases. When editing a shared field,
   retain the full original document and verify a round trip with another
   application's optional data and personal colours still present.
