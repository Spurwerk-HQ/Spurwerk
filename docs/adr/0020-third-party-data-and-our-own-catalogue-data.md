# ADR-0020 — Third-party data only from the user's side; our own Catalogue data from measurements and individual facts

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-10.

- **Status:** Accepted on 2026-12-10 by @greluc; its rule 4 superseded by ADR-0028,
  its rule 1 in one point by ADR-0061
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** O-22, O-23, O-29, O-60 · R-LIB-1, R-LIB-2, R-LIB-6, R-LIB-8, R-LIB-9 · ADR-0004 ·
  ADR-0005 · ADR-0008 · [04](../plan/04-architecture.md) §2, §6 ·
  [06](../plan/06-licence-analysis.md) §5, §6 · [07](../plan/07-modularity-and-extensibility.md)
  §4.5

## Context

A planning tool is only as useful as its data: track geometry, decoder definitions, signal systems
and articles. Much of that data exists in other tools, under licences and terms of their own:
JMRI's decoder definitions and signal systems are GPL-2.0-only, which never combines with our
GPL-3.0-or-later program (ADR-0004 rule 2); five of six sampled XTrackCAD parameter files carry no
licence statement, so their licence cannot be verified in the files; no manufacturer read publishes
track geometry under an open licence, PECO's terms forbid building a database from its site content,
and Märklin reserves all of its website content. A collection of facts can carry the database right
even where single facts are free (UrhG §87b). GPL-2.0 § 2 and GPL-3.0 § 5 let a data package sit
next to the program on one medium without its licence spreading, as long as the package stays a
separate work. These findings come from the research of 2026-12-08 (O-23,
[06](../plan/06-licence-analysis.md) §5); they are not legal advice.

@greluc decided on this research on 2026-12-08 (O-60) and on 2026-12-10 (O-23), without a legal
review and without requests to rights holders. The rules below were rules 4 and 6 of ADR-0004, and
the part of its rule 2 on JMRI's data, until he moved them here on 2026-12-10.

## Decision

We will keep third-party data out of everything the project ships, take it only from the user's
side, and build our own Catalogue data ourselves:

1. **Data files of other tools** (XTrackCAD parameter files, JMRI decoder definitions and signal
   systems) are imported from the user's own installation or from a download the user starts at the
   original source (O-60). The program and every release of the project (installer, starter set,
   article database) never contain them. Imported entries keep their origin and licence; packages
   the app builds, Project templates and submissions to the article database leave them out, and a
   Project or a file that carries definitions keeps only a reference to them
   ([04](../plan/04-architecture.md) §2).
2. **The project's package index** lists a package of third-party data only when every file states
   its licence, that licence is free in the sense of the Open Definition (no non-commercial or
   no-derivatives terms), every notice it requires travels with the package
   ([06](../plan/06-licence-analysis.md) §5), the files are unmodified or each change is marked with
   its date and its source offered, and nothing in it comes from a source whose terms forbid reuse.
   An index the user adds is the user's responsibility.
3. **JMRI's data:** the app offers a download the user starts at JMRI's own source, and the project
   builds no package of JMRI's data. A package of JMRI's unmodified decoder definitions may be
   listed in the project's package index only under rule 2 and an ADR of its own, never as part of
   the program or of our own data (O-60, O-23).
4. **Our own Catalogue data** comes from our own measurements and individual facts per article,
   each entry naming its source; never from a systematic transfer of a manufacturer's tables,
   catalogue or website, never from a source whose terms forbid reuse, and never by extracting
   another tool's library wholesale. It is published as the open article database under the ODbL
   (O-22, R-LIB-9). Because the FSF lists the ODbL as incompatible with the GPL, the starter set
   and the article-database releases are kept as data files next to the program, never compiled
   into the binary ([06](../plan/06-licence-analysis.md) §4, §5). Standard values from standards
   and regulations follow ADR-0021 rule 2.

## Consequences

- No release of the project contains third-party data, so none needs a legal review of it, and the
  licences of JMRI's and XTrackCAD's data never reach the program or our own data.
- The first run needs a guided import ("point to your XTrackCAD or JMRI installation") and a
  starter set of our own track definitions (R-LIB-2). Measuring each track system of the starter
  set costs work that copying a library would have saved.
- A Project that uses third-party entries opens completely only where those entries are installed:
  the Catalogue in the data root keeps the version a Project uses, and on another machine each
  piece that uses a missing entry shows as a placeholder with its connections and the offer to
  import it ([04](../plan/04-architecture.md) §2, §6).
- Documents that show the layout (PDF plans, images, parts lists, DXF drawings) show such pieces
  and name their origin; files that carry definitions (a Catalogue export, a package, another
  program's layout format) keep only the reference.
- The package manifest needs fields for origin, holders and changes, and the package format must
  still let a user install a modified copy of a data package; both are inputs to O-29.
- Whether a Project or an export that embeds GPL data needs the licence text stays open (O-23);
  under rule 1 neither embeds it.

## Alternatives considered

- **Ship a starter set built from XTrackCAD's parameter files** — most sampled files state no
  licence, so their licence cannot be verified, and the release would carry third-party data.
- **Build a package of JMRI's decoder definitions ourselves** — the project would carry the
  compliance duties of GPL-2.0-only data that JMRI has enforced before (06 §5); a download at
  JMRI's source gives the user the same data.
- **Embed third-party entries in the Project file** — every Project passed on would carry
  third-party data with its licence and notices; a reference with a placeholder keeps the Project
  our own.
- **List only our own packages in the project's index** — free third-party data that meets rule 2
  would have no place to go; the conditions keep the index clean without excluding it.
