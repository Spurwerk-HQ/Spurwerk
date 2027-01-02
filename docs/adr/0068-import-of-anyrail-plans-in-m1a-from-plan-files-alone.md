# ADR-0068 — The import of AnyRail plans comes in M1a, learnt from plan files alone

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc; for this one format an exception from the last
  sentence of ADR-0021 rule 1 and from ADR-0062 rule 5
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** R-IO-1a · R-IO-8 · R-IO-8b · R-IO-17 · R-SEC-2 · O-21 · ADR-0007 · ADR-0061 · ADR-0069 ·
  [ADR-0020](0020-third-party-data-and-our-own-catalogue-data.md) ·
  [ADR-0021](0021-specifications-and-rule-sources-of-others.md) ·
  [ADR-0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md) ·
  [05](../plan/05-roadmap.md) M1a

## Context

AnyRail is the inspiration tool of Spurwerk (O-64). It saves plans as `.any` files and publishes no
description of them. ADR-0021 rule 1 puts the import of an undocumented format after 1.0 and after the
legal review of O-21; ADR-0062 made one exception, for WinTrack, and rule 5 there keeps every other
format waiting.

Since version 7.24, AnyRail exports plans as OMRIF, which is published and carries no article number,
scale, gauge, layer or drawing (02 §1.4). A user who switches would lose those, and has to own a current
AnyRail to export at all.

The track libraries of AnyRail are part of the program. Its website offers sample plans for many of them,
which are `.any` files with placed track. How a data file is laid out is, by the research recorded in
O-21, not protected by software copyright; whether a format can be protected as a work of its own is
open. This record is not legal advice, and no legal counsel has read it.

## Decision

1. The import of AnyRail plans is part of 1.0 and comes in M1a, as the crate `import-anyrail` behind the
   importer extension point (ADR-0007), with a preview (R-IO-17), limits and a fuzz target.
2. It does not wait for O-21. @greluc accepts the legal risk that remains.
3. Plan files are the only source: plans that @greluc made or was given, and the sample plans that
   AnyRail's website offers. AnyRail is never decompiled, disassembled or watched while it runs, its
   protection is never circumvented, and nothing else of an installation is read: neither the program nor
   its library and data files.
4. Track articles come only from the track that a plan holds, as far as the plan states their shape and
   number. The user imports them from a file of their own; they are third-party data under ADR-0020.
5. No plan file is committed. Tests use synthetic files and, opt-in, the user's own plans.
6. The importer reads the format versions that were checked with real plans and refuses every other
   version with a message that names it.
7. The exception covers AnyRail plans only. Every other undocumented format still waits for O-21, an ADR
   of its own and 1.0.

## Consequences

- Users of AnyRail take over their plans with article numbers, layers and drawings, as far as the files
  state them. OMRIF stays the way for programs whose format is published (R-IO-3).
- If a rights holder objects or O-21 finds against the import, the crate can be removed without touching
  another part. Projects already imported stay valid, because they hold Spurwerk's own objects.
- The sample plans show only some pieces of each library, so the articles taken from them are no complete
  track system.
- A new version of AnyRail may write another format; its plans are refused until they are checked.

## Alternatives considered

- **OMRIF alone** — documented and free of the legal question, but it loses article numbers, scale,
  gauge, layers and drawings.
- **After 1.0 and after O-21** (ADR-0021 unchanged) — no legal risk before the review, but no import
  before 1.0.
- **Reading the libraries of the installation** — would give whole track systems, but they are the data
  that AnyRail protects and sells.
