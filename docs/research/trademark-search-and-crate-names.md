# Trademark search for Spurwerk and crate-name reservation (O-67)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/22; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

"Are "Spurwerk" or "SPWK" registered or applied for as trademarks in classes relevant to software (DPMA, EUIPO, WIPO, USPTO), and what are crates.io's rules for reserving the `spwk-` crate names before the crates are published?"

All registers and APIs below were read on 2026-12-08. This is not legal advice: it records what the
sources say; whether counsel is needed is @greluc's decision. Private individuals who own a mark
are recorded as "private individual" only.

## Answer

- **No live or pending mark that consists of "Spurwerk" or "SPWK" alone is in class 9 or class
  42** in DPMAregister, EUIPO eSearch plus, the WIPO Global Brand Database or the USPTO trademark
  search. The only live mark containing "Spurwerk" in class 42 is "SPURWERK BEWEGT BREMEN", for
  building planning.
- **One pending German application in the software classes resembles the name:** "spuerwerk GTM"
  (word and figurative mark, DE 3020262655564, filed 2026-11-17 by a company, Spürwerk GTM GmbH,
  Munich), classes 9, 35 and 42. Its goods and services are not yet published. DPMAregister finds
  it for the query "Spurwerk"; TMview finds it only with its fuzzy search. Whether it is similar
  enough to matter is a legal question that was not assessed (inference).
- **Live marks containing "Spurwerk" lie outside software:** the EU word mark "Spurwerk" for
  bicycles (class 12), the German marks "spurwerk.nrw" (a public-transport company; classes 6, 12,
  16, 19, 35, 37) and "SPURWERK BEWEGT BREMEN" (a real-estate developer; class 42 limited to
  building planning, no software term). A German word mark "Spurwerk" that covered software
  development (classes 35, 37, 41, 42) expired in 2009 and was cancelled.
- **"SPWK" is a clothing mark (class 25)** of an Italian company in the EU, the USA and about ten
  other offices; Chinese registrations cover classes 14, 18, 35 and 41. No "SPWK" mark exists in
  class 9, 28 or 42, none in the German national register and none in WIPO's International
  Register.
- **No hit in class 28** (toys, model railways) for either term. Class 41: only the expired German
  mark and a Chinese "SPWK" mark of an internet café business.
- **No model-railway or software product or company named Spurwerk** turned up in web searches; the
  name is used by a commercial quarter in Bremen, the bicycle mark and the transport company's mark.
- **crates.io:** every planned name is free (81 names checked, all HTTP 404). crates.io has no
  way to reserve a name without publishing a crate, and no prefix or namespace reservation. Names
  are first come, first served; a crate that "exists only to reserve a name for a prolonged period
  of time" without genuine function or significant development activity is name squatting and may
  be deleted. A transfer needs the current owner's explicit approval.

### DPMA (DPMAregister, query `marke="Spurwerk"` and `SPWK`, national, EU and international data)

| Mark | Owner type | Number | Status | Nice classes | Filed |
|---|---|---|---|---|---|
| Spurwerk (word) | private individual | DE 399115447 | expired 2009-02-28, cancelled 2009-03-01 | 35, 37, 41, 42 | 1999-02-27 |
| spurwerk.nrw (word and figurative) | company: Bochum-Gelsenkirchener Straßenbahnen AG | DE 3020090548943 | registered 2010-02-19, term to 2029-09-30 | 6, 12, 16, 19, 35, 37 | 2009-09-18 |
| SPURWERK BEWEGT BREMEN (word and figurative) | company: PSP Entwicklungs-GmbH, Bremen | DE 3020210221911 | registered 2022-01-04 | 6, 19, 35, 36, 37, 39, 42 | 2021-09-30 |
| spuerwerk GTM (word and figurative) | company: Spürwerk GTM GmbH, Munich | DE 3020262655564 | application received, not registered | 9, 35, 42 | 2026-11-17 |
| Spurwerk (word, EU data set) | company: bäm GmbH | EM 018412831 | see EUIPO | 12 | 2021-03-02 |
| SPWK (word, EU data set) | company: G. & G. S.r.l. | EM 018523243 | see EUIPO | 25 | 2021-07-27 |

### EUIPO (eSearch plus, basic search)

| Mark | Owner type | Number | Status | Nice classes | Filed |
|---|---|---|---|---|---|
| Spurwerk (word) | company: bäm GmbH, Hamburg | 018412831 | registered 2021-07-03, expiry 2031-03-02 | 12 (bicycles, e-bikes, parts) | 2021-03-02 |
| SPWK (word) | company: G. & G. S.r.l., Bologna | 018523243 | registered 2021-11-27, expiry 2031-07-27 | 25 (clothing, footwear, headgear) | 2021-07-27 |

### WIPO (Global Brand Database; International Register data through it and TMview)

| Query | Records | Offices | Nice classes | International registration (WO) |
|---|---|---|---|---|
| "spurwerk", contains word | 5 (four marks listed) | DE 4, EM 1 | 6, 12, 16, 19, 35, 36, 37, 39, 42 | none |
| "SPWK", contains word | 12 | US 2; CA, CH, EM, GB, ID, IL, JP, KR, NO, TH 1 each | 25 only | none |
| "spurwerk", fuzzy | 111 | not reviewed in full | — | — |

### USPTO (trademark search, search box)

| Mark | Owner type | Serial | Status | Nice classes | Filed |
|---|---|---|---|---|---|
| query "spurwerk" | — | — | no results | — | — |
| SPWK (word) | company: G. & G. S.r.l. (Italy) | 90853382 | live, registered | 25 | 2021-07-28 |
| SPWK (word) | company | 75303394 | dead, cancelled | 25 | 1997-06-04 |

### Crate names on crates.io (API `GET /api/v1/crates/<name>`, 2026-12-08T14:25Z)

The API matches names regardless of case and of `-` versus `_`, so each 404 also covers the
`spwk_…` spelling. "Extra" marks names not in the plan, checked for similar spellings.

| Name | From | Result |
|---|---|---|
| `spurwerk` | binary name, 04 §3 | not taken (404) |
| `spwk` | short form, O-1 | not taken (404) |
| `spur-werk` | extra | not taken (404) |
| `spurwerck` | extra | not taken (404) |
| `spurwerk-app` | extra | not taken (404) |
| `spwk-shared-kernel` | 04 §3.2 | not taken (404) |
| `spwk-geometry` | 04 §3.3 | not taken (404) |
| `spwk-catalogue` | 04 §3.3 | not taken (404) |
| `spwk-track` | 04 §3.3 | not taken (404) |
| `spwk-electrical` | 04 §3.3 | not taken (404) |
| `spwk-benchwork` | 04 §3.3 | not taken (404) |
| `spwk-scenery` | 04 §3.3 | not taken (404) |
| `spwk-control` | 04 §3.3 | not taken (404) |
| `spwk-rolling-stock` | 04 §3.3 | not taken (404) |
| `spwk-collection` | 04 §3.3 | not taken (404) |
| `spwk-document` | 04 §3.3 | not taken (404) |
| `spwk-operations` | 04 §3.3 | not taken (404) |
| `spwk-project` | 04 §3.3 | not taken (404) |
| `spwk-hal` | 04 §3.3 | not taken (404) |
| `spwk-ports-component` | 04 §3.3 | not taken (404) |
| `spwk-ports-platform` | 04 §3.3 | not taken (404) |
| `spwk-ports-connection` | 04 §3.3 | not taken (404) |
| `spwk-ports-storage` | 04 §3.3 | not taken (404) |
| `spwk-ports-interchange` | 04 §3.3 | not taken (404) |
| `spwk-plan-check` | 04 §3.4 | not taken (404) |
| `spwk-vehicle-dynamics` | 04 §3.4 | not taken (404) |
| `spwk-virtual-layout` | 04 §3.4 | not taken (404) |
| `spwk-interlocking` | 04 §3.4 | not taken (404) |
| `spwk-emergency-stop` | 04 §3.4 | not taken (404) |
| `spwk-automation` | 04 §3.4 | not taken (404) |
| `spwk-runtime` | 04 §3.4 | not taken (404) |
| `spwk-rules` | 04 §3.4 | not taken (404) |
| `spwk-session-log` | 04 §3.4 | not taken (404) |
| `spwk-document-builder` | 04 §3.4 | not taken (404) |
| `spwk-format-project` | 04 §3.5 | not taken (404) |
| `spwk-store-collection` | 04 §3.5 | not taken (404) |
| `spwk-store-catalogue` | 04 §3.5 | not taken (404) |
| `spwk-store-settings` | 04 §3.5 | not taken (404) |
| `spwk-store-secrets` | 04 §3.5 | not taken (404) |
| `spwk-store-registry` | 04 §3.5 | not taken (404) |
| `spwk-store-recording` | 04 §3.5 | not taken (404) |
| `spwk-store-autosave` | 04 §3.5 | not taken (404) |
| `spwk-backup` | 04 §3.5 | not taken (404) |
| `spwk-data-root` | 04 §3.5 | not taken (404) |
| `spwk-platform-native` | 04 §3.5 | not taken (404) |
| `spwk-audio` | 04 §3.5 | not taken (404) |
| `spwk-input-stop-devices` | 04 §3.5 | not taken (404) |
| `spwk-input-controllers` | 04 §3.5 | not taken (404) |
| `spwk-l10n` | 04 §3.5 | not taken (404) |
| `spwk-theme` | 04 §3.5 | not taken (404) |
| `spwk-packages` | 04 §3.5 | not taken (404) |
| `spwk-extension-host` | 04 §3.5 | not taken (404) |
| `spwk-import-xtrackcad` | 04 §3.5 | not taken (404) |
| `spwk-import-jmri` | 04 §3.5 | not taken (404) |
| `spwk-import-csv` | 04 §3.5 | not taken (404) |
| `spwk-import-dxf` | 04 §3.5 | not taken (404) |
| `spwk-interchange-omrif` | 04 §3.5 | not taken (404) |
| `spwk-export-print` | 04 §3.5 | not taken (404) |
| `spwk-export-cad` | 04 §3.5 | not taken (404) |
| `spwk-export-lists` | 04 §3.5 | not taken (404) |
| `spwk-export-image` | 04 §3.5 | not taken (404) |
| `spwk-transport` | 04 §3.5 | not taken (404) |
| `spwk-backend-jmri` | 04 §3.1 diagram | not taken (404) |
| `spwk-backend-z21` | 04 §3.1 diagram | not taken (404) |
| `spwk-backend-dccex` | 04 §3.1 diagram | not taken (404) |
| `spwk-backend-loconet` | 04 §3.1 diagram | not taken (404) |
| `spwk-server` | 04 §3.5 | not taken (404) |
| `spwk-server-withrottle` | 04 §3.5 | not taken (404) |
| `spwk-server-z21` | 04 §3.5 | not taken (404) |
| `spwk-server-web` | 04 §3.5 | not taken (404) |
| `spwk-server-integration` | 04 §3.5 | not taken (404) |
| `spwk-ui-kit` | 04 §3.6 | not taken (404) |
| `spwk-ui-translator-tools` | 04 §3.6 | not taken (404) |
| `spwk-ui-theme-tools` | 04 §3.6 | not taken (404) |
| `spwk-ui-canvas` | 04 §3.6 | not taken (404) |
| `spwk-ui-view3d` | 04 §3.6 | not taken (404) |
| `spwk-ui-panel` | 04 §3.6 | not taken (404) |
| `spwk-ui` | 04 §3.6 | not taken (404) |
| `spwk-app` | 04 §3.6 | not taken (404) |
| `spwk-testkit` | 04 §3.6, support crates | not taken (404) |
| `spwk-xtask` | 04 §3.6, support crates | not taken (404) |

The crates.io search (`/api/v1/crates?q=`) returns 0 crates for `spwk`, `spurwerk` and
`spur werk`. The `assistant-*` crates and further `backend-*` crates have no fixed names in 04 §3
and were not checked.

## Findings

### Trademark registers

1. **DPMAregister basic search** with "Spurwerk" over national, EU and international marks returns
   5 hits: EM 018412831, DE 399115447, DE 3020090548943, DE 3020210221911 and DE 3020262655564;
   with "SPWK" it returns one hit, EM 018523243
   ([DPMAregister](https://register.dpma.de/DPMAregister/marke/basis)).
2. **DE 399115447 "Spurwerk"**: word mark of a private individual, filed 1999-02-27, registered
   1999-07-29, term expired 2009-02-28, cancelled 2009-03-01 at the proprietor's request; file
   destroyed. Its services included consulting, implementation of hardware and software, software
   development and IT support
   ([register page](https://register.dpma.de/DPMAregister/marke/register/399115447/DE?lang=en)).
   An expired, cancelled mark confers no right today (inference).
3. **DE 3020090548943 "spurwerk.nrw"**: colour word and figurative mark of Bochum-Gelsenkirchener
   Straßenbahnen AG, registered 2010-02-19, term to 2029-09-30; classes 6 (metal and rail
   materials), 12 (land vehicles), 16, 19, 35, 37
   ([register page](https://register.dpma.de/DPMAregister/marke/register/3020090548943/DE?lang=en)).
4. **DE 3020210221911 "SPURWERK BEWEGT BREMEN"**: word and figurative mark of PSP
   Entwicklungs-GmbH, Bremen, registered 2022-01-04; its class 42 text covers scientific and
   technological services, construction and building planning and names no software, IT or data
   processing service
   ([register page](https://register.dpma.de/DPMAregister/marke/register/3020210221911/DE?lang=en)).
   The name belongs to a mixed-use commercial quarter on a former freight yard in Bremen developed
   by Peper & Söhne ([Peper & Söhne](https://peperundsoehne.de/en/spurwerk-welcomes-new-tenants)).
5. **DE 3020262655564 "spuerwerk GTM"**: word and figurative mark (letter series, Vienna codes
   27.05.09, 27.05.10) of Spürwerk GTM GmbH, Munich, filed 2026-11-17, status "application
   received", classes 9, 35, 42; the goods and services are not shown yet; DPMAregister last
   updated 2026-11-23
   ([register page](https://register.dpma.de/DPMAregister/marke/register/3020262655564/DE?lang=en);
   [TMview detail](https://www.tmdn.org/tmview/#/tmview/detail/DE503020262655564)). A web search
   found nothing about the company or a product of that name.
6. **EU 018412831 "Spurwerk"**: word mark of bäm GmbH, Hamburg, filed 2021-03-02, registered
   2021-07-03, expiry 2031-03-02; class 12 only: bicycles, e-bikes, motorised bicycles and their
   parts ([eSearch plus](https://euipo.europa.eu/eSearch/#basic/1+1+1+1/100+100+100+100/Spurwerk);
   [TMview detail](https://www.tmdn.org/tmview/#/tmview/detail/EM500000018412831)).
7. **EU 018523243 "SPWK"**: word mark of G. & G. S.r.l., Bologna, filed 2021-07-27, registered
   2021-11-27, expiry 2031-07-27; class 25 (clothing, outerwear, footwear, headgear)
   ([eSearch plus](https://euipo.europa.eu/eSearch/#basic/1+1+1+1/100+100+100+100/SPWK);
   [DPMAregister EU entry](https://register.dpma.de/DPMAregister/marke/registerhabm?AKZ=018523243)).
8. **WIPO Global Brand Database**: "spurwerk" (contains word) gives 5 records from DPMA (4) and
   EUIPO (1), no record from the International Register; "SPWK" gives 12 records, all class 25,
   from USPTO (2), CIPO, IGE-IPI, EUIPO, UKIPO, DGIP, ILPO, JPO, MOIP, NIPO and DIP, none from
   WIPO's International Register and none from DPMA
   ([Global Brand Database](https://branddb.wipo.int/en/similarname)).
9. **USPTO trademark search**: "spurwerk" gives no results; "SPWK" gives 90853382 (live,
   registered, class 25, G. & G. S.r.l.) and 75303394 (dead, cancelled, class 25)
   ([USPTO trademark search](https://tmsearch.uspto.gov/search/search-information)). A search for
   "spur werk" matches either word (468 results) and was not reviewed.
10. **TMview** aggregates the registers of many offices, among them DPMA, EUIPO, WIPO and USPTO,
    each last updated 2026-12-08; it states that it is not an official register and has no legal effect
    ([participating offices](https://www.tmdn.org/tmview/#/tmview/participating)). Results:
    - word "Spurwerk": the 4 marks of items 2, 3, 4 and 6
      ([search](https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=30&criteria=W&basicSearch=Spurwerk));
    - fuzzy "Spurwerk": the same plus "spuerwerk GTM" and "PURWERK" (DE 3020262180264, company Brands
      in Bocholt GmbH, filed 2026-03-31, registered, class 21)
      ([search](https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spurwerk));
    - fuzzy "Spurwerck": the same 4 marks as the word search
      ([search](https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spurwerck));
    - word "SPWK": 18 marks in classes 14, 18, 25, 35 and 41 at CN, KR, US, IL, CA, JP, TH, EM,
      TR, NO, CH and GB; class 25 marks of G. & G. S.r.l. in most offices, CN marks of a brand
      management company in 14, 18, 25 (ended) and 35, a CN mark of an internet café business in
      41, a TR application in 25 whose applicant is withheld until publication; none at DE or WO
      and none in 9, 28 or 42
      ([search](https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=W&basicSearch=SPWK));
    - fuzzy "Spur werk": 55,724 results, too broad to review; the top-ranked hit is "SPÜR WERK",
      Austria 662/2018, private individual, registered, classes 41, 44, 45, filed 2018-07-09, at an
      office outside the four named
      ([search](https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spur%20werk)).
11. **Web searches** for "Spurwerk" with model railway, software, app or GmbH found no product or
    company of that name in model railways or software; the only uses found were the Bremen
    quarter (item 4) and pages of unrelated companies with other names (web search, 2026-12-08).

### crates.io rules

12. **First come, first served:** "crates.io has a first-come, first-serve policy on crate names";
    the publisher becomes the owner ([crates.io policies](https://crates.io/policies), Package
    Ownership). The Cargo book: "Once a crate name is taken, it cannot be used for another crate"
    ([Publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html)).
13. **No reservation without publishing:** neither the usage policy nor the Cargo book describes a
    way to reserve a name; a name is taken by publishing a crate (inference from both sources).
14. **Name squatting:** the policy forbids content that "exists only to reserve a name for a
    prolonged period of time (often called "name squatting")" without genuine functionality,
    purpose or significant development activity on the corresponding repository; the team may
    delete such crates, in larger squatting cases without notice, usually after giving the author a
    chance to justify the crate ([crates.io policies](https://crates.io/policies), Usage Policy and
    Package Ownership). When the policy was adopted, the crates.io team wrote: "Reserving names is
    still allowed, but only to a certain degree and if you have a good reason for it"
    ([Rust blog, 2023-09-22](https://blog.rust-lang.org/2023/09/22/crates-io-usage-policy-rfc/));
    the RFC became policy on 2023-11-07 (same post;
    [RFC 3463](https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html)).
15. **Placeholder content:** the policy does not mention placeholder crates and sets no minimum
    content. "Prolonged" is not defined (inference). Trading names for money or other compensation
    is forbidden ([crates.io policies](https://crates.io/policies)).
16. **Metadata for a publish:** the Cargo book asks for `license` or `license-file`,
    `description`, `homepage`, `repository` and `readme` before publishing; crates.io allows ASCII
    names only, no reserved names, no special Windows names such as "nul" and at most 64
    characters ([Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html);
    [manifest `name`](https://doc.rust-lang.org/cargo/reference/manifest.html)).
17. **Names are compared with `-` and `_` as equal:** "crates.io normalizes underscores and hyphens
    to be the same for uniqueness purposes"
    ([Rust blog, 2023-10-27](https://blog.rust-lang.org/2023/10/27/crates-io-non-canonical-downloads/)).
    The API lookup also ignores case: `Serde` returns `serde`, `SERDE_JSON` returns `serde_json`
    and `serde-derive` returns `serde_derive` (API, 2026-12-08).
18. **Permanence and deletion:** "a publish is generally permanent. The version can never be
    overwritten, and the code cannot be deleted"; a yank keeps the code
    ([Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)). The usage policy
    lets an owner delete a crate published less than 72 hours ago, or one with a single owner,
    fewer than 1,000 downloads in each month since it was published and no dependent crate on
    crates.io; other deletions go to the crates.io team ([crates.io policies](https://crates.io/policies)).
19. **Transfer:** a person who wants a crate contacts its owner, who adds them as owner; the
    crates.io team "will not transfer ownership of existing crates without the explicit approval of
    the current owner" ([crates.io policies](https://crates.io/policies)). An owner can invite
    GitHub users (full rights) or GitHub teams as `github:org:team`, which may publish and yank but
    not change owners ([Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)).
20. **Disputes:** the team resolves disputes "in favor of protecting users as a whole"; for
    trademark and copyright infringement it respects the legal decisions of the Rust Foundation as
    the legal entity providing crates.io; reports go to the crates.io team by e-mail
    ([crates.io policies](https://crates.io/policies)).
21. **No prefix reservation:** RFC 3243 ("packages as optional namespaces") would let only the
    owners of `foo` create `foo::bar` ([RFC 3243](https://rust-lang.github.io/rfcs/3243-packages-as-optional-namespaces.html)),
    but its tracking issue is open, Cargo support sits behind the unstable `open-namespaces`
    feature and no crates.io support is reported
    ([rust-lang/rust#122349](https://github.com/rust-lang/rust/issues/122349)). Today a prefix
    such as `spwk-` cannot be reserved; each name is held only by its own published crate
    (inference).
22. **Preventing an accidental publish:** a package without a `version` field, or with
    `publish = false`, is not published to crates.io
    ([manifest `publish`](https://doc.rust-lang.org/cargo/reference/manifest.html)).
23. **API use:** the data-access policy asks for a user-agent that identifies the application and
    at most one API request per second, and names the sparse index as the preferred source
    ([data access](https://crates.io/data-access)). The checks above kept to both.

## Differences from the plan

| File, section | What it says | What the sources say |
|---|---|---|
| `docs/open-points.md`, O-1 | "No model-railway product of either name and no crate of either name found on 2026-12-07; no trademark search done" | Still true for products and crates on 2026-12-08. A register search has now been done: the German application "spuerwerk GTM" (classes 9, 35, 42, filed 2026-11-17) is the one sign close to the name in the software classes; the EU word mark "Spurwerk" exists for bicycles (class 12); "SPWK" is a clothing mark (class 25) in the EU and the USA (items 1 to 10) |
| `docs/open-points.md`, O-67 | Asks "whether the `spwk-` crate names are reserved on crates.io" | crates.io has no reservation: a name is held only by publishing a crate under it, there is no prefix or namespace reservation, and holding names without development for a prolonged period counts as name squatting (items 13, 14, 21). The point can only be answered as "publish placeholder or real crates, or accept the risk" (inference) |
| `docs/adr/0016-one-main-repository-and-satellites.md`, Context, Cargo bullet | "A publish is permanent: a version can be yanked, never deleted, and crate names are first come, first served" | The Cargo book now says "generally permanent"; the crates.io usage policy lets an owner delete a whole crate within 72 hours of publishing or when it has a single owner, fewer than 1,000 downloads a month and no dependents (item 18). First come, first served is confirmed (item 12) |
| `docs/adr/0016-one-main-repository-and-satellites.md`, rule 8 and Consequences | "Nothing is published to crates.io without an ADR"; "no crate on crates.io" | A placeholder crate is a publish, so holding `spwk-` names would need that ADR (inference); the plan does not say whether names are to be held at all (incomplete) |
| `docs/plan/04-architecture.md` §3 | Every crate name carries `spwk-`; lists the crates by layer | The `assistant-*` crates and the backends beyond the four in the §3.1 diagram have no names yet, so the set of names to protect is open; the plan does not say whether the workspace crates set `publish = false` to rule out an accidental publish (item 22) (incomplete) |

## Not reached or uncertain

- **USPTO, search by URL:** `https://tmsearch.uspto.gov/search/search-results?query=spurwerk&section=default`
  shows "No results found" even for `query=SPWK`, which has 2 records, because no search request
  is sent from that URL. The search box on https://tmsearch.uspto.gov/search/search-information
  works and gave the results above. A broader check (wildcards, "spur werk" as a phrase) was not
  done: enter `spurwerk` and `"spur werk"` in that search box.
- **WIPO Global Brand Database:** links with a search in the URL were sometimes reset to the full
  database, so the search box at https://branddb.wipo.int/en/similarname was used. The fuzzy
  search for "spurwerk" (111 records) and the phonetic search were not reviewed in full: choose
  "Fuzzy" or "Phonetic" for the brand name `spurwerk` there. The fifth record of the "spurwerk"
  search was counted but not displayed. WIPO's Madrid Monitor (https://www3.wipo.int/madrid/monitor/en/)
  was not searched itself; International Register data was seen through the Global Brand
  Database, TMview and DPMAregister's international data set.
- **TMview "contains" search** did not run from the interface; `criteria=C` in the URL was not
  accepted. Check at https://www.tmdn.org/tmview/ with "Enthält" / "Contains" and `spurwerk`.
- **"spuerwerk GTM" goods and services** are not published yet; check later at
  https://register.dpma.de/DPMAregister/marke/register/3020262655564/DE?lang=en.
- **Likelihood of confusion** between "Spurwerk" and any hit, including "spuerwerk GTM",
  "SPÜR WERK" and the EU bicycle mark, is a legal assessment and was not made.
- **Unregistered rights** (company names in the commercial register, US common-law use) were not
  searched beyond general web searches.
- **crates.io policy text** comes from the source file of the crates.io frontend on its `main`
  branch, because https://crates.io/policies renders only with JavaScript; the page shows no
  "last updated" date. Whether crates.io allows deleting a single version was not checked.

## Sources

All read on 2026-12-08.

- https://register.dpma.de/DPMAregister/marke/basis — DPMAregister basic search for "Spurwerk" and "SPWK"
- https://register.dpma.de/DPMAregister/marke/register/399115447/DE?lang=en — expired "Spurwerk" word mark
- https://register.dpma.de/DPMAregister/marke/register/3020090548943/DE?lang=en — "spurwerk.nrw"
- https://register.dpma.de/DPMAregister/marke/register/3020210221911/DE?lang=en — "SPURWERK BEWEGT BREMEN", class 42 text
- https://register.dpma.de/DPMAregister/marke/register/3020262655564/DE?lang=en — "spuerwerk GTM" application
- https://register.dpma.de/DPMAregister/marke/registerhabm?AKZ=018523243 — EU mark "SPWK" in DPMAregister
- https://euipo.europa.eu/eSearch/#basic/1+1+1+1/100+100+100+100/Spurwerk — EUIPO eSearch plus, "Spurwerk"
- https://euipo.europa.eu/eSearch/#basic/1+1+1+1/100+100+100+100/SPWK — EUIPO eSearch plus, "SPWK"
- https://www.tmdn.org/tmview/#/tmview/participating — offices in TMview and their update dates
- https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=30&criteria=W&basicSearch=Spurwerk — TMview word search
- https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spurwerk — TMview fuzzy search
- https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spurwerck — TMview fuzzy search, variant
- https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=F&basicSearch=Spur%20werk — TMview fuzzy search, two words
- https://www.tmdn.org/tmview/#/tmview/results?page=1&pageSize=100&criteria=W&basicSearch=SPWK — TMview word search, "SPWK"
- https://www.tmdn.org/tmview/#/tmview/detail/EM500000018412831 — EU mark "Spurwerk", goods and dates
- https://www.tmdn.org/tmview/#/tmview/detail/DE503020262655564 — "spuerwerk GTM", mark type and status
- https://branddb.wipo.int/en/similarname — WIPO Global Brand Database, "spurwerk" and "SPWK"
- https://tmsearch.uspto.gov/search/search-information — USPTO trademark search, "spurwerk", "SPWK", "spur werk"
- https://peperundsoehne.de/en/spurwerk-welcomes-new-tenants — what the Bremen "Spurwerk" is
- https://crates.io/policies — usage policy (text read from https://raw.githubusercontent.com/rust-lang/crates.io/main/svelte/src/routes/policies/+page.svelte)
- https://crates.io/data-access — API rules (text read from https://raw.githubusercontent.com/rust-lang/crates.io/main/svelte/src/routes/data-access/+page.svelte)
- https://crates.io/api/v1/crates/{name} — availability of each crate name, normalisation test
- https://crates.io/api/v1/crates?q={term} — crates.io search for "spwk", "spurwerk", "spur werk"
- https://doc.rust-lang.org/cargo/reference/publishing.html — first come, first served, permanence, owners, metadata
- https://doc.rust-lang.org/cargo/reference/manifest.html — crates.io name restrictions, `publish = false`
- https://blog.rust-lang.org/2023/09/22/crates-io-usage-policy-rfc/ — reserving names, adoption date of the policy
- https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html — the policy RFC
- https://blog.rust-lang.org/2023/10/27/crates-io-non-canonical-downloads/ — `-` and `_` treated as equal
- https://rust-lang.github.io/rfcs/3243-packages-as-optional-namespaces.html — namespace proposal
- https://github.com/rust-lang/rust/issues/122349 — implementation status of namespaces
- Web searches (no single URL): "Spurwerk" with Modellbahn; software, app or GmbH; model railway or Eisenbahn software; "Spürwerk GTM"; "spurwerk.nrw"
