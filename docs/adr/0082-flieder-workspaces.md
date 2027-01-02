# ADR-0082 — Adopt Flieder UI 0.9.0 and Design D

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc. Rule 1 superseded by ADR-0083. Supersedes ADR-0081, rule 2 of ADR-0080 and the input precedence in rule 2 of ADR-0073.
- **Date:** 2026-12-30
- **Deciders:** @greluc
- **Related:** R-UI-10, R-UI-14, R-UI-24, R-UI-27, ADR-0011, ADR-0022, ADR-0071, O-117

## Context

The [published packages](../design/shared-components.md#source-review-on-30-december-2026)
provide common workspace navigation, mode-specific action pairs and confirmed input
handling. Unknown input does not establish that a touchscreen is present.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n at exactly 0.9.0 on crates.io.
   Limit the OFL-1.1 exception to the verified Noto Sans Regular and SemiBold in
   flieder-egui =0.9.0. Keep the host copies and disable duplicate font embedding.
   Review on every version change and by 31 March 2027.
2. Adopt [Design D](https://github.com/greluc/flieder/blob/v0.9.0/docs/design/workspaces.md)
   for the workspace, primary actions, tabs, inspector and publications. Apply the
   four factory profiles together. Retain personal themes, Dimmed, system contrast,
   railway colours, protected controls and native windows.
3. Default to Comfortable until touch is confirmed. On a hybrid device use Touch
   automatically and honour explicit desktop sizes. With only touch confirmed
   use Touch. Preserve the saved choice across device changes and finish a gesture
   before changing the layout. Keep at least 48 dip for power and emergency stop
   regardless of the choice. Preserve greater clearances and scaled text.

## Consequences

Check each input and saved size together, including first contact in a detached
window. Verify the header, selection, focus and protected commands at small sizes.
Keep emergency-stop routing independent of the UI.

## Alternatives considered

Treating missing reports as touch forced large controls even on desktop computers.
A product-specific visual preset would diverge from the shared components.
