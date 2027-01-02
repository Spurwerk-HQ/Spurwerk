# ADR-0030 — Track systems and accessories of the starter set

> **Doc type:** Decision record — Accepted. Last reviewed: 2027-01-02.

- **Status:** Accepted on 2026-12-18 by @greluc; supersedes ADR-0028 rule 2 in the point of rule 5; its
  rule 5 superseded by ADR-0053 in the point of answers with conditions, its rule 6 made specific
  by ADR-0053; its rule 8 superseded by ADR-0088
- **Date:** 2026-12-18
- **Deciders:** @greluc
- **Related:** O-23, O-27 · R-LIB-1, R-LIB-2, R-LIB-3, R-LIB-7, R-LIB-9, R-LIB-11, R-TRK-16,
  R-ELC-1, R-ELC-13, R-BLD-1, R-CTL-8 · ADR-0020 · ADR-0028 · [05](../plan/05-roadmap.md) M1a · `GLOSSARY.md` (track
  system)

## Context

R-LIB-2 asks for a starter set of our own track definitions for "the most common track systems",
and R-LIB-7 and R-LIB-11 add the most common vehicles and accessories of its track systems. No
document said which systems those are or what a track system is. ADR-0028 fixed the sources per
value: until a manufacturer consents, the product, its packaging and the instructions that come
with it; its product page per article only for the articles of @greluc's own layouts; a whole range
only with its consent or by @greluc's decision for a manufacturer that does not answer. The
requests for consent of ADR-0028 rule 3 went out on 2026-12-17 and ask for an answer within eight
weeks; a manufacturer that does not answer is asked once more.

What the sources said when read (not legal advice):

- **Sales:** no manufacturer read on 2026-12-13 publishes sales figures, so "most common" cannot be
  ranked by sales.
- **Track systems on the manufacturers' sites, read on 2026-12-18** (article counts as the sites
  show them, sets and accessories included):
  - H0 two-rail: Roco "ROCO LINE" without bedding (70), "ROCO LINE mit Bettung" (59) and "geoLINE"
    (43); Trix "C-Gleis" with bedding, Code 83 (40); PIKO "A-Gleis" without bedding and "A-Gleis
    mit Bettung" (64); Tillig "H0-ELITE-Gleis", Code 83, and Tillig's H0 "Standardgleissystem".
    Fleischmann's "H0 PROFI-GLEIS" shows 20 remaining articles, none of them a straight, a curve
    or a turnout.
  - H0 three-rail: Märklin "C-Gleis" with bedding (68) and "K-Gleis" without bedding (47). PIKO
    lists no three-rail track, Tillig none either.
  - N: Fleischmann "N-Gleis ohne Bettung" (53) and "N-Gleis mit Bettung" (48); Minitrix track (about
    50) and Minitrix track with concrete sleepers, Code 60 (about 42). Roco and PIKO list no N
    track.
  - Z: one Märklin track system (40).
  - G: LGB track (58) and PIKO "G-Gleis" (62).
  - H0e and H0m: Tillig lists H0e track of 9 mm (flex track 85626, turnouts 85637 and 85638) and
    dual-gauge track H0-H0e (flex track 85126, turnouts such as 85191) and H0-H0m (flex track
    85127, turnouts such as 85193); it lists no plain H0m track.
- **Documents:** manufacturers publish instructions of single articles as files (Tillig links a
  "Bedienungsanleitung" from its product pages) and range overviews: Roco geometry brochures as
  PDF (read 2026-12-13), PIKO brochures of its A-Gleis and G-Gleis (2026-12-18).
- **Database right:** a manufacturer that creates the facts of its own products needs an investment
  independent of their creation to claim it (CJEU C-203/02, as read for ADR-0028); pictures,
  drawings and texts stay protected by copyright and are never taken (ADR-0028 rule 4).

@greluc decided on 2026-12-18: H0 two-rail and three-rail, N, Z and G, and Tillig's narrow
gauges; every current system of the four large track makers; a track system as defined in the
glossary; every current track article with joiners and feeders; complete systems only; provisional
values shown as such; instructions as files and range overviews as sources, for the rest of a range
only after an unanswered follow-up and never against a refusal; the whole list in M1a; and the
accessory criterion he chose on 2026-12-13 recorded here.

## Decision

We will ship a starter set of named track systems, each complete, from the widened sources of
rule 5:

1. **Scales:** H0 two-rail, H0 three-rail, N, Z and G, and Tillig's H0e and H0m. Other scales and
   gauges (TT, 0, 1, other narrow gauges) come through the article database (R-LIB-9); their
   standard values are in the Catalogue anyway (R-LIB-3).
2. **Which systems:** in these scales, every track system that Märklin (with Trix and LGB),
   Modelleisenbahn GmbH (Roco, Fleischmann), PIKO and Tillig currently offer, and every track
   system whose manufacturer consents and sends its data (ADR-0028 rule 3). A variant with bedding,
   a variant with the other arrangement of conductors and dual-gauge track are track systems of
   their own (glossary).
3. **The list,** as read on 2026-12-18 and checked again before each system is captured:
   - H0 two-rail: ROCO LINE without bedding, ROCO LINE with bedding, Roco geoLINE, Trix C-Gleis,
     PIKO A-Gleis, PIKO A-Gleis with bedding, Tillig H0-Elite-Gleis;
   - H0 three-rail: Märklin C-Gleis, Märklin K-Gleis;
   - N: Fleischmann without bedding, Fleischmann with bedding, Minitrix track, Minitrix track with
     concrete sleepers (Code 60);
   - Z: Märklin;
   - G: LGB, PIKO G-Gleis;
   - H0e and H0m: Tillig H0e track, Tillig dual-gauge track H0-H0e, Tillig dual-gauge track
     H0-H0m.

   Left out: Tillig's H0 Standardgleissystem, by @greluc's choice, and Fleischmann's H0
   Profi-Gleis, which no longer holds straights, curves or turnouts. A plain H0m system comes with
   a manufacturer's consent or through the article database.
4. **Articles per system:** every track article the manufacturer currently offers (straights,
   curves, flex track, turnouts, crossings, slips, buffer stops, transition, feeder and uncoupling
   tracks, turntables), with the rail joiners, insulated joiners and feeders that parts lists and
   wiring count (R-BLD-1, R-ELC-13). Discontinued articles only where @greluc's own layouts use
   them.
5. **Instructions and range overviews as sources,** superseding ADR-0028 rule 2 in this point: a
   manufacturer's instructions for an article count also when taken as a file from its website,
   and its range overviews (geometry brochures, track-plan books, catalogues) become a kind of
   source. Both serve at once for the articles of @greluc's own layouts, and for the rest of a
   range only once the manufacturer has answered neither the request nor its follow-up. They never
   serve against a refusal: after one, that manufacturer's values come only from the products
   @greluc owns, their packaging and instructions. @greluc weighs an answer with conditions that
   the ODbL cannot carry (ADR-0028 rule 3) for that manufacturer. Each value names the document
   with its title, edition and address; every download needs @greluc's yes, and no document is
   committed to this repository. A product page still serves a whole range only with consent or by
   @greluc's decision (ADR-0028 rule 2), and ADR-0028 rule 4 stands.
6. **Complete or later:** a track system enters the starter set only complete under rule 4. One
   that these sources cannot complete stays out and comes later through the article database. The
   articles of @greluc's own layouts are always in it.
7. **Provisional values ship:** a value still `provisional` (ADR-0028 rule 1) ships, and the app
   shows it as provisional. A value from a consenting manufacturer counts as a second source;
   measurements and tests with 1:1 templates are made on the articles @greluc owns.
8. **Milestone:** the whole list of rule 3 belongs to M1a. M1a waits until each manufacturer of a
   listed system has consented, refused or left its follow-up unanswered, and @greluc has decided
   for it where ADR-0028 rule 2 or rule 5 asks him to.
9. **Accessories (R-LIB-11),** as @greluc chose them on 2026-12-13: besides those of his own
   layouts, the starter set holds
   - the turnout motors and accessory decoders that the maker of a track system of the starter set
     offers for its turnouts;
   - the universal under-baseboard motors of Roco and Fleischmann, and Viessmann's motors, for one
     track system or for any;
   - the basic forms of the signals of R-CTL-8 as light and as semaphore signals (distant, block,
     home and exit signals of Hp/Vr, the shunting signal Sh, and Ks) from the makers that offer
     them in a scale of the starter set;
   - the multiplexer that Viessmann's Ks signals need, and the turnout and signal decoders of ESU,
     Viessmann, Lenz, Tams, ZIMO, LDT, YaMoRC and Uhlenbrock; no servo or switching decoders.

   Their values follow ADR-0028 and rule 5.

## Consequences

- The starter set names 19 track systems, and the glossary defines the track system, which the
  Catalogue format (O-27) takes as its unit with a template of its own.
- M1a cannot be accepted before the answers and the follow-ups to the requests of 2026-12-17, so not
  before the spring of 2027; the requests asked for an answer within eight weeks.
- Range overviews let a whole system be captured from one document, but only after the follow-up,
  so the requests still come first. O-23's "never a systematic transfer of a manufacturer's tables,
  catalogue or website" no longer holds for range overviews; it still holds for websites as a
  whole and for other parties' collections.
- Taking the values of a manufacturer's range overview without its consent can still touch the
  database right where the manufacturer invested in the overview apart from creating its products.
  @greluc accepts this risk without counsel, as for O-23, limited by the follow-up and the refusal
  rule of rule 5.
- A system that a manufacturer refuses leaves the starter set until it consents or the article
  database gathers it; the starter set can end up shorter than rule 3.
- The accessory criterion of rule 9 reaches every scale of rule 1, so G, H0e and H0m gain
  accessories beyond those chosen on 2026-12-13; they are captured with their systems.
- Which locomotives and wagons count as the most common of these systems (R-LIB-7) is still to be
  decided, before M2.

## Alternatives considered

- **Only the systems of @greluc's own layouts** — H0 three-rail and N would have no track to plan
  with.
- **A short list chosen per scale** — not reproducible, and every new scale would need a new choice.
- **The libraries of a planning program as the measure** — the choice would follow another tool and
  carry discontinued systems.
- **One track system per product line, with bedding as a property of the article** — one template
  would have to carry both variants, and checks such as track centres would blur.
- **Instructions only of owned articles and no range overviews** (recommended to @greluc) — leaves
  a range without consent to its product pages and @greluc's decision; he chose the wider sources.
- **Range overviews at once, or also after a refusal** — the first starts the requests badly, the
  second acts against a manufacturer's declared will.
- **Incomplete systems marked as such** — gaps that users find only while planning.
- **Only confirmed values** — nearly every value would have to be measured, which ADR-0028 rejected.
- **The systems of the own layouts in M1a and the rest by 1.0** (recommended to @greluc) — M1a would
  not wait for the manufacturers; he chose the whole set in M1a.
