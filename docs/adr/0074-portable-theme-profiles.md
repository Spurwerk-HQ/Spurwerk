# ADR-0074 — Use one portable theme profile per identity

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Status:** Accepted by @greluc. Supersedes the pack structure in ADR-0010 rules 3 and 8, the version pin in ADR-0073 rule 1 and the settings schema number in its rule 2. Rule 1 superseded in part by [ADR-0075](0075-flieder-menu-release.md).
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** R-UI-14 to R-UI-20 · R-UI-24 · R-EXT-5 · R-SEC-2 · O-105 to O-109 · ADR-0011 · ADR-0016 · ADR-0022 · ADR-0033 · ADR-0071

## Context

Spurwerk has never released a personal theme format. The previous draft and its
test fixtures create no compatibility obligation. The reviewed
[Flieder UI release](../design/shared-components.md#source-review-on-29-december-2026)
provides a renderer-independent document API, four portable palettes, a hosted
tiles adapter and independent control previews.

## Decision

1. Pin Flieder UI, design and internationalisation to 0.4.0. Use its handbook.
   The OFL-1.1 permission covers only the verified Regular and SemiBold Noto Sans
   faces in this exact egui package. Use the existing host fonts. Review the
   permission before every version change and by 31 March 2027 at the latest.
2. Read and produce one UTF-8 `profile.theme.toml` per theme, using
   [Flieder schema 2](https://github.com/greluc/flieder/blob/v0.4.0/docs/portable-themes.md).
   Folders and ZIP archives carry the file and any permitted companion files.
   Keep the template notices and both licence files under ADR-0010 rule 12.
   Do not load, convert or copy the superseded draft. Starting the app creates
   no personal themes.
3. Accept Flieder identifiers, including capital letters, dots and underscores.
   Keep the exact spelling. Reject reserved IDs, collisions and names that are
   unsafe as portable folder components before writing. Limit a profile to
   512 KiB. Check the document and product limits independently.
4. Use version 1 of the optional `org.spurwerk.spurwerk` extension for product
   metadata, names, base, mode and token overrides. Keep personal accents,
   Dimmed, railway roles, aliases and inheritance. Retain the exact personal
   values even if contrast needs a warning. Common palettes must pass the shared
   checks. Preserve other applications' optional extensions. Apply the safety
   checks of ADR-0010 rule 7 to each choice.
5. Offer the profile default and the four common modes separately alongside
   each personal theme selection. Store the mode independently of its ID in
   settings schema 3. A missing mode uses the profile default. Keep the system
   preference, forced-colour policy and input-size rules of ADR-0072 and ADR-0073.

## Consequences

The application can share a profile with another consumer while preserving its
own semantics. Invalid input is reported before installation. The existing
limits on base depth, references, token count and archive paths still apply.
Test actual choices and warnings in the workbench, template export, reload,
backup and restore wherever those functions are present.

## Alternatives considered

- Separate manifests and token documents would require two representations of
  a single editable profile.
- Storing a distinct ID for each mode would break the identity shared between
  consumers.
