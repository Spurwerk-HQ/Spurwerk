# ADR-0077 — Read long menu explanations with Flieder UI 0.5.1

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Status:** Accepted by @greluc. Rules 1 and 2 superseded by [ADR-0079](0079-flieder-context-menu.md). Rule 3 partly superseded by [ADR-0078](0078-flieder-menu-accessibility.md). Supersedes [ADR-0076](0076-flieder-controls.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-14 to R-UI-17, R-UI-21 to R-UI-27, ADR-0022, ADR-0033, ADR-0056, ADR-0071, O-112

## Context

A tooltip can be too small to show a complete translated reason at 300% text
size. [Flieder UI 0.5.1](https://github.com/greluc/flieder/blob/v0.5.1/docs/design/disabled-commands.md)
provides a separate reading area and restores focus to the disabled command.

## Decision

1. Pin `flieder-design`, `flieder-egui` and `flieder-i18n` together at 0.5.1.
   Keep the [reviewed features](../design/shared-components.md#source-review-on-29-december-2026),
   host palette extensions, native windows, `egui_tiles` and unchanged web assets.
2. Restrict OFL-1.1 in `flieder-egui =0.5.1` to the verified Noto Sans Regular
   and SemiBold. Use the host copies with the adapter font feature disabled.
   Review on every version change and by 31 March 2027.
3. Use the shared in-window menu bar and context menu. Keep unavailable
   commands focusable. Where a reason exists, expose it as a description
   and a tooltip. Offer the scrollable explanation when the tooltip does
   not fit. Closing it returns to the same entry in the open menu.
   Preserve the native macOS menu and independent emergency-stop path.

## Consequences

Localise the explanation controls. Verify keyboard and pointer entry, no
pointer preselection, the original context target and the return of focus.
Keep host-specific controls where the released API cannot express them.

## Alternatives considered

Shrinking the text would override the user's text setting. A description
alone would leave the reason invisible to sighted keyboard users.
