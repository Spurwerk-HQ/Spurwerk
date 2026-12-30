# ADR-0073 — Integrate Flieder UI 0.3.0 with the Spurwerk host

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Status:** Accepted by @greluc, partly superseded by ADR-0074 (version and settings schema) and ADR-0079 (context menu gaps). Supersedes the compact target rule in ADR-0072 rule 3. Partly superseded by [ADR-0082](0082-flieder-workspaces.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** O-104 · R-UI-10 · R-UI-14 to R-UI-27 · R-L10N-1 · R-DOC-9 · ADR-0006 · ADR-0011 · ADR-0019 · ADR-0022 · ADR-0033 · ADR-0071 · ADR-0072

## Context

[Flieder UI 0.3.0](https://github.com/greluc/flieder/tree/v0.3.0) distinguishes
control roles and permits explicit smaller targets on hybrid devices. Shared Fluent
catalogues can keep product messages separate from built-in labels and functions.
The [host comparison](https://github.com/greluc/flieder/blob/v0.3.0/docs/design/host-acceptance.md)
uses earlier application revisions. Each integrated view still requires its own tests.

## Decision

1. Pin the three reviewed libraries and the handbook to 0.3.0. Use the existing
   application fonts. Limit the OFL-1.1 exception to the two verified faces supplied in
   `flieder-egui` 0.3.0. Repeat the review before changing version or by 31 March 2027,
   whichever comes first. Keep the notices for fonts and Tabler artwork.
2. With known precise input, use 36 dip targets and 8 dip gaps. Only an explicit
   Compact choice permits 32 dip actions, toggles and searches, and 28 dip other
   targets, with 6 dip gaps. Touch, mixed and unknown input require 48/12 even after
   an explicit choice. This is a Spurwerk exception to the handbook's hybrid option.
   Preserve stricter safety clearance and grow targets for text. Store the preference separately in
   settings schema 2. Re-evaluate the available input on each device report.
3. Use the shared Fluent runtime without implicit functions or injected product keys.
   Keep the product's fallback order, numeric conventions, file limits and diagnostics.
   Keep the independent emergency-stop path, native windows and `egui_tiles` under
   ADR-0033. Use the shared SVG renderer for supported standard actions. Keep
   protected symbols separate. Integrate a shared variant when it meets the full
   host contract.
4. Offer keyboard-operable A4 portrait and landscape in browser publications.
   Portrait is the default with 20 mm margins. Landscape retains 20 mm side margins
   and uses 15 mm at the top and bottom. Preserve the four paper palettes, Light
   default and 12 pt text on 18 pt lines. Keep scaled drawings and labels at their
   approved sizes.

## Consequences

The [integration record](../design/shared-components.md) identifies source checks,
host responsibilities and remaining differences. A narrow window changes layout and
overflow, never the input capability. Test shared edges, names, focus, selection and
text growth in each mode. A release must preserve saved choices and usable fallback
text even when a personal file fails to load.

## Alternatives considered

- Smaller hybrid targets would depend on the user staying with a mouse.
- The optional `egui_dock` adapter would change the docking and window model.
- Implicit Fluent labels could mask an invalid translation of a safety command.
