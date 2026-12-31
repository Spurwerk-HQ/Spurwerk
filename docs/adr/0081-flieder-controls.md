# ADR-0081 — Adopt Flieder UI 0.8.0 for shared controls

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc. Supersedes rule 1 of [ADR-0080](0080-flieder-lime.md). Superseded by [ADR-0082](0082-flieder-workspaces.md).
- **Date:** 2026-12-30
- **Deciders:** @greluc
- **Related:** R-UI-14, R-UI-24, R-UI-27, ADR-0022, ADR-0071, O-116

## Context

The three [reviewed packages](../design/shared-components.md#source-review-on-30-december-2026)
share action measurements, label columns and accessible selection descriptions.
The font licence exception requires a separate decision for each version.

## Decision

1. Pin `flieder-design`, `flieder-egui` and `flieder-i18n` to exactly 0.8.0
   from crates.io. Keep the existing features, four palettes and theme schema.
2. Limit the OFL-1.1 exception for `flieder-egui =0.8.0` to the verified Noto Sans
   Regular and SemiBold files. Use the host fonts once. Keep Flieder font
   embedding disabled. Recheck on every version change and by 31 March 2027.

## Consequences

Check action widths at a line break and after the focus moves. Verify the
accessible selection description on selection and deselection. Keep product
controls wherever a required interaction has yet to pass product acceptance.

## Alternatives considered

The local preview cannot supply the registry checksums required by ADR-0071.
