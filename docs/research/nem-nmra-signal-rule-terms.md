# Terms of NEM, NMRA and German signal rules as rule sources (O-72)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/21; kept on a research branch, never merged. Last reviewed: 2026-12-08.

This is not legal advice. It records what the sources say on 2026-12-08; every conclusion of
the researcher's own is marked "(inference)". @greluc decides whether counsel is needed.

## Question

"Under which terms may Spurwerk use the NEM standards (MOROP), the NMRA standards and recommended
practices, and the German railway signal rules (for example DB Ril 301 and the ESO) as the basis
of its rule tables and signal-system data, beyond NMRA DCC and NEM 680/681, which 06 §3 already
covers?"

## Answer

- **No publisher grants a licence for encoding its values or rules in software, and none of the
  pages read forbids it.** Every restriction found concerns reproducing the documents or the
  website content (text, figures), not using the facts, values and rules they state.
- **ESO:** a federal regulation (Verordnung) and therefore without copyright under § 5(1) UrhG;
  its text and signal definitions may be used and even copied (inference). It defines Hp, Vr, Sh
  and Zs (and more), but **not Ks, and Hl only by reference** to the Deutsche Reichsbahn's DV 301.
- **DB Ril 301 (Signalbuch):** a company rule of DB InfraGO AG, a stock corporation; DB says the
  Richtlinien are "Eigentum der DB InfraGO AG" and allows the use of their texts only for railway
  undertakings' internal rulebooks. Free PDF download as part of the network-access conditions
  (INB); printed copies are sold. Not on its face an official work under § 5 UrhG (inference).
  For **Ks and Hl**, which R-CTL-8 requires for 1.0, Ril 301 appears to be the only source in
  force (inference; the PDF was not read).
- **NEM (MOROP):** free download; MOROP asks that a publication using them names them as MOROP
  standards; the website notice reserves public or commercial reproduction of site content to
  MOROP's prior written consent, under Swiss law. The notice inside the NEM documents is
  unverified (PDF only).
- **NMRA S and RP:** copyrighted, NMRA "does not waive any rights"; reproduction in whole or in
  part needs a written application; name and logo are registered trademarks. Nothing is said
  about implementing the values.
- **General law:** facts and values are free; protected are the expression (text, drawings,
  tables that pass the originality threshold, § 2 UrhG) and, under the database right, a
  substantial part of a database built with substantial investment in obtaining, verifying or
  presenting its contents (§§ 87a, 87b UrhG; Directive 96/9/EC Art. 7(1)). The CJEU's judgments on
  harmonised standards concern standards referenced in EU law and do not reach NEM or NMRA
  documents (inference).
- **Consequence (inference):** Spurwerk can build its rule tables and signal-system data as its
  own data: values and rules re-expressed in its own structure, wording and drawings, each entry
  naming its source and edition ("MOROP-Norm NEM 103, 2024"), never the documents' text, tables
  or figures. The ESO text may be quoted. Open for counsel: whether one table that takes over all
  values of one NEM or NMRA table is a reproduction of a protected technical table (§ 2(1) no. 7
  UrhG), and whether Ril 301 can count as an official work under § 5(2) UrhG.

### NEM standards (MOROP)

| Aspect | Finding | Source |
|---|---|---|
| Publisher | MOROP, "Verband der Modelleisenbahner und Eisenbahnfreunde Europas"; its legal notice names Swiss law and the courts of its seat in Bern | imprint; legal notice |
| Access | Current NEM in German "zum kostenlosen Download"; on 2026-11-01 the 2026 editions were not yet online | morop.org / morop.eu NEM page |
| Stated terms | A publication that uses them should say that they are MOROP standards (a request, worded "bitte") | NEM page |
| Website notice | Content copyrighted; private, informational use only; reproduction or other use "für öffentliche oder kommerzielle Zwecke" only with MOROP's prior written consent; last reviewed April 2017 | legal notice |
| Document notice | Unverified: search snippets of NEM 002 show "© by MOROP" with a reprint permission | PDF not read |
| Effect for Spurwerk (inference) | Values as own data with attribution; no NEM text, figures or tables shipped or quoted without consent | — |

### NMRA standards and recommended practices

| Aspect | Finding | Source |
|---|---|---|
| Publisher | National Model Railroad Association (USA) | nmra.org |
| Access | Listed and linked as PDFs on the public S and RP index page | S and RP index |
| Stated terms | Copyrighted "under US and international copyright laws"; adopted for public and private uses, including by reference in laws; NMRA "does not waive any rights"; permission to reproduce "may be obtained upon written application" | S and RP index |
| Website notice | All pages copyrighted; no reproduction "without the express written permission"; name and logo registered trademarks | NMRA copyright page |
| Conformance | The Conformance/Inspection Seal needs a certificate; RPs are not used for compliance certification | NMRA standards page |
| Effect for Spurwerk (inference) | Values as own data; the name "NMRA" only descriptively; no document text or diagrams; separate legal notice PDF unread | — |

### ESO (Eisenbahn-Signalordnung 1959)

| Aspect | Finding | Source |
|---|---|---|
| Legal nature | Federal regulation of 7 October 1959, issued by the federal transport minister; last amended by Art. 517 of the regulation of 31 August 2015 | gesetze-im-internet.de |
| Copyright | § 5(1) UrhG: laws and regulations "genießen keinen urheberrechtlichen Schutz" | UrhG § 5 |
| Signal content | Abschnitt B: Hp, Vr, Sv, Zs, Ts, Lf, Sh, Ra, Wn, Zp, El, Zg, Fz, Ro, Ne, Bü with aspects and meanings; no Ks; Hl only in Abschnitt C (Hl 13 phased out) and by reference to DR DV 301 in the Unification Treaty annex | ESO text |
| Illustrations | The written description governs; "Die Abbildungen dienen zur Erläuterung"; pictures are in the Bundesgesetzblatt, not in the HTML | ESO para. (7) |
| Portal | No terms for the texts or the XML data; deep links "ausdrücklich erlaubt" | gesetze-im-internet.de notes |
| Effect for Spurwerk (inference) | Hp/Vr, Sh and Zs data may rest on the ESO without restriction; Ks and Hl cannot | — |

### DB Ril 301 (Signalbuch) and other DB Richtlinien

| Aspect | Finding | Source |
|---|---|---|
| Publisher | DB InfraGO AG, Aktiengesellschaft, Frankfurt am Main | dbinfrago.com imprint |
| Legal nature | Part of the operational-technical rules, "Bestandteil der INB" (network-access conditions) | INB 2026 and 2027 rule pages |
| Editions | INB 2026: Ril 301 valid from 15.12.2024 (PDF, 2.2 MB); INB 2027: valid from 13.12.2026 (PDF, 2.5 MB) | same |
| Access | Free PDF download; printed copies sold through DB InfraGO's media department; paid update distribution; registered railway undertakings may ask for copies without document protection | general information page |
| Stated terms | "Die Richtlinien sind Eigentum der DB InfraGO AG"; use of modules or texts "nur für die Erstellung der jeweiligen EVU internen Regelbüchern erlaubt"; for published internal rules: "Die Veröffentlichung berechtigt nicht zur Nutzung der Inhalte als eigenes Regelwerk" | general information page |
| Document notice | Unverified: a search snippet of a DB rule document reads that any reproduction for passing on to third parties needs DB's consent | PDF not read |
| Effect for Spurwerk (inference) | No text, tables or drawings from Ril 301; Ks and Hl aspects and meanings re-expressed in own words and own drawings, as facts about a real signalling system; the legal reading is a counsel question | — |

### General law

| Rule | What it says | Source |
|---|---|---|
| § 2 UrhG | Works include technical representations such as drawings, plans, sketches and tables (Abs. 1 no. 7), but only "persönliche geistige Schöpfungen" (Abs. 2) | UrhG § 2 |
| § 5(1), (2) UrhG | Laws, regulations, official decrees and notices have no copyright; other official works published in the official interest neither, with duties not to alter and to name the source | UrhG § 5 |
| § 5(3) UrhG | Private standards keep their copyright when laws refer to them without quoting them; the author must license publishers on reasonable terms | UrhG § 5 |
| §§ 87a, 87b UrhG | A database maker's right needs a substantial investment in obtaining, verifying or presenting the contents; it covers a substantial part, or repeated and systematic use of insubstantial parts | UrhG §§ 87a, 87b |
| Directive 96/9/EC | Art. 3(1): copyright for a database's selection or arrangement; Art. 7(1): sui generis right after substantial investment | WIPO Lex |
| 17 U.S.C. § 102(b) | No copyright for any idea, procedure, process, system, method of operation, concept, principle or discovery | copyright.gov |
| C-588/21 P | Grand Chamber, 5 March 2024, ECLI:EU:C:2024:201: annulled the Commission's refusal of access to four harmonised standards | FRA case record |

## Findings

### 1. MOROP and the NEM

1. The NEM page offers "die aktuellen Normen europäischer Modelleisenbahnen in deutscher Sprache
   zum kostenlosen Download" and asks: "Sollen Sie diese in einer Publikation benutzen, dann weisen
   Sie bitte darauf hin, dass es sich um eine MOROP-Norm handelt."
   (https://www.morop.eu/index.php/de/nem-normen.html; same text on
   https://www.morop.org/index.php/de/nem-normen.html)
2. The page classifies each NEM as N (binding standard), E (recommendation) or D (documentation);
   NEM with a country mark apply only to that country and are the national associations'
   responsibility. (same)
3. On 2026-11-01 the page noted that the 2026 standards were not yet available because of a
   website fault; the index of valid standards is the 2025 edition. (same)
4. Editions listed on 2026-12-08 for the rule-table candidates: NEM 010 scales and gauges (N,
   2011), NEM 101 gradients (E, 2025), NEM 102 clearance on straight track (N, 2019), NEM 103
   clearance on curves (N, 2024), NEM 104 narrow-gauge clearance (E, 2007), NEM 105 tunnel profiles
   (E, 2013), NEM 110 track and turnout guidance dimensions (N, 2009), NEM 111 minimum radii (N,
   2016), NEM 112 track centres (E, 2024), NEM 113 transition curves (E, 2016), NEM 114 cant (E,
   2008), NEM 301 vehicle gauge (N, 2024); NEM 680 (D, 2006) and NEM 681 (D, 2007) for Selectrix.
   No country-marked NEM covers German signals; NEM 672 and 692 concern signal control electronics.
   (same)
5. The legal notice states that the whole content of the MOROP websites is protected by copyright
   and belongs to MOROP; information is provided "ausschliesslich für den privaten Gebrauch sowie
   zu Informationszwecken"; reproduction, transmission, modification, linking or other use "für
   öffentliche oder kommerzielle Zwecke sind nur mit vorheriger schriftlicher Zustimmung des MOROP
   gestattet"; Swiss law applies, with the courts of the seat in Bern; "Letzte Prüfung: April
   2017"; "© Copyright by MOROP, 1954–2018". It does not mention the NEM.
   (https://www.morop.eu/index.php/de/rechtlicher-hinweis.html; same on morop.org)
6. Whether the notice covers the NEM PDFs as "content of the websites", or whether a notice inside
   each NEM takes precedence, is not stated (inference: the more specific notice in the document
   would be the one to read, which is why the NEM PDFs matter).
7. NEM 003 is titled "Reglement über den Vertrieb der in Kraft gesetzten NEM" (D, 2014); search
   snippets describe it as governing distribution through the member associations, not use.
   (NEM page; the PDF was not read)

### 2. NMRA

1. The S and RP index states: "NMRA Standards documents are copyrighted by NMRA under US and
   international copyright laws"; they are adopted for public and private uses, including "use,
   by reference, in laws and regulations, and use in private self-regulation"; "NMRA does not
   waive any rights in copyright to the NMRA Standards documents"; "Permission to reproduce this
   copyrighted publication in whole or in part may be obtained upon written application to the
   headquarters of the NMRA." (https://www.nmra.org/index-nmra-standards-and-recommended-practices)
2. The same page: "These standards and recommended practices do not address any legal
   requirements"; Standards set limiting dimensions and electrical parameters; Recommended
   Practices are "only less manditory than Standards" [sic]; Technical Notes supplement Standards.
   It links a separate "Legal Notices and Disclaimers" PDF. (same)
3. Current editions linked: RP-7.1 tangent track centres and clearance diagrams (2019.01), RP-7.2
   curved track centres (July 2017), RP-7.3 curved track obstacle clearances (July 2017). (same)
4. The website copyright page: "All pages of the NMRA on the Web are copyright 1995 - 2025"; "No
   part of these pages may be reproduced in whole or in part without the express written
   permission"; the name and logo are registered trademarks that "may not be used without the
   express written permission". It does not mention the Standards. (https://www.nmra.org/nmra-copyright)
5. The terms of use (marked "Pending - February 2022") govern use of the websites; they say
   nothing about the Standards and name no governing law. (https://www.nmra.org/nmra-terms-use-c-12)
6. Products conforming to the Standards may show the Conformance/Inspection Seal only with a
   Certificate of Conformance; Recommended Practices are not used to qualify a product for
   compliance certification. (https://www.nmra.org/standards)
7. None of the NMRA pages addresses implementing the values in software, either way (inference
   from the pages read).

### 3. ESO

1. Title "Eisenbahn-Signalordnung 1959 (ESO 1959)", Ausfertigungsdatum 07.10.1959, last amended by
   Art. 517 of the regulation of 31 August 2015 (BGBl. I S. 1474); the closing formula names the
   federal transport minister. (https://www.gesetze-im-internet.de/eso_1959/BJNR210220959.html)
2. Scope, para. (1): standard-gauge and narrow-gauge railways. Para. (3): the federal ministry may
   allow deviations "im Einzelfall"; para. (4): the Eisenbahn-Bundesamt may approve deviating
   signals of temporary validity; para. (5): it may issue implementing instructions. (same)
3. Abschnitt B defines the signal groups Hp, Vr, Sv, Zs, Ts, Lf, Sh, Ra, Wn, Zp, El, Zg, Fz, Ro,
   Ne and Bü, each with aspects and meanings, e.g. Hp 0 "Halt", Hp 1 "Fahrt", Hp 2
   "Langsamfahrt", Vr 0 to Vr 2, Sh 0 to Sh 2, Zs 1 to Zs 3. (same)
4. The words "Ks", "Kombinationssignal" and "Signalbuch" do not occur; "Hl" occurs only in
   Abschnitt C no. 4 (Hl 13, not to be applied); "DV 301 der Deutschen Reichsbahn" occurs in
   Abschnitt C no. 4 and in the Unification Treaty annex, item 8, which extends Abschnitt C no. 2
   to the DV 301 signals deviating from Abschnitt B (DV 301 of 16 September 1970, valid from
   1 October 1971); item 10 asks the authorities to work towards harmonisation. (same;
   https://www.gesetze-im-internet.de/eso_1959/anhang_ev.html)
5. Para. (7): "Die Abbildungen dienen zur Erläuterung"; the written description governs. The HTML
   carries no pictures; each group cites its Bundesgesetzblatt pages. (ESO text)
6. The portal's notes state no licence or copyright for the texts or the XML data, and expressly
   allow deep links. (https://www.gesetze-im-internet.de/hinweise.html)
7. Where Ks is defined in force, and on which legal basis (an exception under para. (3) or
   otherwise), was not found at a primary source; a secondary encyclopaedia says Ks is not part of
   the ESO. (search only; see "Not reached")

### 4. DB Ril 301 and other DB Richtlinien

1. "Richtlinien des betrieblich-technischen Regelwerks der INB 2027": Ril 301 "Signalbuch", valid
   from 13.12.2026, PDF 2.5 MB; the Richtlinien are offered for download and "Diese sind
   Bestandteil der INB". Ril 301.0001Z21 (S-Bahn Hamburg additions) and the 482.8xxx series
   (local operation of points, level crossings) are listed too.
   (https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/betrieblich-technisch_regelwerke/betrieblich_technisches_regelwerk-13699620)
2. INB 2026: Ril 301 valid from 15.12.2024, PDF 2.2 MB.
   (https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/betrieblich-technisch_regelwerke/betrieblich_technisches_regelwerk-13174542)
3. The general information page states: "Die Richtlinien sind Eigentum der DB InfraGO AG"; use of
   modules or texts "ist nur für die Erstellung der jeweiligen EVU internen Regelbüchern erlaubt",
   and the railway undertaking must be registered with DB InfraGO (heading "Hinweis zur Verwendung
   der Richtlinien ohne Dokumentenschutz"); for the published EIU-internal rules of Ril 408: "Die
   Veröffentlichung berechtigt nicht zur Nutzung der Inhalte als eigenes Regelwerk"; prices of
   printed copies are available from DB InfraGO's media department; a paid distribution list
   delivers updates; there is "kein Rechtsanspruch" to the service of unprotected copies.
   (https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/Allgemeine-Informationen-zu-Regelwerk-11919110)
4. The same page describes the operational-technical rules as "alle Richtlinien und Weisungen,
   welche verbindlich geltende Bestimmungen für die Nutzung ihrer Eisenbahninfrastruktur
   enthalten". (same)
5. Publisher: DB InfraGO AG, Aktiengesellschaft, seat Frankfurt am Main, HRB 50879; the imprint
   states no copyright or usage terms. (https://www.dbinfrago.com/web/impressum-10860374)
6. A search engine's summary of DB's INB 2026 main document says the network-access rules are
   provided free of charge online, and of a DB rule document that any reproduction for passing
   on to third parties needs DB's consent. Both are PDFs and unverified.
7. DB InfraGO is a company, not an authority, and Ril 301 binds through the INB as contract terms
   (inference). § 5(1) UrhG names laws, regulations, official decrees and notices; a company
   directive is none of these on its face (inference); whether § 5(2) "andere amtliche Werke"
   could reach it is a question for counsel. The BGH holds, per secondary reports, that whether a
   work is official depends on all circumstances (I ZR 59/19); not read at the source.

### 5. General law

1. § 2(1) no. 7 UrhG lists "Darstellungen wissenschaftlicher oder technischer Art" such as
   drawings, plans, sketches and tables among protected works; § 2(2) limits works to "persönliche
   geistige Schöpfungen". (https://www.gesetze-im-internet.de/urhg/__2.html)
2. § 5(1) UrhG: "Gesetze, Verordnungen, amtliche Erlasse und Bekanntmachungen sowie
   Entscheidungen und amtlich verfaßte Leitsätze zu Entscheidungen genießen keinen
   urheberrechtlichen Schutz." § 5(2): the same for other official works published in the
   official interest for general information, with the duties of §§ 62 and 63 (no alteration,
   naming the source). § 5(3): copyright in private standards is not affected when laws refer to
   them without quoting them; the author must then license every publisher on reasonable terms.
   (https://www.gesetze-im-internet.de/urhg/__5.html; UrhG of 09.09.1965, last amended by Art. 2
   of the act of 26.5.2026, BGBl. I Nr. 157, per
   https://www.gesetze-im-internet.de/urhg/BJNR012730965.html)
3. § 87a(1) UrhG defines a database as a collection of works, data or other independent elements,
   arranged systematically or methodically and individually accessible, whose "Beschaffung,
   Überprüfung oder Darstellung" needs a substantial investment; § 87b(1) gives its maker the
   exclusive right in the whole or a substantial part, and equates repeated and systematic use of
   insubstantial parts that conflicts with normal exploitation.
   (https://www.gesetze-im-internet.de/urhg/__87a.html, https://www.gesetze-im-internet.de/urhg/__87b.html)
4. Directive 96/9/EC: Art. 3(1) protects a database by copyright when the selection or
   arrangement of its contents is the author's own intellectual creation; Art. 7(1) gives the sui
   generis right for "a substantial investment in either the obtaining, verification or
   presentation of the contents". (https://www.wipo.int/wipolex/en/text/126788)
5. A standard document is mainly a text with figures and tables, not a collection of independent
   elements; the investment of a standards body goes into creating the values, which the database
   right does not count according to secondary reports of C-203/02 (inference; the judgment was
   not read).
6. 17 U.S.C. § 102(b): "In no case does copyright protection for an original work of authorship
   extend to any idea, procedure, process, system", method of operation, concept, principle or
   discovery. (https://www.copyright.gov/title17/92chap1.html) Relevant to the NMRA documents if
   US law applies (inference).
7. C-588/21 P, Public.Resource.Org and Right to Know v Commission: Grand Chamber, 5 March 2024,
   ECLI:EU:C:2024:201; the Court set aside T-185/19 and annulled the Commission's decision
   C(2019) 639 final refusing access to harmonised standards.
   (https://fra.europa.eu/de/caselaw-reference/cjeu-case-c-58821-p-judgment) The reasoning on
   harmonised standards as part of EU law and on copyright was not read.
8. The CJEU cases concern harmonised standards that EU law makes binding; NEM and NMRA documents
   are association standards that, as far as found, no law refers to, so neither those cases nor
   § 5(3) UrhG reach them (inference; no search for a legal reference to NEM was made).

## Differences from the plan

| File, section | What it says | What the sources say |
|---|---|---|
| `docs/open-points.md`, O-72 | "06 §3 covers only NMRA DCC and NEM 680/681"; recorded in 06 §3, 03 R-CHK, R-CTL-8, O-21 | 06 §3 also covers NMRA S-9.7 (LCC/OpenLCB, CC BY-SA 4.0). NEM and NMRA values also feed R-LIB-3 (scales and gauges "with their standard values (NEM, NMRA)", NEM 010), R-TRK-4 (easement presets from the rule table, NEM 113), R-ELC-11 (wire gauge "against a selectable rule table", source unnamed) and the Catalogue's rule tables in 04 §2; O-72 does not list them |
| `docs/plan/06-licence-analysis.md` §3, row "NMRA DCC (S-9.x), RCN" | "Copyrighted documents; implementing them is unrestricted" | NMRA states copyright, no waiver and permission for reproduction on written application; it states nothing about implementation. "Unrestricted" is a conclusion from copyright law (17 U.S.C. § 102(b)), not a stated term (inference). The RCN terms were not part of this research |
| `docs/plan/06-licence-analysis.md` §3, row "Selectrix SX1 (NEM 680, 681)" | "MOROP standards; terms of the documents unverified" | The website terms are now read (free download, attribution requested, public or commercial reproduction of site content only with written consent, Swiss law); the notice inside the documents is still unverified. NEM 680 (2006) and 681 (2007) have status D (documentation), not N (binding standard) |
| `docs/plan/03-requirements.md` R-CTL-8 | German Hp/Vr, Ks, Hl, Sh and Zs signals as data, part of 1.0; source "Own" | The ESO, which has no copyright, defines Hp, Vr, Sh and Zs but not Ks, and Hl only by reference to DR DV 301. Ks and Hl rest on DB's Ril 301 (inference), whose stated terms restrict use of its texts. The plan records neither the split nor the source per signal family |
| `docs/plan/02-tool-survey.md` §2, "Worth taking over" row on standard tables, and §8 | NEM 102, 103, 105, 112, 301 and NMRA RP-7.1 to 7.3, without editions | Current editions: NEM 102 (2019), 103 (2024), 105 (2013), 112 (2024), 301 (2024); RP-7.1 (2019.01), RP-7.2 and RP-7.3 (July 2017). The radius, grade and easement checks need NEM 111 (2016), NEM 101 (2025) and NEM 113 (2016), not named. MOROP's 2026 editions were not yet online on 2026-11-01 |
| `docs/plan/06-licence-analysis.md` §1, row "Data" | Database right "where a substantial investment went into the collection" | Directive 96/9/EC Art. 7(1) and § 87a UrhG require the investment in obtaining, verifying or presenting the contents; secondary reports of C-203/02 say investment in creating data does not count, which matters for values a standards body created (incomplete, not a contradiction) |
| `docs/plan/06-licence-analysis.md` §1, "Legal sources" | EUR-Lex served no content; CURIA served no text | Unchanged on 2026-12-08: EUR-Lex served no content, and CURIA now redirects to infocuria.curia.europa.eu, which served none either |
| `AGENTS.md` "Third-party code and data"; ADR-0004 rules 4, 5 and 6; 06 §6 rules 2 and 3 | Rules for code, for data files of other tools, for formats and protocols "after reading the terms of the specification", and for Catalogue data built "from primary sources (manufacturer data sheets, measurements)" and published under the ODbL | The Catalogue holds rule tables and signal systems (04 §2), but no rule names standards documents or regulations as their sources; rule 5 covers formats and protocols only by its wording. Whether NEM- or NMRA-derived rule tables may be released under the ODbL with the article database is not addressed. The decision on O-72 has no home yet (inference) |

## Not reached or uncertain

PDFs and downloads were not fetched; each would answer the point named.

- **NEM document notices.** NEM 002 (2019), https://www.morop.eu/images/NEM_register/NEM_D/nem002_de_2019.pdf —
  whether "© by MOROP" with a reprint permission ("Nachdruck, auch auszugsweise erlaubt") and a
  request for a specimen copy, as search snippets suggest, is printed on every NEM.
  NEM 003 (2014), https://www.morop.eu/downloads/nem/de/nem003_d.pdf — distribution rules.
  A rule-table NEM to check its own notice, e.g. NEM 103 (2024),
  https://www.morop.org/images/NEM_register/NEM_D/nem103_de_2024.pdf, and NEM 111 (2016),
  https://www.morop.eu/images/NEM_register/NEM_D/nem111_de_2016_20240907.pdf.
  NEM 680, https://www.morop.org/downloads/nem/de/nem680_d.pdf, and NEM 681,
  https://www.morop.org/downloads/nem/de/nem681_d.pdf, for the row in 06 §3.
- **MOROP's scope of terms.** Whether the website notice applies to the NEM PDFs, and whether
  MOROP grants permission for use in software, would need a written answer from MOROP.
- **NMRA legal notice.** https://www.nmra.org/sites/default/files/standards/nmra_standards_rp_notice_disclaimer-1.pdf —
  the terms specific to the S and RP documents. The notices in RP-7.1,
  https://www.nmra.org/sites/default/files/standards/sandrp/General/RP/rp-7.1_tangent_track_centers_and_clearance_diagrams_2019.01.pdf,
  RP-7.2, https://www.nmra.org/sites/default/files/standards/sandrp/General/RP/rp-7.2_curved_track_centers_july_2017.pdf,
  and RP-7.3, https://www.nmra.org/sites/default/files/standards/sandrp/General/RP/rp-7.3_curved_track_obstacle_clearances_july_2017.pdf.
- **DB Ril 301.** INB 2027 edition, https://www.dbinfrago.com/resource/blob/13699534/f8aa2f00d7c281a066d7846bbeb1e41a/Ril-301-INB-2027-data.pdf,
  and INB 2026 edition, https://www.dbinfrago.com/resource/blob/13174940/cb13a4d1ee7bc79e64ecad219bbd91c4/Ril-301-INB-2026-data.pdf —
  its copyright notice, and whether it defines the Ks and Hl signals and on which approval.
- **INB main document.** https://www.dbinfrago.com/resource/blob/13131410/de1379c5c082540f5f2a323012e2e53f/INB-2026-Hauptdokument-data.pdf —
  whether the network-access and operational-technical rules are provided free of charge and
  under which terms; the INB 2027 main document's URL was not found.
- **DB rules portal.** https://regelwerke.deutschebahn.com/login — behind a login, not accessed.
- **ESO with illustrations.** https://www.gesetze-im-internet.de/eso_1959/ESO_1959.pdf — the
  pictures of the signal aspects, which § 5(1) UrhG also covers as part of the regulation
  (inference).
- **Legal basis of Ks signals.** No primary source found; only a secondary encyclopaedia states
  that Ks is not part of the ESO.
- **CJEU judgments.** C-588/21 P full text,
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62021CJ0588 (no content served;
  CURIA's https://curia.europa.eu/juris/liste.jsf?num=C-588/21 redirects to infocuria, no
  content); C-613/14 James Elliott,
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62014CJ0613 and
  https://curia.europa.eu/juris/document/document.jsf?docid=185163&doclang=EN (no content);
  C-203/02 British Horseracing Board, ECLI:EU:C:2004:695, not read. Commentators disagree on
  what C-588/21 P means for the copyright in harmonised standards (search results only).
- **German case law on § 5 UrhG.** BGH I ZR 59/19 (21 January 2021), BGH I ZR 185/03 and the
  BGH's VOB/C judgment of 1983 (I ZR 129/81) were seen only in secondary sources; the BGH's
  decision database reset the connection. A Bundestag research paper on § 5(3),
  https://www.bundestag.de/resource/blob/817174/WD-10-045-20-pdf-3-.pdf, is a PDF.
- **Swiss law.** MOROP's notice chooses Swiss law for its websites; the Swiss Copyright Act was
  not read.
- **Other German signal rules.** Signal rules of non-federal railways (VDV publications, listed on
  DB's rules page) and of other infrastructure managers were not researched.
- **Trademarks.** Whether "NEM" or "MOROP" is a registered mark was not checked.

## Addendum 2026-12-08: the documents read

With @greluc's yes, the PDFs listed under "Not reached or uncertain" were downloaded and read
on 2026-12-08, except the NMRA RP-7.x documents and the INB 2026 edition of Ril 301. They are
not kept and not committed.

- **NEM.** NEM 002 (edition 2019), NEM 003 (2014), NEM 103 (2024), NEM 111 (2016, file dated
  20240907), NEM 680 (2006) and NEM 681 (2007) each carry the line "© by MOROP - Nachdruck
  auch auszugsweise erlaubt, Belegexemplar an MOROP-Präsidenten" (reprinting, also in part,
  allowed; a specimen copy to the MOROP president). NEM 003 has the member associations
  publish and distribute the NEM in their area, electronically only as PDF (referring to NEM 002
  Beiblatt 2i), and translations go to the MOROP president. NEM 002 sorts the NEM into binding
  standards, recommendations and documentations and lets a product be called conforming to an
  NEM only when it does not deviate from the binding standard.
- **NMRA.** The "Important Notices and Disclaimers" PDF: NMRA standards documents are
  copyrighted under US and international law, and making them available "does not waive any
  rights in copyright"; their use is wholly voluntary; they come as is, without a warranty of
  non-infringement or freedom from patent infringement; only the English version is the approved
  document; NMRA gives no interpretations. It grants no right of reproduction and says nothing
  about implementing the values.
- **ESO.** The PDF at gesetze-im-internet.de (last amended 31 August 2015) replaces every signal
  picture with the note that the signals cannot be shown, naming the Federal Law Gazette as the
  place to find them. Paragraph (7) makes the description decisive for a signal's look and the
  pictures only explanatory. Paragraph (4) lets the Eisenbahn-Bundesamt approve signals that
  deviate from the ESO with temporary validity on federal railways, and the supreme state
  transport authority on other railways. Ks does not appear; the Unification Treaty annex adds
  the DV 301 signals of the Deutsche Reichsbahn and names Hf 0, Hl 13 and Sv 4 as no longer
  applied from 18 December 1995.
- **Ril 301** (INB 2027 edition, valid from 13 December 2026). Its first page states that the
  rulebook is protected by copyright, that DB InfraGO AG holds the exclusive and unrestricted
  right of use, and that any reproduction for passing on to third parties needs DB InfraGO's
  consent. Module 301.0001 (1) lists its contents: the ESO signals used at DB, the provisions of
  the implementing rules, the use of signals that deviate from the ESO with temporary validity,
  DB's additions and orientation signs. Module 301.0102 defines the Ks signals and names no legal
  basis for them. Its notices of change record approvals of the Eisenbahn-Bundesamt for Ne 12
  and Ne 13 (decision of 21 December 2009) and Ne 14 as signals deviating from the ESO with
  temporary validity. A covering letter updates Ril 301 with the entry into force of the INB.
- **INB 2026 main document** (as of 1 October 2026). The network-access rules and the
  operational-technical rules are annexes 3.2.1.2.2 and 3.2.1.2.3 of the INB and are provided
  free of charge on the internet; printed copies and a paid update service are sold. Users of
  the network undertake to observe and apply both. The main document states no terms of
  reproduction.

What follows from it (inference):

- The NEM notice permits what the first counsel question in the findings asked about: even a
  table that takes over all values of one NEM table may be reprinted, with a specimen copy to
  the MOROP president. It is more specific than MOROP's website notice. Naming an NEM in the
  product follows NEM 002 only for full conformance.
- For NMRA tables the question stays open: the notice reserves copyright without granting
  reproduction.
- The ESO text alone describes every ESO signal in words, and the description is the binding
  form, so ESO signal data can rest on the regulation text without its pictures.
- Ks rests on Ril 301 in the documents read; whether Ks was approved under paragraph (4) of the
  ESO is not stated there. Free provision under the INB grants no right of reproduction, so Ril
  301 stays a source of facts only, as the findings above say.

## Sources

All read on 2026-12-08.

- https://www.morop.org/ — MOROP home and navigation; undated.
- https://www.morop.eu/ — MOROP home on the second domain; "Letzte Aktualisierung: 04-05-2026".
- https://www.morop.org/index.php/de/nem-normen.html and https://www.morop.eu/index.php/de/nem-normen.html — free download, attribution request, status codes, editions; "Stand 01. November 2026".
- https://www.morop.org/index.php/de/rechtlicher-hinweis.html and https://www.morop.eu/index.php/de/rechtlicher-hinweis.html — website copyright and use terms, Swiss law; "Letzte Prüfung: April 2017".
- https://www.morop.org/index.php/de/impressum.html — publisher name; undated.
- https://www.nmra.org/index-nmra-standards-and-recommended-practices — copyright statement of the S and RP, definitions, editions of RP-7.x; undated page.
- https://www.nmra.org/nmra-copyright — website copyright and trademark statement; "1995 - 2025".
- https://www.nmra.org/nmra-terms-use-c-12 — website terms of use; "Pending - February 2022".
- https://www.nmra.org/standards — conformance seal; undated.
- https://www.gesetze-im-internet.de/eso_1959/ and https://www.gesetze-im-internet.de/eso_1959/BJNR210220959.html — ESO 1959 text; last amended 31 August 2015.
- https://www.gesetze-im-internet.de/eso_1959/anhang_ev.html — Unification Treaty annex, DV 301.
- https://www.gesetze-im-internet.de/hinweise.html — portal notes on status and reuse; undated.
- https://www.gesetze-im-internet.de/urhg/__2.html, https://www.gesetze-im-internet.de/urhg/__5.html, https://www.gesetze-im-internet.de/urhg/__87a.html, https://www.gesetze-im-internet.de/urhg/__87b.html — UrhG §§ 2, 5, 87a, 87b; UrhG last amended 26.5.2026 per https://www.gesetze-im-internet.de/urhg/BJNR012730965.html.
- https://www.dbinfrago.com/regelwerke_netzzugang — overview of DB's rule collections; undated.
- https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/betrieblich-technisch_regelwerke/betrieblich_technisches_regelwerk-13699620 — Ril 301, INB 2027 edition; undated page.
- https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/betrieblich-technisch_regelwerke/betrieblich_technisches_regelwerk-13174542 — Ril 301, INB 2026 edition; undated page.
- https://www.dbinfrago.com/web/schienennetz/netzzugang-und-regulierung/regelwerke/Allgemeine-Informationen-zu-Regelwerk-11919110 — ownership, permitted use, sale and distribution of DB Richtlinien; undated.
- https://www.dbinfrago.com/web/impressum-10860374 — publisher and legal form; undated.
- https://www.wipo.int/wipolex/en/text/126788 — Directive 96/9/EC, Art. 3(1) and 7(1), text as adopted.
- https://www.copyright.gov/title17/92chap1.html — 17 U.S.C. § 102(b); edition undated.
- https://fra.europa.eu/de/caselaw-reference/cjeu-case-c-58821-p-judgment — case record of C-588/21 P: date, formation, ECLI, outcome.

Read for the addendum on 2026-12-08, as PDFs:

- https://www.morop.eu/images/NEM_register/NEM_D/nem002_de_2019.pdf — NEM 002, edition 2019.
- https://www.morop.eu/downloads/nem/de/nem003_d.pdf — NEM 003, edition 2014.
- https://www.morop.org/images/NEM_register/NEM_D/nem103_de_2024.pdf — NEM 103, edition 2024.
- https://www.morop.eu/images/NEM_register/NEM_D/nem111_de_2016_20240907.pdf — NEM 111, edition 2016 (20240907).
- https://www.morop.org/downloads/nem/de/nem680_d.pdf — NEM 680, edition 2006.
- https://www.morop.org/downloads/nem/de/nem681_d.pdf — NEM 681, edition 2007.
- https://www.nmra.org/sites/default/files/standards/nmra_standards_rp_notice_disclaimer-1.pdf — NMRA notices and disclaimers; undated.
- https://www.gesetze-im-internet.de/eso_1959/ESO_1959.pdf — ESO 1959; last amended 31 August 2015.
- https://www.dbinfrago.com/resource/blob/13699534/f8aa2f00d7c281a066d7846bbeb1e41a/Ril-301-INB-2027-data.pdf — Ril 301, valid from 13 December 2026.
- https://www.dbinfrago.com/resource/blob/13131410/de1379c5c082540f5f2a323012e2e53f/INB-2026-Hauptdokument-data.pdf — INB 2026 main document, as of 1 October 2026.
