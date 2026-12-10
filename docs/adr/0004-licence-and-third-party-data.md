# ADR-0004 — Licence GPL-3.0-or-later; code from compatible sources after a check per source, everything else reimplemented

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-10.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-3, O-4, O-6, O-21, O-22, O-23, O-31, O-55, O-56, O-60, O-62, O-72, O-77, O-82 ·
  R-LIB-9 · ADR-0003 · [01](../plan/01-review.md) F26 ·
  [06 licence analysis](../plan/06-licence-analysis.md) ·
  [02](../plan/02-tool-survey.md)

## Context

The goal is to offer the ideas and functions of other model railway tools in one product. Ideas,
features, behaviour, file formats and protocols are not protected by copyright (EU Software
Directive Art. 1(2); CJEU C-406/10); code, data collections, texts and artwork are. The valuable
third-party material in this ecosystem is split between GPL-2.0-only (JMRI's code and decoder
definitions), GPL-2.0-or-later (XTrackCAD), GPL-3.0 (DCC-EX, Templot5, FPLedit, BiDiB tools) and
permissive or MPL-2.0 code (ZIMO protocol libraries, several new projects). GPL-2.0-only and
GPL-3.0 cannot be combined in one work under any licence. Some protocol specifications carry
their own terms (LocoNet Personal Edition: non-commercial only; BiDiB: royalty-free with
obligations). The legal sources were read on 2026-12-08 as far as they could be reached; the
current EU text of the Directive and the judgment's text are still unverified (06 §1). JMRI's
code is GPL-2.0-only with a linking exception, and the draft notes of JMRI 5.18 announce the GPL
alone; neither changes rule 2 (06 §2). Corrected 2026-12-08: that sentence has stood in JMRI's
release notes since version 2.0 of 2007 and announces nothing new (O-23). The full analysis is [06](../plan/06-licence-analysis.md).
@greluc chose
GPL-3.0-or-later on 2026-12-07 (O-4) and allowed taking code from compatible sources after a
licence check per source.

## Decision

We will license our own code and documentation as **`GPL-3.0-or-later`**, except what rule 12
names, with the DCO and the Individual CLA (`CLA.md`, O-3), and:

1. **take code only from cleared sources:** code from a source whose licence can be distributed
   under GPL-3.0-or-later (permissive licences, Apache-2.0, MPL-2.0 without the "Incompatible With
   Secondary Licenses" notice, LGPL, GPL-2.0-or-later and GPL-3.0-or-later) may be
   copied or ported once the source has a row in the register of cleared sources
   ([06](../plan/06-licence-analysis.md) §7): licence verified in the source files themselves,
   scope of what is taken, and the date. Adopted code keeps its authors'
   copyright notices in the SPDX header of every file it reaches, and its origin is named in the
   commit message. Code under GPL-3.0-only (FPLedit; Templot5 and the BiDiB tools unless their
   files say "or later") is never taken, because it would keep the product from a later GPL
   version (decided by @greluc on 2026-12-09);
2. **never take GPL-2.0-only code or data into the product** (JMRI): it is reached only at arm's
   length, as a separate process over a protocol (the JMRI backend, ADR-0003) or as data imported
   from the user's own installation or from a download the user starts. The app offers a download
   the user starts at JMRI's own source, and the project builds no package of JMRI's data; a package
   of JMRI's unmodified decoder definitions may be listed in the project's package index only under
   rule 4 and an ADR of its own, never as part of the program or of our own data (O-60, O-23);
3. **reimplement everything else:** features, workflows and behaviour of any tool, and the code of
   any source without a register row, are rebuilt from public documentation and observation; no UI
   text, icons, manuals or screenshots of other tools are copied;
4. **data files of other tools** (XTrackCAD parameter files, JMRI decoder definitions and signal
   systems) are imported from the user's own installation or from a download the user starts at the
   original source (O-60). The program and every release of the project never contain them. Imported
   entries keep their origin and licence; packages the app builds, Project templates and submissions
   to the article database leave them out, and a Project or a file that carries definitions keeps
   only a reference to them ([04](../plan/04-architecture.md) §2). The project's package index lists
   a package of third-party data only when every file states its licence, that licence is free in
   the sense of the Open Definition, every notice it requires travels with the package
   ([06](../plan/06-licence-analysis.md) §5), the files are unmodified or each change is marked with
   its date and its source offered, and nothing in it comes from a source whose terms forbid reuse.
   Changed 2026-12-10 with @greluc's approval (O-23);
5. implement formats and protocols from their documentation and from observed behaviour, after
   reading the terms of the specification, and only where the terms as read carry it without legal
   counsel or a request to the rights holder, otherwise after 1.0; never from the LocoNet Personal
   Edition; a specification whose terms restrict reproduction (the Z21 LAN protocol, BiDiB, the ECoS
   and Märklin documents) is never committed, shipped, quoted or retold in the repository, and code
   cites it only by section; import an undocumented format of a commercial product only after O-21
   and an accepted ADR for that format, and not before 1.0; commercial tools are never decompiled.
   Changed 2026-12-10 with @greluc's approval (O-21);
6. build our own Catalogue data from our own measurements and individual facts per article, each
   entry naming its source; never by a systematic transfer of a manufacturer's tables, catalogue or
   website, never from a source whose terms forbid reuse, and never by extracting another tool's
   library wholesale (EU database right, O-23); our Catalogue data is published as the open article
   database under the ODbL (O-22, R-LIB-9). Because the FSF lists the ODbL as incompatible with the
   GPL, the starter set and the article-database releases are kept as data files next to the
   program, never compiled into the binary (06 §4, §5). Changed 2026-12-10 with @greluc's
   approval: the sources of our own data, and O-23 confirmed the separate data files;
7. use other products' names only to describe compatibility, never their logos;
8. start every `.rs` file with these two lines, followed by a blank line:

   ```rust
   // SPDX-License-Identifier: GPL-3.0-or-later
   // SPDX-FileCopyrightText: The Spurwerk contributors
   ```

   A file with adopted code adds one `SPDX-FileCopyrightText` line per original copyright holder,
   and its `SPDX-License-Identifier` line names what the source's licence requires
   ([06](../plan/06-licence-analysis.md) §7): `GPL-3.0-or-later` for a GPL-2.0-or-later or
   GPL-3.0-or-later source, and an `AND` expression
   where a file mixes our code with code under another licence, such as
   `GPL-3.0-or-later AND MPL-2.0`;
9. `cargo-deny` allows only dependency licences that can be distributed under GPL-3.0-or-later;
   GPL-2.0-only, GPL-3.0-only, proprietary and non-commercial licences are denied;
10. license the logo, the app icon and the other brand assets in `branding/` under
    **CC BY-SA 4.0** (O-77). Creative Commons lists GPLv3 as a compatible licence for BY-SA 4.0,
    one way only (checked 2026-12-08), so an app icon built into the program stays distributable
    under GPL-3.0-or-later. Every SVG carries the lines
    `SPDX-License-Identifier: CC-BY-SA-4.0` and
    `SPDX-FileCopyrightText: The Spurwerk contributors` in an XML comment, and
    `branding/README.md` asks that a changed fork use its own name and logo;
11. **bundle fonts and icon sets only from cleared sources:** a font under the SIL Open Font
    Licence 1.1 or a permissive licence, and an icon set under MIT, ISC, Apache-2.0 or a comparable
    permissive licence, each with a row in the register of cleared sources (06 §7) for the exact
    release, the licence read in that release's files. A font with a Reserved Font Name is bundled
    only unmodified, so it is never subset. The licence text and copyright notice of every bundled
    font and icon set ship with every installation and package in the third-party notices, and the
    app shows them. An icon file taken from a set keeps its notice as SPDX lines in an XML comment;
    an icon of our own is licensed like the code. Added 2026-12-09 with @greluc's approval: Noto
    Sans and Noto Sans Mono (O-82) and Tabler Icons are the first such sources.
12. **license specifications, schemas and the theme template under `MIT OR Apache-2.0`**
    (O-62, O-55): the specifications and JSON Schemas in `docs/spec/` (ADR-0016 rule 2), among
    them the token schema of themes, the interface description of extensions and the
    integration API, and the theme template the app exports (ADR-0010 rule 12), so that any
    tool, including GPL-2.0-only ones such as JMRI, may copy them. `docs/spec/README.md` states
    the licence for everything below it, `LICENSE-MIT` and `LICENSE-APACHE` sit in
    `docs/spec/`, a file whose format has comments carries the lines
    `SPDX-License-Identifier: MIT OR Apache-2.0` and
    `SPDX-FileCopyrightText: The Spurwerk contributors`, and the exported template carries both
    lines and both licence texts. Everything else stays `GPL-3.0-or-later`: the bundled themes,
    the language packs (ADR-0006 rule 8), the extension development kit and the bindings it
    generates (ADR-0008 rule 12). CLA 1.1 covers this licence (its § 9, O-56). Added
    2026-12-09 with @greluc's approval.
13. **build rule tables, signal systems and standard values as our own data** (O-72): the NEM, the
    NMRA standards and recommended practices, the ESO and DB InfraGO's Ril 301 feed the rule tables
    (R-CHK), the signal systems (R-CTL-8) and the standard values of the Catalogue (R-LIB-3,
    R-TRK-4) only as values and rules in our own structure, wording and drawings, each entry naming
    its source and edition; the documents' text, tables and figures are never taken. The NEM are
    named as MOROP standards, and the app calls a value conforming to an NEM only where it follows
    the binding standard without deviation (NEM 002). Added 2026-12-10 with @greluc's approval.

## Consequences

- Every idea of every tool stays available; in addition, the code of XTrackCAD and of
  GPL-3.0-or-later projects such as DCC-EX can be ported after its check, which saves
  reimplementing their geometry, protocol and format code.
- The whole product is copyleft: anyone who distributes it or a derivative must publish the
  source under GPL-3.0-or-later. Manufacturers and projects under permissive or GPL-2.0-only
  licences cannot take our code into their own products.
- JMRI's decoder definitions and code remain outside the product whatever we do; the first-run
  experience needs a guided import ("point to your XTrackCAD or JMRI installation") and a starter
  set of our own track definitions.
- Every adopted source costs a licence check and a register row; a source whose files disagree with
  its stated licence is not used.
- No code from a GPL-3.0-only source enters the product, so the product as a whole stays
  distributable under GPL-3.0 or any later version. FPLedit's timetable format is implemented
  from its documentation and files (rule 5), and the turnout designer builds on XTrackCAD and
  on published prototype standards, not on Templot5's code.
- Before 1.0 the Z21 and BiDiB systems have direct backends, while LocoNet, Märklin and ECoS systems
  are reached only through the JMRI backend, and only documented formats of other products are
  imported (rule 5, O-21).
- Any tool, including proprietary and GPL-2.0-only ones, may copy our specifications, schemas
  and theme template (rule 12); the program, the language packs and the development kit stay
  copyleft, so an extension conveyed to others carries a GPL-compatible licence (ADR-0008
  rule 12).
- The CLA keeps a later relicensing possible for what it covers: software to a licence the OSI
  approves, data, documentation and media to a licence conformant with the Open Definition (CLA 1.1
  § 9). Code adopted from other projects (06 §7) keeps its licence and can be relicensed only with
  its authors' consent.
  The GPL-2.0-only versus GPL-3.0 split stays whatever we choose.

## Alternatives considered

- **`MIT OR Apache-2.0`** (initial plan, the analysis's recommendation) — widest outbound freedom
  and every permissive source usable, but no GPL code in the product; GPL-3.0 sources would have
  to be reimplemented (06 §4 A).
- **GPL-2.0-or-later** — can include either GPL family per release, never both, and a GPL-2.0
  release excludes Apache-2.0-only crates (06 §4 C).
- **MPL-2.0, AGPL-3.0, EUPL-1.2** — no gain in inbound freedom for a desktop tool (06 §4 B, E, F).
