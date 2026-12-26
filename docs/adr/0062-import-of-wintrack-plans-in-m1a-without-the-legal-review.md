# ADR-0062 — The import of WinTrack plans comes in M1a, without the legal review

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-24 by @greluc; supersedes ADR-0060 rule 3 in its date and its wait
  for O-21, and is for this one format an exception from the last sentence of ADR-0021 rule 1; the
  second sentence of its rule 4 is superseded by
  [ADR-0064](0064-the-wintrack-import-reads-format-7-1-first.md) and the last sentence of its rule 1 by
  [ADR-0069](0069-imported-layouts-keep-heights-structures-and-vehicles-from-m1a-on.md); an exception
  from its rule 5 is [ADR-0068](0068-import-of-anyrail-plans-in-m1a-from-plan-files-alone.md)
- **Date:** 2026-12-24
- **Deciders:** @greluc
- **Related:** R-IO-8a · R-IO-17 · R-SEC-2 · O-21 · O-96 · ADR-0007 · ADR-0061 ·
  [ADR-0021](0021-specifications-and-rule-sources-of-others.md) ·
  [ADR-0060](0060-analysis-of-the-wintrack-plan-format-before-1-0.md) ·
  [05](../plan/05-roadmap.md) M1a, M2

## Context

WinTrack publishes no plan format. ADR-0021 rule 1 and ADR-0060 rule 3 therefore put the import of its
plans (`.tra`) after 1.0 and after the legal review of O-21. The spike of ADR-0060 has since read all 25
plans it was given without loss, so the import is feasible, for format version 7.1.

M1a builds the importer extension point, the preview and the embedding of unmatched track with the
import of XTrackCAD layouts. The heights and grades that these plans hold as well come with M2.

The research recorded in O-21 found that the format of a data file is not protected by software
copyright, while it leaves open whether a format can be protected as a work of its own. It is not legal
advice, and no legal counsel has read it.

## Decision

1. The import of WinTrack plans is part of 1.0 and comes in M1a, as the crate `import-wintrack` behind
   the importer extension point (ADR-0007), with a preview (R-IO-17), limits and a fuzz target. Heights
   and grades follow in M2, like those of XTrackCAD layouts.
2. It does not wait for O-21. @greluc accepts the legal risk that remains.
3. Rules 1, 2, 4 and 5 of ADR-0060 stay: plan files are the only source, WinTrack is never decompiled,
   its article library is never read, no plan file is committed, an article number derived from a
   library number is a suggestion the user confirms, and an object without a name becomes a marker.
4. The importer reads the format versions that were checked with real plans, so far 7.1, and refuses
   every other version with a message that names it. Whether plans of WinTrack 9.0 and later, which
   R-IO-8a asks for, are among them is verified before the import is built (O-96).
5. The exception covers WinTrack plans only. Every other undocumented format still waits for O-21, an
   ADR of its own and 1.0.

## Consequences

- Users of WinTrack can take their plans over before 1.0.
- A plan imported in M1a has no heights. Whoever needs them imports it again from M2 on.
- If a rights holder objects or O-21 finds against the import, the crate can be removed without
  touching another part. Projects already imported stay valid, because they hold Spurwerk's own objects.
- If O-96 shows another format in WinTrack 9.0 and later, the analysis has to be extended under the
  rules of ADR-0060, or R-IO-8a goes back to @greluc.
- A plan does not state which ways a track piece has. For a piece without a matching article they are
  derived from its endpoints and can be wrong, as for a single slip, so the preview marks them.

## Alternatives considered

- **After 1.0 and after O-21** (ADR-0060 rule 3 unchanged) — no legal risk before the review, but users
  of WinTrack would start again from a background image for the whole time before 1.0.
- **Before 1.0, but only after O-21** — would tie a milestone to a review that has no date.
- **In M2 as a whole** — a plan would keep its heights from the first import on, but the example crate
  already reads the rest, and M1a builds everything that rest needs.
