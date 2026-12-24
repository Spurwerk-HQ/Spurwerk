# ADR-0061 — A Project embeds the geometry of an imported layout where no article matches

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-24.

- **Status:** Accepted on 2026-12-24 by @greluc; supersedes ADR-0020 rule 1 in part
- **Date:** 2026-12-24
- **Deciders:** @greluc
- **Related:** R-IO-2 · R-IO-17 · R-LIB-6 · O-23 · ADR-0059 ·
  [ADR-0020](0020-third-party-data-and-our-own-catalogue-data.md) ·
  [04](../plan/04-architecture.md) §2 · [06](../plan/06-licence-analysis.md) §5

## Context

An XTrackCAD layout (`.xtc`) does not only name the turnouts, sectional track and buildings it uses.
It holds a copy of the geometry of each, which came from a parameter file. R-IO-17 matches track
pieces to Catalogue articles and imports the others as free track. ADR-0020 rule 1 lets a Project
hold only a reference to third-party data, and its alternatives reject embedding third-party
entries.

The importer spike of 2026-12-24 (`spike/import-xtrackcad`) shows how often this matters: of 3,566
pieces with an article number in the 46 layouts of an installed XTrackCAD 5.3.1, 650 match no
article of the installed parameter files and 76 match one of another shape. With a reference alone,
these pieces would be placeholders that no import can fill.

Most parameter files state no licence, so the licence of the copied geometry is usually unknown
(ADR-0020, context). This record is not legal advice, and no legal review took place.

## Decision

1. **Track geometry of an imported layout may be embedded.** Where a track piece of an imported
   layout matches no Catalogue article, or only one of another shape, the Project stores the piece's
   own geometry from the layout file as free track: its ends, its paths and their turnout positions.
2. **The same holds for buildings** and other articles without track: where none matches, the Project
   stores the outline and the texts from the layout file as a drawing, with their colours, areas, line
   widths, line types and text styles. Rules 1 and 2 supersede ADR-0020 rule 1 in these points only.
3. **A match stays a reference.** Where an article matches, the Project holds what ADR-0020 rule 1
   and R-LIB-6 say, and no copy of the geometry from the layout file.
4. **The origin stays with the object.** An embedded object keeps the format it was imported from and
   the manufacturer, article number and name the layout gives, and the preview (R-IO-17) lists it.
5. **The rest of ADR-0020 stays.** No Catalogue entry is made from an embedded object. Releases of
   the project, packages the app builds, Project templates, submissions to the article database and
   files that carry definitions leave the embedded geometry out. Parameter files and other data files
   are not embedded.

## Consequences

- An imported layout opens completely on every machine, also where the parameter files are missing.
- A Project that a user passes on can hold third-party geometry whose licence is unknown. Whether
  such a Project needs the licence text or a notice is the question that O-23 left open; ADR-0020
  avoided it by embedding nothing, and it now has a practical case.
- Free track needs more than one path. The draft of the extension interface (ADR-0059) describes free
  track as one curve, so its `free-track` record needs paths and turnout positions before an
  extension can import such a piece.
- An embedded building is a flat, coloured drawing. It has no height and no 3D body, because the
  layout file holds none.
- The importer has to match buildings to articles too. The spike matches track pieces only.

## Alternatives considered

- **Keep only a reference** (ADR-0020 rule 1 unchanged) — a piece without an article would be a
  placeholder for good, although the user's own file holds its shape.
- **Embed the geometry of every object** — matched objects need no copy, and Projects would carry more
  third-party data than the import requires.
- **Leave such objects out** — the layout would lose its connections, against R-IO-17, and its
  buildings.
