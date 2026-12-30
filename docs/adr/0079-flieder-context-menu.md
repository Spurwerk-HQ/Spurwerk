# ADR-0079 — Adopt Flieder UI 0.6.0 and the accessible context menu

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc, partly superseded by ADR-0080 (rules 1 and 2). Supersedes rules 1 and 2 of [ADR-0077](0077-flieder-menu-explanations.md) and the trial restriction in rule 2 of [ADR-0078](0078-flieder-menu-accessibility.md). Amends the gap in [ADR-0073](0073-flieder-host-integration.md) rule 2 for context menu entries only.
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-14, R-UI-24, R-UI-27, ADR-0022, ADR-0071, O-114

## Context

The [released adapter](https://github.com/greluc/flieder/tree/v0.6.0)
exposes the visible bounds of the entire context menu. The workbench
passed the pointer, keyboard and item containment tests on the trial
branch. The adapter uses narrower gaps to show more commands at once.

## Decision

1. Pin `flieder-design`, `flieder-egui` and `flieder-i18n` together at 0.6.0.
   Keep the [reviewed features and sources](../design/shared-components.md#source-review-on-29-december-2026).
2. Allow OFL-1.1 in `flieder-egui =0.6.0` solely for the verified Noto Sans
   Regular and SemiBold. Keep the host copies and disable the font bundle.
   Repeat the review on every version change and by 31 March 2027.
3. Use `Bar::context_menu_for` in the workbench. Keep the target heights
   and use 4 dip between context menu entries at every density. All other
   gaps, including the safety clearances and menu bar spacing, stay unchanged.

## Consequences

Keep the complete menu bounds, original target, focus return and no pointer
preselection under test. Exercise wheel and keyboard scrolling at each window
edge at 100% and 150%. Keep the native macOS menu and standard AccessKit
activation for in-window menu titles.

## Alternatives considered

Keeping a separate implementation would duplicate the shared behaviour
after the placement checks have passed. Reducing the touch target height
would make choosing a command harder.
