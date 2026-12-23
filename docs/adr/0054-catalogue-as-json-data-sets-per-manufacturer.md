# ADR-0054 — The Catalogue as JSON data sets, one per manufacturer, with a source at every value

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc; supersedes ADR-0016 rule 5 in one point: the
  repository of the article database comes in M1a, not in M2; the delivery status of its rule 8
  dropped by ADR-0055
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** O-22, O-23, O-27 · R-LIB-1, R-LIB-2, R-LIB-6 to R-LIB-9, R-LIB-11, R-DEC-9, R-IO-2 ·
  ADR-0005 · ADR-0013 · ADR-0016 · ADR-0020 · ADR-0023 · ADR-0024 · ADR-0028 · ADR-0030 · ADR-0039 ·
  ADR-0052 · ADR-0053 · [04](../plan/04-architecture.md) §2, §4.1, §6, §8.1 ·
  [07](../plan/07-modularity-and-extensibility.md) §4

## Context

O-27 has two parts: the storage format of the Catalogue, needed in M1a before anything is persisted
or imported, and the set-up of the open article database, planned for M2. This record decides the
first part and, because M1a already captures data, the place of the data sets.

Accepted decisions already ask the format for:

- a kind of source, the source, the date checked and a `provisional` status per value (ADR-0028
  rule 1);
- track systems with a template of their own (ADR-0030);
- set articles, and vehicle articles without an article number of their own (ADR-0039);
- unknown kept apart from inapplicable (ADR-0039, ADR-0053);
- one data set per manufacturer, a separate file that can be left out (ADR-0053 rule 8);
- data files next to the program, never compiled in (ADR-0020 rule 4);
- a delivery status, and entries that are never deleted (ADR-0028 rule 5, ADR-0039 rule 8).

The makers' own documents and product pages, read on 2026-12-22 and 2026-12-23, show cases the
format has to carry:

- **One number, two products:** 23180 is a straight track at Märklin and a set of passenger cars at
  Trix, two brands of one company.
- **One product, two brands:** the digital connector box 60116 is listed by Märklin and by Trix.
- **Several sources in one article:** Märklin's page for the 1 gauge turnout 59087 gives its radius,
  but not its length; that can only be measured in a drawing of another document, to about 2 mm.
- **Measures that do not fix the geometry:** for the same turnout, radius and angle do not match the
  length and the track spacing, so the end of its diverging track does not follow from them.

RFC 9562 (May 2024, read on 2026-12-23) defines random UUIDs (version 4, §5.4) and UUIDs computed
from a namespace and a name (version 5, §5.5), which are the same wherever they are computed.

## Decision

We will store the Catalogue as readable JSON data sets, one file per manufacturer, in which every
value names its source:

1. **Data set.** A data set is one uncompressed JSON file in the I-JSON profile (04 §6). It holds
   the format ID, the schema version, its own ID, its licence, the list of its sources, its track
   systems and its articles. Entries and members have a fixed order, articles by brand and article
   number, so a change shows as a small difference in Git.
2. **One per company.** A data set of our own data covers one company, because consent and
   withdrawal come from the company (ADR-0053). Every article number in it names its brand: Märklin,
   Trix and LGB share the data set of Gebr. Märklin & Cie. GmbH, Roco and Fleischmann that of
   Modelleisenbahn GmbH.
3. **Identity.** Every article and every track system has a UUID that never changes and is never
   reused.
   - In our own data and in the user's own entries it is random (version 4).
   - In entries imported from another tool it is computed (version 5) from the tool, the
     manufacturer and the article number in the source, or the entry's own key there if it has no
     number, under a namespace that the specification fixes. The same source thus gives the same ID
     on every computer, and a Project's reference to a third-party entry finds it again (ADR-0020
     rule 1).
4. **Numbers.** An article lists one or more numbers, each with its brand and whether it is current or
   former. A search, an import and DCC-A (R-DEC-9) find the article under each of them. Two articles
   of our own data never share a current pair of brand and number. If a brand gives a number to a new
   product, the new article gets its own UUID and the number becomes a former one of the old article.
   A vehicle sold only in a set is named by the set's UUID and its position (ADR-0039 rule 3).
5. **Values.** Every technical value holds the value, its kind of source, a reference to the source in
   the data set's list, the date checked, its status (`provisional` or `confirmed`) and, where it is
   known, a tolerance. It holds one piece of evidence; the commit that confirms a value names what
   confirmed it. Units are fixed per field and part of its name: millimetres, decimal degrees.
6. **Unknown and inapplicable.** Every field that the kind of an article has is present: with a value,
   as `unknown` or as `inapplicable`. A missing field is an error, also in a contribution. A migration
   that adds a field sets it to `unknown`.
7. **Geometry, both ways.** A track article holds the maker's measures of its kind (length, radius,
   angle, side) and its geometry as endpoints and paths.
   - A tool computes the geometry from the measures, with the same crate as the Catalogue editor, and
     marks it as derived. Where the measures do not fix it, the geometry comes from a source of its
     own, like any other value.
   - The app reads only the stored geometry, for our own articles, imports and turnouts of the user's
     design alike. The measures serve display, parts lists and checks.
   - CI computes the geometry again and refuses a data set in which it differs or contradicts the
     measures beyond their tolerance.
8. **Track systems, status and sets.** A track system holds the template its articles share, such as
   gauge, rail profile, sleepers, conductors and track spacing. An article names every track system
   it fits, never "all". It carries its delivery status and, once replaced, the article that
   replaces it (ADR-0028 rule 5); no entry is deleted, except after a withdrawal under ADR-0053
   rule 6. A set article lists its contents as ADR-0039 rule 3 says.
9. **Names.** Every article of our own published data has a name in German and in English. A name
   that the manufacturer itself gives in a language is the one used for that language; the project
   translates the others by hand. Further languages are optional, and the app falls back to English.
10. **Where the data lies.**
    - The starter set lies next to the program and is read there, never copied into the data root.
      Where the user has installed a release of the article database, the newer of the two applies.
    - The data root holds the user's own entries as one data set in the same format, in which sources
      are optional, and one data set per imported source with the SHA-256 of that source. An import
      stays until the user removes it.
    - Own entries are saved like the Collection (ADR-0023 rules 3 and 4): by a command of their own
      or with a Project, with autosave.
    - When the article database gains an article whose brand and number the user has already entered,
      the app offers to replace the user's entry.
11. **Repository.** The data sets of our own data live from M1a in the satellite repository
    `Spurwerk-Articles`, which @greluc creates before the first capture.
    - The main repository holds no manufacturer's data. Its package build takes one release of
      `Spurwerk-Articles`, pinned by version and SHA-256; its tests use invented articles.
    - `Spurwerk-Articles` uses the released schema, validator and geometry tool of the main repository
      (ADR-0016 rule 5).
    - A value enters it only once ADR-0028, ADR-0030, ADR-0039 and ADR-0053 allow its publication.
    - It accepts no contribution before the second part of O-27 is decided.
12. **Schema.** The specification and its JSON Schema lie in `docs/spec/catalogue/` (ADR-0016 rules 2
    to 4) with an integer schema version and forward-only migrations. The snapshot in a Project
    (ADR-0005 rule 1) and the packages of track, vehicle and accessory articles (07 §4.2) use the same
    form of entry. Signal systems, rule tables and decoder definitions follow rules 1 and 3 and get
    their schema when they are built.

## Consequences

- A withdrawal removes one file, and the program's repository never held the data. The history of
  `Spurwerk-Articles` still does; how it is cleaned is decided with the second part of O-27, before
  the repository takes contributions.
- Anyone can read, compare and check the data with ordinary tools, and other programs can use the
  geometry without computing it.
- The stored geometry repeats what the measures say, an exception to the rule that derived data is
  not stored (04 §1). Every change to the computation changes every data set; the CI check of rule 7
  keeps the two from drifting apart.
- The files are larger than they need to be: evidence at every value, explicit unknown fields and
  computed geometry. For a few thousand articles that means some megabytes, which packages compress.
  M1a measures loading them all with the starter set.
- UUIDs do not show what they name, and nothing in them prevents entering an article twice. The check
  of rule 4 does that inside our own data; for the user's entries it is the offer of rule 10.
- Names in two languages for every article are lasting work, above all where a maker gives no English
  name, and the capture of a track system is not finished without them.
- With one piece of evidence per value, the file does not show a source that contradicts it or what
  confirmed it; the history of `Spurwerk-Articles` does.
- M1a needs a satellite repository with CI, a release and a pinned schema, which was planned for M2.
  What stays for M2 is opening it: contributions, review, entry licences and the deny list of sources.
- An app update brings newer Catalogue data without a migration in the data root, and backups hold
  only what the user added.

## Alternatives considered

- **A container of compressed JSON parts, as for Projects and the Collection** — one format for
  everything, but unreadable in Git, so contributions would need a second form.
- **SQLite** — no need to load everything, but binary, about 9.6 MB of C code and an exception to the
  file service (ADR-0023), without a measured need at this size.
- **One file per brand** — smaller files, but a withdrawal would touch several, and links between
  brands would cross files.
- **Copying the starter set into the data root** — every update would have to reconcile the copy, and
  backups would hold data everyone has.
- **Evidence per article with exceptions per value** — about half the size, but a value added later
  would silently inherit the wrong source.
- **Brand and article number as the identity** (recommended to @greluc) — readable and free of
  duplicates, but a corrected or changed number would break references; @greluc chose UUIDs.
- **Computing the geometry only in the app, storing it only where the measures do not fix it**
  (recommended to @greluc) — no repeated data; @greluc chose to store it always.
- **A list of all evidence per value** (recommended to @greluc) — shows contradictions and what
  confirmed a value; @greluc chose one piece of evidence with a status.
- **Names as the manufacturer writes them, with a name the app builds from kind and measures**
  (recommended to @greluc) — no translation work; @greluc chose translations by hand.
- **A missing field as unknown** — shorter files, but a forgotten value would look like one that was
  searched for in vain.
- **Data sets in the main repository until M2** — simplest, but a withdrawal before the move would
  mean rewriting the program's history.
