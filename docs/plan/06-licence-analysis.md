# Licence analysis: freedom to offer what other tools offer

> **Doc type:** Living reference — current. Last reviewed: 2027-01-02.

The question (asked by @greluc on 2026-12-07): which licence gives the project the greatest freedom
to offer the ideas and functions of other model railway tools? This document is the analysis behind
[ADR-0004](../adr/0004-licence-and-third-party-data.md) and ADR-0020 to ADR-0022, which took over
its rules on data, specifications, brand assets and fonts. It is an engineering assessment, **not
legal advice**; O-23 records how third-party data is shipped and offered, decided on 2026-12-10
without a legal review. @greluc chose option D, `GPL-3.0-or-later`, on 2026-12-07 (O-4, §6); §7 is
the register of sources whose code may be taken under that licence.

## 1. What a licence controls, and what it does not

| What we want to take from another tool | Protected by | Does our licence choice matter? |
|---|---|---|
| **Ideas, features, workflows, algorithms, behaviour** (e.g. "routes with flank protection", "helix assistant", "speed profiling") | Not protected by copyright: EU Software Directive 2009/24/EC Art. 1(2) excludes ideas and principles, including those underlying interfaces; the CJEU (C-406/10, *SAS Institute v WPL*, 2012) held that functionality, programming languages and data-file formats are not protected | **No.** Free under any licence, as long as no code, text or artwork is copied |
| **File formats and protocols** (reading another tool's files, speaking a command station's protocol) | Not protected as such (same sources); observing a program's behaviour cannot be excluded by contract (Directive Art. 5(3), 8), decompilation for interoperability only under Art. 6. Specification **documents** are copyrighted texts and may come with terms of use | **No**, but the terms of a specification document can restrict who may use it (§3) |
| **Source code** of another project | Copyright, under that project's licence | **Yes**: only code whose licence is compatible with ours can be copied or ported (a translation to Rust is a derivative work) |
| **Data**: track libraries, decoder definitions, signal systems, article catalogues | Copyright where the selection or expression is creative, and in the EU the sui generis **database right** (Directive 96/9/EC) where a substantial investment went into the collection | **Yes** for copying into the product; **no** for importing the user's own copy at run time |
| **Names, logos, look** (trademarks, icons, UI artwork, manuals, screenshots) | Trademark and copyright | Independent of our licence: never copy artwork or text; use product names only to describe compatibility ("imports XTrackCAD files") |
| **Patents** | Patent law | Rarely relevant here; Apache-2.0 and GPL-3.0 add an explicit patent licence from contributors |

**Consequence:** the freedom the owner asks for — offering the ideas and functions of other tools —
exists regardless of the licence, provided the project reimplements instead of copying. The
licence decides only which third-party **code and data** can become part of the product, and
what others may do with our work.

**Legal sources, checked on 2026-12-08.** The wording of Art. 1(2) of Directive 2009/24/EC (23 April
2009) was read in the text as adopted on legislation.gov.uk; EUR-Lex served no content to the
automated reader, so the current EU text and its in-force status are unverified. C-406/10 is a Grand
Chamber judgment of 2 May 2012, EU:C:2012:259 (WIPO Lex record); CURIA served no text, so the
holding rests on that record and on published commentary. The FSF licence list was read in its
revision of 2026-04-22 (§4). The EU text and the judgment's text stay unverified, because O-23 was
decided on 2026-12-10 without a legal review.

## 2. Licences in this ecosystem

From the tool survey ([02](02-tool-survey.md)); "unverified" points need a check before code or
data from that project is used. Until its files show a version clause, a GPL-2.0 source counts
as GPL-2.0-only, which closes it to us like JMRI's code (§5), and a GPL-3.0 source counts as
GPL-3.0-only, from which ADR-0004 rule 1 takes no code either.

| Project | Licence | What would be worth taking |
|---|---|---|
| JMRI (code) | GPL-2.0-only with a linking exception worded like the GNU Classpath exception (`LICENSE.txt`); documentation CC BY-SA 4.0. The 5.18 draft release notes say JMRI is now available only under the GPL; re-checked on 2026-12-08: 5.18 is not released, its notes are still a draft, and `LICENSE.txt` still carries the exception. Corrected 2026-12-08: the same sentence stands in the notes of JMRI 2.0 (2007-12-31) and 5.15.2, so it is standing text, not a new announcement (O-23). The GPL-2.0-only handling (§5) does not change either way. Re-checked 2026-12-18: 5.18 came out as a production release on 2026-12-09, and its notes keep the sentence. `LICENSE.txt` is byte-identical in `master`, `v5.18` and `v5.19.2` (19,605 bytes, SHA-256 `35ea3c5054c85308a4d56b2a3296ba1de549f87ba6c628cf0a9955f4e9b7542e`), last changed in 2020. Its exception matches the SPDX text `Classpath-exception-2.0` word for word except for the name ("JMRI or its parts" for "this library") and "2.0" after the licence's title, so the closest SPDX expression is `GPL-2.0-only WITH Classpath-exception-2.0`; GitHub's licence detection shows `NOASSERTION`. jmri.org's copyright page and the "Licensing" section of its Technical page name GPL version 2 with the classpath exception and no later version; the copyright page puts the documentation under CC BY-SA 4.0. Java sources such as `jmri/server/json/JsonServer.java` carry no licence header of their own, so `LICENSE.txt` covers them | Code: little (Java); behaviour and documentation: much (ideas are free) |
| JMRI decoder definitions (`xml/decoders`) | GPL-2.0 **only** ("version 2" without "or later" in the file headers); the headers refer to `COPYING`, which in `xml/decoders` is JMRI's licence file with the linking exception, and JMRI asks for credit when its decoder content is used or reformatted (checked 2026-12-08, O-23). Re-checked 2026-12-18 in release 5.18: the sampled headers of `Zimo_MN_small_v5.xml` and of `sidlo_enum_aspect.xml` and `pane-FREDiFunctionMap.xml` in the folder `public_domain` all carry the same "version 2" notice, so that folder's name does not make its files public domain; `xml/decoders/COPYING` is byte-identical to `LICENSE.txt`; `xml/decoders/README` adds that some decoder information is copyright the decoder manufacturer, a claim a package of these files would carry along (O-23). The credit request stands in an informal summary in the "Licensing" section of jmri.org's Technical page, next to two conditions that the GPL-2.0 text does not contain: no use of part or all of JMRI in another project without credit or a special arrangement, and modifications either made available to JMRI or distributed together with an unmodified version. The licence itself is `COPYING`; a package of unmodified files with credit to JMRI meets both | The most complete open set of decoder CV models (905 definitions in 38 folders on `master`; corrected 2026-12-18: the folders are not all manufacturers', for example `nmra`, `parts`, `public_domain` and `rail_community`, and release 5.18 holds 890 definitions in 36 folders): high value |
| JMRI signal systems | GPL-2.0 (with the code; unverified). Checked 2026-12-08: the sampled file `xml/signals/basic/aspects.xml` has no licence header, only a copyright element naming JMRI, so its licence rests on the project's `LICENSE.txt` (O-23) | Little for German-speaking users: the only German definition is "DB HV 1969", marked "Missing aspect mapping, not finished"; no Ks, Hl, Sh or Zs; nothing for Austria (checked on jmri.org/xml/signals on 2026-12-07) |
| XTrackCAD | GPL-2.0-or-later: "or (at your option) any later version" in the source headers (for example `app/bin/ctrain.c`), and `GPL-2+` for `Files: *` in `debian/copyright` of 5.3.1GA-1 (checked 2026-12-08); SourceForge says "GPLv2". Checked 2026-12-25 in the source repository on SourceForge at `428f1bd03d4b`: the same notice in the files that read layouts and parameter files | Ideas and the formats. Our importer takes facts about the format from these files, such as the order of the fields in each version, and no code (2026-12-25); code would need a row in §7 |
| XTrackCAD parameter files | No licence file in the folder; Debian covers them as GPL-2.0-or-later; an upstream statement per file is unverified. Checked 2026-12-08: of six sampled files in `app/lib/params`, five carry no licence statement and one carries its own GPL-2.0-or-later notice; `app/COPYING` is the plain GPL-2.0 text; Debian ships the files as the separate package `xtrkcad-common`; one sampled file names PECO's website and PDFs as its data source (O-23). Checked 2026-12-24 by keyword search in all 351 `.xtp` files of an installed XTrackCAD 5.3.1: 349 carry no licence or copyright notice; the two that do, `proto-ng-3-foot.xtp` and `protosteam.xtp`, state GPL-2.0-or-later and hold only vehicles, no track; 26 carry a comment that looks like a source, among them PECO's website and a Minitrix catalogue. The pages Home, Contribute and ParameterFile of the project's SourceForge wiki name no licence and no terms of contribution for these files; xtrkcad.org did not answer. The files are therefore no source of our own Catalogue data: where an entry is protected, GPL-2.0 §2(b) keeps a work derived from it under the GPL, so we could not license it under the ODbL and the DbCL (ADR-0055 rule 11). Bare facts such as an article number, a length or a radius are free. Whether anyone holds a database right in the library (UrhG §§ 87a, 87d, 127a) is open; according to a law firm's commentary on CJEU C-304/07, whose text could not be read, taking data over after viewing it on screen can be an extraction too (O-23) | Track libraries: high value; never shipped by the project, and only files that state their licence may enter its package index (O-23) |
| LiveRail (liverail.io) | Proprietary; reverse engineering forbidden by its terms | Ideas only |
| Templot5 | GPL-3.0, version clause unverified: `README.txt` on the SourceForge files page (2025-01-06) says "released under GNU/GPLv3" without "or later", and the project summary page names no licence; the source headers are only in a download archive and were not read (2026-12-08) | Turnout geometry for hand-built track |
| DCC-EX (incl. EX-RAIL) | GPL-3.0-or-later: "either version 3 of the License, or (at your option) any later version" in the header of `CommandStation-EX.ino` (`DCC-EX/CommandStation-EX`, branch `master`, checked 2026-12-08) | Protocol knowledge (the protocol itself is free to implement) |
| FPLedit | GPL-3.0 without "or later": `LICENSE` of `fpledit/fpledit` on GitHub is the plain GPL-3.0 text, and the source files carry no licence header (checked 2026-12-08); counts as GPL-3.0-only | `.fpl` timetable format knowledge |
| BiDiB-Wizard, jbidibc | GPL-3.0 (version clause unverified) | Protocol knowledge; the BiDiB specification has its own terms (§3) |
| Traintastic | GPL-2.0 ("only" or "or later" unverified). Checked 2026-12-08: the header of `server/src/hardware/protocol/loconet/messages.hpp` says GPL version 2 "or (at your option) any later version"; only that file was read; the README says the LocoNet implementation rests on reverse engineering and uses no confidential Digitrax documentation (O-21) | Architecture ideas; independent LocoNet implementation as a reference of behaviour |
| DCCExpressHub, TauStellwerk, KLAUS (ZIMO) | GPL-3.0 (version clause unverified) | Ideas |
| Railmops, Model Railroad System | GPL-2.0 per 02 §4 (version clause unverified) | Ideas: traffic generation, car forwarding, timetable generation |
| TrainDatabase | GPL-3.0 per 02 §4 (version clause unverified) | Ideas; how the Z21 app export is read (O-21) |
| jTrainGraph | No licence found (unverified) | Ideas only |
| RailControl | GPL-3.0-or-later (`debian/copyright` of the Debian package 026+dfsg1-6, checked 2026-12-08; source on GitHub, `teddych/railcontrol`) | Ideas: browser-based control |
| ZIMO protocol libraries (DCC, Z21, MDU, DECUP, ZCAN.Gluon) | MPL-2.0 (`zcan`: MIT) | Reference implementations of protocols, decoder update protocols |
| Trainmaster, BTrain | MIT | Ideas, small code |
| JCS | Apache-2.0 | Ideas, small code |
| `dcc-rs` (Rust) | MPL-2.0 | DCC packet code |
| OMRIF format, schema and scripts | `MIT`, "Copyright (c) DRail Software" (omrif.com, checked 2026-12-25; read on 2026-12-08 as "free to use" without a named licence) | The format, and the schema for tests |
| railML | CC BY-NC-ND (CC BY-ND after certification) | Not usable as data or schema in an open product |
| Rocrail | Proprietary since 2015 per Wikipedia (until then GPL-3.0); unverified, because the project's own pages on rocrail-wiki.net refused automated access on 2026-12-08 | Ideas only |
| AnyRail (inspiration tool, 02 §1.4) | Proprietary; no EULA on its website, the installer's terms not read (checked 2026-12-08) | Ideas only; its OMRIF format (above); the format of its plans from plan files alone (ADR-0068); its libraries never |
| Trackplanner.io (02 §1.5) | Proprietary, no source published; its terms of 2026-12-01, as read by the survey on 2026-12-08, forbid systematic extraction, access by scripts, crawlers or AI agents beyond normal use, and using the service or its data to develop a competing product | Nothing: not evaluated, no ideas, data or descriptions of its functions taken (O-65) |
| Commercial tools (TrainController, Win-Digipet, iTrain, SCARM, WinTrack, EEP, MBControl, …) | proprietary | Ideas only |

## 3. Specifications with their own terms

| Specification | Terms (as surveyed) | Effect |
|---|---|---|
| NMRA DCC (S-9.x), RCN | Copyrighted documents; implementing them is unrestricted. Corrected 2026-12-08: NMRA states copyright without waiver and allows reproduction on written application, but says nothing about implementing its documents; "unrestricted" rests on copyright law, under which methods and facts are free, not on a stated term (O-72). The RCN terms were not re-read. Checked 2026-12-08: NMRA's notice on its standards documents adds that their use is wholly voluntary and that NMRA does not warrant freedom from patent infringement; it grants no right of reproduction (O-72) | Free to implement |
| Roco Z21 LAN protocol | Freely downloadable PDF, no stated terms. Corrected 2026-12-08: the Z21 FAQ (5.12) says "No licence is required to use it", while the z21.eu website terms (version of 01/08/20, §3.3) allow content, downloads and technical descriptions only for private, non-commercial use and need written consent for any other use; the PDF's own legal section is still unread (O-21). Checked 2026-12-08: the legal section of the PDF (version 1.13) disclaims liability, keeps the copyright with Modelleisenbahn GmbH and needs express consent to reproduce the information or use it in other electronic or printed publications; it grants no licence and does not mention implementations | Free to implement once the PDF's notice is re-checked (O-21, before M5); the PDF itself is never committed, shipped or quoted at length. Checked 2026-12-08: the notice is read; whether its clause on other publications reaches an implementation or its documentation stays with O-21. Decided 2026-12-10 by @greluc (O-21): the backend and the Z21-app server are built from the PDF; its text, its tables and a protocol description of our own never enter the repository, and code cites it by section; the LocoNet tunnel follows LocoNet after 1.0. Changed 2026-12-18 by @greluc (ADR-0031): the backend is part of 1.0, built in M0c; the Z21-app server stays after 1.0. Changed 2026-12-25 (@greluc, ADR-0067): built in M5 |
| BiDiB | Royalty-free with obligations: inform the working group before publishing, disclose the implementation, coordinate extensions, test interoperability, fix incompatibilities within two months, logo only with permission. Corrected 2026-12-08: revision 1.30 (2026-05-05) §1.3 sets twelve conditions. Informing is due before the first planned implementation as well as before publishing; disclosure covers extensions and the encoding of transmitted data, not the whole implementation. Not listed above: implement the described functions completely (a PC program may leave functions out, but what it implements follows the specification); publish manufacturer and product IDs on bidib.org; name bidib.org as the source in the data sheet and the manual; publish the document elsewhere, even in part, only with written consent; the logo and the term "BiDiB" only with consent; provide devices and software free of charge for compatibility checks; a deliberate violation revokes the licence for all of the licensee's products (O-21). Notified by @greluc on 2026-12-17 under §1.3, before the first planned implementation, with four questions: consent to the term "BiDiB", the duties on IDs for a PC program and the ID of its test doubles, whether message names, codes and constants in source code count as publishing in part, and what the list of vendors needs. An answer whose signature names bidib.org came by e-mail on 2026-12-19, which @greluc keeps: nothing stands against an implementation; as many automatically generated requests arrive and it is unclear whether they lead to an implementation that is maintained over time, a serious intention to implement should be followed by contact from a person. It answered none of the four questions (O-21) | Compatible with open source; the obligations are process work, independent of our licence. Decided 2026-12-10 by @greluc (O-21): the backend (R-HW-7) is built under all twelve conditions, kept as a checklist in the runbook. @greluc informs the working group before the implementation starts and before the first release that ships it; the first notice asks for consent to the term "BiDiB" in the UI and the user guide, and which of the duties on IDs apply to a PC program; without the consent the backend moves after 1.0. The logo is not used; what the backend implements follows the specification, and the user guide states the supported features and classes and names bidib.org as the source; an extension is agreed with the working group first; the specification is never committed, quoted or retold. The answer of 2026-12-19 gives no consent to the term, so R-HW-7 keeps its condition, and the four questions stay open |
| LocoNet Personal Edition | Private, non-commercial use only; Digitrax trade secret; commercial use needs a licence. Checked 2026-12-08: Digitrax's LocoNet page also bans distributing anything that incorporates it for any fee and says that having or using the Personal Edition counts as accepting its terms; Digitrax's legal page names US and German/European patents for products attached to LocoNet; its list of LocoNet software licensees includes JMRI, an open-source project (O-21) | **Not usable** as a source for an open-source implementation (an OSI licence cannot exclude commercial use). Implement only from independent sources (observed traffic, as Traintastic did) after O-21, or reach LocoNet through JMRI or a Z21 gateway. Contributors who hold the Personal Edition stay out of that code; a Digitrax licence, as JMRI has, is a route O-21 weighs. Decided 2026-12-10 by @greluc (O-21): LocoNet moves after 1.0 (R-HW-6, the LocoNet interfaces of R-HW-18, the Z21's LocoNet tunnel), because the research does not show that independent sources and the patents allow a backend under GPL-3.0-or-later; until then it is reached through the JMRI backend. Checked 2026-12-18: the three US patents Digitrax names show as expired on Google Patents; the German and European ones have no numbers (§5) |
| ESU ECoS PC interface | Free download after forum registration; terms unknown. Checked 2026-12-08: ESU's FAQ (entry dated "04.11.2011") calls the PC interface an open protocol available to all interested software providers and private users; the description itself sits behind the free forum login, and its own terms were not reached (O-21). Corrected 2026-12-09: the first edition of the description is a public download without a login and states its terms. Read on 2026-12-09 with @greluc's yes: "Netzwerkspezifikation für das PC-Interface für Protokoll-Version 0.1", edition I of June 2007, `https://www.esu.eu/uploads/tx_esudownloads/ECoS_PC-Schnittstellenbeschreibung_ESUKG_DE_Auflage_I.pdf`, 179,116 bytes, SHA-256 `540a4fe4ead0a5e6192a796ee3da5f81a93b7ca36cee679d6f553048b782922d`. Its licence section (German, "Lizenzbestimmungen"): implementing the protocol concludes the licence; the rights are free, non-exclusive, restricted and non-transferable; implementing it in client software for PC systems is allowed without restriction; implementing it in a server, in particular in a device for controlling model toys, is expressly forbidden, and so is implementing it in software that runs on other than PC systems; developing further communication methods based on the protocol, modifying it included, is forbidden; passing the document on or making it publicly available is forbidden; ESU may change the protocol and the terms at any time; German law applies, venue Ulm. The FAQ entry says a newer description is downloadable for members of the free ECoS support forum; its terms are unread, because the forum needs an account that only @greluc can create (O-21) | Read the terms before implementing (O-21). Checked 2026-12-09: read for edition I; they allow a client on PC systems and forbid servers, software on other than PC systems and passing the document on, which bears on the server variant (R-NF-12, ADR-0014) and on distribution under GPL-3.0-or-later; the open questions are in O-21. A backend from edition I alone could neither switch accessories nor read RailCom or ECoSDetector feedback (02 §5). The PDF is never committed, shipped, quoted or passed on, and a copy is fetched again only with @greluc's yes. Until O-21 is decided, the ECoS is reached through the JMRI backend (§5, way 1). Decided 2026-12-10 by @greluc (O-21): the backend (R-HW-9) moves after 1.0, and the questions of O-21 stay open until then |
| Märklin CS2 CAN protocol | Published PDF; terms unverified. Checked 2026-12-08: the PDF (`cs2CAN-Protokoll-2_0.pdf`) is listed on the CS2 updates page, whose download area opens only after accepting the licence for the "MÄRKLIN CS Software"; that licence (§2.2) bans reverse engineering except where the law permits it, interoperability named; Märklin's disclaimer bans any reproduction without written approval. The CS3 updates page has no protocol document, so no published specification for the CS3 was found (O-21). Checked 2026-12-08: the English licence text (`LicA_Software_CS_Updates_english.pdf`) covers the CS software and its updates, names no documents, and lets the "data files / Software" offered for download be used only as Märklin provides; the right of use may be revoked at any time, one's own additions may not be passed on, and reconstructing file formats or interoperability interfaces is forbidden unless the law expressly allows it (§3 there) | Read the terms before implementing (O-21); the PDF is never copied. Checked 2026-12-08: the licence is not accepted before the O-21 review (@greluc), so the CAN document stays unread. Decided 2026-12-10 by @greluc (O-21): the backend (R-HW-8) moves after 1.0 and the document stays unread; until then the CS2 and CS3 are reached through the JMRI backend. Added 2026-12-22: asked by @greluc on 2026-12-17, Märklin answered by e-mail on 2026-12-22, which @greluc keeps: the use of the MCAN protocol is free; control programs, JMRI among them, use it without any restriction; there is no other way to control Märklin's command stations from outside, and the data are the same over the CAN bus and over Ethernet. The answer names no condition and no separate document for the CS3. With @greluc's yes of the same day the licence for the CS software was accepted and the document downloaded (`cs2CAN-Protokoll-2_0.pdf`, version 2.0 of 2012-02-07, 68 pages, 980,570 bytes, SHA-256 `98b3d6cb884cb74cfd33a5e2e6a11430b431f7743a49db73d577274c8f46bc7a`); its notice requires Märklin's written consent for reproduction, adaptation and distribution beyond the limits of copyright law. Free to implement after 1.0 (R-HW-8); the document is never committed, shipped, quoted or passed on, and code cites it by section. How far it holds for the CS3 beyond the e-mail's statement is **unverified**. Checked again 2026-12-22, on @greluc's question: Märklin's service, download and product pages and the sitemap of maerklin.de name no protocol document for the CS3. The CS3's [changelog 2.6.0](https://www.maerklin.de/fileadmin/media/service/cs3/Maerklin_CS3_v2.6.0_changelog.pdf) says that version 1.2 brought its interface for PC control programs to the level of the CS2, that version 1.3 modelled the broadcast interface on the CS2's, and that version 2.5.2 corrected a wrongly implemented CAN command for S88 feedback. So the CS2 document is the only published description, and by the changelog the CS3 follows the CS2; which of its commands the CS3 implements stays **unverified** until a test on the device |
| LCC/OpenLCB (NMRA S-9.7) | Documents under CC BY-SA 4.0 | Free to implement; quoting the text brings CC BY-SA duties |
| WiThrottle | Documented by JMRI | Free to implement (server and client) |
| JMRI JSON | Protocol of a GPL-2.0-only project, documented on its website (CC BY-SA 4.0); the JSON Schema files in its source tree carry no licence statement of their own and so fall under `LICENSE.txt` (checked 2026-12-08) | Free to implement from the documentation and observed messages; schema and source files are never copied or used to generate code (§5.1) |
| DCC-EX native | Documented by the project; the firmware is GPL-3.0-or-later (§2) | Free to implement; firmware code only after a row in §7 |
| MQTT | Open standard; the model-railway topics are JMRI's conventions, documented under CC BY-SA 4.0 | Free to implement; quoting JMRI's text brings CC BY-SA duties |
| XpressNet | Documentation freely available, no formal licence (02 §5); the notice of the current document unverified | Read the terms before implementing (R-HW-18) |
| P50 / P50X | Community and manufacturer documentation; terms unverified | Read the terms before implementing (R-HW-18, through TAMS Master Control) |
| OpenDCC command station (P50X and XpressNet) | Command reference on opendcc.de, one page for the Intellibox mode (P50X) and one for XpressNet. The site's copyright notice allows copying its content only with the author's express consent, above all for commercial use, and forbids licensing, selling or otherwise marketing content or software without the author's written permission (read on 2026-12-18). Asked by @greluc on 2026-12-17, the author answered by e-mail on 2026-12-18, which @greluc keeps: the command set may be implemented; the command reference is not to be replicated, so that it stays the single source; changes are not announced. The answer named no further condition (O-21) | Free to implement after 1.0 (R-HW-18). The command reference is never committed, shipped, quoted or retold, and the repository holds no protocol description of its own; code cites it by section, and the user guide links to it. As changes are not announced, the reference is read again at its source before the backend is built or changed |
| SPROG command set (SPROG II and SPROG 3 over USB) | SPROG DCC Ltd publishes no description of the command set on its download page, and its website terms (11.1) forbid reproducing the site without prior written consent (checked 2026-12-17; the download page again on 2026-12-18). Asked by @greluc on 2026-12-17, SPROG DCC answered by e-mail on 2026-12-18, which @greluc keeps: it is happy for Spurwerk to support its products and to use the protocol and the documentation in an open-source project, and it named no condition (O-21). The e-mail attached the "SPROG II Firmware User Guide", version 1.0 of January 2012 (`SprogIIv3Firmware.pdf`, 225,235 bytes, SHA-256 `60ac9b212fa4c6877a397357acc694b744e1ec4dcaabfc98d27b47e8576e9297`), as the command set of the SPROG II and SPROG 3 over USB, stable for many years; the guide states SPROG DCC's copyright and no further terms. The guide names no command station mode; the e-mail says JMRI uses one, in which the program keeps the locomotives refreshed by sending a regular stream of DCC packets. The Pi-SPROG speaks a different protocol based on MERG CBUS (same e-mail) | Free to implement after 1.0 (R-HW-18). As @greluc's request promised, the guide is never committed, shipped, quoted or passed on; code cites it by section, and contributors obtain it from SPROG DCC. Before the backend is built, SPROG DCC is asked for the current version and for what the guide leaves open, such as the command station mode. The Pi-SPROG is reached through CBUS, whose terms stay unverified |
| SRCP | Open specification (0.8.4); terms unverified | Read the terms before implementing (R-HW-18) |
| Selectrix SX1 (NEM 680, 681) | MOROP standards; terms of the documents unverified. Checked 2026-12-08: MOROP offers the NEM as a free download and asks that a publication name them as MOROP standards; its website notice reserves public or commercial reproduction of site content to its written consent, under Swiss law; NEM 680 and 681 have the status D (documentation), not N (binding standard); the notice inside the documents is unverified (O-72). Checked 2026-12-08: NEM 680 (edition 2006) and NEM 681 (edition 2007) carry MOROP's notice that reprinting, also in part, is allowed, with a specimen copy to the MOROP president (O-72) | Read the terms before implementing (R-HW-19). Checked 2026-12-08: read; the documents restrict nothing but reprinting, which they allow |
| Trix Computer-Interface 66842 (Selectrix over RS-232) | Asked by @greluc on 2026-12-17, Märklin answered by e-mail on 2026-12-22, which @greluc keeps: the interface dates from Trix's time in Nuremberg, has not been made for a long time and is no longer supported; the e-mail attached its instructions with programming notes (36-9688-00, undated, 2 pages, 173,274 bytes, SHA-256 `f94046fa86485051b86d6703966b439afe0361003638443794bfd8ad19aed32a`), and Märklin can provide nothing more. The answer names no condition and does not state its consent to an implementation separately; the instructions carry no terms | Free to implement after 1.0, by demand (R-HW-19): the facts of the protocol are free (ADR-0021). As @greluc's request promised, the instructions are never committed, shipped, quoted or passed on; code cites them by section |
| ZIMO ZCAN | Documented by ZIMO; reference libraries MPL-2.0 and MIT (§2); terms of the document unverified | Read the terms before implementing (R-HW-19) |
| S88 / S88-N with the HSI-88 interface | Community specification; terms of the HSI-88 documentation unverified | Read the terms before implementing (R-HW-19) |
| Doehler & Haass FCC USB interface | D&H offers the USB interface documentation of the FCC, edition of 2011-08-20, as a free download in the archive of its digital-system downloads (`FCC_Interface_Doku.pdf`, not opened); newer editions only on request to those with a legitimate interest, because of past plagiarism. The FCC is no longer available (product page). The website notice needs written consent for reproduction and for any use beyond the limits of copyright (checked 2026-12-17 and 2026-12-18). Asked by @greluc on 2026-12-17 about the D&H Programmer, D&H answered by e-mail on 2026-12-18, which @greluc keeps: Spurwerk may implement the protocol of the FCC command station, whose documentation is a free download; the protocol of the Programmer is reserved to vendors of commercial software and private users. The answer named no condition for the FCC and did not say whether its consent covers what the request described for the Programmer: distribution under GPL-3.0-or-later, the server variant and a test double (O-21). Asked again by @greluc on 2026-12-18 whether an exception for the Programmer was possible in open-source software, whose public code would show how the interface works, D&H declined the same day, citing the protection of its intellectual property against plagiarism, and asked that its decision be respected; the answer concerns the Programmer only and leaves the consent for the FCC as given | Free to implement after 1.0, by demand (R-HW-19). Before the backend is built, the document's own notice is read and D&H is asked for the current edition; a download needs @greluc's yes. The document is never committed, shipped, quoted or passed on; code cites it by section. The Programmer is not supported, as D&H keeps its documentation for vendors of commercial software and private users and declined an exception for open-source software |
| C/MRI and CMRInet | The NMRA lists "LCS-9.10 C/MRI Introduction v1.0 (2014.12.01)" and "LCS-9.10.1 CMRInet v1.1 (2014.12.01)" in its library of specifications from other groups, which those groups maintain and the NMRA board does not necessarily review; CMRInet is not among the NMRA's own standards and recommended practices, and the library page states no terms for these documents (checked 2026-12-18; the PDFs not opened). JLC Enterprises offers the C/MRI User's Manual, version 3.2, as a free download behind a free account on its website; its terms of service forbid reproducing any portion of the service without written permission and say nothing specific about the manuals (checked 2026-12-18). Asked by @greluc on 2026-12-17, JLC Enterprises answered by e-mail on 2026-12-18, which @greluc keeps: the use of CMRInet and the C/MRI nodes in Spurwerk is fine with it; CMRInet is now an NMRA standard and free to use; the manuals were updated, mainly in their parts recommendations, are a free download for anyone with a free account and are kept up to date. The answer named no condition (O-21) | Free to implement after 1.0 (R-HW-18). Before the backend is built, the NMRA documents and the current manuals are read at their source, with their own terms; an account and a download need @greluc's yes. As @greluc's request promised, the documents are never committed, shipped, quoted or passed on; code cites them by section, and contributors obtain them from the NMRA or JLC Enterprises |
| KPF-Zeller Speed-Cat | KPF-Zeller publishes no description of how a PC program reads the Speed-Cat; its product page names guides for Win-Digipet, TrainController and iTrain and software of its own for Windows (checked 2026-12-17). Asked by @greluc on 2026-12-17, KPF-Zeller answered by e-mail on 2026-12-18, which @greluc keeps: it will pass on the interface description in all the details needed and assures the passing on of these data; the protocol is serial over USB with few parameters; it sends more once @greluc replies that this works as a start. The description had not arrived by then. Added 2026-12-20: after @greluc's reply, KPF-Zeller sent the description of the serial protocol and, in a second e-mail, the formula that turns its readings into a prototype speed, both by e-mail on 2026-12-20, which @greluc keeps; neither names a condition. The first answer named no condition and did not say whether "passing on these data" covers more than distribution with Spurwerk, which the request asked for (O-21) | Free to implement after 1.0 (R-HW-18), once the description has arrived and its own terms are read; updated 2026-12-20: it has arrived and states no terms of its own. As @greluc's request promised, the description and the formula are never committed, shipped, quoted or passed on unless KPF-Zeller allows more; code cites it by section |
| PI Engineering RailDriver | P.I. Engineering describes the RailDriver's data reports in its SDK on GitHub (`piengineering/PI-Engineering-SDK`): the page "RailDriver Desktop Train Cab Controller Data Report" and sample programs for Windows in C#, C++ and Visual Basic with prebuilt DLLs. Its `EULA.TXT` licensed the SDK for use with P.I. Engineering hardware only and forbade derivative works and reverse engineering (checked 2026-12-17). Asked by @greluc on 2026-12-17, P.I. Engineering answered by e-mail on 2026-12-21, which @greluc keeps: its developers welcome support for the RailDriver in Spurwerk and changed the licence of the SDK on GitHub to show it; the RailDriver part of the SDK has not changed for some time and should stay current for some time. The answer named no condition and promised no notice of changes (O-21). Checked at the source on 2026-12-21: commit `c2f31f90c7cc981cb982315e363a48a5fb81c54e` of the same day adds `LICENSE` with the MIT text ("Copyright (c) 2026 PI Engineering, Inc."), which covers the software and its documentation files, and the following commit `56ba8d0a3ac3d5f1995567f13de7700ae0298407` deletes `EULA.TXT`; GitHub shows the repository as MIT. The data report page is unchanged since 2022 and still ends with "Select Rights Reserved" under a copyright of 2018; the RailDriver folder last changed on 2024-02-14 | Free to implement after 1.0 (R-HW-18). As @greluc's request promised, the SDK and its documentation are not committed, shipped or quoted, and code cites the data report by section. The MIT licence allows more than the request asked for: code or text from the SDK may be taken only with a row in §7, which reads the files of the exact commit, and with P.I. Engineering's copyright notice. As changes are not announced, the data report is read again at its source before the backend is built or changed |
| CVP EasyDCC computer port | CVP Products offers "EasyDCC Computer Port RS232 Protocol and Examples" as a public PDF in its EasyDCC document center (`EASYDCC_COMPUTER_PORT_Operation.pdf`, not opened). The website's disclaimer allows downloading, storing and referencing its information only for personal and non-commercial use, keeps the copyright with CVP Products and forbids displaying, reproducing, distributing, modifying or re-using it on another system without permission (checked 2026-12-22). Asked by @greluc on 2026-12-17, CVP Products answered by e-mail on 2026-12-22, which @greluc keeps: Spurwerk has permission to create compatible software; the documentation on the website is the latest; support for customers who use CVP equipment with Spurwerk is Spurwerk's responsibility, and CVP offers none for third-party software. The answer named no further condition, promised no notice of new versions and did not mention separately what the request described, such as distribution under GPL-3.0-or-later (O-21) | Free to implement after 1.0 (R-HW-18). The permission covers compatible software, not the document: as @greluc's request promised, the PDF is never committed, shipped, quoted or passed on; code cites it by section, and contributors obtain it from CVP Products. The user guide names the project, not CVP Products, as the contact for questions about EasyDCC with Spurwerk. Before the backend is built or changed, the document and its own terms are read at the source, as changes are not announced; a download needs @greluc's yes |
| CTI Electronics Acela | CTI Electronics offers the "Acela Programmer's Guide" on its software page as a public ZIP archive (`AcelaZip.zip`, not downloaded), which by that page holds the guide as `Acela.pdf` and the source code and executable of a sample program, AcelaApp, in Visual Basic. The page invites users to write their own control software for the Acela, names no terms for the archive and carries "All rights reserved" (checked 2026-12-23). Asked by @greluc on 2026-12-17, CTI Electronics answered by e-mail on 2026-12-23, which @greluc keeps: the Acela protocol can be treated as in the public domain; CTI makes it available to anyone who wishes to write software for hardware that adheres to the protocol, and Spurwerk is free to support it. The answer named no condition. It speaks of the protocol, not of the guide or the sample program, and did not say whether the guide on the website is the latest version or whether new versions are announced (O-21) | Free to implement after 1.0 (R-HW-18). As @greluc's request promised, the guide is never committed, shipped, quoted or passed on; code cites it by section, and contributors obtain it from CTI Electronics. The sample program is not used as a source of code: the answer does not cover it. Before the backend is built or changed, the guide and its own terms are read at the source, as changes are not announced; a download needs @greluc's yes |
| Dcc4Pc Omnibus | Dcc4Pc offers the Omnibus protocol specification on its downloads page as a public PDF (`omnibus_specification.pdf`, not opened). The page names no terms, version or date for it; the products page says that the protocol is available there free of charge, so that anyone can make compatible devices (checked 2026-12-24). Asked by @greluc on 2026-12-17, the director of Dcc4Pc answered by e-mail on 2026-12-24, which @greluc keeps: Spurwerk has permission to implement the protocol, as the specification is already published and JMRI has implemented it for several years. The answer named no condition. It did not say whether the specification on the website is the latest version or whether new versions are announced, and did not mention separately what the request described, such as distribution under GPL-3.0-or-later (O-21) | Free to implement after 1.0 (R-HW-18). The permission covers the protocol, not the document: as @greluc's request promised, the PDF is never committed, shipped, quoted or passed on; code cites it by section, and contributors obtain it from Dcc4Pc. Dcc4Pc's name and product names only name the devices, without logos. JMRI's implementation is GPL-2.0-only and is no source of code (§5.1). Before the backend is built or changed, the specification and its own terms are read at the source, as changes are not announced; a download needs @greluc's yes. When the backend is ready, @greluc tells Dcc4Pc, as promised by e-mail on 2026-12-24 |

Every further system of R-HW-18 has a protocol of its own whose terms are **unverified**; each is
read before its backend is built:

| Protocol | Terms |
|---|---|
| NCE (PowerPro, PowerCab) | unverified |
| ZIMO MX-1 | unverified |
| Lionel TMCC | unverified |
| Wangrow System One | unverified |
| MRC | unverified |
| MERG CBUS | unverified. SPROG DCC's e-mail of 2026-12-18 (SPROG command set above) says that MERG does not own the protocol and that its documents are open source "in theory"; not checked at the source |
| Modbus (also Maple Systems panels) | unverified |
| Digi XBee | unverified |
| IPOCS (IPOCSMR) | unverified |
| X10 and Insteon power-line control | unverified |
| NAC Services RPS | unverified |
| DCC Specialties | unverified |
| Oak Tree Systems RCI | unverified |
| Protrak Grapevine | unverified |
| TracTronics SECSI | unverified |
| Anyma DMX | unverified |
| RFID readers | unverified |
| Bachrus speedometers | unverified |
| QSI Quantum Programmer | unverified |

## 4. The options

Compatibility rules used below (FSF licence list, revision of 2026-04-22, read on 2026-12-08):
permissive licences (MIT, BSD, ISC, Zlib) combine with every GPL version; Apache-2.0 combines with
GPL-3.0 but **not** with GPL-2.0; MPL-2.0 combines with permissive code (file-level copyleft) and
with the GPL through its secondary-licence clause, unless a file carries the "Incompatible With
Secondary Licenses" notice; **GPL-2.0-only and GPL-3.0 cannot be combined in one work**. The same
list names the ODbL a free copyleft licence for data that is incompatible with the GPL.

| Option | Can include GPL-2.0-only code/data (JMRI) | Can include GPL-3.0 code (DCC-EX, Templot5, FPLedit) | Can include Apache-2.0-only Rust crates | Others may reuse our code in… | Assessment |
|---|---|---|---|---|---|
| **A. `MIT OR Apache-2.0`** (initial plan) | No (in the binary); yes as a separate data package (§5) | No (in the binary) | Yes | anything, including GPL projects and commercial products | Widest outbound freedom; every permissive and MPL source usable; GPL only at arm's length |
| **B. MPL-2.0** | No | No | Yes | anything; our files stay open | Like A, with file-level copyleft; no gain in inbound freedom |
| **C. GPL-2.0-or-later** | Yes (the combination is distributed as GPL-2.0) | Yes (distributed as GPL-3.0) — but never both at once | Only under GPL-3.0 distribution; a GPL-2.0 distribution excludes Apache-2.0-only crates | GPL projects only | Must pick one GPL version per release; the Rust ecosystem's Apache-2.0 crates make a GPL-2.0 release hard |
| **D. GPL-3.0-or-later** (as Tallyline; chosen, §6) | No (GPL-2.0-only is incompatible) | Yes | Yes | GPL-3.0 projects only | Opens GPL-3.0 code, still closes JMRI's data and code, and closes permissive reuse |
| **E. AGPL-3.0** | No | Yes | Yes | AGPL projects only | Adds network duties without benefit for a desktop tool |
| **F. EUPL-1.2** | Through its compatibility clause the combination can be relicensed to GPL-2.0 or GPL-3.0 | as C | as C | via the compatibility clause | In effect C with extra complexity |

**No single licence opens everything:** JMRI's GPL-2.0-only material and the GPL-3.0 projects
exclude each other in every option. The choice is therefore between maximum outbound freedom
with GPL at arm's length (A) and access to one GPL family at the price of closing the other and
all permissive reuse (C or D).

## 5. Ways to use material that our licence cannot include

Under GPL-3.0-or-later, code under GPL-3.0 and GPL-2.0-or-later can become part of the product
after the check of §7. GPL-2.0-only material (JMRI's code, decoder definitions and signal systems)
cannot: the program and our own data never contain it. For data files of other tools, whatever
their licence, @greluc decided on 2026-12-08 (O-60, ADR-0020 rule 1):

- the app may read them from the user's own installation or from a download the user starts at
  the original source, also before the legal review;
- shipping or offering them needs the legal review O-23 and an accepted ADR;
- JMRI's GPL-2.0-only decoder definitions may then be offered only as a separately shipped data
  package (way 3), with an ADR of their own.

Changed 2026-12-10 by @greluc (O-23), without a legal review: the program and the project's releases
never contain third-party data; the app offers downloads the user starts at the original source,
JMRI's included; a Project references entries of third-party data and never embeds them (way 2); and
the project's package index lists a package of third-party data only under ADR-0020 rule 2 (way 3),
JMRI's unmodified files with an ADR of their own.

Changed 2026-12-24 by @greluc, without a legal review
([ADR-0061](../adr/0061-a-project-embeds-the-geometry-of-an-imported-layout.md)): a Project
embeds the geometry of track and buildings in an imported layout where no Catalogue article matches.
That geometry can come from a parameter file whose licence is unknown.

The material is reached in these ways:

1. **Separate process over a protocol.** Talking to JMRI over its JSON API, or launching a GPL
   tool as its own program, keeps the programs separate works. This is how the JMRI backend
   (ADR-0003) reaches every system JMRI supports until its native backend exists. The backend is
   built from JMRI's protocol documentation and from observed messages; JMRI's JSON Schema files
   and source files are never committed and never used to generate code (§3). The FSF's FAQ entry
   on aggregation could not be re-read on 2026-12-18: gnu.org answered three requests with
   HTTP 429.
2. **User's own copy at run time.** Importing XTrackCAD parameter files or JMRI decoder definitions
   from the user's installation, or from a download the user starts at the original source, copies
   nothing into the product. Every Catalogue entry records its origin and licence. An entry of
   third-party data is only referenced by a Project and by every file that carries definitions,
   never embedded (04 §2, O-23), and it is left out of the packages the app builds and out of
   submissions to the open article database (R-LIB-9).
3. **A separate data package as an aggregate.** GPL data files shipped as separate files next to the
   program, under their own licence with its text and source (the XML or text files are their own
   source), are "mere aggregation" in the GPL's terms and do not change the program's licence.
   Converted data stays under its licence and stays a separate file; it is never compiled into the
   binary. The project offers such a package only in its package index, under ADR-0020 rule 2
   (O-23), with strict compliance: JMRI enforced its licence against KAM over copied decoder files
   (*Jacobsen v. Katzer*, 2008). Corrected 2026-12-08: the files were then under the Artistic
   Licence, whose conditions the Federal Circuit held enforceable as copyright; the notices the
   defendants left out were the authors' names, the copyright notices, the reference to the
   `COPYING` file, the original source and a description of changes (O-23).
4. **Not in-process plugins.** Loading GPL-2.0-only code as a plugin into our process makes one
   combined work in the FSF's reading; the plugin boundary is a separate process. JMRI's own
   exception (§2) would permit linking unmodified JMRI with independent modules into one
   executable whatever their licence; ADR-0004 rule 2 keeps JMRI out of the product all the
   same, and the exception never covers code copied or adapted from JMRI, which is not an
   independent module and stays GPL-2.0-only.

**JMRI's source code is not a source of protocols.** Asked by @greluc on 2026-12-18 whether
direct backends could take their protocols from JMRI's source without copying its code; checked at
the sources on 2026-12-18 (not legal advice):

- *Copyright leaves the facts free.* The ideas and principles underlying a program, those of its
  interfaces included, are not protected (Directive 2009/24/EC Art. 1(2), UrhG §69a(2)), so message
  layouts and codes learned from JMRI's code may be used. Its expression, structure, names and
  comments may not: a backend that follows JMRI's code closely would be a work based on
  GPL-2.0-only code, which ADR-0004 excludes. A safe route would need a strict separation of the
  person who reads JMRI's code from the person who implements.
- *It solves none of the other questions.* The terms of a manufacturer's specification bind
  whoever implements the protocol, whatever the source: the licence of the ECoS description is
  concluded by implementing the protocol, and whether it reaches a backend built without the
  document stays open (O-21). Patents protect a method whatever the source. A trade-secret claim
  (Digitrax calls LocoNet one) is not answered by the code being public; information that is
  generally known or readily accessible is no trade secret (GeschGehG §2 no. 1(a)), and observing
  a product made publicly available is allowed (§3(1) no. 2), but whether that applies is a
  question for O-21. ADR-0021 rule 1 names a protocol's documentation and observed behaviour as
  sources; JMRI's code is neither.
- *Observed traffic is the statutory route.* A person entitled to use a program may observe, study
  and test it to find its underlying ideas while loading, running or transmitting it (UrhG
  §69d(3)), and a contract term against that is void (§69g(2)). Decompiling (§69e) is not needed
  for JMRI, whose source is public, and its information may not be used for a program
  substantially similar in its expression (§69e(2) no. 3).
- *Findings on JMRI.* Its `LICENSE.txt` is GPL version 2 only with JMRI's exception that permits
  linking JMRI with independent modules; the `COPYING` file in its ECoS folder (`jmrix/ecos`) has
  the same text and carries no terms of ESU. JMRI's Märklin page connects over Märklin CAN, names
  the CS3 and the CS2, documents and tests the CS2 only, and supports no function that only the
  web server interfaces of the CS2 or CS3 offer (jmri.org).
- *Digitrax's patents.* For products attached to LocoNet, Digitrax names three US patents and
  German and European patents without numbers (digitrax.com/legal). Google Patents shows US
  6,275,739 as expired on 2018-10-13 and US 6,367,742 and US 6,533,224 as expired on 2020-07-31,
  and states that its status is an assumption, not a legal conclusion; a German or European
  member of these families was not identified. Two further Digitrax patents of the same inventor
  read on that day show as expired (US 6,536,716 in 2021, US 8,292,237 in 2026), and one as active
  until 2031 (US 8,229,582, a sound definition language); the other numbers on Digitrax's general
  list were not checked.
- The text of GPL-2.0 on gnu.org could not be read on 2026-12-18 (HTTP 429 three times), so its
  wording was not re-checked that day.

The decision follows from it: JMRI is reached as a running program (way 1), and since ADR-0031 the
JMRI backend in M5 reaches the systems JMRI supports before 1.0, without these questions; direct
backends for them stay after 1.0 under O-21.

Our own Catalogue data under the ODbL (§6 rule 3) meets the same boundary from the other side: since
the FSF reads the ODbL as incompatible with the GPL (§4), the starter set (R-LIB-2) and the releases
of the article database are best kept as separate data files next to the program, never compiled
into the binary, as O-23 confirmed on 2026-12-10.

## 6. Recommendation and decision

The analysis recommended keeping **`MIT OR Apache-2.0`** (option A), with the CLA and DCO as in
p4kx:

- It already gives the freedom that matters most: every idea, feature and workflow of every tool
  can be reimplemented, every file format and open protocol can be supported, and all permissive
  and MPL code in the ecosystem can be used.
- GPL material is reached at arm's length (§5): JMRI as a backend process, the user's own
  XTrackCAD and JMRI files, and after the legal review possibly separate GPL data packages.
- It gives the widest outbound freedom: manufacturers, clubs and other projects (including GPL
  projects of either version) can reuse our code, which serves the goal of becoming the hub
  between tools (OMRIF, JMRI, XTrackCAD, FPLedit formats).
- The CLA keeps the project able to relicense later if a GPL integration ever becomes essential;
  no option can undo the GPL-2.0-only versus GPL-3.0 split.

**Decision (@greluc, 2026-12-07, O-4): option D, `GPL-3.0-or-later`**, with the CLA and DCO. It
trades outbound freedom for inbound freedom: the code of XTrackCAD (GPL-2.0-or-later) and of the
GPL-3.0 projects (DCC-EX, Templot5, FPLedit, BiDiB tools) can be ported instead of reimplemented,
while every permissive, Apache-2.0 and MPL-2.0 source stays usable. JMRI's GPL-2.0-only material
stays at arm's length (§5), and our code can be reused only in GPL-3.0-compatible projects. The
CLA keeps a later relicensing possible for the code it covers; code adopted from other projects
(§7) keeps its licence and can be relicensed only with its authors' consent (O-31). Changed
2026-12-09 by @greluc: code from GPL-3.0-only sources such as FPLedit is not taken, so the
product stays distributable under any later GPL version (ADR-0004 rule 1).

Working rules that follow (binding through `AGENTS.md`, ADR-0004, ADR-0020 to ADR-0022, ADR-0028,
ADR-0030, ADR-0039, ADR-0052 and ADR-0053, rule 6 through ADR-0008):

1. Code from another project only after its source has a row in §7, never from a GPL-3.0-only
   source; adopted code keeps its authors' copyright notices; no UI text, icons, manuals or
   screenshots of other tools.
2. Implement formats and protocols from their documentation and from observed behaviour; read the
   terms of a specification before using it (§3), and use it only where the terms as read carry it,
   otherwise after 1.0 (O-21); never commit, quote or retell a specification whose terms restrict
   reproduction; never use the LocoNet Personal Edition.
3. Build our own Catalogue data per value, each naming its kind of source, the source and the date
   checked: from the product, its packaging and instructions, a manufacturer's product page per
   article only for the articles of @greluc's own layouts, our own measurements, and a
   manufacturer's whole range only with its consent; by automated extraction only under
   ADR-0052 and ADR-0053, never from a source whose terms forbid reuse, never by extracting another tool's
   library wholesale, and without prices (database right, O-23, ADR-0028); publish it as the open article database under
   the ODbL (O-22). Whether the CLA must cover contributions under the ODbL is O-56. Rule tables,
   signal systems and standard values come from standards and regulations only as our own data,
   each entry naming its source and edition (ADR-0021 rule 2, O-72). Updated 2026-12-13: ADR-0028
   superseded ADR-0020 rule 4. Updated 2026-12-18: under ADR-0030 rule 5 a manufacturer's
   instructions count also as a file from its website, and its range overviews serve for the
   articles of @greluc's own layouts and, once the manufacturer has answered neither the request
   nor the follow-up, for its whole range, never against a refusal. Updated 2026-12-20: under
   ADR-0039 these sources serve vehicle articles too; the article number, name and contents of the
   track makers' current starter packs are read from their product pages as references to the
   makers' goods, and the values on those pages and on the pages of the vehicle articles they link
   to serve once the maker has consented or left the follow-up unanswered, never after a refusal.
   Updated 2026-12-22: ADR-0052 allows reading the product pages of a manufacturer that consented
   and knows of it automatically, by @greluc's decision per manufacturer; Märklin with Trix and LGB
   is the first. Updated 2026-12-23: under ADR-0053 the track articles of a track maker of the
   starter set that left the follow-up unanswered for eight weeks, or whose conditions the ODbL
   cannot carry, come from its range overviews, instructions and product pages, these read
   automatically only without a machine-readable reservation; after a refusal its data leaves with
   the next release. The ODbL stays: ADR-0053 compares it with non-commercial, revocable and
   permissive licences and gives each manufacturer a data set of its own. Also on 2026-12-23:
   ADR-0055 puts the contents of the database under the DbCL 1.0, which the ODbL does not cover,
   opens it to contributions under a source register and a deny list, and says how a
   manufacturer's data leaves the history.
4. GPL-2.0-only code only at arm's length (§5). Data files of other tools only from the user's
   installation or from a download the user starts at the original source; never in the program or a
   release of the project, only referenced by a Project, and offered only as a package in the
   project's index under ADR-0020 rule 2, JMRI's GPL-2.0-only files only with an ADR of their own
   (§5, O-23, O-60).
5. Product names only to describe compatibility; no logos; "RailCom" and similar marks
   descriptively.
6. Extensions (ADR-0008) that are conveyed to others carry a licence compatible with
   GPL-3.0-or-later, because the FSF reads code that uses bindings to GPL facilities as linked to
   them (GPL FAQ, checked on 2026-12-07); there is no additional permission under GPL-3.0 §7,
   and the development kit and its bindings are GPL-3.0-or-later (O-31,
   [08](08-extension-system.md) §14). Companion programs (ADR-0009) talk to the app over a
   protocol as separate programs (§5) and choose their own licence.
7. Our logo, app icon and other brand assets are licensed under CC BY-SA 4.0 (ADR-0022 rule 1,
   O-77), which may be included in GPLv3 adaptations but not the reverse; whether the CLA must
   cover contributions under CC BY-SA 4.0 is O-56.
8. The specifications and JSON Schemas in `docs/spec/` and the theme template the app exports
   are licensed `MIT OR Apache-2.0`, so that any tool, including GPL-2.0-only ones, may copy
   them (ADR-0004 rule 12, O-62); version 1.1 of the CLA must cover it (O-56).

Language packs and theme packs both start from a template exported from our files (O-55,
decided 2026-12-09). A translation adapts our texts, so a shared language pack carries
GPL-3.0-or-later (ADR-0006 rule 8). The theme template is `MIT OR Apache-2.0`, so a theme of
its author's own values carries the licence its author states, while one derived from another
theme carries that theme's licence (ADR-0010 rule 12).

## 7. Register of cleared sources

A source may give code to the product (ADR-0004 rule 1), or a font or an icon set (ADR-0004 rule
11), only with a row here, added in the same commit as the first adopted code or with the decision
to bundle the font or icon set. The licence is verified in the source files themselves (headers
and licence file of the exact release or commit), not taken from a project page; a source whose
files disagree with each other is not cleared.

| Source (release or commit) | Licence as verified, and where | What may be taken | Checked on | By |
|---|---|---|---|---|
| Noto Sans, tag `NotoSans-v2.015` (2024-11-20) of `notofonts/latin-greek-cyrillic` | `OFL-1.1`: `OFL.txt` at the tag, "Copyright 2022 The Noto Project Authors", no Reserved Font Name | The font files, bundled and subset (O-82) | 2026-12-09 | Claude, for @greluc |
| Noto Sans Mono, tag `NotoSansMono-v2.014` (2023-09-30) of the same repository | `OFL-1.1`: `OFL.txt` at the tag, same notice, no Reserved Font Name | The font files, bundled and subset (O-82) | 2026-12-09 | Claude, for @greluc |
| Tabler Icons, tag `v3.56.0` (2026-12-07) of `tabler/tabler-icons` | `MIT`: `LICENSE` at the tag, "Copyright (c) 2020-2026 Paweł Kuna"; the SVG sources carry no licence header | Icon files, bundled with their notice (design system version 1b) | 2026-12-09 | Claude, for @greluc |
| [Tabler Icons v3.63.0](https://github.com/tabler/tabler-icons/tree/v3.63.0), Outline | `MIT` in the [release licence](https://github.com/tabler/tabler-icons/blob/v3.63.0/LICENSE), "Copyright (c) 2020-2026 Paweł Kuna". Checked the notice against Flieder 0.2.0 and the unmarked outline SVG sources. | Outline icons with their notice and SPDX attribution under ADR-0022 rule 2. Keep the product artwork and reserved symbols separate. | 2026-12-29 | Codex, for @greluc |
| [Flieder 0.2.0](https://github.com/greluc/flieder/tree/v0.2.0), commit `26b9c1e81831521227ca95ffd87f74f6ce4ed1e8d07a950d8aeb3f745042a097` | `MIT` chosen from `MIT OR Apache-2.0` for the stylesheets. The release README and `LICENSE-MIT` name the terms and "Copyright (c) 2026 the Flieder UI contributors". Neither stylesheet declares different terms. | [`web/tokens.css`](https://github.com/greluc/flieder/blob/v0.2.0/web/tokens.css) and [`web/flieder.css`](https://github.com/greluc/flieder/blob/v0.2.0/web/flieder.css) with the notice and licence, local font URLs and SPDX headers. The Noto rows govern the actual fonts. | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.3.0](https://github.com/greluc/flieder/tree/v0.3.0), signed tag at `08ae457e77008c198e816a45b30e89f4d4bae7fd1218c5cfc8b25fc0479317dc` | Choose `MIT` from `MIT OR Apache-2.0` for the code and CSS. The release README, manifests and LICENSE-MIT credit "Copyright (c) 2026 the Flieder UI contributors". All three registry archives match the tag. The two Noto Sans faces and OFL.txt match Spurwerk byte for byte. All 61 Tabler SVGs and the notice match the original 3.63.0 Outline distribution. | Use the three registry libraries under [ADR-0073](../adr/0073-flieder-host-integration.md). Use [web/tokens-radio.css](https://github.com/greluc/flieder/blob/v0.3.0/web/tokens-radio.css) and [web/flieder.css](https://github.com/greluc/flieder/blob/v0.3.0/web/flieder.css) with SPDX headers, notice, local font URLs, host selectors, input restrictions and independent print choices. Retain the Noto and Tabler notices with those assets. | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.4.0](https://github.com/greluc/flieder/tree/v0.4.0), signed tag at `ad9d9ae45a4239552f455f4f6e38ddf8eee8235da907c4153b53aea331bde4eb` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 165 packaged Rust files against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0073. Keep the Noto and Tabler notices. The web stylesheets and brand handbook are unchanged from 0.3.0. See the [package review](../design/shared-components.md#source-review-on-29-december-2026). | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.4.1](https://github.com/greluc/flieder/tree/v0.4.1), signed tag at `0382b23e74a6cb5af9b30950c712d986fe7099ca7c7da97d6fa7875dc40384e2` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 169 packaged Rust files against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0075. Keep the Noto and Tabler notices. The web stylesheets and brand handbook are unchanged from 0.3.0. See the [package review](../design/shared-components.md#source-review-on-29-december-2026). | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.5.0](https://github.com/greluc/flieder/tree/v0.5.0), signed tag at `00684af46ba593b1f8a8dae58634f68db851abc024f943dce0246d9b0b01014a` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 209 packaged Rust files against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0076. Keep the Noto and Tabler notices. Use the revised web stylesheets with the unchanged handbook. See the [package review](../design/shared-components.md#source-review-on-29-december-2026). | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.5.1](https://github.com/greluc/flieder/tree/v0.5.1), signed tag at `12d2e140dcd50157f8fb4a11bd917738544a2930ca5369ee7c2e427f004708a1` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 212 packaged Rust files against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0077. Keep the Noto and Tabler notices. Use the same web stylesheets with the unchanged handbook. See the [package review](../design/shared-components.md#source-review-on-29-december-2026). | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.6.0](https://github.com/greluc/flieder/tree/v0.6.0), signed tag at `7c903a11a5345af9fb1a904998aca925e9bc9bd62692c72d0c12ca6e70d616b1` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 257 packaged Rust files against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0079. Keep the Noto and Tabler notices. Keep the unchanged web stylesheets. See the [package review](../design/shared-components.md#source-review-on-29-december-2026). | 2026-12-29 | Codex, for @greluc |
| [Flieder UI 0.9.0](https://github.com/greluc/flieder/tree/v0.9.0), signed tag at `75c8795b6f243627a2f9065d6ec3d545ae721e903df2c6c20e743db257ef2e00` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 383 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 61 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable crates.io packages under ADR-0082. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#source-review-on-30-december-2026). | 2026-12-30 | Codex, for @greluc |
| [Flieder UI 0.10.0](https://github.com/greluc/flieder/tree/v0.10.0), signed tag at `bed13bce2703f435ea4e3db2e9fcaa82b2da1ad79bbe58b631e69e2e6f027bee` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 427 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0083. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0100-source-review). | 2026-12-30 | Codex, for @greluc |
| [Flieder UI 0.12.0](https://github.com/greluc/flieder/tree/v0.12.0), signed tag at `20b60ff2c46bb496c7b4cbdf5cf09fc5e867ece67543cbb4d73e5ed2a790defc` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 449 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0089. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0120-source-review). | 2027-01-02 | Codex, for @greluc |
| [Flieder UI 0.11.3](https://github.com/greluc/flieder/tree/v0.11.3), signed tag at `0418f01c0f25187670a8cb895409c57147a91dec6c93d2023f036e49cbadc76e` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 440 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0087. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0113-source-review). | 2026-12-31 | Codex, for @greluc |
| [Flieder UI 0.11.2](https://github.com/greluc/flieder/tree/v0.11.2), signed tag at `f4bc17b7e10a92e51266329a7d210469246be2a898c18ec2ca57e1f54e3982d1` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 439 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0086. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0112-source-review). | 2026-12-31 | Codex, for @greluc |
| [Flieder UI 0.11.1](https://github.com/greluc/flieder/tree/v0.11.1), signed tag at `1ca0c5cc74230b1b3d68e997ae00cfa9239d381b4dc2b7443ed384d5b223e7d3` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 439 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0085. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0111-source-review). | 2026-12-31 | Codex, for @greluc |
| [Flieder UI 0.11.0](https://github.com/greluc/flieder/tree/v0.11.0), signed tag at `7a6c462f7bc8f32a63c902ff9434dd2e8feb21d8fc51cb5f50bbfffe0ec394f5` | Choose `MIT` from `MIT OR Apache-2.0` for the code. Checked the release manifests, MIT and Apache licences and all 430 original package files byte for byte against the tag. The Noto Sans Regular and SemiBold files and OFL.txt match the approved host copies. All 67 Tabler SVGs and the MIT notice match Outline 3.63.0. | Use the three stable desktop crates.io packages under ADR-0084. Keep the Noto and Tabler notices. Use web/input.js, web/tokens-radio.css and web/flieder.css plus documents/site/layout.css and publication.css under MIT with notices and local font paths. See the [package review](../design/shared-components.md#flieder-0110-source-review). | 2026-12-31 | Codex, for @greluc |
| Cantarell Regular, version 0.05, as embedded in the crate `sctk-adwaita` 0.10.1 (`src/title/Cantarell-Regular.ttf`, SHA-256 `d15f25bcdaba2e25f54c32d4e29e68fedeb1b7a1d8fbc83f7c4475916e93b55f`) | `OFL-1.1`: the font file's own name table, "Copyright (c) 2009-2011, Understanding Limited" and "Copyright (c) 2010-2011, Jakub Steiner", no Reserved Font Name; the crate itself (MIT) carries no licence file for the font | The unmodified font inside the Linux programs, for the window title that `winit` draws under Wayland without server-side decorations (04 §10) | 2026-12-23 | Claude, for @greluc |
| msi-path-guard, tag `v0.2.0` (2026-12-25) of `greluc/msi-path-guard`, release asset `msi-path-guard-0.2.0-wix.zip` | `MIT OR Apache-2.0`: `LICENSE-MIT` ("Copyright (c) 2026 the P4KX contributors") and `LICENSE-APACHE` at the tag, and the SPDX lines of `wix/path-guard.wxi` and `wix/Set-PathGuardPackageCode.ps1` | Those two files, unchanged, from the release archive that CI downloads pinned by SHA-256; never committed (ADR-0043 rule 2) | 2026-12-25 | Claude, for @greluc |
| Compact-ICC-Profiles, commit `bdd8466` (2023-06-07) of `saucecontrol/Compact-ICC-Profiles`, which has no release | `CC0-1.0`: the file `license` at the commit, and the README says it for every profile | `sRGB-v4.icc` (480 bytes, SHA-256 `c56e1685d888f5edb92fe07f2750f387f8fe8e91b32ff8fb0b56bfbbb9458353`), unchanged with its licence text, as the output intent of the PDFs of `export-print` | 2026-12-24 | Claude, for @greluc |
| OMRIF, schema version 1.0 (`OMRIFSchema.v1.0.json`, 25,387 bytes, SHA-256 `5d1747d67bd5be367c920b9516a039dc24be270f2a8e9f724c2661b024b495cc`) from omrif.com | `MIT`: the page `omrif.com/license/`, "Copyright (c) DRail Software", which names the format, its JSON Schema and the example scripts; the schema itself carries no licence line | The schema, unchanged with its licence text, in the tests of `interchange-omrif` only (@greluc, 2026-12-25); no release holds it | 2026-12-25 | Claude, for @greluc |

The Noto files were bundled on 2026-12-23, unchanged: `hinted/ttf` of `NotoSans-v2.015.zip`
(SHA-256 `0c34df072a3fa7efbb7cbf34950e1f971a4447cffe365d3a359e2d4089b958f5`) and of
`NotoSansMono-v2.014.zip` (`090cf6c5e03f337a755630ca888b1fef463e64ae7b33ee134e9309c05f978732`),
with the `OFL.txt` that both archives share. The name tables of the four files state the same
copyright notice and OFL 1.1, and their embedding permission is unrestricted.
Corrected 2026-12-29: only the 0.2.0 row is limited to the two web stylesheets.
Review the Rust packages in the later rows through
the dependency checks of [04 §12](04-architecture.md). The two WiX files serve only the Windows MSI.
Likely candidates from §2, with the version clause as checked on
2026-12-08 at the URLs of §2:

| Candidate | Licence found | SPDX identifier of a ported file |
|---|---|---|
| XTrackCAD | GPL-2.0-or-later in the source headers (the project page says "GPLv2") | `GPL-3.0-or-later` |
| DCC-EX | GPL-3.0-or-later in the source header | `GPL-3.0-or-later` |
| FPLedit | GPL-3.0 text without "or later", no source headers | none: not taken (GPL-3.0-only, ADR-0004 rule 1) |
| Templot5 | GPL-3.0 per `README.txt`; headers not read | `GPL-3.0-or-later` if the headers say "or later"; otherwise not taken |
| BiDiB-Wizard, jbidibc | GPL-3.0, version clause unverified | `GPL-3.0-or-later` if the files say "or later"; otherwise not taken |
| ZIMO protocol libraries | MPL-2.0 (`zcan`: MIT) | `MPL-2.0` (`zcan`: `MIT`) |
| `dcc-rs` | MPL-2.0 | `MPL-2.0` |

A file with ported code carries the identifier its source's licence requires, combined with ours
where the file mixes both; ADR-0004 rule 8 names the forms. The register row is written only
after the exact release or commit has been read.
