# ADR-0088 — The track systems of the starter set in a milestone of their own

> **Doc type:** Decision record — Accepted. Last reviewed: 2027-01-02.

- **Status:** Accepted on 2027-01-02 by @greluc; supersedes ADR-0030 rule 8
- **Date:** 2027-01-02
- **Deciders:** @greluc
- **Related:** R-LIB-2, R-LIB-9 · O-27 · ADR-0030 · ADR-0053 · ADR-0054 · ADR-0055 ·
  [05](../plan/05-roadmap.md) M1a, M8d

## Context

ADR-0030 rule 8 put all 19 track systems of the starter set into M1a. M1a then waits until each
track maker has consented, refused or left its follow-up unanswered, which takes until 2027-04-08 at
the earliest if a maker stays silent (ADR-0053), and until every system is captured and checked.

The functions of M1a do not need the data. By 2027-01-02 they are built, and a layout can be planned
with free track and with articles from an XTrackCAD installation or from AnyRail plans.

## Decision

We will take the track systems of the starter set out of M1a:

1. **A milestone of its own, M8d,** holds the whole list of ADR-0030 rule 3, what has to stand in
   `Spurwerk-Articles` before the first capture (ADR-0055), and the starter set next to the program
   (ADR-0054 rule 11).
2. **It starts after M1a and is accepted before M9.** Its work runs beside the other milestones, and
   release 1.0 waits for it.
3. **M1a is accepted without the data.** The notes of its pre-release say that no track library comes
   with the program and how articles are imported.
4. **M8d waits for the track makers** as ADR-0030 rule 8 said for M1a: until each manufacturer of a
   listed system has consented, refused or left its follow-up unanswered, and @greluc has decided
   for it where he is asked to.
5. **The other rules stand:** the systems, their completeness, their sources and "complete or later"
   (ADR-0030, ADR-0053).

Where an accepted ADR names M1a for the starter set or for what comes before its first capture, it
means M8d.

## Consequences

- M1a can be accepted without waiting for anyone outside the project.
- Until M8d the program brings no track library. Whoever has neither an XTrackCAD installation nor
  plans with articles plans with free track.
- `Spurwerk-Articles` has nothing to release before the first track system is captured, so its first
  release for the community comes with M8d and no longer with M2.
- The vehicle articles of M2 and the accessories of M3 come from the same makers and need the same
  checks in `Spurwerk-Articles`. Whether they move as well is decided when those milestones are cut.

## Alternatives considered

- **M1a waits for the first track system only** — new users would have one library early, but M1a
  would still wait for the checks, the capture and their review.
- **M1a waits for all 19 systems** — its acceptance would depend on answers of manufacturers.
