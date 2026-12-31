# ADR-0083 — Adopt Flieder 0.10.0 for docking and publications

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc. Rule 1 and the tab edge exception in rule 2 superseded by ADR-0084. Supersedes rule 1 of ADR-0082.
- **Date:** 2026-12-30
- **Deciders:** @greluc
- **Related:** R-UI-4, R-UI-7, R-UI-10, R-UI-14, R-UI-24, R-UI-27, ADR-0022, ADR-0071, O-118

## Context

The [source review](../design/shared-components.md#flieder-0100-source-review)
covers the released packages, typefaces, icons and offline styles. The shared
dock area can fill a native window without imposing a fixed inspector.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.10.0 on crates.io.
   Limit the OFL-1.1 exception to Noto Sans Regular and SemiBold in
   flieder-egui =0.10.0. Use the verified host fonts only. Review at each
   version change and by 31 March 2027.
2. Keep the four Design D profiles, personal choices, Dimmed and the protected
   controls of ADR-0082. Use the shared panel header across the menu area.
   Keep the full accessible name, selection and focus. In the planning tools
   an inactive, unfocused tab may meet the edge of the scrolling strip mid-label
   until Flieder ships the correction. Recheck that exception on upgrade.
3. Apply the [print rules](../design/system/17-print-style.md) independently of
   UI preferences. Keep titles, legends and calibrated geometry within the
   sheet budget. Preserve a minimum 0.25 mm rule for printed tables.

## Consequences

Use a separate viewport per panel and keep native window ownership, emergency
stop and power in Spurwerk. Check narrow widths, zoom, focus and both paper
orientations. Verify physical devices and printed dimensions separately.

## Alternatives considered

A product-specific patch to shared tabs would duplicate the component.
A smaller drawing would invalidate the calibration.
