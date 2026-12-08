# Accessibility standards and laws for a free desktop app (O-36)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/6; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which accessibility standards and laws apply to a free, open-source desktop application and its
distribution, each in its latest version: WCAG 2.2 with WCAG2ICT, EN 301 549 (current version,
clause 11), the ISO 9241 parts, the European Accessibility Act and its German implementation
(BFSG), Section 508, and any other found; what does each require of software like Spurwerk, and
which of them bind this project at all?

## Answer

No accessibility law found in this research binds Spurwerk as it is planned: a free desktop
application for model railways, published by a private maintainer, with no shop, no paid service
and no e-book function. The European Accessibility Act and the BFSG cover only a closed list of
products and services. The only software they list as a product is an operating system for
consumer computer hardware. The software services they list (e-book software, e-commerce, banking,
telecoms, transport) are services in the sense of an economic activity normally provided for
remuneration. Section 508, the EU Web Accessibility Directive, BITV 2.0 / BGG § 12a, ADA Title II
and the UK PSBAR bind public bodies only. They can bind a public body that procures, provides or
uses Spurwerk, never the project itself. The standards (WCAG 2.2, WCAG2ICT, EN 301 549, ISO 9241)
are voluntary for Spurwerk. They matter because the laws above point to them, so public bodies and
companies that redistribute the app may ask for conformance to them.

The current European reference is **EN 301 549 V4.1.1 (2026-09)**, published by ETSI on
2026-09-02. Its clause 11 is now called "Non-web software" and is aligned with **WCAG 2.2** and
with the **WCAG2ICT Group Note of 11 December 2025**. The authoring-tool requirements have moved
from 11.8 to **5.10**. Clause 12 is now "Information about products and services". As of
2026-12-08 no EN 301 549 version was found cited in the Official Journal under the EAA, and
V3.2.1 remains the version cited under the Web Accessibility Directive.

The plan's default target (WCAG 2.2 AA as WCAG2ICT applies it, plus EN 301 549 clause 11) matches
the current documents. It should name V4.1.1 and the other clauses whose preconditions Spurwerk
meets: 5 (generic, including 5.10 authoring tools), 10 (exported PDFs and other documents) and 12.3.

**Question 6:** no law that could bind Spurwerk requires manual screen-reader tests before a
release. None of the laws found prescribes them, even for the parties those laws do bind.
EN 301 549 Annex C checks the platform-accessibility clauses with "an appropriate accessibility
inspection tool", and lets other testing approaches be used if they are justified. The closest
rule is BFSGV § 4(2) No. 10: a BFSG-covered product must publish a list of the assistive
technologies it was tested with. That rule does not reach Spurwerk. O-74's deferral is therefore
not contradicted by law. This is a reading of the sources, not legal advice: a lawyer should
confirm the scope conclusions if the project's form of distribution changes.

| Standard / law | Latest version found (checked 2026-12-08) | Binds Spurwerk? | Why |
|---|---|---|---|
| WCAG 2.2 | W3C Recommendation, 12 December 2024; also ISO/IEC 40500:2025 | No (reference) | A W3C recommendation; laws cite it only for the parties they bind |
| WCAG2ICT | W3C Group Note, 11 December 2025 | No (guidance) | Informative; "not possible to conform to WCAG2ICT" |
| EN 301 549 | V4.1.1 (2026-09), adopted 2026-08-24; not cited in the OJ under the EAA; V3.2.1 cited under the WAD | No (voluntary) | A harmonised standard gives a presumption of conformity to those a directive binds |
| ISO 9241-171, -110, -112, -11, -20, -210, -125, -161 | -171:2025, -110:2020, -112:2025, -11:2018, -20:2021, -210:2019, -125:2017, -161:2025 | No (voluntary) | ISO standards, bought and applied by choice |
| European Accessibility Act, Directive (EU) 2019/882 | Applies from 28 June 2025 | No | Spurwerk is not a listed product or service, and the project is not an economic operator providing one |
| BFSG and BFSGV (DE) | BFSG of 16 July 2021, last amended 6 May 2024; BFSGV of 15 June 2022, last amended 10 July 2026 | No | Same closed list as the EAA |
| Section 508 (US) | 29 U.S.C. 794d; Revised 508 Standards (final rule 18 January 2017, WCAG 2.0 AA) | No | Binds US federal agencies when they develop, procure, maintain or use ICT |
| Web Accessibility Directive (EU) 2016/2102 | In force; EN 301 549 V3.2.1 is its cited standard | No | Public sector websites and mobile applications only |
| BITV 2.0 / BGG § 12a (DE) | BITV 2.0 last amended 24 October 2023 | No | Binds federal public bodies, including for graphical user interfaces they provide for use |
| ADA Title II / Title III (US) | Title II rule: WCAG 2.1 AA, compliance dates moved to 2027 and 2028 | No | Title II covers state and local governments; Title III covers places of public accommodation |
| UK Equality Act 2010 s. 29 / PSBAR 2018 | In force | Unclear (EqA) / No (PSBAR) | The EqA covers services to the public "for payment or not"; applying it to free software distributed from Germany needs a lawyer |
| Accessible Canada Act / CAN/ASC-EN 301 549:2024 | Act current to 2026-11-12 | No | Federal entities and federally regulated businesses |
| EN 17161:2019, ISO/IEC 30071-1:2019, ATAG 2.0 | See Findings | No | Organisational and authoring-tool guidance |
| BGG reform draft (DE), BT-Drs. 21/5140 | Government draft of 1 April 2026; enactment not found | Not in force | Would extend non-discrimination duties to businesses ("Unternehmer") offering goods to the public; changes to goods would count as a disproportionate burden |

## Findings

### WCAG 2.2

- The current version is the **W3C Recommendation of 12 December 2024**, published at
  https://www.w3.org/TR/2024/REC-WCAG22-20241212/. The first Recommendation was 5 October 2023;
  the history lists nothing newer than 12 December 2024
  ([W3C TR](https://www.w3.org/TR/WCAG22/), [history](https://www.w3.org/standards/history/WCAG22/),
  checked 2026-12-08).
- It has three conformance levels: A, AA and AAA. Success criterion 4.1.1 Parsing is marked
  "removed". The criteria new in 2.2 include 2.5.7 Dragging Movements (AA), 2.5.8 Target Size
  (Minimum) (AA), 3.2.6 Consistent Help (A), 3.3.7 Redundant Entry (A) and 3.3.8 Accessible
  Authentication (Minimum) (AA) ([W3C TR](https://www.w3.org/TR/WCAG22/), checked 2026-12-08).
- WCAG 2.2 is also **ISO/IEC 40500:2025** (edition 2, published 2025-09-24). On 2026-02-05 it
  moved to stage 90.92 ("to be revised"). A successor, ISO/IEC DIS 40500 edition 3, closed its
  vote on 2026-07-11 (stage 40.60)
  ([ISO 40500:2025](https://committee.iso.org/standard/91029.html),
  [ISO/IEC DIS 40500](https://committee.iso.org/standard/94018.html), checked 2026-12-08).
  EN 301 549 V4.1.1 cites WCAG 2.2 normatively as "W3C Recommendation (12 December 2024)/ISO/IEC
  40500:2025" (EN 301 549 V4.1.1 §2.1 [4]).
- **WCAG 3.0** is still a Working Draft; the latest is dated 10 September 2026
  ([history](https://www.w3.org/standards/history/wcag-3.0/), checked 2026-12-08).
- **Binds Spurwerk:** no. WCAG itself places no legal obligation on anyone.

### WCAG2ICT

- The current version is the **W3C Group Note "Guidance on Applying WCAG 2 to Non-Web Information
  and Communications Technologies (WCAG2ICT)", 11 December 2025**
  (https://www.w3.org/TR/2025/NOTE-wcag2ict-22-20251211/). Earlier Notes were published on
  8 October 2024, 15 November 2024 and 21 August 2025
  ([W3C TR](https://www.w3.org/TR/wcag2ict-22/),
  [history](https://www.w3.org/standards/history/wcag2ict-22/), checked 2026-12-08).
- It covers WCAG 2.0, 2.1 and 2.2 at Levels A and AA, for both **non-web documents** and
  **non-web software**. It is informative: "not normative and does not set requirements", and
  "WCAG2ICT is not a standard, so it is not possible to conform to WCAG2ICT". It is endorsed by the
  Accessibility Guidelines Working Group, not by W3C as a whole
  ([W3C TR](https://www.w3.org/TR/wcag2ict-22/), checked 2026-12-08).
- It replaces terms for software. "Web page" becomes "software program", "set of web pages"
  becomes "set of software programs" (which it notes is extremely rare) and "web content" becomes
  "content". The criteria that use "set of" wording are 2.4.1, 2.4.5, 3.2.3, 3.2.4 and 3.2.6.
  WCAG2ICT records that Section 508 and EN 301 549 treat 2.4.1, 2.4.5, 3.2.3 and 3.2.4 as not
  applying to non-web software, and that EN 301 549 also excludes 2.4.2 and 3.1.2
  ([W3C TR](https://www.w3.org/TR/wcag2ict-22/), checked 2026-12-08).
- **Binds Spurwerk:** no. EN 301 549 V4.1.1 cites this Note as informative reference [i.25] and
  states that clauses 11.1 to 11.5 "are intended to harmonize with" it (EN 301 549 V4.1.1 §11.0).

### EN 301 549

**Version and status.**

- ETSI's deliverable directory lists **V4.1.1, published 2026-09-02** (directory `04.01.01_60`),
  after drafts `04.01.00_20` (2025-11-12) and `04.01.00_30` (2026-06-24); V3.2.1 was published
  2021-03-19 ([ETSI deliver](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/),
  checked 2026-12-08). Its title page reads "EN 301 549 V4.1.1 (2026-09) — Harmonised European
  Standard — Accessibility requirements for ICT products and services", produced by ETSI TC Human
  Factors jointly with CEN and CENELEC
  ([PDF](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf),
  checked 2026-12-08).
- The foreword gives these dates: adoption 24 August 2026; latest announcement 30 November 2026;
  latest national publication 31 May 2027; withdrawal of conflicting national standards
  31 May 2028. V4.1.1 was prepared under standardisation request **C(2022) 6456 (M/587)** in
  support of the EAA. It aligns clauses 9, 10 and 11 with WCAG 2.2, adds Annex ZA (Web
  Accessibility Directive) and Annex ZB (EAA), and adds clause A.2 for evaluating EAA
  conformance. A presumption of conformity with the EAA arises only "once the present document is
  cited in the Official Journal" (EN 301 549 V4.1.1, Foreword).
- **OJ citation.** The Commission's harmonised-standards page lists, under accessibility, only
  "Websites and mobile applications of public sector bodies". That page cites Implementing
  Decision (EU) 2018/2048, as amended by (EU) 2021/1339, and has no entry for Directive (EU)
  2019/882 ([Commission list](https://single-market-economy.ec.europa.eu/single-market/goods/european-standards/harmonised-standards_en),
  [WAD page](https://single-market-economy.ec.europa.eu/single-market/goods/european-standards/harmonised-standards/accessibility-websites-and-mobile-applications_en),
  checked 2026-12-08). No EAA citation of any EN 301 549 version was found. EUR-Lex itself could
  not be searched (see "Not reached").

**Structure relevant to Spurwerk (V4.1.1).**

- All requirements are **self-scoping**: a "Where ICT …" precondition decides whether they apply.
  Conformance means meeting every applicable "shall"; "should" clauses are recommendations
  (§14.1).
- **Clause 11 "Non-web software"** applies to platform software, to non-web software that
  provides a user interface, to assistive technology and to mobile applications (§11.0). Its
  structure:
  - **11.1 to 11.4** map WCAG 2.2 A and AA success criteria to non-web software, either "shall
    satisfy WCAG 2.2 Success Criterion x" or through a rewritten table (Tables 11.1 to 11.17).
  - **Void** criteria: 2.4.1 Bypass Blocks, 2.4.5 Multiple Ways, 3.1.2 Language of Parts, 3.2.3
    Consistent Navigation, 3.2.6 Consistent Help and 4.1.1.
  - **Replaced** criteria: 2.4.2 becomes 11.2.4.2 "Non-web software titled", which requires
    window or screen titles where the platform supports them. 3.2.4 becomes 11.3.2.4,
    "Consistent identification" within one software program.
  - **Included** WCAG 2.2 criteria: 2.4.11 Focus Not Obscured (Minimum), 2.5.7 Dragging
    Movements, 2.5.8 Target Size (Minimum), 3.3.7 Redundant Entry and 3.3.8 Accessible
    Authentication (Minimum).
  - **11.4.1.3** asks that status messages be programmatically determinable without receiving
    focus.
  - Requirements carry a "not closed to programmatic access" precondition, so for open
    functionality they apply in full (§§11.1–11.4).
- **11.5 Interoperability with keyboards and assistive technology** (§11.5):
  - **11.5.2.1** binds **platform software** only.
  - **11.5.2.3 "Use of accessibility services" is now a recommendation** ("should use the
    applicable documented platform accessibility services"). In V3.2.1 it was a "shall".
  - **11.5.2.5 to 11.5.2.17 remain requirements** for non-web software with a user interface, each
    met "by using the services as described in clause 11.5.2.3":
    - 11.5.2.5 object information (role, state, boundary, name, description);
    - 11.5.2.6 rows, columns and headers;
    - 11.5.2.7 values;
    - 11.5.2.8 label relationships;
    - 11.5.2.9 parent-child relationships;
    - 11.5.2.10 text;
    - 11.5.2.11 list of available actions;
    - 11.5.2.12 execution of available actions;
    - 11.5.2.13 tracking of focus and selection;
    - 11.5.2.14 modification of focus and selection;
    - 11.5.2.15 change notification;
    - 11.5.2.16 modification of states and properties;
    - 11.5.2.17 modification of values and text.
- **11.6.2** says non-web software "shall not disrupt documented platform accessibility features".
  **11.7** says a user interface "shall follow the values of the user preference settings for
  documented platform accessibility features" unless that is essential. Examples given: colour
  filters, contrast, text size, pointer size, text cursor (§11.6–11.7).
- **Clause 5 (generic)** also applies to software where its preconditions hold:
  - 5.2 activation of accessibility features;
  - 5.4 preservation of accessibility information during conversion;
  - 5.9 simultaneous user actions: at least one mode must not require them;
  - **5.10 Authoring tools** (moved from V3.2.1 §11.8). This covers 5.10.1 content technology,
    5.10.2 accessible content creation, 5.10.3 preservation in transformations, 5.10.4 repair
    assistance and 5.10.5 templates.

  EN 301 549 defines an "authoring tool" as "software that can be used to create or modify
  content" (§3.1, §5.10). *Inference, not stated by the source:* Spurwerk edits Projects and writes
  PDF documents (ADR-0013), so the 5.10 preconditions are likely true for its document export.
- **Clause 10 "Non-web documents"** covers documents such as exported PDFs and a PDF user guide
  (table of contents §10).
- **Clause 12 "Information about products and services":** 12.1 requires accessible product
  information. **12.3** says that where documentation or an official web page about the ICT
  exists, it must give, directly or by link, "information on the accessibility features of the
  ICT, how to use the features, and how to get support for accessibility features" (§12).
- **§14.3 "One mode":** requirements count as met if they are met in at least one mode that
  provides all the same information and functionality and that can be reached accessibly (§14.3).
  *Inference:* this is the standard's basis for an accessible alternative mode such as R-UI-25,
  provided that mode really offers all the same information and functionality.
- **Testing:** Annex C is normative and gives tests that are "sufficient but other testing
  approaches can be used if justified" (§14.1). The C.11.5.2.x tests are "Inspection" tests
  "using an appropriate accessibility inspection tool for platforms" (C.11.5.2.5 ff.). The whole
  document mentions a screen reader only once, as an example of assistive technology in a
  definition (§3.1).
- **Binds Spurwerk:** no. The standard is voluntary. Under a directive that binds an economic
  operator or a public body, a cited version gives a presumption of conformity.

### ISO 9241 parts (software accessibility and interaction)

All entries were read on committee.iso.org on 2026-12-08, because iso.org returned HTTP 403.

| Part | Current edition | Status | Source |
|---|---|---|---|
| 9241-171 Software accessibility | **2025**, ed. 2, published 2025-12-05; replaces 9241-171:2008 | Published. It "specifies requirements and gives guidelines" for accessible software; it complements 9241-11 and 9241-210 | [86308](https://committee.iso.org/standard/86308.html) |
| 9241-110 Interaction principles | 2020, ed. 2 | Confirmed 2025-10-30 (90.93); no revision | [75258](https://committee.iso.org/standard/75258.html) |
| 9241-112 Principles for the presentation of information | **2025**, ed. 2, published 2025-06-04; replaces 2017 | Published; also covers outputs such as printed documents and exported files | [87518](https://committee.iso.org/standard/87518.html) |
| 9241-11 Usability: definitions and concepts | 2018, ed. 2 | Confirmed 2023-10-30 | [63500](https://committee.iso.org/standard/63500.html) |
| 9241-20 An ergonomic approach to accessibility within the ISO 9241 series | 2021, ed. 2 | Published 2021-11-26; no revision shown. The 2008 "Accessibility guidelines for ICT equipment and services" is withdrawn | [80709](https://committee.iso.org/standard/80709.html) |
| 9241-210 Human-centred design for interactive systems | 2019, ed. 2 | Confirmed 2025-05-22 | [77520](https://committee.iso.org/standard/77520.html) |
| 9241-125 Guidance on visual presentation of information | 2017, ed. 1 | Confirmed 2022-12-20 | [64839](https://committee.iso.org/standard/64839.html) |
| 9241-161 Visual user-interface elements | **2025**, ed. 2, published 2025-12-10; replaces 2016 | Published | [85790](https://committee.iso.org/standard/85790.html) |

**Binds Spurwerk:** no. These are voluntary standards. EN 301 549 borrows its definitions of
"user interface" and "user interface element" from 9241-110 and 9241-171 (EN 301 549 V4.1.1 §3.1).

### European Accessibility Act, Directive (EU) 2019/882

EUR-Lex returned empty responses. The text was read from the copy of the Official Journal text on
legislation.gov.uk (as it stood on 31 January 2020) and identified through the Publications Office
record ([OP record](https://op.europa.eu/en/publication-detail/-/publication/6eb3ceb5-8905-11e9-9369-01aa75ed71a1/language-en):
Directive of 17 April 2019, OJ reference JOL_2019_151_R_0003; checked 2026-12-08).

- **Products (Art. 2(1)), placed on the market after 28 June 2025:**
  - consumer general-purpose computer hardware systems and their operating systems;
  - payment terminals and certain self-service terminals;
  - consumer terminal equipment with interactive computing capability for electronic
    communications or audiovisual media;
  - e-readers.

  ([Art. 2](https://www.legislation.gov.uk/eudr/2019/882/article/2), checked 2026-12-08)
- **Services (Art. 2(2)), provided to consumers after 28 June 2025:**
  - electronic communications services;
  - services giving access to audiovisual media;
  - elements of air, bus, rail and waterborne passenger transport;
  - consumer banking;
  - **e-books and dedicated software**;
  - **e-commerce services**.

  Art. 2(3) adds emergency communications to 112 (ibid.).
- **Definitions (Art. 3):**
  - "product" means "a substance, preparation, or good produced through a manufacturing process"
    (point 2);
  - "service" means a service as defined in Art. 4(1) of Directive 2006/123/EC (point 3), that is
    "any self-employed economic activity, normally provided for remuneration"
    ([2006/123 Art. 4](https://www.legislation.gov.uk/eudr/2006/123/article/4));
  - "making available on the market" means any supply of a product "on the Union market in the
    course of a commercial activity, whether in return for payment or free of charge" (point 15);
  - "placing on the market" means "the first making available of a product on the Union market"
    (point 16);
  - "economic operator" means "the manufacturer, the authorised representative, the importer, the
    distributor or the service provider" (point 21);
  - "microenterprise": fewer than 10 persons and annual turnover or balance sheet total of at most
    EUR 2 million (point 23);
  - "e-commerce services" are services provided at a distance to conclude a consumer contract
    (point 30);
  - "e-book and dedicated software" is a service providing digital files of a book, plus software
    dedicated to accessing them (point 41);
  - "operating system" (point 38).

  ([Art. 3](https://www.legislation.gov.uk/eudr/2019/882/article/3), checked 2026-12-08)
- **Microenterprise exemption (Art. 4(5)):** "Microenterprises providing services shall be exempt
  from complying with the accessibility requirements referred to in paragraph 3 …". There is no
  exemption for microenterprises dealing in products
  ([Art. 4](https://www.legislation.gov.uk/eudr/2019/882/article/4), checked 2026-12-08).
- **Dates:**
  - transposition by 28 June 2022, application from 28 June 2025 (Art. 31(1)–(2));
  - Art. 4(8) obligations may apply from 28 June 2027 at the latest (Art. 31(3));
  - transition for services until 28 June 2030; self-service terminals up to 20 years (Art. 32)

  ([Art. 31](https://www.legislation.gov.uk/eudr/2019/882/article/31),
  [Art. 32](https://www.legislation.gov.uk/eudr/2019/882/article/32), checked 2026-12-08).
- **Conformity assessment for products (Annex IV):** internal production control, technical
  documentation, CE marking and an EU declaration of conformity. No test method is prescribed
  ([Annex IV](https://www.legislation.gov.uk/eudr/2019/882/annex/IV), checked 2026-12-08).
- **Free software by a private individual.** Free supply alone does not take a product out of
  scope, because point 15 includes supply "free of charge". The supply must still be "in the
  course of a commercial activity". The Directive does not define that term, and the Commission's
  interpretation (the Blue Guide, OJ C 247, 2022) could not be reached. The question is moot for
  Spurwerk. A model-railway desktop application is not an operating system, terminal or e-reader,
  so it is not a listed product. It is not e-book software, an e-commerce service or any other
  listed service. Spurwerk also offers no economic activity normally provided for remuneration,
  so it does not meet the definition of "service" in the first place. Spurwerk would only come
  closer to the Act's scope if it added a paid online shop, a consumer contract concluded through
  the app, or e-book functions. A lawyer should confirm this reading before such a change.
- **Binds Spurwerk:** no.

### BFSG and BFSGV (German implementation)

- **BFSG**, "Gesetz zur Umsetzung der Richtlinie (EU) 2019/882 … (Barrierefreiheitsstärkungsgesetz)",
  dated 16 July 2021, BGBl. I S. 2970, "Zuletzt geändert durch Art. 32 G v. 6.5.2024 I Nr. 149".
  It entered into force on 28 June 2025; a few provisions did so on 23 July 2021
  ([gesetze-im-internet.de](https://www.gesetze-im-internet.de/bfsg/BJNR297010021.html),
  checked 2026-12-08).
  - § 1(2) lists the products and § 1(3) the services. They match the EAA, for example "E-Books
    und hierfür bestimmte Software" and "Dienstleistungen im elektronischen Geschäftsverkehr".
  - § 2 defines the terms:
    - No. 3 "Dienstleistung": a service under Art. 4(1) of Directive 2006/123/EC;
    - No. 9 "Bereitstellung auf dem Markt": "jede entgeltliche oder unentgeltliche Abgabe eines
      Produkts zum Vertrieb, zum Gebrauch oder zum Verbrauch auf dem Unionsmarkt im Rahmen einer
      Geschäftstätigkeit";
    - No. 10 "Inverkehrbringen": the first making available;
    - No. 15 "Wirtschaftsakteur": "ein Hersteller, Bevollmächtigter, Einführer, Händler oder
      Dienstleistungserbringer";
    - No. 17 "Kleinstunternehmen": fewer than ten employees, at most EUR 2 million.
  - § 3(3): "Absatz 1 gilt nicht für Kleinstunternehmen, die Dienstleistungen anbieten oder
    erbringen."
  - § 38 sets the transition: services until 27 June 2030; self-service terminals at most 15 years.

  (ibid.)
- **BFSGV**, "Verordnung über die Barrierefreiheitsanforderungen für Produkte und Dienstleistungen
  nach dem Barrierefreiheitsstärkungsgesetz", dated 15 June 2022, BGBl. I S. 928. It was last
  amended by "Art. 1 V v. 10.7.2026 I Nr. 205", promulgated on 15 July 2026
  ([gesetze-im-internet.de](https://www.gesetze-im-internet.de/bfsgv/BJNR092800022.html),
  [recht.bund.de](https://www.recht.bund.de/bgbl/1/2026/205/VO.html), checked 2026-12-08).
  - § 1 limits it to the BFSG's products and services.
  - § 3 refers to the state of the art; the Bundesfachstelle Barrierefreiheit publishes the list
    of relevant standards.
  - § 6 sets user-interface requirements for covered products.
  - § 4(2) No. 10 requires a description of the product's interface to assistive technology,
    including "eine Liste derjenigen Hilfsmittel …, die zusammen mit dem Produkt getestet wurden".
  - It does not name EN 301 549.
  - What the 2026 amendment changed was not reached.
- The Bundesfachstelle's FAQ (as of July 2025) points to harmonised standards and EN 301 549 for
  IT. It notes that the current version references WCAG 2.1 and that the updated version "wird auf
  die WCAG 2.2 verweisen". It also states that microenterprises placing products on the market are
  covered ([FAQ](https://www.bundesfachstelle-barrierefreiheit.de/DE/Barrierefreiheitsstaerkungsgesetz/FAQ/faq_node.html),
  checked 2026-12-08). This is an official interpretation aid, not law.
- **Binds Spurwerk:** no, for the same reasons as the EAA.

### Section 508 (United States)

- **Statute:** "When developing, procuring, maintaining, or using electronic and information
  technology, each Federal department or agency … shall ensure" accessibility (29 U.S.C.
  794d(a)(1)(A), US Code 2023 edition,
  [govinfo](https://www.govinfo.gov/content/pkg/USCODE-2023-title29/html/USCODE-2023-title29-chap16-subchapV-sec794d.htm),
  checked 2026-12-08).
- **Standards:** the Revised 508 Standards, 36 CFR 1194; final rule 18 January 2017
  (82 FR 5832), corrected 22 January 2018.
  - E101.1: compliance is "mandatory for Federal agencies subject to Section 508".
  - E201.1 covers ICT "procured, developed, maintained, or used by agencies".
  - E207.2 requires WCAG **2.0** Level A and AA for software. For non-web software it excludes
    2.4.1, 2.4.5, 3.2.3, 3.2.4 and Conformance Requirement 3.
  - Chapter 5 covers software:
    - 502 interoperability with assistive technology; 502.2.2 says software "shall not disrupt
      platform features that are defined in the platform documentation as accessibility features";
    - 503.2 says applications "shall permit user preferences from platform settings for color,
      contrast, font type, font size, … and focus cursor";
    - 504 covers authoring tools. 504.2.2 says tools exporting PDF 1.7 (ISO 32000-1) must also be
      able to export PDF/UA-1.
  - Chapter 6 covers support documentation and services.

  ([Access Board](https://www.access-board.gov/ict/), checked 2026-12-08)
- No rulemaking to move Section 508 to WCAG 2.1 or 2.2 was found. section508.gov was reviewed in
  July 2026 and states no screen-reader test duty
  ([section508.gov](https://www.section508.gov/develop/applicability-conformance/), checked
  2026-12-08).
- *Inference:* 504.2.2's precondition is export of PDF 1.7. Spurwerk plans PDF 2.0 with PDF/UA-2
  (ADR-0013), so that precondition may be false. A federal buyer would still assess the PDFs.
- **Binds Spurwerk:** no. It binds US federal agencies, which may ask vendors or projects for a
  conformance report.

### EU Web Accessibility Directive (EU) 2016/2102 and its German implementation (BITV 2.0, BGG § 12a)

- **WAD:** Member States ensure that the websites and mobile applications of **public sector
  bodies** are accessible (Art. 1).
  ([Art. 1](https://www.legislation.gov.uk/eudr/2016/2102/article/1),
  [Art. 3](https://www.legislation.gov.uk/eudr/2016/2102/article/3), checked 2026-12-08;
  copy as of 31 January 2020)
  - A "mobile application" is "application software designed and developed, by or on behalf of
    public sector bodies, for use by the general public on mobile devices" (Art. 3(2)).
  - Desktop software is not covered.
  - Its cited standard is EN 301 549 V3.2.1 (Implementing Decision (EU) 2018/2048 as amended by
    2021/1339, per the Commission page above).
- **BGG § 12a:** federal public bodies make their websites and mobile applications accessible,
  together with electronically supported administrative processes and "grafische
  Programmoberflächen". Accessibility must be considered "bereits bei der Planung, Entwicklung,
  Ausschreibung und Beschaffung" (Abs. 3)
  ([§ 12a BGG](https://www.gesetze-im-internet.de/bgg/__12a.html), checked 2026-12-08).
- **BITV 2.0** (12 September 2011, last amended by "Art. 1 V v. 24.10.2023 I Nr. 286"):
  - § 2(1) No. 4 covers graphical user interfaces that are integrated into the other covered
    offerings or "von den öffentlichen Stellen zur Nutzung bereitgestellt werden";
  - § 2a(6) includes "webbasierte und nicht webbasierte Anwendungen";
  - § 3(2) gives a presumption of conformity for harmonised standards cited in the OJ.

  ([BITV 2.0](https://www.gesetze-im-internet.de/bitv_2_0/BJNR184300011.html), checked 2026-12-08)
- **Binds Spurwerk:** no. A **federal public body** that provides Spurwerk to its staff or the
  public would have to meet BITV 2.0 for it. That obligation falls on the body, not the project.
  The laws of the Länder for their own public bodies were not researched.

### EU public procurement, Directive 2014/24/EU Art. 42(1)

- For procurement "intended for use by natural persons", technical specifications "shall … take
  into account accessibility criteria for persons with disabilities or design for all users".
  Where EU law sets mandatory accessibility requirements, specifications refer to them
  ([Art. 42](https://www.legislation.gov.uk/eudr/2014/24/article/42), checked 2026-12-08; copy as
  of 31 January 2020).
- **Binds Spurwerk:** no. It binds contracting authorities. Whether downloading a free app counts
  as procurement is outside this research.

### Other standards and laws found

- **ISO/IEC 30071-1:2019**, a code of practice for creating accessible ICT products and services,
  for organisations. Confirmed on 2024-09-17
  ([70913](https://committee.iso.org/standard/70913.html), checked 2026-12-08). Reference only.
- **EN 17161:2019**, "Design for All – Accessibility following a Design for All approach in
  products, goods and services – Extending the range of users": organisational requirements, no
  technical design specifications. The Commission lists the Design for All standards for updating
  under M/587. Read from the Commission's
  [standards page](https://commission.europa.eu/strategy-and-policy/policies/justice-and-fundamental-rights/disability/european-accessibility-standards_en)
  and the
  [AccessibleEU entry](https://accessible-eu-centre.ec.europa.eu/content-corner/digital-library/en-171612019-design-all-accessibility-following-design-all-approach-products-goods-and-services_en),
  checked 2026-12-08; the CEN catalogue page was not reached. Reference only.
- **ATAG 2.0**, W3C Recommendation of 24 September 2015, covers tools that produce **web**
  content ([W3C](https://www.w3.org/TR/ATAG20/), checked 2026-12-08). EN 301 549 §5.10.0 names it
  as further guidance. Reference only; Spurwerk does not produce web content.
- **US ADA:**
  - **Title II:** the DOJ's 2024 rule adopted WCAG 2.1 AA for the web content and mobile apps of
    state and local governments. An interim final rule, effective 2026-04-20, moved the compliance
    dates to **26 April 2027** (population of 50,000 or more) and **26 April 2028** (smaller
    entities and special districts). It states that the Title III regulations (28 CFR part 36)
    are not addressed ([DOJ IFR](https://www.ada.gov/assets/pdfs/2026-ifr.pdf), checked
    2026-12-08).
  - **Title III** binds "any person who owns, leases (or leases to), or operates a place of public
    accommodation" (42 U.S.C. 12182(a),
    [govinfo](https://www.govinfo.gov/content/pkg/USCODE-2023-title42/html/USCODE-2023-title42-chap126-subchapIII-sec12182.htm),
    checked 2026-12-08).
  - **Binds Spurwerk:** no regulation found that sets a software standard for the project.
- **UK:**
  - **Equality Act 2010 s. 29(1):** a person "concerned with the provision of a service to the
    public or a section of the public (for payment or not)" must not discriminate. Service
    providers have a duty to make reasonable adjustments (s. 29(7)). The section extends to
    England, Wales and Scotland ([s. 29](https://www.legislation.gov.uk/ukpga/2010/15/section/29),
    checked 2026-12-08). It sets no technical standard and no testing duty. Whether it reaches free
    software published from Germany needs a lawyer's reading.
  - **PSBAR 2018** (SI 2018/952) covers the websites and mobile applications of public sector
    bodies ([reg. 3](https://www.legislation.gov.uk/uksi/2018/952/regulation/3), checked
    2026-12-08). It does not bind the project.
- **Canada:** the Accessible Canada Act applies to federal government entities and to businesses
  "within the legislative authority of Parliament" (s. 7(1)); the Act is current to 2026-11-12
  ([Justice Laws](https://laws-lois.justice.gc.ca/eng/acts/A-0.6/page-1.html), checked
  2026-12-08). Accessibility Standards Canada publishes **CAN/ASC-EN 301 549:2024**, an identical
  adoption of EN 301 549:2021 (V3.2.1, WCAG 2.1)
  ([ASC](https://accessible.canada.ca/creating-accessibility-standards/summary-can-asc-en-301-5492024-accessibility-requirements-ict-products-and-services-en-301-5492021-idt),
  checked 2026-12-08). Does not bind the project.
- **Germany, BGG reform draft:** the government draft BT-Drs. 21/5140 of 1 April 2026 would add a
  new § 7(2) BGG.
  - An "Unternehmer, der der Öffentlichkeit zur Verfügung stehende bewegliche Güter anbietet …"
    must not discriminate in access to those goods.
  - Refusing reasonable accommodation would count as discrimination, but "für Unternehmer im Sinne
    des Absatzes 2 gelten alle baulichen Veränderungen sowie Änderungen an Gütern und
    Dienstleistungen als unverhältnismäßige und unbillige Belastung".
  - The explanatory memorandum includes software among "bewegliche Güter".

  ([Drucksache](https://dserver.bundestag.de/btd/21/051/2105140.pdf), checked 2026-12-08). The
  BMAS says the cabinet adopted it in February 2026 and sent it to the Bundestag
  ([BMAS](https://www.bmas.de/DE/Service/Gesetze-und-Gesetzesvorhaben/gesetz-zur-gleichstellung-behinderter-menschen.html),
  checked 2026-12-08). No enactment was found. Even if enacted, a private non-commercial maintainer
  is unlikely to be an "Unternehmer", and changes to goods are deemed disproportionate. A lawyer
  should confirm this if it becomes law.

### Manual screen-reader tests before a release (question 6)

- **EAA / BFSG:** Annex IV prescribes no test method. BFSGV § 4(2) No. 10 requires covered
  products to list the assistive technologies they were tested with. These laws do not bind
  Spurwerk (above).
- **EN 301 549 V4.1.1:** the Annex C tests are sufficient, not exclusive, and the tests for clause
  11.5 use "an appropriate accessibility inspection tool" (§14.1, C.11.5.2.5 ff.).
- **Section 508, WAD, BITV 2.0, ADA Title II:** no screen-reader test duty was found. These laws
  bind only public bodies in any case.
- **Result:** no law that applies, or could plausibly apply, to Spurwerk requires manual
  screen-reader tests before a release. Automated checks of the accessibility tree match the
  inspection approach of EN 301 549 Annex C.

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| `docs/plan/03-requirements.md` R-UI-24; `docs/adr/0012-*.md` Context and rule 3; `docs/open-points.md` O-36 | Default target: "clause 11 'Software' of EN 301 549"; ADR-0012 says EN 301 549 "has a clause 11 'Software'" | The current version is EN 301 549 **V4.1.1 (2026-09)**; clause 11 is titled **"Non-web software"** and aligned with WCAG 2.2 ([ETSI](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf)) | Name the version and title: "clause 11 'Non-web software' of EN 301 549 V4.1.1 (2026-09)"; in ADR-0012 add a dated note (ADR text proper stays) |
| Same places | The default names only clause 11 | Conformance means every applicable requirement: clause 5 (including **5.10 Authoring tools**, moved from 11.8), clause 10 for non-web documents (exported PDFs), clause 12.3 (§14.1) | Extend the default to "clauses 5, 10, 11 and 12 of EN 301 549 V4.1.1 as their preconditions apply", or state explicitly which are excluded |
| `docs/open-points.md` O-36 | "its current version is confirmed at ETSI in the research" | Confirmed: V4.1.1 published 2026-09-02, adopted 2026-08-24; no OJ citation under the EAA found; V3.2.1 remains cited under the WAD | Record the confirmed version and the citation status with the date checked |
| `docs/adr/0012-*.md` Context; O-36 | WCAG2ICT is "a W3C Group Note on applying WCAG 2 to non-web software" | The current Note is dated **11 December 2025**; it covers non-web documents and software for WCAG 2.0–2.2; "it is not possible to conform to WCAG2ICT" | Date the Note; word conformance claims as "WCAG 2.2 Level AA, interpreted per WCAG2ICT (W3C Group Note, 11 December 2025)", never "conforms to WCAG2ICT" |
| `docs/open-points.md` O-74 | Reconsidered "if the research of O-36 finds that a law which applies to the app requires these checks" | No law found applies to Spurwerk; none researched requires manual screen-reader tests | Record that the trigger did not fire; the deferral stands on its own reasons |
| `docs/plan/03-requirements.md` R-DOC-9 | A user-guide chapter "Accessibility" on the app's features and settings | EN 301 549 §12.3 also asks for "how to get support for accessibility features", reachable from the official documentation or web page | Add "and how to get support for accessibility features" to R-DOC-9 |
| `docs/adr/0012-*.md` rule 2 | Research covers "the ISO 9241 parts on interaction principles and software accessibility" (no editions) | ISO 9241-171 is now the **2025** edition ("Software accessibility", requirements and guidelines); 9241-112 and 9241-161 also have 2025 editions | No correction needed; cite these editions in `docs/design/` |
| `docs/adr/0012-*.md` rule 2 | EAA and German law are examined "whether they apply to this app" | They do not apply as long as Spurwerk is free, has no paid service or shop and no e-book function | Record the result and the conditions that would reopen it (O-36 decision text) |

## Not reached or uncertain

- **EUR-Lex** returned empty responses for every request (HTML, PDF, ELI). As a result:
  - the EAA, WAD, Directive 2006/123/EC and Directive 2014/24/EU were read from legislation.gov.uk
    copies of the OJ text as of 31 January 2020; amendments or corrigenda after that date were not
    checked;
  - the OJ could not be searched for a citation of EN 301 549 V4.1.1. The "not cited under the
    EAA" finding rests on the Commission's harmonised-standards pages, which list no EAA entry;
  - that Implementing Decision (EU) 2021/1339 names EN 301 549 **V3.2.1** rests on the ETSI
    foreword and the Bundesfachstelle FAQ, not on the Decision's text.
- **"Commercial activity"** under the EAA: the Commission's Blue Guide (OJ C 247, 2022) was not
  reached. The conclusion does not depend on it, because Spurwerk is not a listed product or
  service.
- **iso.org** returned HTTP 403. Edition data comes from the committee.iso.org pages of the same
  catalogue. The edition number of ISO/IEC DIS 40500 appeared inconsistently (1 and 3) across
  fetches, and which WCAG 2.2 text the DIS adopts was not established.
- **BFSGV amendment of 10 July 2026** (BGBl. 2026 I Nr. 205): its content was not reached. Only its
  title and dates were.
- **BGG reform (BT-Drs. 21/5140):** its status after the June 2026 hearing was not confirmed.
  dip.bundestag.de returned no content.
- **US sources:** uscode.house.gov returned 404, so govinfo's 2023 edition of the US Code was used.
  eCFR and federalregister.gov redirected to a bot check, which was not bypassed, so the DOJ
  interim final rule was read from ada.gov.
- **EN 301 549 V4.1.1** was read as text extracted from ETSI's PDF. The rewritten tables
  11.1–11.17 and Annex A.2.3 were not reviewed item by item.
- **Not researched:** the accessibility laws of the German Länder; national EAA transpositions
  other than Germany's; jurisdictions beyond the EU, Germany, the US, the UK and Canada (for
  example Australia and Japan).
- **Legal readings** (the UK Equality Act's reach, "Unternehmer" in the BGG draft, whether free
  downloads count as procurement) are flagged as needing a lawyer. This record states sources, not
  legal advice.

## Sources

All checked 2026-12-08.

- Web Content Accessibility Guidelines (WCAG) 2.2. W3C, Recommendation, 12 December 2024. https://www.w3.org/TR/WCAG22/ ; history https://www.w3.org/standards/history/WCAG22/
- Guidance on Applying WCAG 2 to Non-Web Information and Communications Technologies (WCAG2ICT). W3C AG WG, Group Note, 11 December 2025. https://www.w3.org/TR/wcag2ict-22/ ; history https://www.w3.org/standards/history/wcag2ict-22/
- WCAG 3.0 publication history. W3C, Working Draft, 10 September 2026. https://www.w3.org/standards/history/wcag-3.0/
- Authoring Tool Accessibility Guidelines (ATAG) 2.0. W3C, Recommendation, 24 September 2015. https://www.w3.org/TR/ATAG20/
- EN 301 549 V4.1.1 (2026-09), Accessibility requirements for ICT products and services. ETSI/CEN/CENELEC, published 2026-09-02. https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf ; version list https://www.etsi.org/deliver/etsi_en/301500_301599/301549/
- EN 301 549 V3.2.1 (2021-03). ETSI/CEN/CENELEC. https://www.etsi.org/deliver/etsi_en/301500_301599/301549/03.02.01_60/en_301549v030201p.pdf
- Harmonised standards; Accessibility – websites and mobile applications. European Commission (DG GROW), no date shown. https://single-market-economy.ec.europa.eu/single-market/goods/european-standards/harmonised-standards_en ; https://single-market-economy.ec.europa.eu/single-market/goods/european-standards/harmonised-standards/accessibility-websites-and-mobile-applications_en
- European accessibility standards. European Commission, no date shown. https://commission.europa.eu/strategy-and-policy/policies/justice-and-fundamental-rights/disability/european-accessibility-standards_en
- ISO/IEC 40500:2025 (ed. 2) and ISO/IEC DIS 40500 (ed. 3). ISO/IEC JTC 1. https://committee.iso.org/standard/91029.html ; https://committee.iso.org/standard/94018.html
- ISO 9241-171:2025; -110:2020; -112:2025; -11:2018; -20:2021; -210:2019; -125:2017; -161:2025. ISO/TC 159/SC 4. https://committee.iso.org/standard/86308.html ; /75258.html ; /87518.html ; /63500.html ; /80709.html ; /77520.html ; /64839.html ; /85790.html
- ISO/IEC 30071-1:2019. ISO/IEC JTC 1, confirmed 2024. https://committee.iso.org/standard/70913.html
- Directive (EU) 2019/882 (European Accessibility Act). Publications Office record https://op.europa.eu/en/publication-detail/-/publication/6eb3ceb5-8905-11e9-9369-01aa75ed71a1/language-en ; text (copy of OJ text as of 31 January 2020) https://www.legislation.gov.uk/eudr/2019/882/article/2 , /article/3 , /article/4 , /article/31 , /article/32 , /annex/IV
- Directive 2006/123/EC, Art. 4. Copy of OJ text. https://www.legislation.gov.uk/eudr/2006/123/article/4
- Directive (EU) 2016/2102 (Web Accessibility Directive), Arts. 1 and 3. Copy of OJ text. https://www.legislation.gov.uk/eudr/2016/2102/article/1 ; /article/3
- Directive 2014/24/EU, Art. 42. Copy of OJ text. https://www.legislation.gov.uk/eudr/2014/24/article/42
- Barrierefreiheitsstärkungsgesetz (BFSG), 16 July 2021, last amended 6 May 2024. Bundesamt für Justiz. https://www.gesetze-im-internet.de/bfsg/BJNR297010021.html
- Verordnung zum Barrierefreiheitsstärkungsgesetz (BFSGV), 15 June 2022, last amended 10 July 2026. Bundesamt für Justiz. https://www.gesetze-im-internet.de/bfsgv/BJNR092800022.html ; amendment record https://www.recht.bund.de/bgbl/1/2026/205/VO.html
- FAQ zum BFSG. Bundesfachstelle Barrierefreiheit, as of July 2025. https://www.bundesfachstelle-barrierefreiheit.de/DE/Barrierefreiheitsstaerkungsgesetz/FAQ/faq_node.html
- BITV 2.0, 12 September 2011, last amended 24 October 2023. https://www.gesetze-im-internet.de/bitv_2_0/BJNR184300011.html
- Behindertengleichstellungsgesetz § 12a. https://www.gesetze-im-internet.de/bgg/__12a.html
- Entwurf eines Gesetzes zur Änderung des Behindertengleichstellungsgesetzes, BT-Drs. 21/5140, 1 April 2026. Deutscher Bundestag. https://dserver.bundestag.de/btd/21/051/2105140.pdf ; BMAS status page https://www.bmas.de/DE/Service/Gesetze-und-Gesetzesvorhaben/gesetz-zur-gleichstellung-behinderter-menschen.html
- 29 U.S.C. 794d (Section 508). US Code, 2023 edition. https://www.govinfo.gov/content/pkg/USCODE-2023-title29/html/USCODE-2023-title29-chap16-subchapV-sec794d.htm
- Revised 508 Standards and 255 Guidelines (36 CFR 1194). U.S. Access Board, final rule 18 January 2017. https://www.access-board.gov/ict/
- Applicability & Conformance Requirements. GSA section508.gov, reviewed July 2026. https://www.section508.gov/develop/applicability-conformance/
- Extension of Compliance Dates … State and Local Government Entities (interim final rule, AG Order No. 6742-2026). US DOJ, effective 2026-04-20. https://www.ada.gov/assets/pdfs/2026-ifr.pdf
- 42 U.S.C. 12182 (ADA Title III). US Code, 2023 edition. https://www.govinfo.gov/content/pkg/USCODE-2023-title42/html/USCODE-2023-title42-chap126-subchapIII-sec12182.htm
- Equality Act 2010, s. 29. legislation.gov.uk. https://www.legislation.gov.uk/ukpga/2010/15/section/29
- Public Sector Bodies (Websites and Mobile Applications) (No. 2) Accessibility Regulations 2018, reg. 3. legislation.gov.uk. https://www.legislation.gov.uk/uksi/2018/952/regulation/3
- Accessible Canada Act (S.C. 2019, c. 10), current to 2026-11-12. Justice Laws. https://laws-lois.justice.gc.ca/eng/acts/A-0.6/page-1.html
- Summary of CAN/ASC-EN 301 549:2024. Accessibility Standards Canada. https://accessible.canada.ca/creating-accessibility-standards/summary-can-asc-en-301-5492024-accessibility-requirements-ict-products-and-services-en-301-5492021-idt
- EN 17161:2019 entry. AccessibleEU (European Commission). https://accessible-eu-centre.ec.europa.eu/content-corner/digital-library/en-171612019-design-all-accessibility-following-design-all-approach-products-goods-and-services_en
