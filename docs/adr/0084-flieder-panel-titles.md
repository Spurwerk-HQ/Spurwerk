# ADR-0084 — Adopt Flieder 0.11.0 and fit panel titles

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-31.

- **Status:** Accepted by @greluc. Rule 1 superseded by ADR-0085. Supersedes rule 1 and the tab edge exception in rule 2 of ADR-0083.
- **Date:** 2026-12-31
- **Deciders:** @greluc
- **Related:** R-UI-4, R-UI-14, R-UI-24, R-UI-27, O-119, ADR-0022, ADR-0071

## Context

An inactive tab near a fixed menu could show part of a letter.
Flieder fits the title to the visible portion of the tab after scrolling.
The [source review](../design/shared-components.md#flieder-0110-source-review)
covers the new packages, unchanged fonts, icons and web assets.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.11.0 on crates.io.
   Limit the OFL-1.1 exception to the verified Noto Sans Regular and SemiBold
   in flieder-egui =0.11.0. Use only the host copies. Review on every version
   change and by 31 March 2027.
2. Require whole glyphs at both edges of the panel strip, including inactive
   tabs. Keep the full name for assistive technology and the tooltip.
   Preserve the focus, selection, menu position and touch targets.

## Consequences

Check the smallest window at every scale in both languages. In English,
check Layers at 80% and Catalogue at 100%. Keep native docks, safety
controls, personal themes and print settings as specified in ADR-0083.

## Alternatives considered

Retaining the exception would conceal a regression. A local caption
renderer would duplicate the shared component.
