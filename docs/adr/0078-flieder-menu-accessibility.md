# ADR-0078 — Keep the full context menu accessible

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Status:** Accepted by @greluc. Trial restriction superseded by [ADR-0079](0079-flieder-context-menu.md). Partly supersedes rule 3 of [ADR-0077](0077-flieder-menu-explanations.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-24, R-UI-27, ADR-0056, ADR-0071, O-113

## Context

Flieder UI 0.5.1 exposes the expanded state of menu titles. Its standard
AccessKit activation toggles that state. Separate expand and collapse
requests have no effect. In a context menu the items have bounds, but the
menu node itself lacks the rectangle needed to verify its placement.

## Decision

1. Use the shared in-window menu bar. Accept `Action::Click` on a title
   to open and close its menu. Check the expanded state on both transitions.
   Other controls retain their own accessibility actions.
2. Keep the workbench context menu in `ui-kit`. Exercise Flieder's
   `Bar::context_menu_for` on a separate local test branch until a stable
   release exposes the visible rectangle of the entire menu.
3. Require the existing placement tests for the pointer and the focused
   object, and the check that all entries fit when there is enough height.
   Keep the explanation and focus-return checks on the test branch.

## Consequences

The workbench can use the scrollable explanation in the main menu while
retaining the accessible context menu. Verify the shared context menu again
before adopting it. The native macOS menu remains unchanged.

## Alternatives considered

Calculating a rectangle from the entries would omit the menu padding and
could conceal incorrect positioning or clipping of the menu itself.
