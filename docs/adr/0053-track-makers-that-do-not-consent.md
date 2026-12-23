# ADR-0053 — Track makers that do not consent: sources after silence, conditions and later refusal

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc; supersedes ADR-0052 rule 1 and ADR-0028 rule 4 in
  the point of rule 3, and ADR-0030 rule 5 in the point of rule 5; makes ADR-0030 rule 6 specific
  through rule 7; its rule 6 completed by ADR-0055 for the history of `Spurwerk-Articles`
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** O-22, O-23, O-27 · R-LIB-2, R-LIB-8, R-LIB-9 · ADR-0020 · ADR-0024 · ADR-0028 ·
  ADR-0030 · ADR-0039 · ADR-0052 · [05](../plan/05-roadmap.md) M1a

## Context

M1a ships the 19 track systems of ADR-0030 rule 3. Märklin (with Trix and LGB) consented on
2026-12-22, which covers seven of them. The other twelve belong to PIKO, Tillig and Modelleisenbahn
GmbH (Roco, Fleischmann), which had not answered the requests of 2026-12-17 by 2026-12-23; the
latter sent an automatic receipt.

The accepted rules leave open what happens if they stay silent: when a follow-up counts as
unanswered, whether their product pages serve for a whole range (ADR-0028 rule 2 leaves it to
@greluc) and whether these may be read automatically (ADR-0052 rule 1 allows it only after consent).
ADR-0030 rule 5 leaves an answer with conditions that the ODbL cannot carry to a decision for each
manufacturer, no rule covers a refusal that comes after publication, and ADR-0030 rule 6 asks for
complete systems without saying which values an article needs.

What the sources said when read (not legal advice):

- **Imprints** of PIKO, Tillig and Modelleisenbahn GmbH reserve the use of their data or contents to
  their consent (2026-12-13, ADR-0028).
- **`robots.txt`** (2026-12-23): those of PIKO's shop and tillig.com allow the product pages; those
  of Roco and Fleischmann block AI agents and reserve rights.
- **Product pages** (2026-12-23): Tillig's give length, radius and angle of most track articles.
  PIKO's give straights and most curves in millimetres, but the length of turnouts and crossings
  only by naming another track, or not at all.
- **The requests** say that until an answer the articles are taken one by one, that the database
  stands under the ODbL, and that a version published under it stays so.
- **ODbL 1.0** (2026-12-23): the licensor may stop distributing the database or release it under
  other terms (§3.3), which does not withdraw a licence already granted (§9.5); commercial use is
  included (§3.1); rights in the individual contents are not covered (§2.4).
- **Other licences** (2026-12-23): CC BY-NC-SA 4.0 is irrevocable too (§2(a)(1), §6(c)). The Open
  Definition 2.1 asks for permissions that are irrevocable (§2.1) and open to any purpose (§2.1.8),
  so neither a non-commercial nor a revocable licence conforms to it; ADR-0020 rule 2 and CLA 1.1
  §9 rest on it.
- **UrhG** (2026-12-23): the right of a database's maker (§87b (1)) makes no exception for
  non-commercial use. An infringement leads to claims for injunction and damages (§97) and for
  recall and removal from the channels of distribution, where proportionate (§98 (2), (4)).

## Decision

We will complete the track systems of a maker that stays silent from everything its documents and
product pages state, after it has been told so, give way to a refusal at any time, and keep the
ODbL for the article database:

1. **Scope:** the track articles, rail joiners and feeders (ADR-0030 rule 4) of a manufacturer of a
   system in ADR-0030 rule 3 that was asked under ADR-0028 rule 3 and has not consented. Vehicle
   articles stay under ADR-0039, accessories under ADR-0030 rule 9.
2. **Silence:** a manufacturer that has not answered within eight weeks of the request gets one
   follow-up, sent by @greluc. It gives eight weeks to answer and says that afterwards the track
   articles are taken from the manufacturer's documents and product pages, automatically where
   rule 3 allows it, and published under the ODbL with their source. Without an answer in that time
   the follow-up is unanswered. An automatic receipt is not an answer.
3. **Sources after silence,** for the whole range: instructions and range overviews (ADR-0030
   rule 5); the product pages, article by article, by @greluc's decision under ADR-0028 rule 2 taken
   here; and the product pages read automatically where the site carries no machine-readable
   reservation, under ADR-0052 rules 3 to 7. A reservation that stands only in an imprint does not
   exclude these pages. A site with a machine-readable reservation is never read automatically, and
   terms that forbid building a database, such as PECO's, still exclude a source.
4. **Nothing earlier:** no value from the product pages of such a manufacturer enters the Catalogue
   or a release before its follow-up is unanswered, whenever it was read, except for the articles of
   @greluc's own layouts (ADR-0028 rule 2).
5. **Conditions that the ODbL cannot carry** are declined (ADR-0028 rule 3), and the answer then
   counts like an unanswered follow-up, once the manufacturer has been told what rule 2 says. If it
   objects to a source or to automatic reading, that source is not used.
6. **Refusal, at any time:** capturing stops at once. Before publication ADR-0030 rule 5 applies.
   After publication the next release of the starter set and of the article database holds only the
   manufacturer's articles of @greluc's own layouts, with values from the sources ADR-0030 rule 5
   leaves after a refusal. Earlier releases stay available unless the manufacturer asks for their
   removal; then the project takes every download of its own that holds the manufacturer's data
   offline, releases of the app that bring the starter set included.
7. **Complete** (ADR-0030 rule 6) means that every current track article of the system has its whole
   geometry: length, radius and angle, as far as its kind has them, in millimetres and degrees. Any
   other missing value shows as unknown, and a check that needs it says so. A system whose geometry
   these sources cannot complete stays out.
8. **The ODbL stays, with one data set per manufacturer:** the starter set and the article database
   keep each manufacturer's articles in a data set of its own, a separate file that can be left out
   without changing another. This holds for every manufacturer, whether it consented or not.
9. **Withdrawn releases:** the project's package index lists the package versions taken offline under
   rule 6 as revoked, with the reason (ADR-0024 rule 4). When the user refreshes the index, the app
   names an installed version that was revoked and offers the current one; it removes nothing by
   itself. Projects stay usable, because they hold their own copy of every entry they use
   ([04](../plan/04-architecture.md) §2).

## Consequences

- M1a waits for one date per manufacturer: the requests' eight weeks end on 2027-02-11, so an
  unanswered follow-up is certain no earlier than 2027-04-08.
- Silence no longer keeps the systems of PIKO and Tillig out for lack of a source, but PIKO's
  turnouts and crossings still need their lengths from its range overviews. Roco's and
  Fleischmann's systems rest on range overviews and reading by hand.
- Reading automatically and publishing without consent, against a reservation in the imprint, can
  touch the manufacturers' database right and their terms (ADR-0028, context), more than the
  sources of ADR-0030 do. @greluc accepts this risk without counsel, as for O-23, limited by the
  announcement of rule 2 and by rule 6.
- Rules 6, 8 and 9 end what the project distributes. They do not reach copies others hold: those
  stay licensed under the ODbL as far as the project's own rights go, while a right of the
  manufacturer exists whatever the licence.
- Taking releases of the app offline removes the means to go back to them. Their source stays in the
  repository, whose history needs the same care once it holds Catalogue data; the storage format
  and the place of the data sets are decided with O-27.
- Commercial use of the database stays allowed. A manufacturer that does not want this can offer a
  package of its own, on its own terms, which the user installs (ADR-0024 rule 9).
- The Catalogue format keeps "unknown" apart from "not applicable" for track articles too (O-27).
- Tillig's site lists plain H0m track (flex track 85627, turnouts 85631 and 85632, turnout kit 85640,
  read on 2026-12-23), unlike the context of ADR-0030. Whether it is a track system of the starter
  set is decided when the list is checked again before capture (ADR-0030 rule 3).

## Alternatives considered

- **Range overviews, with gaps filled by hand from the product pages** (recommended to @greluc) —
  needs no change to ADR-0052 and carries less risk, but means weeks of work by hand; he chose the
  wider sources.
- **Range overviews and instructions only** — least risk, but a system with gaps stays out.
- **Leave the systems of silent manufacturers out** — up to twelve of the 19 systems would be
  missing.
- **Four weeks for the follow-up** (recommended to @greluc) — M1a would wait less; he chose the eight
  weeks of the first request.
- **A non-commercial licence (CC BY-NC-SA 4.0)** — as irrevocable as the ODbL, unclear for clubs and
  layout builders, against ADR-0020 rule 2 and CLA 1.1 §9, and no protection where a manufacturer
  has a right.
- **A revocable licence of our own** — the only way to oblige users to delete data, but it needs
  counsel, cannot be enforced in an app without account or background check, and would reach into
  the copies in users' Projects.
- **Other terms for single manufacturers' data sets** — several licences side by side, and no help
  with a manufacturer that stays silent.
- **CC0, CC BY 4.0 or CDLA-Permissive 2.0** — allow commercial use as well, bring no recall, and drop
  the duty to keep changed databases open.
- **Publish nothing without consent** — avoids the risk, but up to twelve systems would be missing.
- **Decide for each manufacturer after the answers** — keeps the question open until spring without
  a new fact to expect from a manufacturer that stays silent.
