# ADR-0087 — Adopt Flieder 0.11.3 for focus after closing details

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-31.

- **Status:** Accepted by @greluc. Rule 1 superseded by ADR-0089. Supersedes rule 1 of ADR-0086.
- **Date:** 2026-12-31
- **Deciders:** @greluc
- **Related:** R-UI-14, R-UI-24, R-UI-27, O-122, ADR-0022, ADR-0071, ADR-0086

## Context

In a narrow workspace, a detail view can replace its tree or table.
When the user returns, keyboard navigation must resume at the active
object even after scrolling the preview or resizing the window.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.11.3 on crates.io.
   Limit the OFL-1.1 exception to the [verified](../design/shared-components.md#flieder-0113-source-review)
   Noto Sans Regular and SemiBold in flieder-egui =0.11.3. Embed only the host
   copies. Review on every version change and by 31 March 2027.
2. Keep stable object identities and collection state across the switch.
   Use Flieder’s focus restoration and verify the active row or cell.
   Take the offline input module from the same signed release as the
   shared document styles required by ADR-0086 rule 2.

## Consequences

The application retains its egui features, language catalogues,
personal themes and independent safety controls. The document palette
and the portable theme format are unchanged.

## Alternatives considered

Tracking the keyboard target separately in each host would duplicate
the collection state and could select a different row after reordering.
