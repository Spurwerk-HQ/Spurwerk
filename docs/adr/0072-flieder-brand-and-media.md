# ADR-0072 — Apply Flieder across Spurwerk and its publications

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Status:** Accepted by @greluc, partly superseded by ADR-0073 (rule 3) and ADR-0080 (rule 1). Supersedes the start and accent defaults of ADR-0010 rule 5 and ADR-0071 rule 1 where they differ.
- **Date:** 2026-12-29
- **Deciders:** @greluc
- **Related:** O-35 · O-77 to O-82 · O-102 · O-103 · R-UI-10 · R-UI-14 to R-UI-27 · R-DOC-9 · R-IO-12 · ADR-0011 · ADR-0012 · ADR-0019 · ADR-0022

## Context

The [Flieder 0.2.0 handbook](https://github.com/greluc/flieder/blob/v0.2.0/brand/handbook.md)
distinguishes the sender, the product and the interface. A dim layout room, user themes,
railway signals and the independent emergency stop have requirements of their own.

## Decision

1. Use the [four Flieder palettes](https://github.com/greluc/flieder/blob/v0.2.0/docs/design/README.md)
   for ordinary controls. Use `#58279C` for the primary action and `#3C1F66` for substantial brand
   fields. Keep the approved Spurwerk logo, clear space and colours. Lead with Spurwerk and use
   lowercase greluc as the sender. Distinguish Flieder, the system, from Flieder UI, the libraries.
2. Start in System with a Dark fallback. Honour a fixed choice. Apply platform contrast colours
   only while following the system. Leave browser-enforced colours and other assistive overrides
   intact. Preserve Dimmed, personal accents, pack inheritance, the editor and per-view choices.
   Keep the source profile when switching modes. Protected artwork and railway meanings stay
   independent. Every safety fallback and the press-to-stop path remain in force.
3. For precise input use 36 dip targets with 8 dip gaps. Compact requires an explicit choice
   and precise input (28/6). Touch, mixed or unknown capabilities require 48/12. Keep stricter
   safety clearance. Use 6 dip control corners, 120 ms brief feedback and immediate reduced
   motion. Use Tabler Outline 3.63.0 at a proportional 2 in 24, subject to ADR-0022.
4. Use the same theme roles for the site, guide and specifications through the distributed
   Flieder CSS, with local fonts and notices. Keep the identical Noto Sans files in `theme`
   for the desktop, headless output and web. Keep Noto Sans Mono and language fallback fonts.
   A fixed document offers the four editions. Default to Dark on screen and Light on paper.
   Set prose at 12 pt with 18 pt leading. Preserve scale and a separate monochrome proof.
5. Apply ADR-0071 rules 2 to 4. Use the reviewed public APIs where they meet the contract.
   Keep the existing implementation of each missing variant until the shared implementation
   ships and passes review. In particular a release-on-click button cannot dispatch a stop.

## Consequences

The [integration record](../design/shared-components.md) distinguishes the shared surface
from the controls that still need a compatible API. Retest each binding with keyboard, touch,
real catalogues, text scaling and the accessibility tree. Restore the last tested lockfiles,
styles and resources together on regression. Keep user preferences and documents intact.

## Alternatives considered

- A single immutable accent would remove the user's existing theme choices.
- Recolouring the product logo would invalidate the approved artwork.
- Replacing specialised controls with generic clicks would lose keyboard and safety behaviour.
