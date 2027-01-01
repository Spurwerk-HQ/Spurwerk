# ADR-0075 — Pin Flieder UI 0.4.1 for accessible menu integration

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Status:** Accepted by @greluc. Supersedes the version pin and corresponding font permission in ADR-0074 rule 1. Rules 1 and 2 superseded by [ADR-0076](0076-flieder-controls.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-14 to R-UI-17 · R-UI-21 to R-UI-27 · ADR-0022 · ADR-0033 · ADR-0071 · ADR-0074 · O-107 · O-110

## Context

The [0.4.1 release](https://github.com/greluc/flieder/tree/v0.4.1) adds
keyboard navigation for unavailable commands, access-key and focus handling
and separate open, closed and chosen outcomes for context menus. Its published
archives match the signed release. The package versions must agree.

## Decision

1. Use exactly 0.4.1 for `flieder-design`, `flieder-i18n` and `flieder-egui`.
   Keep the [reviewed features and source checks](../design/shared-components.md#source-review-on-29-december-2026).
   Flieder schema 2, the host's profiles and its native windows keep the
   contract of [ADR-0074](0074-portable-theme-profiles.md).
2. Limit the OFL-1.1 permission to the byte-verified Noto Sans Regular and
   SemiBold in `flieder-egui =0.4.1`. Use the existing host copies once.
   Review the exception before every version change and by 31 March 2027.
3. Check keyboard, focus and context-menu behaviour against O-107 before
   replacing existing menu controls. Keep the independent stop path intact.

## Consequences

The application and its parser tests use one reviewed release. No additional
dependency, font copy, device access or network destination is needed. The
web assets and handbook match the versions reviewed for 0.3.0 and 0.4.0.

## Alternatives considered

The 0.4.0 menu API lacks the distinct cancellation outcome and the option
to focus an unavailable command.
