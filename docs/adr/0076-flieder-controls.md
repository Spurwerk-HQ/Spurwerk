# ADR-0076 — Use Flieder UI 0.5.0 for shared controls and print

> **Doc type:** Decision record — Superseded by ADR-0077. Last reviewed: 2026-12-29.

- **Status:** Superseded by [ADR-0077](0077-flieder-menu-explanations.md). Supersedes rules 1 and 2 of [ADR-0075](0075-flieder-menu-release.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-14 to R-UI-17, R-UI-21 to R-UI-27, ADR-0022, ADR-0033, ADR-0071, O-107, O-111

## Context

[Flieder 0.5.0](https://github.com/greluc/flieder/tree/v0.5.0) provides shared
inputs, cell navigation, menus without pointer preselection and independent
print choices. Long explanations can still disappear at 300% text scale.

## Decision

1. Pin `flieder-design`, `flieder-egui` and `flieder-i18n` together at 0.5.0.
   Retain the [reviewed features](../design/shared-components.md#source-review-on-29-december-2026),
   host palette extensions, native windows and `egui_tiles`. Use the tagged web assets.
2. Restrict OFL-1.1 in `flieder-egui =0.5.0` to the verified Noto Sans Regular
   and SemiBold. Keep the host copies and disable the adapter font feature.
   Recheck on every version change and by 31 March 2027.
3. Use the shared menu where unavailable items need no explanation. Retain
   the existing menus in the planning application until a stable release
   offers an independently scrollable explanation and restores the focus to
   the same entry in the open menu. Keep the independent stop path intact.

## Consequences

The application can adopt controls individually. Check keyboard interaction,
accessible output and focus return in the host for each control.

## Alternatives considered

A description available only to assistive technology omits a visible reason.
The inline variant would add an extra line to the command.
