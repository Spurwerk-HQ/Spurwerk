# ADR-0089 — Validate language packs with Flieder 0.12.0

> **Doc type:** Decision record — Accepted. Last reviewed: 2027-01-02.

- **Status:** Accepted by @greluc. Supersedes rule 1 of ADR-0087.
- **Date:** 2027-01-02
- **Deciders:** @greluc
- **Related:** R-L10N-1, R-L10N-7, R-UI-14, O-123, ADR-0006, ADR-0022, ADR-0071

## Context

A cycle or an oversized pattern can affect several messages. Flieder
can identify the offending definition before the catalogue becomes active.

## Decision

1. Pin flieder-design, flieder-egui and flieder-i18n to =0.12.0 on crates.io.
   Limit the OFL-1.1 exception to the [verified](../design/shared-components.md#flieder-0120-source-review)
   Noto Sans Regular and SemiBold in flieder-egui =0.12.0. Embed only the host
   copies. Review on every version change and by 31 March 2027.
2. Reject a language pack on a reference cycle or a pattern exceeding 16 KiB
   after expansion. Report the original resource, line and cause. Keep the
   active catalogue. Missing references and unusable run-time results still
   follow the fallback chain in ADR-0006.

## Consequences

The pack checker reports an expansion failure once. Shared contrast roles
come from the signed release. Personal themes, system colours, branding
and the independent safety controls retain their contracts.

## Alternatives considered

Falling back for individual messages in a cyclic catalogue would leave
other messages depending on the same invalid definition.
