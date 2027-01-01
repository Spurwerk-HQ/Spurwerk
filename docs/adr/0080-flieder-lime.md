# ADR-0080 — Adopt Flieder UI 0.7.0 and lime actions

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc. Rule 1 superseded by [ADR-0081](0081-flieder-controls.md). Supersedes rules 1 and 2 of [ADR-0079](0079-flieder-context-menu.md) and the standard palettes and primary action in [ADR-0072](0072-flieder-brand-and-media.md) rule 1. Partly superseded by [ADR-0082](0082-flieder-workspaces.md).
- **Date:** 2026-12-30
- **Deciders:** @greluc
- **Related:** R-UI-14, R-UI-15, R-UI-24, R-UI-27, ADR-0022, ADR-0071, O-115

## Context

The [brand handbook](https://github.com/greluc/flieder/blob/v0.7.0/brand/handbook.md)
pairs lime actions with violet labels and neutral work surfaces. An inherited
error colour can lose contrast against a personal profile's surfaces.

## Decision

1. Pin `flieder-design`, `flieder-egui` and `flieder-i18n` together at 0.7.0.
   Use the [reviewed packages](../design/shared-components.md#source-review-on-30-december-2026).
   Limit OFL-1.1 in `flieder-egui =0.7.0` to Noto Sans Regular and SemiBold.
   Keep the host copies with font embedding in Flieder disabled. Recheck on
   every version change and by 31 March 2027.
2. Use all four standard palettes for controls and publications. Put `#3C1F66`
   on `#B2EC5E` for primary actions (9.53 to 1). Preserve the approved artwork,
   railway and safety roles, system overrides, Dimmed and personal accents.
3. When no inherited error text colour passes on all required surfaces of
   a portable palette, try its own error colour against those same surfaces.
   Reject an unreadable result. Keep the profile file intact.

## Consequences

Check each mode, including pressed and hover surfaces, against the product
contrast table. Keep the 4 dip context menu gap and full target heights.

## Alternatives considered

Retaining the violet action would diverge from the shared controls. Applying
a blanket replacement to personal profiles would discard user choices.
