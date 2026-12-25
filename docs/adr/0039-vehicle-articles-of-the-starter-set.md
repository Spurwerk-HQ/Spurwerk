# ADR-0039 — Vehicle articles of the starter set: own layouts and the track makers' starter packs

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-20 by @greluc; supersedes ADR-0028 rule 2 for vehicle and set
  articles in the two points of rule 6; the delivery status of its rule 8 dropped by ADR-0055
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** O-23, O-27 · R-LIB-7, R-LIB-9, R-COL-7, R-COL-10, R-DEC-9 · ADR-0028 rules 1 to 6 ·
  ADR-0030 rules 3, 5, 7 and 8 · [05](../plan/05-roadmap.md) M2, M9 · `GLOSSARY.md` (set article,
  starter pack, vehicle article)

## Context

R-LIB-7 and ADR-0028 rule 6 put vehicle articles into the starter set: the vehicles of @greluc's own
layouts and "the most common locomotives and wagons" of its track systems. ADR-0030 named the 19
track systems and left open, before M2, which vehicles count as the most common. Until a
manufacturer consents, ADR-0028 rule 2 takes vehicle values from the product, its packaging and its
instructions, and from a product page only for the articles of @greluc's own layouts; ADR-0030
rule 5 added instructions as files and range overviews for track, and its rule 9 for accessories.
The requests of ADR-0028 rule 3 went out on 2026-12-17; each tells the manufacturer that until it
answers, its articles are taken one by one from product, packaging and instructions, and from its
product pages only for the articles of @greluc's own layouts.

What the manufacturers' own sites said when read on 2026-12-20 (not legal advice):

- **Sales:** no manufacturer publishes sales figures (ADR-0030), so "most common" cannot be ranked
  by sales.
- **Starter packs with track of a system of ADR-0030 rule 3**, with their locomotives and wagons:
  - Märklin H0: 12 packs, all with C-Gleis and none with K-Gleis; 12 locomotives, 31 wagons. Six
    "my world" packs come with plastic track of their own, and one pack holds no vehicle.
  - Märklin Z: 5 packs, one of them a version for 120 V; 5 locomotives, 14 wagons.
  - Trix H0: 1 pack with 1 locomotive and 3 wagons. Minitrix: 8 packs, 8 locomotives, 17 wagons.
  - PIKO H0 A-Gleis: 47 packs, 14 of them marked as not orderable at present. PIKO G: 10 packs,
    10 locomotives, 20 wagons. LGB: 6 packs, one of them a version for 120 V; 6 locomotives,
    12 wagons.
  - Roco H0 about 13 packs and Fleischmann N about 4, from search-engine copies only, because both
    sites refused automated reading: **unverified**.
  - Tillig offers none for H0, H0e or H0m at present.
- **Pack pages** give one length for the whole train, never one per vehicle, and no mass; a decoder
  interface only on some PIKO H0 packs and at Fleischmann. Many pack locomotives are fictional or
  carry no road number.
- **Packs and single articles:** that a pack vehicle is also sold singly can rarely be shown. Five
  pages link a pack to single articles as its vehicle or as an add-on, for example Märklin 29890
  and 30000, Minitrix 11167 and 18621.
- **Single articles:** most product pages give the length over buffers; only Tillig gives a mass,
  with packaging; PIKO, Tillig, Roco and Fleischmann name the decoder interface, the Märklin group
  only the protocol.
- **Sets on @greluc's own layouts:** a Roco starter pack in H0, and Märklin starter packs and wagon
  sets in Z, whose makers give neither length nor mass per vehicle.

@greluc decided on 2026-12-20: every current starter pack of the track makers as the measure, as
set articles with their whole contents and the single articles their makers link to them; any
sourced value suffices; the sources of ADR-0030 rule 5 for vehicles as well; product-page values of
the packs only after the answers to the requests, and a refusing maker's packs kept without
values; the list read in M2 and again before 1.0.

## Decision

We will ship the vehicles of @greluc's own layouts and every current starter pack of the starter
set's track makers, as set articles with their contents:

1. **Own layouts:** every vehicle that @greluc's own layouts list as chosen, ordered, owned or
   installed; none that they list as archived or rejected.
2. **The most common vehicles** are those of every starter pack that Märklin (with Trix, Minitrix
   and LGB), Modelleisenbahn GmbH (Roco, Fleischmann), PIKO and Tillig currently offer with track of
   a system of ADR-0030 rule 3. A pack is current while its maker lists it, also while it is not
   orderable for a time and also in a version for another mains voltage; it is not once its maker
   marks it sold out or discontinued.
3. **Set articles:** a starter pack, like every set on @greluc's own layouts, is a set article that
   lists its contents: each vehicle as a vehicle article named by the set's article number and its
   position in the set, the track by reference to the track articles of its system, everything
   else (controller, power supply, booklet) by name only.
4. **Linked single articles:** every vehicle article, wagon sets included, that the maker's page of
   a pack or of the article links to the pack, as the pack's vehicle sold singly or as its add-on,
   enters with the pack. A likeness of class, railway or epoch is no link.
5. **Values:** any value with a source suffices. A vehicle article ships once its manufacturer and
   its article number, or its set article and position, are known; a value without a source stays
   unknown, kept apart from a value that does not apply (R-COL-10), and the app shows it as
   unknown. No vehicle value is derived from a train's length; a set article keeps that length as a
   value of its own.
6. **Sources:** vehicle articles take their values from the sources of ADR-0028 and of ADR-0030
   rule 5; provisional values ship as ADR-0030 rule 7 says. The list of rule 2 (each pack's
   article number, name and contents) and the links of rule 4 are read by hand from the makers'
   product pages, for every maker, as references to its goods. These two points supersede
   ADR-0028 rule 2 for vehicle and set articles. The values on the product pages of these packs
   and of their linked articles serve once the maker has consented or left the request and its
   follow-up unanswered, by the decision of @greluc that ADR-0028 rule 2 provides for, taken here
   for every such maker, and never after a refusal.
7. **After a refusal,** a maker's packs and linked articles stay in the starter set without values:
   their article numbers, names and contents only refer to its goods (ADR-0028 rule 4), and values
   come only from the products @greluc owns, their packaging and their instructions.
8. **When read:** the list is read when the vehicle articles are captured in M2 and again before
   release 1.0; after 1.0, new packs come through the article database (R-LIB-9). An entry is never
   deleted (O-27): a discontinued pack keeps its delivery status.
9. **DCC-A:** where data space 7 names a set article, the app offers that set's vehicles to choose
   from and takes the chosen one's values into the vehicle's record (R-DEC-9).

## Consequences

- The starter set gains about a hundred starter packs with about a hundred locomotives and 250
  wagons as read on 2026-12-20 (Roco and Fleischmann unverified), far more than the "small set" of
  ADR-0028 rule 6. Most pack vehicles carry little more than their name until their maker consents
  or @greluc measures one he owns, because no pack page gives a length or a mass per vehicle.
- A beginner's first vehicles and their makers' add-ons are in the Catalogue under their own
  identity, so a vehicle record (R-COL-10) and a DCC-A report (R-DEC-9) can start from the right
  article.
- The Catalogue format (O-27) needs set articles with a list of contents, vehicle articles named by
  a set and a position, references from a set to track articles, contents named only, and unknown
  values kept apart from inapplicable ones.
- Starter packs change every year; reading the list at capture and before 1.0 makes 1.0 ship the
  packs on sale at its release, and the article database carries them afterwards.
- Product-page values of the packs wait for the answers to the requests of 2026-12-17, which keeps
  the promise made in them. M2 comes after M1a, which waits for the same answers (ADR-0030 rule 8),
  so M2 loses no time.
- A refusing maker's packs stay as references, with the contents read from its product pages.
  @greluc accepts this without counsel, as for O-23; values never come from its pages after the
  refusal.
- ADR-0028 rule 6 is made specific; its rules 1, 3, 4, 5 and 7 stand.

## Alternatives considered

- **The most numerous or most often modelled prototype classes** — needs a choice of articles per
  class and a count across whole ranges that nobody can check.
- **The entry-level lines (Märklin Start up, PIKO Hobby)** — only some makers have one, and PIKO's
  holds about 178 articles.
- **Only the vehicles of @greluc's own layouts, the rest through the article database** — vehicle
  records and DCC-A reports would start from nothing for nearly every user.
- **Set vehicles only inside their set, or only as vehicle types** — a vehicle record or a DCC-A
  report could not point to the vehicle itself.
- **At least manufacturer, article number, vehicle type and length over buffers** (recommended to
  @greluc) — nearly no pack vehicle would ship before consent or measurement; he chose any sourced
  value.
- **Product-page values of the packs at once** (@greluc's first choice) — breaks the promise of the
  requests of 2026-12-17; he chose to wait for the answers.
- **A refusing maker's packs left out, as its track systems are** (recommended to @greluc) — he kept
  them as references without values.
- **Single articles of the same class, railway and epoch by our own match** — not checkable, as
  liveries and road numbers often differ.
- **Vehicle lengths derived from a train's length** — the sum matched the single articles in few
  cases.
- **Reading the list before every minor release** — keeps it current after 1.0 at a yearly cost the
  article database can carry instead.
