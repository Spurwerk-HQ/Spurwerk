# ADR-0069 — Imported layouts keep heights, buildings, bridges, benchwork and vehicles from M1a on

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc; supersedes ADR-0062 rule 1, last sentence
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** R-IO-2 · R-IO-3 · R-IO-8a · R-IO-8b · R-IO-17 · R-TRK-7 · R-TRK-13 · R-TRK-15 · R-BLD-3 ·
  R-COL-10 · [ADR-0023](0023-collection-as-a-container-of-json-parts.md) ·
  [ADR-0061](0061-a-project-embeds-the-geometry-of-an-imported-layout.md) ·
  [ADR-0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md) ·
  [05](../plan/05-roadmap.md) M1a, M2

## Context

The roadmap of 2026-12-24 brought the import of XTrackCAD layouts and WinTrack plans into M1a and left
heights, buildings, roadbed, bridges, benchwork and vehicles in M2, because the Project had no place for
them. The preview counted them as left out, and a layout that needs them had to be imported again in M2,
which loses what the user has changed since.

On 2026-12-25 @greluc asked for full support of the layout and parameter files of XTrackCAD and decided to
bring the missing models forward.

## Decision

1. Every import of a layout in M1a keeps the heights, buildings, roadbed, bridges, hidden track, table
   edges and benchwork timber that its file states. The Project gets the parts of its model that hold
   them, with commands, undo, the file format and a way to see and change them.
2. This holds for XTrackCAD, WinTrack, AnyRail and OMRIF, each as far as its format states these things.
3. A building without a matching article becomes one object with its outline in its colours, which keeps
   what the file calls it (ADR-0061 rules 2 and 4). Matching buildings to articles waits for the
   Catalogue of structures in M2 (R-LIB-7).
4. The vehicles of a layout go into the Collection and never into a Project. The user chooses which. For
   this the Collection of ADR-0023 begins in M1a with the basic data of vehicles: manufacturer, article
   number, name, railway company, road number, dimensions and a note.
5. What does not serve an import stays in M2: entering a target grade, the printed height profile, the
   checks of grades and clearance, the helix assistant, designing benchwork, and of the Collection trains,
   spare articles, current draw, addresses, speed profiles and Depot.

## Consequences

- M1a grows, and M1b covers the Collection in its backup.
- A layout need not be imported a second time.
- The first version of the Project format of a release already holds heights and structures, so no
  migration is needed for them.

## Alternatives considered

- **Keep them in M2** — M1a would be done earlier, but every layout with heights would be imported twice.
- **Bring forward all of M2 that concerns vehicles** — trains, addresses and speed profiles are not in the
  files that are imported.
