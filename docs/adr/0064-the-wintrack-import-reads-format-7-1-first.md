# ADR-0064 — The WinTrack import reads format 7.1 first and does not wait for newer plans

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc; supersedes the second sentence of ADR-0062 rule 4
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** R-IO-8a · O-96 ·
  [ADR-0060](0060-analysis-of-the-wintrack-plan-format-before-1-0.md) ·
  [ADR-0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md)

## Context

R-IO-8a asks for plans of WinTrack 9.0 and later. ADR-0062 rule 4 lets the importer read only format
versions that were checked with real plans, and asks for such a check with plans of 9.0 and later
before the import is built. All 25 plans read so far carry format version 7.1, and it is not known
which program versions write it. @greluc cannot obtain a plan of 9.0 or later at present, so the import
would wait without a date.

## Decision

1. The import enters M1a and reads format version 7.1 alone.
2. Every other version is refused with a message that names it. The user guide says which version is
   read.
3. O-96 stays open. Once plans of WinTrack 9.0 or later can be read, they are checked under the rules
   of ADR-0060, and a version is added only after that check.
4. All other rules of ADR-0062 and ADR-0060 stay.

## Consequences

- Whoever has plans in format 7.1 can take them over now.
- R-IO-8a is met only in part until O-96 is answered. A user of a newer WinTrack may find that no plan
  opens. The vendor's version history says that 9.0 can also save in older formats; whether 7.1 is one
  of them is not known, so the program does not promise it.
- A plan in an unchecked format is never read by guess, so it cannot become a wrong layout.

## Alternatives considered

- **Wait for plans of 9.0 or later** (ADR-0062 rule 4 unchanged) — keeps a finished import back
  without a date.
- **Read every version and warn** — could place track wrongly without anyone noticing.
