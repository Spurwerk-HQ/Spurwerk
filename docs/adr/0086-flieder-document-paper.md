# ADR-0086 — Adopt Flieder 0.11.2 for document tables

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-31.

- **Status:** Accepted by @greluc. Rule 1 superseded by ADR-0087. Supersedes rule 1 of ADR-0085.
- **Date:** 2026-12-31
- **Deciders:** @greluc
- **Related:** R-UI-14, R-UI-24, R-UI-27, O-121, ADR-0022, ADR-0071, ADR-0083

## Context

The Nu Html Checker cannot validate the table background expressed through
`light-dark()` with custom properties. Flieder exports the paper colour
from the same document palette as the alternate row colour.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.11.2 on crates.io.
   Limit the OFL-1.1 exception to the [verified](../design/shared-components.md#flieder-0112-source-review)
   Noto Sans Regular and SemiBold in flieder-egui =0.11.2. Embed only the host
   copies. Review on every version change and by 31 March 2027.
2. Ship the publication rules and radio tokens from the same release.
   Use `--flieder-document-paper` for tables and odd data rows.
   Verify both A4 orientations, all four palettes and explicit choices
   that differ from the system. Keep HTML and CSS validation enabled.

## Consequences

The application and its offline documents share a reviewed palette.
Keep the existing tab behaviour, language catalogues, personal themes,
egui features and independent safety controls.

## Alternatives considered

Maintaining separate host selectors would duplicate Flieder’s palette
mapping and require a second review whenever the colours change.
