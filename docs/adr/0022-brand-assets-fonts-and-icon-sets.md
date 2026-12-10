# ADR-0022 — Brand assets under CC BY-SA 4.0; fonts and icon sets only from cleared sources

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-10.

- **Status:** Accepted on 2026-12-10 by @greluc
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** O-56, O-67, O-77, O-82 · R-UI-22, R-UI-23 · ADR-0004 · ADR-0012 · ADR-0016 ·
  [06](../plan/06-licence-analysis.md) §6, §7 · design system
  [04](../design/system/04-typography.md), [09](../design/system/09-iconography.md),
  [18](../design/system/18-brand.md)

## Context

The program is `GPL-3.0-or-later` (ADR-0004), but not everything it carries is code. The logo, the
app icon and the other brand assets are artwork, and the app icon is built into the program.
Creative Commons lists GPLv3 as a compatible licence for BY-SA 4.0, one way only (checked
2026-12-08). Whether the drafts are protected by copyright is uncertain, as German law protects
only personal intellectual creations (§ 2 (2) UrhG); the brand rests mainly on the name (O-67).

The app and its PDFs embed fonts and icons made by others. Most candidate fonts are under the SIL
Open Font Licence 1.1, under which a font with a Reserved Font Name may not be modified under that
name, which a subset is; icon sets come under permissive licences. Neither the register of cleared
sources (06 §7) nor ADR-0004 covered them (O-82).

@greluc decided the brand assets on 2026-12-08 (O-77) and the fonts and icon sets on 2026-12-09
(O-82). The rules below were rules 10 and 11 of ADR-0004 until he moved them here on 2026-12-10.

## Decision

We will license our brand assets for reuse with attribution and share-alike, and bundle the works of
others only from cleared sources:

1. **Brand assets:** the logo, the app icon and the other brand assets in `branding/` are licensed
   under **CC BY-SA 4.0** (O-77), so an app icon built into the program stays distributable under
   GPL-3.0-or-later. Every SVG carries the lines `SPDX-License-Identifier: CC-BY-SA-4.0` and
   `SPDX-FileCopyrightText: The Spurwerk contributors` in an XML comment, and
   `branding/README.md` asks that a changed fork use its own name and logo.
2. **Fonts and icon sets** are bundled only from cleared sources: a font under the SIL Open Font
   Licence 1.1 or a permissive licence, and an icon set under MIT, ISC, Apache-2.0 or a comparable
   permissive licence, each with a row in the register of cleared sources (06 §7) for the exact
   release, the licence read in that release's files. A font with a Reserved Font Name is bundled
   only unmodified, so it is never subset. The licence text and copyright notice of every bundled
   font and icon set ship with every installation and package in the third-party notices, and the
   app shows them. An icon file taken from a set keeps its notice as SPDX lines in an XML comment;
   an icon of our own is licensed like the code. Noto Sans and Noto Sans Mono (O-82) and Tabler
   Icons are the first such sources.

## Consequences

- Anyone may reuse the brand assets with attribution under the same licence, and GPLv3 adaptations
  may include them; the request that a changed fork use its own name and logo has no registered
  trademark behind it (O-67). Whether the CLA must cover contributions under CC BY-SA 4.0 is O-56.
- Every font and icon set costs a register row per release, and a new release is a new check.
- A font with a Reserved Font Name cannot be subset, which makes PDFs that embed it larger; Noto
  Sans and Noto Sans Mono have none and may be subset.
- Every installation and package carries the third-party notices, and the app needs a place to
  show them.

## Alternatives considered

- **Brand assets under GPL-3.0-or-later, like the code** — a licence written for software, whose
  terms on source and installation fit artwork poorly; CC BY-SA 4.0 keeps the share-alike and still
  lets the icon go into the program.
- **The fonts of the platform instead of bundled ones** — no licence duties, but the layout and the
  smallest-window test would no longer hold on every platform (design system
  [04](../design/system/04-typography.md) §1).
