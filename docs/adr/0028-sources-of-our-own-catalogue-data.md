# ADR-0028 — Our own Catalogue data: sources per value, manufacturers' consent, vehicle articles and no prices

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-13 by @greluc; supersedes ADR-0020 rule 4; its rule 2 superseded
  in one point by ADR-0030, and in two points for vehicle and set articles by ADR-0039; its rule 6
  made specific by ADR-0039; its rule 4 superseded by ADR-0052 in the point of automated
  extraction, for manufacturers that consented, and by ADR-0053 for track makers that stay silent; the
  delivery status of its rule 5 dropped by ADR-0055, which keeps the reference to the replacing
  article
- **Date:** 2026-12-13
- **Deciders:** @greluc
- **Related:** O-22, O-23, O-27 · R-LIB-1, R-LIB-2, R-LIB-7, R-LIB-9, R-BLD-1, R-BLD-14, R-COL-7,
  R-COL-10, R-DEC-1, R-DEC-7, R-DEC-9 · ADR-0016 rule 5 · ADR-0020 · ADR-0021 rule 2 ·
  [04](../plan/04-architecture.md) §2 · [06](../plan/06-licence-analysis.md) §6

## Context

Planning and operation need data on track, turnouts, turnout motors, signals, decoders and
vehicles, and the app ships it (R-LIB-2, R-LIB-9). Buying and measuring every article of every
system is not realistic. ADR-0020 rule 4 allows our own measurements and individual facts per
article, but it does not say which sources count for a fact, how a manufacturer's whole range may
enter, or what the Catalogue holds for vehicles and prices.

What the sources said when read on 2026-12-13 (not legal advice):

- **Copyright:** a work is a personal intellectual creation (UrhG §2 (2)); technical drawings and
  tables can be one (§2 (1) no. 7), bare facts such as an article number, a length or a radius are
  not.
- **Database right:** it protects a substantial investment in obtaining, verifying or presenting
  the contents and forbids taking a substantial part, or insubstantial parts repeatedly and
  systematically against the database's normal exploitation (UrhG §87a (1), §87b (1)). Obtaining
  means seeking out and collecting existing materials, not creating them, so a manufacturer that
  creates the facts of its own products needs an investment independent of their creation
  (CJEU C-203/02 paras 31, 35). A taking is forbidden only where it risks the maker's return on the
  investment, weighed against new products built from the information (CJEU C-762/19 paras 41,
  44).
- **Text and data mining** allows the copies made for mining, deleted afterwards, not distributing
  the result, and not against a reservation in machine-readable form (UrhG §44b (2), (3)).
- **Trade marks:** a manufacturer's name may be used to refer to its goods, in line with honest
  practices (MarkenG §23 (1) no. 3, (2)).
- **Manufacturers:** their product pages give the geometry per article (Tillig 85181, for example:
  branch angle 15°, radius 273, length 228 mm). The imprints of Tillig, Modelleisenbahn GmbH
  (Roco, Fleischmann), PIKO and Viessmann reserve the use of their data or contents to their
  consent; none of the manufacturers read publishes track geometry under an open licence, Märklin
  reserves all website content, and PECO's terms forbid building a database from its site's
  content (ADR-0020). Roco's `robots.txt` declares its content signals, among them no AI training,
  to be reservations of rights under Art. 4 of Directive (EU) 2019/790.
- **Other open databases:** Open Food Facts takes contributors' facts only from the product's label
  and packaging, never from other websites, the producer's own included; producers send their own
  data, which replaces the contributors' once checked. The OpenStreetMap Foundation offers
  templates with which a source's holder grants permission in a signed form.
- **Vehicles:** RCN-218 (27.07.2026) §5.9 gives DCC-A data space 7 to the vehicle's manufacturer
  name and product number, so that a command station with a database for that manufacturer can
  identify the vehicle.
- **Prices** differ by dealer and change every year; R-BLD-14 already keeps them on the user's side,
  without price feeds.

@greluc decided on 2026-12-13: ask the manufacturers for consent first; until a manufacturer
consents, take values per article from the product, its packaging and its instructions, and from
its product page only for the articles of @greluc's own layouts; ship vehicle articles as well as
identifying vehicles by DCC-A; keep prices out of the Catalogue.

## Decision

We will build our own Catalogue data per value, with its source, and take a manufacturer's range
as a whole only with its consent:

1. **Every value names its source:** its kind (the manufacturer with consent, the product, its
   packaging, its instructions, the manufacturer's product page, our own measurement, derived from
   other values), the source itself and the date it was checked. A value stays `provisional` until
   a second source, a measurement or a test with a 1:1 template confirms it.
2. **Until a manufacturer consents,** its values come from the product, its packaging and the
   instructions that come with it, and from its product page only per article, for the articles
   of @greluc's own layouts. A manufacturer's range as a whole comes from its product pages only
   with its consent, or by a decision of @greluc for that manufacturer when it does not answer.
3. **Manufacturers are asked first.** The project asks each manufacturer for consent to take the
   technical data of its articles into the article database under the ODbL, naming it as the
   source, and for a data file if it wishes; @greluc sends every request. The data of a
   manufacturer that consents becomes the reference for its articles and replaces values from
   other sources. Conditions that the ODbL cannot carry (non-commercial use only, approval of every
   change, withdrawal of published data) are declined, and that manufacturer stays under rule 2.
4. **Never taken:** pictures, drawings, texts and logos (the app draws every part from its
   values); automated extraction of a website; a source whose terms forbid reuse, such as PECO's
   website; another tool's library or another party's article collection as a whole. A
   manufacturer's name and article numbers only refer to its goods, and nothing suggests a
   partnership that does not exist.
5. **No prices in the Catalogue.** An article carries its delivery status instead: announced,
   available, discontinued, replaced by another article. Prices are the user's (R-BLD-1, R-BLD-14).
6. **Vehicles:** the app identifies a vehicle by the manufacturer and product number of DCC-A data
   space 7 and looks them up in the Catalogue (R-DEC-9). The starter set (R-LIB-2) also holds a
   small set of vehicle articles: the vehicles of @greluc's own layouts and the most common
   locomotives and wagons of its track systems, under rules 1 to 4 (R-LIB-7).
7. **Publication:** our own Catalogue data is published as the open article database under the
   ODbL (O-22, R-LIB-9). Because the FSF lists the ODbL as incompatible with the GPL, the starter
   set and the article-database releases are data files next to the program, never compiled into
   the binary ([06](../plan/06-licence-analysis.md) §4, §5). Standard values from standards and
   regulations follow ADR-0021 rule 2.

## Consequences

- Until manufacturers answer, the starter set grows article by article, starting with the systems
  of @greluc's own layouts; a manufacturer that consents adds its range at once and removes the
  remaining legal risk for its data.
- Requests to manufacturers take time and may go unanswered; nothing waits for them, because
  rule 2 keeps the work going.
- Every value carries a source and a date, which makes the storage format larger and lets the
  database check its sources and list values whose date has expired. These are inputs to the
  Catalogue format and the article database (O-27), with the lifecycle, a deny list of sources,
  the checks in CI and a route for manufacturers' files.
- Parts lists and shopping lists show prices only where the user has entered or imported them;
  the Catalogue no longer goes stale with every price list.
- A vehicle whose decoder fills data space 7 finds its article without typing; purchased decoders
  fill it only where their manufacturer supports it, so vehicles without it are entered by hand
  (R-COL-10).
- ADR-0020 rule 4 is superseded; its rules 1 to 3 stand.

## Alternatives considered

- **Buy and measure every article** — the cost of every article of every system; rejected by
  @greluc.
- **Take whole ranges from the product pages without consent** — the database right gives a
  manufacturer little hold on facts it created itself, but every imprint read reserves its data,
  and a request after such a taking starts badly; consent comes first.
- **Read the manufacturers' websites automatically** — text and data mining does not cover shipping
  the result, the pages change, and it contradicts R-COL-7.
- **License another planning tool's libraries** — the article database would carry a closed part
  under a vendor's terms, which the ODbL cannot pass on.
- **Identify vehicles only by DCC-A and ship no vehicle articles** — vehicles without DCC-A, and
  those whose decoder leaves data space 7 empty, would start from nothing.
- **Ship recommended retail prices with their date as a hint** — they go stale every year, and a
  catalogue that repeats a manufacturer's prices with its data comes closest to replacing the
  manufacturer's own catalogue.
