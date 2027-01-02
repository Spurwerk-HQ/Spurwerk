# ADR-0004 — Licence GPL-3.0-or-later; code from compatible sources after a check per source, everything else reimplemented

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-10.

- **Status:** Accepted on 2026-12-10 by @greluc; its rule 12 superseded in part by ADR-0065
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-3, O-4, O-6, O-31, O-55, O-56, O-60, O-62 · ADR-0003 · ADR-0020 · ADR-0021 ·
  ADR-0022 · [01](../plan/01-review.md) F26 ·
  [06 licence analysis](../plan/06-licence-analysis.md) · [02](../plan/02-tool-survey.md)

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
release notes since version 2.0 of 2007 and announces nothing new (O-23). The full analysis is
[06](../plan/06-licence-analysis.md). @greluc chose GPL-3.0-or-later on 2026-12-07 (O-4) and
allowed taking code from compatible sources after a licence check per source.

On 2026-12-10, before accepting this record, @greluc moved its rules on third-party data, on
others' specifications and rule sources, and on brand assets, fonts and icon sets into ADR-0020,
ADR-0021 and ADR-0022. The rules that moved keep their numbers here as pointers, so that every
reference to the other rules stays valid.

## Decision

We will license our own code and documentation as **`GPL-3.0-or-later`**, except what rule 12 and
ADR-0022 rule 1 name, with the DCO and the Individual CLA (`CLA.md`, O-3), and:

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
   from the user's own installation or from a download the user starts; how JMRI's data may be
   offered is ADR-0020 rule 3 (O-60, O-23);
3. **reimplement everything else:** features, workflows and behaviour of any tool, and the code of
   any source without a register row, are rebuilt from public documentation and observation; no UI
   text, icons, manuals or screenshots of other tools are copied;
4. *moved on 2026-12-10 to ADR-0020 rules 1 to 3: data of other tools;*
5. *moved on 2026-12-10 to ADR-0021 rule 1: others' formats and protocols;*
6. *moved on 2026-12-10 to ADR-0020 rule 4: our own Catalogue data;*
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
10. *moved on 2026-12-10 to ADR-0022 rule 1: brand assets;*
11. *moved on 2026-12-10 to ADR-0022 rule 2: fonts and icon sets;*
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
    2026-12-09 with @greluc's approval;
13. *moved on 2026-12-10 to ADR-0021 rule 2: rule tables, signal systems and standard values.*

## Consequences

- Every idea of every tool stays available; in addition, the code of XTrackCAD and of
  GPL-3.0-or-later projects such as DCC-EX can be ported after its check, which saves
  reimplementing their geometry, protocol and format code.
- The whole product is copyleft: anyone who distributes it or a derivative must publish the
  source under GPL-3.0-or-later. Manufacturers and projects under permissive or GPL-2.0-only
  licences cannot take our code into their own products.
- JMRI's code remains outside the product whatever we do; its data reaches the app only from the
  user's side (ADR-0020).
- Every adopted source costs a licence check and a register row; a source whose files disagree with
  its stated licence is not used.
- No code from a GPL-3.0-only source enters the product, so the product as a whole stays
  distributable under GPL-3.0 or any later version. FPLedit's timetable format is implemented
  from its documentation and files (ADR-0021 rule 1), and the turnout designer builds on XTrackCAD
  and on published prototype standards, not on Templot5's code.
- Any tool, including proprietary and GPL-2.0-only ones, may copy our specifications, schemas
  and theme template (rule 12); the program, the language packs and the development kit stay
  copyleft, so an extension conveyed to others carries a GPL-compatible licence (ADR-0008
  rule 12).
- The CLA keeps a later relicensing possible for what it covers: software to a licence the OSI
  approves, data, documentation and media to a licence conformant with the Open Definition (CLA 1.1
  § 9). Code adopted from other projects (06 §7) keeps its licence and can be relicensed only with
  its authors' consent.
- The split between GPL-2.0-only and GPL-3.0 material stays, whatever licence we choose.

## Alternatives considered

- **`MIT OR Apache-2.0`** (initial plan, the analysis's recommendation) — widest outbound freedom
  and every permissive source usable, but no GPL code in the product; GPL-3.0 sources would have
  to be reimplemented (06 §4 A).
- **GPL-2.0-or-later** — can include either GPL family per release, never both, and a GPL-2.0
  release excludes Apache-2.0-only crates (06 §4 C).
- **MPL-2.0, AGPL-3.0, EUPL-1.2** — no gain in inbound freedom for a desktop tool (06 §4 B, E, F).
