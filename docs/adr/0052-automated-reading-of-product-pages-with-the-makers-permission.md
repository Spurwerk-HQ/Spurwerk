# ADR-0052 — Automated reading of product pages with the maker's permission

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-22 by @greluc; supersedes ADR-0028 rule 4 in the point of
  automated extraction; its rule 1 superseded by ADR-0053 for the track articles of track makers
  that stay silent; the delivery status of its rule 4 dropped by ADR-0055
- **Date:** 2026-12-22
- **Deciders:** @greluc
- **Related:** O-23, O-27 · R-LIB-2, R-LIB-7, R-LIB-9, R-LIB-11, R-COL-7 · ADR-0028 · ADR-0030 ·
  ADR-0039

## Context

ADR-0028 rule 2 lets a manufacturer's whole range enter the Catalogue from its product pages once it
consents; rule 4 forbids extracting a website automatically, and R-COL-7 excludes scraped
manufacturer catalogues. A consenting manufacturer that sends no data file is therefore captured by
hand, article by article.

Gebr. Märklin & Cie. GmbH (Märklin, Trix, LGB) answered the request for consent by e-mail on
2026-12-22, which @greluc keeps: he may in principle access all product information available on
its website and in its catalogues and cite it in the software, ideally with a link to the original
source. The answer names neither the ODbL, nor automated reading, nor a data file. @greluc weighed
it the same day and takes it as consent under ADR-0028 rule 3, and wants the whole range read
automatically.

What the sources said when read on 2026-12-22 (not legal advice):

- **Disclaimer** of maerklin.de and trix.de: texts, images and "further data" are protected, and any
  reproduction, in whole or in part, needs written permission. The e-mail is the only permission.
- **`robots.txt`** of maerklin.de, trix.de and lgb.de: everything allowed, `Crawl-delay: 2`, a
  sitemap named; no reservation against text and data mining in the file.
- **Product pages:** number, gauge and delivery status stand in fixed places; length, radius and
  angle of a track article stand only in its running text (Märklin 24611 and 8500).
- **Database right:** UrhG §87b, as read for ADR-0028, forbids taking a substantial part of a
  protected database without its maker's consent; UrhG §44b does not cover publishing the result.

## Decision

We will read a manufacturer's product pages automatically where it has allowed the use of its
product information, under these rules:

1. **Per manufacturer, by @greluc's decision:** only a manufacturer that has consented under ADR-0028
   rule 3, whose site carries no machine-readable reservation, and for which @greluc has decided it.
   The first is Gebr. Märklin & Cie. GmbH with Märklin, Trix and LGB. No other manufacturer follows
   from this ADR.
2. **The manufacturer knows:** it is told that its pages are read automatically and that the values
   are published under the ODbL, before the first run. If it objects, reading stops, and nothing
   read is published.
3. **Politely:** only product pages found through the sitemap or the product database; `robots.txt`
   read before each run and obeyed; one request at a time, with at least its crawl delay between
   two; no login, no form, no way around a block; an error or a refusal ends the run.
4. **Facts only:** article number, designation, gauge, track system, dimensions, technical values and
   delivery status. No pictures, drawings, descriptions, logos or prices; a page's text is dropped
   once its values are taken. Files such as instructions are not fetched.
5. **Every value** names the manufacturer, links the product page and carries the date checked, as
   ADR-0028 rule 1 says. A value taken from running text stays `provisional` until a second source,
   a measurement or a person confirms it.
6. **Reviewed before it ships:** a person checks a sample of every kind of article against the pages,
   and the geometry of each track system for consistency, before its values enter the Catalogue.
7. **Developer tool only:** the reader is never part of the app, and the app never reads a
   manufacturer's website.

ADR-0028 rules 1 to 3, 5 to 7 and the rest of rule 4 stand.

## Consequences

- The ranges of Märklin, Trix and LGB can be captured in one pass per year instead of by hand, among
  them seven of the 19 track systems of ADR-0030 rule 3.
- R-COL-7 needs an amendment with the acceptance: its "never from scraped manufacturer catalogues"
  then excepts manufacturers under rule 1.
- The permission is narrower than the use: "cite in your software" does not plainly cover passing a
  whole range on to anyone under the ODbL. @greluc accepts this risk without counsel. A version once
  published under the ODbL cannot be recalled, so rule 2 comes first.
- The values have no home before the Catalogue format (O-27); a run before M1a would produce
  data that has to be converted.
- A changed page layout breaks the reader, and wrong values can enter in bulk; rules 5 and 6 cost
  review time to catch that.

## Alternatives considered

- **By hand, article by article** — keeps ADR-0028 as it is and suits one track system, but not a
  whole range.
- **Ask for a data file again** — the best source; the request offered it, and the answer did not
  take it up.
- **Ask for explicit consent to the ODbL first** (recommended to @greluc) — removes the main risk; he
  chose to state his reading of the answer instead.
- **Automated reading for every manufacturer without a reservation** — goes against the requests,
  which promised to take articles one by one until an answer.
