# ADR-0085 — Adopt Flieder 0.11.1 for workspace tabs and reading order

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-31.

- **Status:** Accepted by @greluc. Rule 1 superseded by ADR-0086. Supersedes rule 1 of ADR-0084.
- **Date:** 2026-12-31
- **Deciders:** @greluc
- **Related:** R-UI-4, R-UI-14, R-UI-24, R-UI-27, O-120, ADR-0022, ADR-0071

## Context

The [package review](../design/shared-components.md#flieder-0111-source-review)
covers workspace tabs at scroll boundaries and mixed-direction text in
notices and commands. The existing dock and theme contracts still apply.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.11.1 on crates.io.
   Limit the OFL-1.1 exception to the verified Noto Sans Regular and SemiBold
   in flieder-egui =0.11.1. Use the host copies once. Review on every version
   change and by 31 March 2027.
2. Let Flieder fit workspace titles and symbols at both scroll edges.
   Preserve full names, tooltips, selection and keyboard focus. Pass logical
   text to notices and actions. Preserve panel title checks under ADR-0084.

## Consequences

Keep egui 0.38.1, the selected features, local catalogues, personal themes
and independent safety controls. Check scrolling at both desktop densities
and with touch, including keyboard navigation and zoom.

## Alternatives considered

Local text reordering or a second tab renderer would duplicate Flieder
and risk a mismatch between visual and accessible names.
