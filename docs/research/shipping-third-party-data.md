# Shipping third-party data (O-23)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/20; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

"Under which conditions may Spurwerk ship or offer third-party data: XTrackCAD parameter files
(licence verified in the files), JMRI decoder definitions (GPL-2.0-only) as a separately shipped
data package, manufacturer track libraries; what makes a data package a separate work, and which
notices must travel with it?"

This is not legal advice. It records what the sources say, read on 2026-12-08; every conclusion of
our own is marked "(inference)". Whether counsel is needed is @greluc's decision (O-23).

## Answer

- **What makes a data package a separate work.** Both GPL versions let a covered work sit next to
  other works "on a volume of a storage or distribution medium" without the licence spreading to
  them: "mere aggregation" (GPL-2.0 §2) or an "aggregate" (GPL-3.0 §5). GPL-3.0 adds a condition:
  the compilation must not be used to limit the users' access or legal rights beyond what the
  individual works allow. The FSF FAQ draws the line by how the parts are combined: the same
  executable or a shared address space makes one program, while pipes, sockets and command-line
  arguments normally mean separate programs; and a program read by an interpreter is "just data"
  to it. Applied to Spurwerk (inference): a data package stays a separate work when its files are
  never compiled into or linked with the binary, are read through a documented file format, hold
  no code, are not needed for the program to run, carry their own licence and notices, and the
  package envelope (signature, index) does not stop a user from modifying the data and installing
  the modified copy.
- **What does not stay separate (inference).** Data converted into another format, merged with our
  data or embedded into a Project is a modified copy of the original and stays under the original
  licence; it then needs the change notices of GPL-2.0 §2a or GPL-3.0 §5a. GPL-2.0-only data can
  never be merged into a GPL-3.0 work: the FSF says the two versions are incompatible.
- **Notices that must travel** with GPL data (GPL-2.0 §1–§3, GPL-3.0 §4–§6, the FSF FAQ, the
  *Jacobsen v. Katzer* opinion, Debian Policy §12.5):
  1. every copyright and licence notice in the files, unchanged (authors, years, "version 2");
  2. the complete licence text, in the package, not as a link (FSF FAQ, WhyMustIInclude);
  3. the file the headers refer to: JMRI's headers point to "COPYING", which in `xml/decoders` is
     JMRI's licence file with its linking exception, not the plain GPL;
  4. the warranty disclaimer;
  5. for every changed file, a prominent notice that it was changed and when (GPL-2.0 §2a, GPL-3.0
     §5a); *Jacobsen* turned on omitted author names, copyright notices, the reference to COPYING,
     the identification of the original source and the description of changes;
  6. the source: unmodified XML or text files are their own source; for converted data, the
     preferred form for modification must be offered from the same place (GPL-2.0 §3, GPL-3.0 §6d);
  7. credit to JMRI for decoder content, which JMRI's own licensing summary asks for;
  8. as practice, a copyright file naming each part's licence, copyright holders and where the
     upstream files were obtained (Debian Policy §12.5).
- **Manufacturer track libraries.** No manufacturer that was read publishes its track geometry
  under an open licence or as a data file for other programs. Märklin states that all content of
  its website is protected by copyright; PECO's terms of 2026-02-27 forbid copying, distributing
  and commercially exploiting site content and creating a database from it; Tillig points users to
  track libraries inside commercial planners. Shipping a manufacturer's library needs that
  manufacturer's written licence (inference). Own data measured from the products stays the safe
  route (ADR-0004 rule 6), within the EU database right, which protects a substantial part of a
  database even where the contents are not copyrightable (Directive 96/9/EC Art. 7(1), 7(4)).

| Data source | Licence found in the files | May it be shipped or offered? | Conditions | Notices that travel |
|---|---|---|---|---|
| XTrackCAD parameter files (`app/lib/params/*.xtp`) | 5 of 6 sampled files carry no licence statement (only an author and date, a data source, or nothing); 1 carries its own GPL-2.0-or-later notice. The folder has no licence file; `app/COPYING` is the plain GPL-2.0 text; the SourceForge page says "GPLv2"; Debian covers all but one file under `Files: *`, GPL-2+ | Not on the strength of the files: for most files the licence **cannot** be verified in the files themselves, which the ticket assumed (inference). Possible as a separate GPL-2.0-or-later package once the licence of each shipped file is established | Per-file check of what is shipped; a written statement from the XTrackCAD maintainers covering the parameter files; check of files whose data came from manufacturer material whose terms forbid reuse (one sampled file names PECO's website and PDFs as its source) (inference) | Each file unchanged with its comments; the GPL-2.0 text; a copyright file with origin and holders; change notices on converted files |
| JMRI decoder definitions (`xml/decoders`) | "version 2" of the GPL, no "or later"; copyright JMRI; refers to `COPYING`, which is JMRI's licence file (GPL-2.0 with the linking exception) | Never inside the program or our own data (GPL-2.0 and GPL-3.0 are incompatible). As a separately offered GPL-2.0-only package of unmodified files: an aggregate in the GPL's terms (inference) | GPL-2.0 §1–§3 complied with in full; files unmodified or every change marked with its date; source offered alongside anything converted; credit to JMRI | Headers unchanged; `COPYING` from `xml/decoders`; credit to JMRI; change notices; source |
| JMRI signal systems (`xml/signals`) | Sampled file has no licence header, only a copyright element naming JMRI (2009, 2010) | Same as decoder definitions, with the licence resting on the project's `LICENSE.txt` (inference) | As above; licence statement for these files asked of JMRI first (inference) | As above |
| Manufacturer track libraries | No open licence found; geometry is published in brochures and catalogues (PDF) and inside commercial planners | Only with the manufacturer's written licence (inference) | Licence per manufacturer; or own data from measurement and individual facts, never a substantial extraction | Whatever the licence requires |

## Findings

### 1. The GPL texts and the FSF FAQ

- **GPL-2.0** (read as the verbatim text in JMRI's `LICENSE.txt` and XTrackCAD's `app/COPYING`;
  gnu.org refused automated access, see "Not reached"): §0 applies to any program or other work
  that carries a notice of its copyright holder saying it may be distributed under the GPL. §1:
  verbatim copies keep the copyright notice, the disclaimer and all notices about the licence, and
  give recipients a copy of the licence. §2a: modified files carry prominent notices of the change
  and its date; §2b: a work that contains or is derived from the Program is licensed as a whole;
  sections that are not derived and can reasonably stand alone are outside the licence when
  distributed as separate works; mere aggregation of another work with the Program on a storage or
  distribution medium does not bring it under the licence. §3: object or executable forms come
  with the source, a written offer valid three years, or the offer received; source is "the
  preferred form of the work for making modifications to it"; offering the source from the same
  place as the object code counts as distributing it. §9: without a version number any version may
  be chosen; with "or any later version" that version or a later one.
  https://raw.githubusercontent.com/JMRI/JMRI/master/LICENSE.txt ·
  https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/COPYING
- **GPL-3.0** (page updated 2023-11-30): §1 defines Source Code as the preferred form for making
  modifications; §4 verbatim copies keep notices and give recipients the licence; §5a modified
  works carry prominent notices with a relevant date, §5b a statement of release under the licence,
  §5c the whole work is licensed under it; the last paragraph of §5 defines an "aggregate" of
  separate and independent works on a storage or distribution medium, which does not extend the
  licence to the other parts **if** the compilation is not used to limit the users' access or legal
  rights beyond what the individual works permit; §6d object code offered from a designated place
  is accompanied by equivalent access to the source, which may be on another server with clear
  directions. https://www.gnu.org/licenses/gpl-3.0.html
- **FSF GPL FAQ** (updated 2026-01-13), https://www.gnu.org/licenses/gpl-faq.html:
  - *MereAggregation:* an aggregate is separate programs distributed together on the same media; it
    is allowed even with incompatible licences, as long as the aggregate's licence does not stop
    users exercising each program's rights. Same executable or shared address space: one program;
    pipes, sockets, command-line arguments: normally separate, unless complex internal data
    structures are exchanged.
  - *IfInterpreterIsGPL:* the interpreted program is "just data" to the interpreter; this changes
    when the interpreter offers bindings to GPL facilities.
  - *GPLOutput / WhatCaseIsOutputGPL:* output is in general not covered by the program's licence,
    except where it copies substantial parts of the program.
  - *GPLOtherThanSoftware:* the GPL can be used for any work with a clear source form.
  - *GPLPlugins:* whether a program and its plug-ins are one work depends on how they communicate:
    fork and exec without intimate data exchange suggests separate programs, shared complex data
    structures or dynamic linking one program.
  - *v2v3Compatibility:* GPLv2 and GPLv3 are incompatible; "version 2 or later" code is compatible
    with GPLv3; GPLv2-only code cannot be upgraded while it stays in the project.
  - *WhyMustIInclude:* the licence text must travel with every copy; a URL is not reliable.
  - *SourceAndBinaryOnDifferentSites / DistributeWithSourceOnInternet:* source may sit on another
    site with clear instructions, kept available as long as the object code is offered.
  - *FontException:* the FSF offers an exception so that a document embedding a GPL font does not
    become GPL-covered; without such an exception, embedding is the open question (inference).

### 2. JMRI

- `LICENSE.txt` (branch `master`): JMRI's own notice names "version 2" of the GPL without "or
  later"; "(at your option) any later version" appears only in the GPL's own appendix; it adds a
  linking exception for independent modules linked into an executable, which a modified version
  may drop; the full GPL-2.0 text follows. https://raw.githubusercontent.com/JMRI/JMRI/master/LICENSE.txt
- Decoder definition header (`xml/decoders/0NMRA.xml`): copyright JMRI with years 2001–2010, the
  terms of "version 2 of the GNU General Public License", no "or later", and a reference to the
  "COPYING" file. https://raw.githubusercontent.com/JMRI/JMRI/master/xml/decoders/0NMRA.xml
- `xml/decoders/COPYING` is JMRI's licence file: the JMRI notice naming version 2, the linking
  exception, then the GPL-2.0 text. https://raw.githubusercontent.com/JMRI/JMRI/master/xml/decoders/COPYING ·
  listing: https://api.github.com/repos/JMRI/JMRI/contents/xml/decoders
- Signal system sample (`xml/signals/basic/aspects.xml`): no licence comment; a `<copyright>`
  element naming JMRI, 2009 and 2010.
  https://raw.githubusercontent.com/JMRI/JMRI/master/xml/signals/basic/aspects.xml
- Copyright page: code under GPL 2.0 with the Classpath Exception; documentation and website under
  CC BY-SA 4.0; code, documentation and auxiliary files copyright the JMRI community 1997–2026; no
  separate statement for decoder or signal files. https://www.jmri.org/copyright.shtml
- Technical page, section "Licensing": GPL version 2 with the classpath exception; contributors
  sign an assignment form so that JMRI can register copyright. On decoder definition files it says
  users are welcome to use them, including reformatting their content into another form, but must
  give JMRI credit; it also says JMRI may not be used in another project without credit to JMRI or
  a special arrangement, and that modified code must be offered back or shipped with an unmodified
  version (the latter reads like the Artistic Licence, not the GPL; inference).
  https://www.jmri.org/help/en/html/doc/Technical/index.shtml
- The sentence "JMRI is now only available under the GNU General Public License" stands in the
  notes of JMRI 2.0 (released 2007-12-31), of 5.15.2 (2026-01-09) and of the 5.18 draft (no date,
  "draft release note only"); none of them mentions the classpath exception.
  https://www.jmri.org/releasenotes/jmri2.0.shtml · https://www.jmri.org/releasenotes/jmri5.15.2.shtml ·
  https://www.jmri.org/releasenotes/jmri5.18.shtml
- JMRI publishes derived forms of its decoder data (HTML, CSV, `.properties`) generated by XSLT;
  the page states no separate licence for them. https://jmri.org/xml/XSLT

### 3. *Jacobsen v. Katzer*

- Federal Circuit, No. 2008-1001, decided 2008-08-13, reported as 535 F.3d 1373 (read in a
  reproduction of the opinion, not on the court's site; see "Not reached"). The material copied
  was decoder definition files of DecoderPro (JMRI), distributed under the **Artistic Licence**.
  The defendants' product allegedly omitted the authors' names, JMRI's copyright notices, the
  references to the COPYING file, the identification of the original source and a description of
  changes, and renamed files. The court held that the licence terms ("provided that") are
  conditions, so exceeding them can be copyright infringement, not only breach of contract; it did
  not decide whether the files are copyrightable (the registration was presumed valid); it vacated
  the denial of a preliminary injunction and remanded.
  https://caselaw.findlaw.com/us-federal-circuit/1189790.html
- JMRI's case page lists a summary judgment ruling of 2009-12-10 and reports that the case
  settled on 2010-02-17. https://jmri.org/k/

### 4. XTrackCAD

- Repository `xtrkcad-fork/xtrkcad` (Mercurial, branch `default`, commit
  `03940eb376648cac1b2fd61a67d3cdb527e9fb96`): `app/lib/params` holds about 346 `.xtp` files plus a
  `CMakeLists.txt`; no licence or README file in the folder. Top level: an empty `README`, no
  COPYING. `app/COPYING` is the unmodified GPL-2.0 text (June 1991) with no project notice and the
  appendix placeholders unfilled. https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/lib/params/ ·
  https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/ ·
  https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/
- Sampled headers (comment lines and `CONTENTS` only, no data read into this file):
  `RocoGeoLineHO.xtp` names an individual author and 2008, no licence; `HO-Piko-A.xtp` names an
  individual author and 2010, no licence; `HO-Marklin C-Track.xtp` and `TilligTTModellGS.xtp` have
  no comments at all; `HO-Peco-Code83.xtp` says its data was updated from PECO's website and PDFs,
  no licence; `protosteam.xtp` carries a copyright line for an individual (2012), "Released under
  the Gnu GPL 2.0 License" and the "or (at your option) any later version" wording.
  https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/lib/params/RocoGeoLineHO.xtp ·
  …/HO-Piko-A.xtp · …/HO-Marklin%20C-Track.xtp · …/TilligTTModellGS.xtp · …/HO-Peco-Code83.xtp ·
  …/protosteam.xtp
- The project page says "GPLv2"; the wiki pages ParameterFile, Contribute and DownloadInstall state
  no licence for parameter files and no terms for contributing them.
  https://sourceforge.net/projects/xtrkcad-fork/ · https://sourceforge.net/p/xtrkcad-fork/wiki/ParameterFile/ ·
  https://sourceforge.net/p/xtrkcad-fork/wiki/Contribute/ · https://sourceforge.net/p/xtrkcad-fork/wiki/DownloadInstall/
- Debian `xtrkcad` 1:5.3.1GA-1 (sid): `debian/copyright` has 22 stanzas; `Files: *` is GPL-2+; the
  only stanza for a parameter file is `app/lib/params/protosteam.xtp` (GPL-2+). Debian ships the
  parameter files in a separate binary package `xtrkcad-common` under `/usr/share/xtrkcad/params/`
  (about 343 `.xtp` files) with its own `/usr/share/doc/xtrkcad-common/copyright`. Releases up to
  3.1.4 were in Debian's non-free section.
  https://sources.debian.org/src/xtrkcad/1:5.3.1GA-1/debian/copyright/ ·
  https://packages.debian.org/source/sid/xtrkcad · https://packages.debian.org/sid/all/xtrkcad-common/filelist ·
  https://sources.debian.org/src/xtrkcad/

### 5. Manufacturer track libraries

- **Märklin** (Gebr. Märklin & Cie. GmbH, operator of the site): the imprint says all content of the
  website is protected by copyright and grants no reuse; the "Lizenzvereinbarung" under downloads
  covers only the free CS software (non-exclusive, non-transferable, no modification) and says
  nothing about track data. Track geometry appears in the C-track planning booklet (PDF, not
  fetched). Märklin's planning software is described in Märklin PDFs as compatible with WinTrack
  (search result, not fetched). https://www.maerklin.de/de/impressum ·
  https://www.maerklin.de/de/service/downloads/lizenzvereinbarung
- **PECO**: Terms of Service, last updated 2026-02-27, section 2 "Intellectual Property": all
  content, including product information and downloads, belongs to or is licensed to PECO; viewing
  and printing for personal non-commercial use is allowed; copying, modifying, distributing,
  commercial exploitation and "Create a database using content from this site" are forbidden
  without written permission. https://peco-uk.com/policies/terms-of-service
- **Tillig**: the planning page offers a printed planning folder and a USB stick of plans, and names
  third-party planners with Tillig track libraries (WinTrack, WinRail, Railroad-Professional,
  RailModeller Pro and Express); it states no licence for the libraries.
  https://www.tillig.com/eng/gleisplanung.html
- **PIKO**: the PIKO shop hosts a page for the WinTrack planner demo; no licence for track data
  stated. A-track geometry is in a brochure offered as a download (not fetched).
  https://piko-shop.de/en/seite/gleisplaner-software-wintrack-demo-62.html
- **Kato**: Kato USA publishes example track plans, supplied as examples without individual
  support (search result); no geometry data file or licence found. https://katousa.com/track-plans-ho-plans
- **Roco, Fleischmann, Trix, Minitrix, LGB**: no page of theirs with geometry terms was reached.

### 6. EU database right

- Directive 96/9/EC as adopted: Art. 7(1) gives the maker of a database with a substantial
  investment in obtaining, verifying or presenting its contents the right to prevent extraction or
  re-utilisation of all or a substantial part; Art. 7(2) defines extraction (transfer to another
  medium by any means) and re-utilisation (making available to the public); Art. 7(4) the right
  applies whether or not the database or its contents are protected by copyright; Art. 7(5)
  repeated and systematic extraction of insubstantial parts is also barred where it conflicts with
  normal exploitation. Art. 8(1) a lawful user may extract and re-utilise insubstantial parts for
  any purpose. https://www.legislation.gov.uk/eudr/1996/9/article/7/adopted ·
  https://www.legislation.gov.uk/eudr/1996/9/article/8/adopted

### 7. How others ship third-party data

- **Debian Policy** 4.7.4.1, §12.5: every package carries a verbatim copy of its copyright
  information and distribution licences in `/usr/share/doc/<package>/copyright`, states where the
  upstream sources came from, and refers to `/usr/share/common-licenses` for the GPL; the
  machine-readable format is optional. https://www.debian.org/doc/debian-policy/ch-docs.html
- **DFSG** (Social Contract 1.2, 2022-10-01), item 9: a licence must not place restrictions on other
  software distributed along with it; item 2: source must be included. https://www.debian.org/social_contract
- **KiCad libraries**: CC BY-SA 4.0 with an exception: designs and generated files that use the
  libraries are not adapted material and need no share-alike or attribution; redistributing the
  libraries or parts of them as a collection stays under CC BY-SA 4.0 and keeps the attribution and
  licence documents. https://www.kicad.org/libraries/license/

## Differences from the plan

1. **`docs/plan/06-licence-analysis.md` §2, row "XTrackCAD parameter files"** says: no licence file
   in the folder; Debian covers them as GPL-2.0-or-later; an upstream statement per file is
   unverified. **Sources:** 5 of 6 sampled files carry no licence statement at all, one carries its
   own GPL-2.0-or-later notice; `app/COPYING` is the bare GPL-2.0 text; the wiki states no licence
   for parameter files. The ticket's premise "licence verified in the files" does not hold for most
   files, and by the rule of 06 §7 ("verified in the source files themselves") they could not be
   cleared on their files alone (inference). One sampled file names PECO's website and PDFs as its
   data source, and PECO's terms forbid building a database from that content: a right the
   XTrackCAD licence cannot grant (inference). The row also omits that Debian ships them as the
   separate package `xtrkcad-common`.
2. **06 §2, row "JMRI (code)", and ADR-0004 "Context"** say the 5.18 draft notes announce that JMRI
   is now available only under the GPL. **Sources:** the identical sentence stands in the notes of
   2.0 (2007-12-31) and 5.15.2 (2026-01-09); it is standing text, not a new announcement, and says
   nothing about the linking exception (inference). The conclusion of 06 (no change to the
   handling) stays.
3. **06 §2, row "JMRI decoder definitions"** gives GPL-2.0 only. **Sources** confirm it and add: the
   headers refer to `COPYING`, which in `xml/decoders` is JMRI's licence file with the linking
   exception; JMRI asks for credit when its decoder content is used or reformatted. Both belong in
   the notices of any package.
4. **06 §2, row "JMRI signal systems"** says GPL-2.0, unverified. **Sources:** the sampled file has no
   licence header, only a copyright element naming JMRI; its licence rests on the project's
   `LICENSE.txt` (inference), still not stated in the file.
5. **06 §5 way 3** cites *Jacobsen v. Katzer* (2008) as JMRI enforcing "its licence". **Sources:** the
   files were then under the Artistic Licence; the opinion held licence conditions enforceable as
   copyright, did not rule on copyrightability, and remanded; JMRI reports a settlement on
   2010-02-17. The useful lesson for O-23 is the list of omitted notices (authors, copyright
   notices, COPYING reference, original source, description of changes), which the plan does not
   name.
6. **06 §5 way 3** says GPL data files next to the program are "mere aggregation" and converted data
   stays under its licence. **Sources** add two conditions the plan leaves out: GPL-3.0 §5 counts an
   aggregate only if the compilation does not limit users' rights (relevant to the signed envelope
   and index of 07 §4.1 and §4.3; installing a modified unsigned package must stay possible,
   inference), and every converted or changed file needs a dated change notice (GPL-2.0 §2a,
   GPL-3.0 §5a) and its source offered from the same place (GPL-2.0 §3).
7. **ADR-0004 rules 2 and 4, 06 §5, O-60, 03 A4** require a *separately shipped* data package.
   **Sources:** the GPL and the FAQ accept an aggregate on the same medium, for example one
   download. The plan's rule is stricter than the licences require; that is a choice, not a
   contradiction (inference).
8. **`docs/plan/04-architecture.md` §2 "Provenance", 03 R-LIB-1, 07 §4.5 and the exporter row of 07
   §3.1** say an entry imported from a third-party installation carries "its licence notice" when
   embedded in a Project or exported. **Sources:** GPL-2.0 §1 and the FAQ require the licence text
   itself with every copy, and §2 brings a work containing GPL material under the licence as a
   whole; KiCad needed an explicit exception so that designs embedding library data are not
   adapted material, and neither JMRI nor XTrackCAD grants one. A notice alone may not suffice for
   a Project shared with others; O-23 should cover Projects and exports, not only packages
   (inference).
9. **07 §4.1** lists the package manifest fields: licence as an SPDX expression with the licence text.
   **Sources** (Debian Policy §12.5, GPL-2.0 §1–§3, *Jacobsen*) also expect the upstream origin, the
   copyright holders, unchanged file notices, change notes and the source location; the envelope
   has no field for them (inference).
10. **ADR-0004 rule 6, 06 §6 rule 3, 03 R-LIB-2** build own data "from primary sources (manufacturer
    data sheets, measurements)". **Sources:** PECO's terms forbid copying site content and building a
    database from it, and Märklin reserves all website content; no manufacturer read grants reuse.
    Measurements and individual facts look unaffected, but a systematic transfer from a
    manufacturer's website or catalogue meets those terms and Art. 7(5) of the Directive
    (inference). The plan names only another tool's library as the risk.
11. **06 §1, "Legal sources"** says EUR-Lex served no content. Same again on 2026-12-08 for Directive
    96/9/EC; its Art. 7 and 8 were read as adopted on legislation.gov.uk; the current consolidated
    text is unverified.

## Not reached or uncertain

- **gnu.org GPL-2.0 page** (https://www.gnu.org/licenses/old-licenses/gpl-2.0.html): HTTP 429 three
  times. The GPL-2.0 text was read in the verbatim copies in JMRI's `LICENSE.txt` and XTrackCAD's
  `app/COPYING`; the page's own date was not read.
- **Official text of *Jacobsen v. Katzer***: the Federal Circuit serves its opinions as PDF; not
  fetched. The opinion was read in the FindLaw reproduction. The remand rulings (N.D. Cal. 2009),
  the summary judgment of 2009-12-10 and the settlement papers are PDFs in JMRI's docket
  (https://jmri.org/k/); not fetched. A Creative Commons wiki entry (secondary, not read) reports a
  dismissal by agreement in the Federal Circuit on 2010-02-22.
- **EUR-Lex**, Directive 96/9/EC consolidated text
  (https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31996L0009): empty page; whether
  later acts amended Art. 7 and 8 is unverified.
- **Manufacturer geometry publications**, PDFs not fetched: Märklin C-track planning booklet
  (https://static.maerklin.de/damcontent/61/a2/61a276495a4cc96ef1a036e8826a389e1768493727.pdf),
  PIKO A-track brochure (https://www.piko-shop.de/de/medien/piko-a-gleis-prospekt,-gratis-download-3125/vw_name-download.htm),
  Tillig catalogue extracts (https://www.tillig.com/dateien/Downloads/Prospekte/). They would show
  whether geometry tables carry their own notice or terms.
- **Terms of use of Roco, Fleischmann, PIKO, Tillig, Kato, Trix, Minitrix and LGB**: not reached or
  not read; only Märklin's imprint and licence page and PECO's terms were read.
- **Sample sizes:** 6 of about 346 XTrackCAD parameter files and 1 JMRI decoder definition (plus
  `COPYING`) were read; other files may differ.
- **Legal questions for counsel** (O-23): whether track geometry and decoder definitions are
  copyrightable works or only database contents in the EU and Germany; whether XTrackCAD files
  without a notice are licensed at all (GPL-2.0 §0 needs a notice of the copyright holder); whether
  JMRI's "use with credit" statement is an additional permission or only a summary; what the source
  of converted data is; whether a Project embedding GPL data is a work based on it; whether GPL-3.0
  §0 "copyright-like laws" covers the database right (GPL-3.0 §0 not read for this).

## Sources

All read on 2026-12-08.

- https://raw.githubusercontent.com/JMRI/JMRI/master/LICENSE.txt — JMRI licence notice, linking exception, GPL-2.0 text (branch `master`)
- https://raw.githubusercontent.com/JMRI/JMRI/master/xml/decoders/0NMRA.xml — decoder header (licence lines only)
- https://raw.githubusercontent.com/JMRI/JMRI/master/xml/decoders/COPYING — licence file the decoder headers refer to
- https://api.github.com/repos/JMRI/JMRI/contents/xml/decoders — directory listing (first part)
- https://raw.githubusercontent.com/JMRI/JMRI/master/xml/signals/basic/aspects.xml — signal system header
- https://www.jmri.org/copyright.shtml — licences of code and documentation (page undated, © 1997–2026)
- https://www.jmri.org/help/en/html/doc/Technical/index.shtml — licensing summary, decoder files, assignment form
- https://www.jmri.org/releasenotes/jmri2.0.shtml — "only available under the GPL", 2007-12-31
- https://www.jmri.org/releasenotes/jmri5.15.2.shtml — same sentence, 2026-01-09
- https://www.jmri.org/releasenotes/jmri5.18.shtml — same sentence, draft, undated
- https://jmri.org/xml/XSLT — derived forms of decoder data
- https://jmri.org/k/ — JMRI's page on the KAM case: summary judgment 2009-12-10, settlement 2010-02-17
- https://caselaw.findlaw.com/us-federal-circuit/1189790.html — *Jacobsen v. Katzer*, Fed. Cir. No. 2008-1001, 2008-08-13 (reproduction)
- https://www.gnu.org/licenses/gpl-3.0.html — GPL-3.0 §1, §4, §5, §6, §14 (page updated 2023-11-30)
- https://www.gnu.org/licenses/gpl-faq.html — MereAggregation, IfInterpreterIsGPL, GPLOutput, GPLOtherThanSoftware, v2v3Compatibility, WhyMustIInclude, SourceAndBinaryOnDifferentSites, DistributeWithSourceOnInternet, FontException, GPLPlugins (updated 2026-01-13)
- https://sourceforge.net/projects/xtrkcad-fork/ — project licence "GPLv2", current source download 5.4.0
- https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/ — top level (commit `03940eb376648cac1b2fd61a67d3cdb527e9fb96`)
- https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/ and …/app/COPYING — GPL-2.0 text
- https://sourceforge.net/p/xtrkcad-fork/xtrkcad/ci/default/tree/app/lib/params/ — parameter folder and six sampled files
- https://sourceforge.net/p/xtrkcad-fork/wiki/ParameterFile/, …/Contribute/, …/DownloadInstall/ — no licence statements (undated)
- https://sources.debian.org/src/xtrkcad/ — versions and suites
- https://sources.debian.org/src/xtrkcad/1:5.3.1GA-1/debian/copyright/ — Debian copyright stanzas
- https://packages.debian.org/source/sid/xtrkcad and https://packages.debian.org/sid/all/xtrkcad-common/filelist — separate data package
- https://www.debian.org/doc/debian-policy/ch-docs.html — Debian Policy 4.7.4.1 §12.5
- https://www.debian.org/social_contract — DFSG items 2 and 9 (Social Contract 1.2, 2022-10-01)
- https://www.kicad.org/libraries/license/ — KiCad library licence and its exception (undated)
- https://www.legislation.gov.uk/eudr/1996/9/article/7/adopted and …/article/8/adopted — Directive 96/9/EC as adopted
- https://www.maerklin.de/de/impressum — Märklin copyright statement (© 2026)
- https://www.maerklin.de/de/service/downloads/lizenzvereinbarung — Märklin CS software licence (undated)
- https://peco-uk.com/policies/terms-of-service — PECO terms, last updated 2026-02-27
- https://www.tillig.com/eng/gleisplanung.html — Tillig planning aids and third-party libraries (undated)
- https://piko-shop.de/en/seite/gleisplaner-software-wintrack-demo-62.html — WinTrack demo page (undated)
- https://katousa.com/track-plans-ho-plans — Kato example plans (search result only)
