# Specification terms and undocumented formats (O-21)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/19; kept on a research branch, never merged. Last reviewed: 2026-12-08.

This is not legal advice. It records what the sources say, read on 2026-12-08; every conclusion
of the researcher's own is marked "(inference)". @greluc decides whether counsel is needed.

## Question

"What do the published terms say for each protocol specification a backend needs (the notice of
the Z21 LAN protocol PDF, ESU ECoS, Märklin CAN for CS2 and CS3, BiDiB and its obligations,
LocoNet from independent sources only), and what does the law (the EU Software Directive
2009/24/EC, German UrhG §69e, database rights) allow for importing undocumented file formats (the
Z21 export, CS2 and CS3 locomotive lists, AnyRail, SCARM, WinTrack; TrainController, iTrain,
Rocrail and Win-Digipet projects)?"

## Answer

- **Z21 LAN:** Roco's own FAQ says no licence is needed to use the protocol. The z21.eu website
  terms allow downloads and "technical descriptions" only for private, non-commercial use, and
  need written consent for anything else. The PDF's own legal section was not read (PDF).
  Implementing is very likely free; copying or republishing the PDF is not (inference).
- **ESU ECoS:** ESU's FAQ (2011) calls the PC interface an open protocol for all software
  providers and private users. The description can only be downloaded by members of the free
  forum. The document's own terms are behind the login and were not reached.
- **Märklin CAN:** the CS2 CAN protocol 2.0 PDF is listed on the CS2 updates page. The HTML pages
  give no terms for it. The download area sits behind a licence agreement for the "MÄRKLIN CS
  Software", which bans reverse engineering unless the law allows it, for example for
  interoperability. The site disclaimer bans copying content without written approval. Märklin's
  pages show **no CS3 protocol document**.
- **BiDiB:** revision 1.30 (05.05.2026) §1.3 lets anyone implement it without licence fees under
  12 conditions. The plan lists only part of them (see "Differences from the plan").
- **LocoNet:** the Personal Edition is for private, non-commercial use only. Any distribution
  for a fee is banned, and having or using the document counts as accepting its terms. Digitrax
  claims trade secret, copyright, trademark and patents, and licenses commercial use. Its list of
  software licensees includes JMRI, an open-source project. Independent sources are thin:
  Traintastic's reverse-engineered code (GPL-2.0-or-later in the file checked) and the
  LoconetOverTcp transport description. JMRI and the MRRwA library are not independent: they use
  Digitrax material with permission that covers only those projects.
- **Law on undocumented formats:** a data-file format is not protected by software copyright
  (Directive Art. 1(2), UrhG §69a(2), CJEU C-406/10 para. 39). Para. 45 of the same judgment
  leaves open copyright in a format as a work of its own under Directive 2001/29/EC, where it is
  its author's own intellectual creation; whether any named format meets that test is for the
  legal review. Someone entitled to use a program
  may observe, study and test it, and a contract cannot take that away (Art. 5(3), 8; §69d(3),
  §69g(2)). Decompiling is allowed only under the strict conditions of Art. 6 and §69e, and
  ADR-0004 forbids it anyway. Reading a file the user made breaks no software copyright
  (inference).
- **Database right:** it protects a substantial investment and belongs to whoever made it
  (§87a). A user's own layout or locomotive list belongs to that user (inference). Built-in
  manufacturer data inside an export (a locomotive catalogue, product pictures) can be protected.
  The private-use exception does not cover electronic databases (§87c(1) no. 1), while a lawful
  user may always take insubstantial parts (§87e, Art. 8(1), 15). Import the user's own entries,
  not a manufacturer's built-in catalogue as a whole (inference).
- **Trade secrets:** observing or testing a product one lawfully holds is lawful, unless one is
  under a duty to limit getting the secret (GeschGehG §3(1) no. 2; Directive 2016/943 Art.
  3(1)(b)). A contributor who accepted the LocoNet Personal Edition terms may be under such a
  duty, which is why Traintastic keeps contributors under a Digitrax NDA out (inference).
- **Commercial tools:** none of AnyRail, SCARM, WinTrack, TrainController, iTrain, Rocrail or
  Win-Digipet documents its project format on the pages read. AnyRail's documented route is the
  OMRIF export ("free to use", schema v1.0). The AnyRail and iTrain terms read have no clause
  against analysing files. For the others no licence text was found, or the site was not
  reached.

| Protocol | Document, version | Published terms found | Effect (inference) | Still open |
|---|---|---|---|---|
| Z21 LAN | "Z21 LAN Protokoll V1.13" (DE and EN), 1.6 MB PDF on z21.eu | FAQ 5.12: "No licence is required to use it."; website terms (version 01/08/20) §3.3: content and downloads for private, non-commercial use only; other use needs written consent | Implementing is free; do not commit, republish or quote the PDF at length | The PDF's own legal section |
| ESU ECoS | Interface description, forum download (version unknown) | FAQ (04.11.2011): open protocol for all software providers and private users; free forum membership needed; website terms have no copyright or use clause | Implementing looks intended; the ECoS also answers `help()` over the network | The document's own terms (login) |
| Märklin CAN (CS2) | `cs2CAN-Protokoll-2_0.pdf`, 0.94 MB | Nothing protocol-specific on HTML pages; download area behind the "MÄRKLIN CS Software" licence (reverse engineering banned except where the law allows, interoperability named); site disclaimer: no copying without written approval | Implementing from the PDF is not forbidden by any text read; never copy the PDF | The PDF's notice; `LicA_Software_CS_Updates_english.pdf` |
| Märklin CS3 | No document found on Märklin's pages | — | A CS3 backend rests on the CS2 document plus observed behaviour, unless Märklin publishes more | Whether Märklin states that the CS3 speaks the CS2 protocol |
| BiDiB | Protocol revision 1.30, 05.05.2026, §1.3 | Licence-free with 12 conditions (Findings) | Compatible with open source; extra process steps beyond the plan's list | Whether the logo and ID duties apply to PC software; descriptive use of the name |
| LocoNet | Personal Edition (PDF, version not on the page) | Private non-commercial use only; any paid distribution banned; possession or use means acceptance; trade secret; commercial licence on request | Never a source (as planned); keep contributors bound by the Personal Edition or an NDA out of LocoNet code; a Digitrax licence is a second route | The PDF; whether Digitrax would license an open-source project like JMRI |

| Format | Documented by its owner (pages read) | Published terms on analysing or importing | Effect (inference) |
|---|---|---|---|
| Z21 app export | No; FAQ says the layout and the locomotive database are exported, no format given | None found | Undocumented; user data is the user's; built-in pictures may be Roco's |
| CS2 locomotive list (`lokomotive.cs2`) | No format description on Märklin's pages; the CAN PDF is said to cover the config-data transfer only in part (forum, unverified) | Märklin software licence allows interoperability where the law does | Undocumented |
| CS3 locomotive list | Nothing found | As above | Undocumented |
| AnyRail `.any` | No; OMRIF export documented, schema v1.0, "free to use" | Manual "Licensing": personal licence, not shared; nothing on analysis | Use OMRIF (R-IO-3); `.any` stays undocumented |
| SCARM | Not reached (HTTP 429) | Not reached | Open |
| WinTrack (V17.0 3D) | No; features list export to DXF, JPG, BMP, WMF only | No licence text on the site | Undocumented |
| TrainController | Not reached (site serves only its title) | Not reached | Open |
| iTrain (`.tcd`) | No format page | Terms (updated 2026-11-30): personal, non-transferable; pricing page: private use only, club or commercial use by agreement; nothing on analysis | Undocumented |
| Rocrail (`plan.xml`) | Wiki refused access (HTTP 403) | Not reached | Open |
| Win-Digipet (2025) | No format page | No licence text on the site | Undocumented |

## Findings

### Z21 LAN protocol

- The English manuals page lists "Z21 LAN Protokoll V1.13 (EN)", 1.6 MB, with no terms next to it
  ([z21.eu/en/downloads/manuals](https://www.z21.eu/en/downloads/manuals)); the German page lists
  "Z21 LAN Protokoll V1.13" in "Technische Downloads", also without terms
  ([z21.eu/de/downloads/anleitungen](https://www.z21.eu/de/downloads/anleitungen)).
- FAQ 5.12 asks whether the protocol is open source or needs a licence. The answer: the protocol
  has been available since the start of 2013 in the downloads area, and "No licence is required
  to use it." ([z21.eu FAQ](https://www.z21.eu/en/faq-support/faq)).
- The website terms of Modelleisenbahn GmbH (German "Fassung August 2020"; English "Version of
  01/08/20") cover every use of www.z21.eu. §3.3 reserves all rights in the content, naming
  photos, figures and technical descriptions. Content, downloads and copies are allowed only for
  private, non-commercial purposes, with copyright notices kept. Any other use, such as commercial
  copying or publication, needs prior written consent. Austrian law applies
  ([AGB](https://www.z21.eu/de/agb), [GTC](https://www.z21.eu/en/gtc)).
- A search-engine excerpt says the PDF opens with a section "Rechtliches, Haftungsausschluss".
  Not read, because it is in the PDF (see "Not reached or uncertain").
- (inference) The FAQ speaks about using the protocol and the website terms about the content.
  Read together: implementing needs no licence, but the PDF may not be put in the repository,
  shipped or quoted beyond short references. The PDF's own section may change this.

### ESU ECoS PC interface

- ESU FAQ entry of 04.11.2011: the PC interface serves firmware updates and PC control programs.
  It is an open protocol available to all interested software providers and private users. The
  description can only be downloaded by members of the ECoS support forum, which is free
  ([ESU FAQ, ECoS](https://www.esu.eu/en/support/faq/digital-systems/ecos-command-station/)).
- Registration is required for the forum
  ([forums overview](https://www.esu.eu/en/forum/forums-overview/)). The public download pages
  have no PC-interface entry ([downloads](https://www.esu.eu/en/downloads/),
  [software](https://www.esu.eu/en/downloads/software/)).
- ESU's terms of use cover registration, the forum, data and cookies. They say nothing about
  copyright, documents, permitted use or reverse engineering, and carry no date
  ([terms of use](https://www.esu.eu/en/unternehmen/information/terms-of-use/)).
- The GPL-3.0 project `ecos-help-generator` on GitHub builds HTML documentation by sending many
  `help(...)` commands to an ECoS.
  (inference) The device documents itself, so observed behaviour is a possible source; it needs
  real hardware and so @greluc's yes per action.
- JMRI's ECoS page names port 15471 and says nothing about how the documentation was obtained
  ([JMRI ECoS](https://www.jmri.org/help/en/html/hardware/ecos/index.shtml)).

### Märklin CAN (CS2 and CS3)

- The CS2 updates page lists `cs2CAN-Protokoll-2_0.pdf` (0.94 MB) next to firmware images and a
  licence PDF `LicA_Software_CS_Updates_english.pdf`
  ([CS2 updates](https://www.maerklin.de/de/service/downloads/cs2-updates)). The general download
  page has no protocol entry ([downloads](https://www.maerklin.de/de/service/downloads)).
- The download area is gated by a licence agreement. It covers the "MÄRKLIN CS Software" (PC or
  mobile control through the Central Station) and does not mention documents or protocols. §2.2
  bans reverse engineering, decompiling and disassembly. The bans do not apply where the law
  permits the act, and interoperability is given as an example. No date or version
  ([Lizenzvereinbarung](https://www.maerklin.de/de/service/downloads/lizenzvereinbarung)).
- The site disclaimer says all texts, images and other data are protected. Any reproduction, in
  whole or in part, needs written approval from Gebr. Märklin & Cie. GmbH
  ([disclaimer](https://www.maerklin.de/de/disclaimer); imprint
  [maerklin.de/de/impressum](https://www.maerklin.de/de/impressum)).
- The CS3 updates page (software 2.6.2 of 18.08.2026) lists manuals and help PDFs, but no
  protocol document, and makes no statement that the CS3 uses the CS2 protocol
  ([CS3 updates](https://www.maerklin.de/de/service/downloads/cs3-updates);
  [technical documents](https://www.maerklin.de/de/service/anleitungen-ersatzteile/technische-dokumente)).
- JMRI's Märklin code cites the same PDF URL
  ([JMRI MarklinConstants](https://www.jmri.org/JavaDoc/doc/jmri/jmrix/marklin/MarklinConstants.html),
  seen in a search result). Forum users report that the config-data commands (0x20, 0x21), which
  carry the locomotive list, are not fully documented
  ([marklin-users.net](https://www.marklin-users.net/forum/posts/t44121-The-Hash-field-in-the-CAN-bus-protocol),
  secondary).

### BiDiB

Protocol document, revision 1.30 of 05.05.2026, §1.3 "Rechtliches, Lizenz". The German text is
the binding one; the English page has the same revision
([German](https://bidib.org/protokoll/bidib_general.html),
[English](https://bidib.org/protokoll/bidib_general_e.html)). BiDiB may be implemented without
licence fees on the PC and the hardware side, under these conditions:

1. Inform the working group before any publication **or first planned implementation** in a new
   product; this is kept confidential until the product is published.
2. Implement the described functions completely unless marked optional, and state the supported
   features and classes. PC programs may leave functions out, but what they implement must
   follow the specification.
3. Publish manufacturer and product IDs on bidib.org, with a short description, the supported
   classes and a link to the product documentation.
4. Agree every protocol extension with the working group in advance, and disclose it in the
   protocol and the reference implementation.
5. Disclose the encoding of data sent over BiDiB and keep it freely usable; exceptions only in
   justified cases such as firmware updates.
6. Refer to bidib.org as the original source in the product brochure or data sheet **and** in the
   manual.
7. Publishing the document elsewhere, even in part, needs prior written consent and a reference
   to bidib.org.
8. Mark devices using BiDiB with the logo. The logo **and the term BiDiB** may be used only with
   the working group's prior explicit consent.
9. Provide devices and software free of charge for compatibility checks on request.
10. Test interoperability with due care; fix an incompatibility within two months, or for pure
    software by the next release, or the licence for that product may be revoked.
11. Investigate incompatibilities together first; if no agreement is reached, the working group
    decides.
12. Deliberate violations revoke the licence for all of the licensee's products.

The home page carries a copyright notice of www.bidib.org naming its working-group authors
([bidib.org](https://www.bidib.org/)). (inference) The duties are process work, compatible with
GPL-3.0-or-later. Duty 7 limits quoting the specification in `docs/`, and duty 8 needs consent
before the product names "BiDiB" in its UI or documents.

### LocoNet

- Digitrax's LocoNet page gives the Personal Edition's terms. The information is for Digitrax
  users' personal use and experimentation, and only for non-commercial private use. Distributing
  products that incorporate it is banned if any fee is charged. LocoNet is trade-secret property
  of Digitrax, no rights for commercial use are granted, and having or using the document counts
  as accepting these terms. No date on the page
  ([digitrax.com/support/loconet/home](https://www.digitrax.com/support/loconet/home/)).
- Digitrax's legal page calls LocoNet trade-secret technology and copyrighted property, lists it
  as a mark of Digitrax, and says Digitrax licenses commercial use non-exclusively. It names US
  patents 6,275,739, 6,367,742 and 6,533,224 and German/European patents for products attached to
  LocoNet ([digitrax.com/legal](https://digitrax.com/legal)).
- The licensee page lists hardware licensees, among them Uhlenbrock and "Modelleisenbahn Munchen
  GmbH". Its software licensees include Win-Digipet, iTrain and JMRI, described as open source
  ([LocoNet licensees](https://www.digitrax.com/support/loconet/loconet-licensees/)).
- **Not independent:** JMRI's `LnConstants` says most of its comment blocks quote the opcode
  summary of the Personal Edition. It says some message formats are Digitrax's, used with a
  permission that covers JMRI only
  ([JMRI LnConstants](https://www.jmri.org/JavaDoc/doc/jmri/jmrix/loconet/LnConstants.html)). The
  MRRwA LocoNet library says the same for message formats of Digitrax and Uhlenbrock
  ([mrrwa/LocoNet](https://github.com/mrrwa/LocoNet)).
- **Independent:** Traintastic's README says its LocoNet implementation is based on reverse
  engineering and publicly observable behaviour and uses no confidential Digitrax documentation.
  Contributors under a Digitrax NDA may not touch the LocoNet parts
  ([traintastic/traintastic](https://github.com/traintastic/traintastic)). The header of
  `server/src/hardware/protocol/loconet/messages.hpp` says GPL version 2 "or (at your option) any
  later version", with a copyright notice of its author for 2019–2024
  ([messages.hpp](https://github.com/traintastic/traintastic/blob/master/server/src/hardware/protocol/loconet/messages.hpp)).
- **Independent, transport only:** the LoconetOverTcp protocol (draft version 2; versions 0 of
  2002, 1 of 2002, 2 of 2015; written by an individual) defines line-based ASCII framing over TCP. It
  does not describe LocoNet opcodes, states no licence or terms, and does not mention Digitrax
  ([LoconetOverTcp](https://loconetovertcp.sourceforge.net/Protocol/LoconetOverTcp.html)).
- (inference) LocoNet knowledge without the Personal Edition can come from our own captures of
  traffic (passive, with @greluc's yes per capture), Traintastic's code after a register row in
  06 §7, and LoconetOverTcp for the transport. Contributors who have read or hold the Personal
  Edition stay out of that code, as Traintastic does. A Digitrax licence, like JMRI's, would be
  an alternative to ask about.

### The law

- **Directive 2009/24/EC** (23 April 2009), text as adopted on legislation.gov.uk:
  - Art. 1(2): protection covers the expression of a program. Ideas and principles behind any
    element, including those behind its interfaces, are not protected.
  - Art. 5(3): a person entitled to use a copy may, without authorisation, observe, study or test
    how the program works, to find the ideas and principles behind it, while loading, running or
    storing it as entitled.
  - Art. 6(1): reproducing and translating code is allowed only where indispensable for
    interoperability of an independently created program. Conditions: done by a licensee or
    another entitled person, the information not already readily available, and limited to the
    parts needed.
  - Art. 6(2): information gained this way may not serve other goals, be given to others unless
    needed for interoperability, or be used for a program substantially similar in expression.
  - Art. 8: the Directive leaves patents, trade marks, unfair competition, trade secrets and
    contract law untouched, and contract terms contrary to Art. 6 or 5(2) and (3) are null and
    void.
  - Recital 11: logic, algorithms and programming languages are ideas and principles; recital 15
    deals with reproduction and translation for interoperability.

  Sources: [body](https://www.legislation.gov.uk/eudr/2009/24/body/adopted) and
  [recitals](https://www.legislation.gov.uk/eudr/2009/24/introduction/adopted). EUR-Lex again
  served no content, so the in-force status was not checked.
- **UrhG** (gesetze-im-internet.de, no version date shown on the pages):
  - [§69a(2)](https://www.gesetze-im-internet.de/urhg/__69a.html): ideas and principles,
    including those behind interfaces, are not protected.
  - [§69d(3)](https://www.gesetze-im-internet.de/urhg/__69d.html): observing, studying and testing
    as in Art. 5(3). §69d now has seven paragraphs (4: text and data mining; 5: teaching).
  - [§69e](https://www.gesetze-im-internet.de/urhg/__69e.html): decompiling under the same three
    conditions and three limits as Art. 6.
  - [§69g](https://www.gesetze-im-internet.de/urhg/__69g.html): trade secrets, unfair competition
    and contracts stay untouched (para. 1); contract terms contrary to §69d(2), (3), (5), (7) or
    §69e are void (para. 2).
- **CJEU C-406/10, SAS Institute v WPL** (Grand Chamber, 2 May 2012, EU:C:2012:259,
  [WIPO Lex](https://www.wipo.int/wipolex/en/judgments/details/1728)). Para. 39, as quoted by the
  Court of Appeal: neither the functionality of a program nor the programming language and the
  format of data files are a form of its expression. Para. 61: no infringement where a lawful
  acquirer only studied, observed and tested the program to reproduce its functionality. Para. 45:
  para. 39 does not rule out that the language and the format of the data files are protected
  as works under the Information Society Directive (2001/29/EC) if they are their author's own
  intellectual creation
  ([EWCA Civ 1482](https://caselaw.nationalarchives.gov.uk/ewca/civ/2013/1482), paras. 47 and
  50, checked again 2026-12-08). The CJEU text itself was not reached.
- **CJEU C-13/20, Top System** (6 October 2021): commentary says a lawful acquirer may decompile
  to correct errors under Art. 5(1), and that Art. 6 is not the only basis for decompiling
  ([CMS](https://cms.law/en/gbr/legal-updates/decompilation-defences-and-copyright-cjeu-top-system-decision),
  secondary; judgment not reached). Not relevant while ADR-0004 forbids decompiling (inference).
- **Database right, Directive 96/9/EC** (11 March 1996): Art. 7(1) gives the maker a right where
  obtaining, verifying or presenting the contents took a substantial investment. Art. 7(5)
  covers repeated, systematic taking of insubstantial parts. Art. 8(1) lets a lawful user take
  insubstantial parts, and Art. 15 voids contract terms against that. Art. 1(3) excludes the
  programs used to make or run a database
  ([body](https://www.legislation.gov.uk/eudr/1996/9/body/adopted)).
- **UrhG §§87a–87e:**
  - [§87a](https://www.gesetze-im-internet.de/urhg/__87a.html): database definition; the maker is
    whoever made the investment.
  - [§87b](https://www.gesetze-im-internet.de/urhg/__87b.html): exclusive right over the whole or
    a substantial part, and over repeated, systematic taking of insubstantial parts.
  - [§87c(1)](https://www.gesetze-im-internet.de/urhg/__87c.html): private use does **not**
    cover databases whose elements are accessible electronically; research, teaching and text
    and data mining are allowed.
  - [§87d](https://www.gesetze-im-internet.de/urhg/__87d.html): 15 years from publication.
  - [§87e](https://www.gesetze-im-internet.de/urhg/__87e.html): contract terms barring a lawful
    user from insubstantial parts are void.
- **Trade secrets:** [GeschGehG §3(1) no. 2](https://www.gesetze-im-internet.de/geschgehg/__3.html)
  and [Directive 2016/943 Art. 3(1)(a), (b)](https://www.legislation.gov.uk/eudr/2016/943/article/3/adopted):
  independent discovery is lawful, and so is observing, studying, taking apart or testing a
  product that is public or lawfully held, by someone free of a duty to limit getting the secret.
- (inference) For an undocumented file: the format is free under software copyright (subject to
  para. 45 of C-406/10 above), and studying sample
  files a licensed copy writes is covered by Art. 5(3) and §69d(3). The file's content belongs to
  whoever created it, so the user's own entries are the user's. Content the vendor supplied
  (catalogues, pictures) may carry copyright or the database right. EULA terms bind those who
  accepted them; for the person entitled to use the program, a clause against Art. 5(3) acts is
  void.

### Commercial tools and command-station exports

- **Z21 app export:** FAQ 1.4 and 1.5 say an export contains the layout and the locomotive
  database, moved by SD card, share sheet or e-mail. FAQ 3.2 says the locomotive records of the
  multiMAUS and the app are not compatible. No format is given
  ([z21.eu FAQ](https://www.z21.eu/en/faq-support/faq)). TrainDatabase (GPL-3.0 per 02 §4)
  imports it (its GitHub repository, seen in a search result).
- **CS2/CS3 locomotive lists:** no format description on Märklin's pages (Märklin section
  above).
- **AnyRail:** developer DRail Software. The FAQ and the manual's "Licensing" page say the
  licence is personal and may not be shared, and say nothing on reverse engineering or file
  analysis ([FAQ](https://www.anyrail.com/faq),
  [Licensing](https://www.anyrail.com/AR7Docs/en/licensing/)). The manual describes the OMRIF
  export ([OMRIF export](https://www.anyrail.com/AR7Docs/en/generatinganomriffile/)). omrif.com:
  schema v1.0 (JSON Schema 2020-12), "OMRIF is free to use", no named licence, AnyRail exports it
  ([omrif.com](https://www.omrif.com)).
- **SCARM:** scarm.info answered HTTP 429 twice. Search results show only licence-key and
  free-version pages ([scarm.info](https://www.scarm.info/)).
- **WinTrack:** V17.0 3D by "ibs". Export to DXF, JPG, BMP, WMF; no import, no format and no
  licence text ([features](https://www.wintrack.de/features.html),
  [home](https://www.wintrack.de/)).
- **TrainController:** freiwald.com redirects to freiwaldsoftware.de, which served only the
  title "Railroad & Co." ([freiwaldsoftware.de](https://freiwaldsoftware.de/)).
- **iTrain:** the pricing page says a licence is personal, for private use only and not
  transferable; club or commercial use is by agreement
  ([pricing](https://berros.eu/en/itrain/pricing.php)). The terms page (updated 2026-11-30) says
  nothing on reverse engineering or files ([conditions](https://berros.eu/en/itrain/conditions.php)).
  Manuals are PDFs, not read. iTrain is a LocoNet software licensee (above).
- **Rocrail:** rocrail.net redirects to rocrail-wiki.net, which answered HTTP 403
  ([rocrail.net](https://rocrail.net/)). RailEssentials imports a user-selected `plan.xml` (its
  GitHub wiki page "Import RocRail plan.xml", seen in a search result).
- **Win-Digipet:** current edition 2025 (Premium, Small). No licence text and no format pages on
  the site ([home](https://www.windigipet.de/wiki/index.php),
  [Bestellen](https://www.windigipet.de/wiki/index.php?title=Bestellen)).

## Differences from the plan

1. **06 §3, row "Roco Z21 LAN protocol", and 02 §5, row "Z21 LAN"** say "no stated terms".
   Sources: FAQ 5.12 says no licence is needed, while the z21.eu website terms §3.3 limit
   downloads and technical descriptions to private, non-commercial use and need written consent
   for anything else. The PDF's own section is still unread, so the M5 check in 05 is open.
2. **06 §3, row "ESU ECoS PC interface", and 02 §5** say "terms unknown". Sources: ESU's FAQ
   (04.11.2011) calls it an open protocol for all software providers and private users. The
   document's own terms remain unread (login).
3. **06 §3, row "Märklin CS2 CAN protocol"; 02 §5, row "Märklin CAN (CS2/CS3)"; 03 R-HW-8.**
   They treat CS2 and CS3 as covered by one published PDF. Sources: Märklin publishes a CS2
   document only, on a download page behind a software licence with an interoperability
   carve-out, and a disclaimer banning copies. No CS3 document or statement was found, so a CS3
   backend has no published specification.
4. **06 §3, row "BiDiB", and 02 §5** list the obligations as "inform the working group before
   publishing, disclose the implementation, coordinate extensions, test interoperability, fix
   incompatibilities within two months, logo only with permission". Sources (rev. 1.30): inform
   before publication **or the first planned implementation**. Disclosure covers extensions and
   the encoding of transmitted data, not the whole implementation. Missing from the plan: complete
   implementation of described functions, IDs on bidib.org, a reference to bidib.org in data
   sheet and manual, consent to publish any part of the document, logo marking, consent for the
   **term "BiDiB"** itself, free provision for compatibility checks, and revocation for all
   products. R-HW-7 and 05 M8 ("after its process") are affected.
5. **06 §3, row "LocoNet Personal Edition"** matches the source but leaves out four points.
   (a) Having or using the document counts as accepting its terms, which matters for
   contributors. (b) Distribution for any fee is banned. (c) Digitrax names patents (06 §1 calls
   patents "rarely relevant"). (d) JMRI, an open-source project, is a Digitrax software licensee,
   a route 06 does not consider.
6. **06 §3, LocoNet row, and 02 §5** offer "reach LocoNet through JMRI or a Z21 gateway".
   (inference) The Z21 tunnels LocoNet messages; reading them still needs LocoNet message
   knowledge, so the Z21 route does not avoid the independent-sources question. What the Z21 PDF
   documents about LocoNet content is unread.
7. **06 §2, row "Traintastic"** says GPL-2.0 "'only' or 'or later' unverified". Source: the
   LocoNet `messages.hpp` header says GPL-2.0-or-later. Only that file was checked.
8. **06 §1, table row "Data"** says the licence choice does not matter "for importing the
   user's own copy at run time". (inference) True for the licence choice, but incomplete on
   legality: §87b covers reproducing a substantial part, and §87c(1) no. 1 excludes electronic
   databases from private use. Importing a whole proprietary catalogue (for example one built
   into a command station) needs a licence or another exception. Only insubstantial parts are
   guaranteed (§87e). Data under an open licence, such as XTrackCAD's, is not affected.
9. **06 §1, "Legal sources"** says the current EU text and the judgment are unverified. Still
   true: EUR-Lex and CURIA served nothing. New: Art. 5, 6 and 8 and the recitals were read on
   legislation.gov.uk, and para. 39 of C-406/10 was confirmed through the Court of Appeal's
   quote.
10. **06 §2, row "AnyRail"** ("no EULA on its website"): the manual's "Licensing" page gives a
    personal, non-shareable licence and no clause on analysis. The row is consistent but can name
    that page.
11. **06 §2, row "Commercial tools"** groups iTrain under "proprietary" without terms. Sources:
    iTrain's terms (2026-11-30) and pricing page give a personal, private-use licence, with no
    clause against analysing files.
12. **03 R-IO-8 and R-IO-11, 02 §4 ("Undocumented"):** consistent. No owner documents any of the
    named formats on the pages read; only AnyRail offers a documented export (OMRIF, R-IO-3).

## Not reached or uncertain

PDFs (not fetched; to read later with @greluc's permission):

- Z21 LAN protocol V1.13, German:
  `https://www.z21.eu/media/Kwc_Basic_DownloadTag_Component/47-1652-959-downloadTag/default/69bad87e/1783594010/z21-lan-protokoll.pdf`.
  Answers what "Rechtliches, Haftungsausschluss" says, and what the protocol documents about
  tunnelled LocoNet.
- Z21 LAN protocol V1.13, English:
  `https://www.z21.eu/media/Kwc_Basic_DownloadTag_Component/root-en-main_47-1652-959-downloadTag-download/default/d559b9cf/1783594010/z21-lan-protokoll-en.pdf`.
  The path is relative on the z21.eu page; the timestamp segment changes over time.
- Märklin CS2 CAN protocol 2.0:
  `http://streaming.maerklin.de/public-media/cs2/cs2CAN-Protokoll-2_0.pdf`. Answers its own
  notice, version and date, and whether it covers the locomotive list and the CS3.
- Märklin licence PDF:
  `http://streaming.maerklin.de/public-media/cs2/LicA_Software_CS_Updates_english.pdf`. Answers
  whether it covers documents.
- Märklin CS3 help PDF on operation with a PC, under `/fileadmin/media/service/cs3/CS3_Hilfe/` on
  maerklin.de (exact file name not captured).
- Digitrax LocoNet Personal Edition:
  `https://www.digitrax.com/support/loconet/loconetpersonaledition.pdf`. Answers the version and
  the full terms; reading it may itself count as accepting them (Digitrax page), so @greluc should
  decide who reads it.
- C-406/10 full text (WIPO Lex):
  `https://wipolex-resources-eu-central-1-358922420655.s3.amazonaws.com/edocs/lexdocs/judgments/en/eu/eu061-jen.pdf`.

Behind a login, refused or empty:

- The ESU ECoS interface description: free forum login, URL unknown; not registered.
- EUR-Lex (Directive 2009/24/EC in-force status, C-406/10, C-13/20) and CURIA (redirects to
  infocuria, empty) served no content. BAILII answered HTTP 403.
- scarm.info (HTTP 429 twice), freiwaldsoftware.de (title only), rocrail-wiki.net (HTTP 403).

Uncertain or not researched:

- CJEU database-right case law (for example on "substantial investment" and on extraction) was
  not read. Neither the statutes nor the pages read name a judgment.
- Whether the Data Act (Regulation (EU) 2023/2854), which has a provision on the database right
  for data from connected products, applies to command-station exports. A lead for the legal
  review only, from no source read here.
- Whether a format a vendor encrypts or obfuscates brings in the rules on technical protection
  measures (§95a UrhG and following). Not researched.
- Whether the BiDiB consent for "the term BiDiB" reaches descriptive use in a UI ("connects to
  BiDiB"); trademark law not researched.
- Whether the Digitrax patents listed are still in force. Not checked.
- That the CS3 speaks the CS2 CAN protocol: no Märklin source found.
- 02 §6 says TrainController ends; Freiwald's site was not reached, so not re-checked.
- ESU's FAQ dates from 2011; whether ESU still offers the description on the same terms is
  unknown.

## Addendum 2026-12-08: the Z21 protocol PDF read

With @greluc's yes, the German Z21 LAN protocol PDF (document version 1.13 of 6 November 2023,
78 pages) was downloaded and read on 2026-12-08. It is not kept and not committed. The Märklin
PDFs were not downloaded, because the download area asks to accept Märklin's licence agreement
first; the LocoNet Personal Edition was left out, as above.

- **"Rechtliches, Haftungsausschluss".** Modelleisenbahn GmbH disclaims every liability for the
  content and for damage from using or not using the information, gives no warranty of
  currency, correctness or completeness, and may change the information without notice. The
  copyright in the information it created stays with it. Reproducing the information or using
  it in other electronic or printed publications is not permitted without express consent.
  The section names trademarks of third parties; LocoNet is named as a registered trademark of
  Digitrax.
- **No licence.** The document states no licence and says nothing about implementing the
  protocol, about programs or about interoperability.
- **Tunnelled LocoNet.** The LocoNet messages pass the Z21 raw; the document does not describe
  the LocoNet protocol and refers to Digitrax for it, pointing to the LocoNet specification and
  its Personal Edition "zu Lernzwecken" (for learning).

What follows from it (inference):

- The document's clause and the FAQ fit together when an implementation is not a "publication":
  the FAQ needs no licence to use the protocol, and the clause stops reproducing the document
  or carrying its information into other publications. Whether a program, its source code or
  its documentation counts as such a publication is the question left for the legal review
  (O-21). Until then the PDF is never committed or republished, and Spurwerk's own documents
  describe the protocol in their own words, without its tables.
- A Z21 backend that offers LocoNet through the tunnel needs LocoNet knowledge, which the Z21
  document does not give; the LocoNet route of 06 §3 (independent sources only) applies to it.

## Sources

All read on 2026-12-08.

- https://www.z21.eu/en/downloads/manuals — Z21 LAN protocol V1.13 (EN) listing, no terms.
- https://www.z21.eu/de/downloads/anleitungen — German V1.13 listing and link, no terms.
- https://www.z21.eu/en/faq-support/faq — FAQ 5.12 (no licence), 1.4, 1.5, 3.2 (export); no date.
- https://www.z21.eu/de/agb and https://www.z21.eu/en/gtc — website terms §3.3; Fassung August 2020 / version 01/08/20.
- https://www.z21.eu/media/Kwc_Basic_DownloadTag_Component/47-1652-959-downloadTag/default/69bad87e/1783594010/z21-lan-protokoll.pdf — Z21 LAN Protokoll, document version 1.13 of 6 November 2023 (read for the addendum).
- https://www.esu.eu/en/support/faq/digital-systems/ecos-command-station/ — PC interface FAQ, entry of 04.11.2011.
- https://www.esu.eu/en/unternehmen/information/terms-of-use/ — ESU terms of use, undated.
- https://www.esu.eu/en/forum/forums-overview/ , https://www.esu.eu/en/downloads/ , https://www.esu.eu/en/downloads/software/ — registration, no public interface download.
- https://www.jmri.org/help/en/html/hardware/ecos/index.shtml — ECoS port 15471.
- https://www.maerklin.de/de/service/downloads/cs2-updates — CS2 CAN protocol 2.0 PDF listing.
- https://www.maerklin.de/de/service/downloads/cs3-updates — CS3 software 2.6.2 (18.08.2026), no protocol document.
- https://www.maerklin.de/de/service/downloads and https://www.maerklin.de/de/service/anleitungen-ersatzteile/technische-dokumente — no protocol entry.
- https://www.maerklin.de/de/service/downloads/lizenzvereinbarung — licence for the MÄRKLIN CS Software, §2.2; undated.
- https://www.maerklin.de/de/disclaimer and https://www.maerklin.de/de/impressum — copyright notice, reproduction only with written approval.
- https://bidib.org/protokoll/bidib_general.html and https://bidib.org/protokoll/bidib_general_e.html — §1.3 licence, revision 1.30 of 05.05.2026.
- https://www.bidib.org/ and https://www.bidib.org/protokoll/intro.html — copyright line, no separate licence page.
- https://www.digitrax.com/support/loconet/home/ — Personal Edition terms; undated.
- https://digitrax.com/legal — trade secret, copyright, marks, patents, commercial licensing.
- https://www.digitrax.com/support/loconet/loconet-licensees/ — hardware and software licensees.
- https://www.jmri.org/JavaDoc/doc/jmri/jmrix/loconet/LnConstants.html — origin of JMRI's LocoNet comments, Digitrax permission.
- https://github.com/mrrwa/LocoNet — MRRwA notice on Digitrax and Uhlenbrock message formats.
- https://github.com/traintastic/traintastic — README legal notes on LocoNet.
- https://github.com/traintastic/traintastic/blob/master/server/src/hardware/protocol/loconet/messages.hpp — GPL-2.0-or-later header.
- https://loconetovertcp.sourceforge.net/Protocol/LoconetOverTcp.html — LoconetOverTcp draft version 2.
- https://www.legislation.gov.uk/eudr/2009/24/body/adopted and https://www.legislation.gov.uk/eudr/2009/24/introduction/adopted — Directive 2009/24/EC as adopted, 23 April 2009.
- https://www.legislation.gov.uk/eudr/1996/9/body/adopted — Directive 96/9/EC as adopted, 11 March 1996.
- https://www.legislation.gov.uk/eudr/2016/943/article/3/adopted — Directive (EU) 2016/943 Art. 3.
- https://www.gesetze-im-internet.de/urhg/__69a.html , __69d.html , __69e.html , __69g.html — UrhG software provisions.
- https://www.gesetze-im-internet.de/urhg/__87a.html , __87b.html , __87c.html , __87d.html , __87e.html — UrhG database right.
- https://www.gesetze-im-internet.de/geschgehg/__3.html — GeschGehG §3.
- https://www.wipo.int/wipolex/en/judgments/details/1728 — C-406/10 record (date, EU:C:2012:259).
- https://caselaw.nationalarchives.gov.uk/ewca/civ/2013/1482 — [2013] EWCA Civ 1482, quoting C-406/10 paras. 39, 45, 61, 66–69.
- https://cms.law/en/gbr/legal-updates/decompilation-defences-and-copyright-cjeu-top-system-decision — secondary summary of C-13/20.
- https://www.anyrail.com/faq , https://www.anyrail.com/AR7Docs/en/licensing/ , https://www.anyrail.com/AR7Docs/en/generatinganomriffile/ — AnyRail licence and OMRIF export.
- https://www.omrif.com — OMRIF schema v1.0, "free to use".
- https://www.wintrack.de/ and https://www.wintrack.de/features.html — WinTrack V17.0 3D, exports.
- https://berros.eu/en/itrain/pricing.php and https://berros.eu/en/itrain/conditions.php — iTrain licence (updated 2026-11-30).
- https://www.windigipet.de/wiki/index.php and https://www.windigipet.de/wiki/index.php?title=Bestellen — Win-Digipet 2025.
- https://freiwaldsoftware.de/ , https://rocrail.net/ (to rocrail-wiki.net), https://www.scarm.info/ — not reached (title only, 403, 429).
