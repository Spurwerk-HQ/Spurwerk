# Licences of packs, specifications, schemas and extensions (O-55, O-62, O-31)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/16; kept on a research branch, never merged. Last reviewed: 2026-12-08.

This is a record of what the sources say, not legal advice. Every conclusion of the author of this
record is marked "(inference)"; @greluc decides whether counsel is needed.

## Question

"What do the legal sources say about: a translation of our Fluent catalogues and a theme made from
our exported template (derivative work or not); licensing specifications and JSON Schemas under
GPL-3.0-or-later versus a permissive licence; extensions that use only the extension interface (the
FSF's GPL FAQ, additional permissions under GPL-3.0 section 7); and the consequence of adopting a
GPL-3.0-only source for the whole product?"

## Answer

- **Translation of our catalogues: an adaptation.** German law treats a translation as an
  adaptation (UrhG § 3) whose publication or exploitation needs the original author's consent
  (§ 23(1)); GPL-3.0 calls adapting a work in a way that needs copyright permission "modify"
  (§ 0) and requires a conveyed modified version to be licensed as a whole under the GPL (§ 5(c)).
  A shared language pack that translates our messages is therefore a GPL-covered work, as far as
  the translated text is itself protected (§ 2(2)) (inference). KDE and Mozilla license
  translations like the program they translate.
- **Theme from the exported template: usually not an adaptation.** Token names belong to the
  format, an interface; ideas and principles underlying interfaces are not protected (Directive
  2009/24/EC Art. 1(2), UrhG § 69a(2)). Values an author chooses are the author's own. A theme that
  keeps our template comments or copies a bundled theme's values contains our material, and that
  material stays under the GPL (inference). The FSF recommends simple permissive terms for
  templates (GPL FAQ #WMS); Drupal treats theme data as outside the GPL unless it is derived from
  GPL material.
- **One reasoning for both (O-55) (inference):** a shared pack needs our licence only for the
  protectable expression it copies or adapts from our files. A translation always adapts our texts;
  a theme normally copies nothing protectable, but the exported template invites copying. The two
  ADRs are consistent under this test; the gap is the unstated licence of the exported templates.
- **Specifications and JSON Schemas (O-62):** the format itself is free to implement whatever the
  licence (06 §1; Art. 1(2) of 2009/24/EC). The licence governs copying the schema files and the
  text, and code generated from them that copies their content (GPL FAQ #GPLOutput, inference).
  The FSF recommends the software's licence for data made for one program, the GFDL or an
  all-permissive licence for documentation, and a lax licence where wide adoption of a free format
  matters. The comparable projects read (JSON Schema, OpenAPI, SchemaStore, Fluent) all use
  permissive licences. Apache-2.0 and Expat combine with GPL-3.0; CC0 and CC BY 4.0 are compatible
  but not meant for software, and CC0 is not OSI-approved.
- **Extensions (O-31):** in the FSF's reading, plug-ins that share an address space, call
  functions and share data structures with the program form one combined program, and programs for
  an interpreter that offers bindings to GPL facilities must be GPL-compatible; the FAQ itself says
  that where the line lies is ultimately a question for judges. An additional permission under
  GPL-3.0 § 7 is an exception to the licence's conditions that only copyright holders can grant,
  that covers only their part, and that anyone conveying a copy may remove. The licence of the
  development kit and generated bindings, which are copied into every extension, matters at least
  as much, and the plan does not state it.
- **A GPL-3.0-only source:** GPL-3.0 into a GPL-3.0-or-later project is "OK" in the FSF's
  compatibility matrix, but § 14 gives the "later version" option only where the code says so. The
  product as a whole can then be conveyed only under GPL-3.0 while the code is in it; a later GPL
  version, a relicensing under the CLA and an O-31 permission cannot reach that code without its
  authors (inference, consistent with ADR-0004).

| Subject | What the sources support | Plan's default | Fits? |
|---|---|---|---|
| Shared language pack | Covered work, GPL as a whole | GPL-3.0-or-later (ADR-0006 rule 8) | Yes; no source cited in the plan |
| Shared theme pack | Author's licence unless it copies our material | Author's licence (ADR-0010 rule 12) | Yes, if the template's own licence is settled |
| Specifications, schemas | Either is lawful; permissive is the norm for comparable specs | GPL-3.0-or-later (O-62) | Open decision; CLA wording matters (O-56) |
| Extensions conveyed | GPL-compatible in the FSF reading; § 7 permission possible | GPL-compatible (ADR-0008 rule 12) | Yes; kit and bindings licence missing |
| GPL-3.0-only source | Whole product GPL-3.0 only while included | Same (ADR-0004) | Yes; side effects on O-31 not named |

## Findings

### 1. A translation of our Fluent catalogues

- UrhG § 3: translations and other adaptations that are personal intellectual creations of the
  adapter are protected as independent works, without prejudice to the copyright in the adapted
  work (https://www.gesetze-im-internet.de/urhg/__3.html).
- UrhG § 23(1): adaptations may be published or exploited only with the author's consent; a new
  work that keeps a sufficient distance from the original is not an adaptation. § 23(2) requires
  consent already for creating an adaptation only in listed cases (film, works of fine art built
  from plans, architecture, database works) (https://www.gesetze-im-internet.de/urhg/__23.html).
  Making a translation for oneself therefore needs no consent; sharing it does (inference).
- UrhG § 2(2): only personal intellectual creations are works; § 2(1) no. 1 names written works
  and computer programs as literary works (https://www.gesetze-im-internet.de/urhg/__2.html). Single
  short strings ("Save") are unlikely to reach that threshold; the catalogue with its wording and
  translator comments as a whole likely does (inference; see "Not reached" on CJEU case law).
- If a Fluent catalogue counted as a computer program, UrhG § 69c no. 2 and Directive 2009/24/EC
  Art. 4(1)(b) reserve its translation and adaptation to the rightholder
  (https://www.gesetze-im-internet.de/urhg/__69c.html,
  https://www.legislation.gov.uk/eudr/2009/24/article/4/adopted). The catalogue is message text
  rather than a program, but the outcome for a shared pack is the same either way (inference).
- GPL-3.0 § 0 defines "modify" as copying from or adapting a work in a fashion requiring copyright
  permission, other than an exact copy; § 2 allows making and running covered works one does not
  convey without conditions; § 5(c) requires a conveyed work based on the Program to be licensed as
  a whole under the GPL (https://www.gnu.org/licenses/gpl-3.0.txt).
- GPL FAQ #TranslateCode: under copyright law a translation is a kind of modification, so the
  translated work falls under the original's licence. The FAQ speaks of code; no FAQ entry
  addresses translations of messages or documentation
  (https://www.gnu.org/licenses/gpl-faq.html#TranslateCode).
- GPL FAQ #GPLRequireSourcePostedPublic: modified versions may be kept private
  (https://www.gnu.org/licenses/gpl-faq.html#GPLRequireSourcePostedPublic).
- Practice: KDE's Licensing Policy, section 7, requires translations of text from library files to
  use the library terms and allows translations of other text to use the library or application
  terms, so translations follow the licence of what they translate
  (https://community.kde.org/Policies/Licensing_Policy). Mozilla keeps Firefox's localised messages
  in `mozilla-l10n/firefox-l10n` under MPL-2.0, the licence of Firefox
  (https://github.com/mozilla-l10n/firefox-l10n). The Translation Project asks translators of many
  packages, GNU packages almost always, to sign a disclaimer so that their translations can be
  distributed freely; it is not an assignment, which presupposes that translators hold rights in
  their translations (https://translationproject.org/html/whydisclaim.html; the last clause is
  inference).
- Result (inference): a language pack shared with others is a modified version of our catalogue
  files and carries the GPL; a regional pack derived from `de-DE` adapts `de-DE` in the same way.
  The translator's own manifest text and credits are not derived.

### 2. A theme made from the exported template

- Directive 2009/24/EC Art. 1(2) and UrhG § 69a(2): protection covers the expression of a program;
  ideas and principles underlying any element, including interfaces, are not protected; Art. 1(3)
  and § 69a(3): originality as the author's own intellectual creation, no other criteria
  (https://www.legislation.gov.uk/eudr/2009/24/article/1/adopted,
  https://www.gesetze-im-internet.de/urhg/__69a.html). 06 §1 records C-406/10 (SAS Institute) for
  data file formats; it was not re-read here.
- A theme pack is data: token names, sRGB values, lengths, references (ADR-0010 rule 3). The token
  names are the pack format, an interface (inference). The values an author sets are their own
  expression, if any.
- GPL FAQ #WMS: templates of a content management system are combined with users' data and the
  result distributed; the FSF therefore recommends simple permissive terms for templates and
  copyleft only for substantial code they call, with a sample exception
  (https://www.gnu.org/licenses/gpl-faq.html#WMS).
- FSF "How to Choose a License for Your Own Work", "Other data for programs": data made for one
  software project should use that software's licence
  (https://www.gnu.org/licenses/license-recommendations.html).
- Drupal's licensing FAQ: modules and themes that interact with Drupal's code are derivative and
  conveyed under GPL-2.0-or-later; the GPL applies to code, not to data such as images; an image
  derived from a GPL image Drupal provides stays GPL; only derivative works are subject to the GPL
  (https://www.drupal.org/about/licensing). WordPress treats themes, which contain PHP, as
  derivative works and admits a "legal grey area" (https://wordpress.org/about/license/).
- The exported template holds every token of the default theme with its comment (ADR-0010
  rule 8). A theme that keeps those comments, or that is the template with a few values changed,
  copies our text and our default values (inference). Whether a palette of default values is
  original enough to be protected is uncertain (§ 2(2); inference).
- Fonts in a theme: the FSF list calls the SIL OFL a free copyleft licence for fonts, and notes that
  a GPL font cannot be embedded in a document unless the document is GPL or the font carries the
  font exception (https://www.gnu.org/licenses/license-list.html;
  https://www.gnu.org/licenses/gpl-faq.html#FontException).

### 3. One reasoning for both (O-55)

- The common test (inference, from §§ 2, 3, 23 UrhG and GPL § 0, § 5): a shared pack needs our
  permission only for the protectable expression it reproduces or adapts from our files.
  - Language pack: translating our messages adapts our text; the pack is a covered work.
  - Theme pack: setting own values against token names copies nothing protectable; the pack is the
    author's work. Keeping our template comments or copying a bundled theme brings GPL material in.
  - A theme derived in the theme editor from another user's theme adapts that theme, whose licence
    then applies.
- Ways to make the outcome predictable (inference): state the licence of the exported templates
  (for themes, an all-permissive licence or a § 7 permission as #WMS suggests, which keeps
  ADR-0010 rule 12 safe); or have the template export and the theme editor write only the tokens a
  user sets, without our comments. Neither changes the language pack result, because the
  translated messages remain adaptations; only a permission on the `en-GB` catalogue itself would.

### 4. Specifications and JSON Schemas (O-62)

- What a licence on a specification controls: copying and adapting the text and the schema files.
  Implementing the format is not controlled: 06 §1 (C-406/10, Directive Art. 1(2)), confirmed for
  Art. 1(2) at https://www.legislation.gov.uk/eudr/2009/24/article/1/adopted.
- A validator or editor that reads our schema at run time treats it as input data (GPL FAQ
  #IfInterpreterIsGPL: an interpreted program is just data to the interpreter; inference by
  analogy). Code generated from the schema that copies its names and descriptions carries the
  schema's licence (GPL FAQ #GPLOutput: copied text in output keeps its licence, the Bison
  example) (inference). Under GPL-3.0-or-later, a non-GPL tool could implement the format but not
  ship our schema files or such generated code (inference).
- FSF recommendations (https://www.gnu.org/licenses/license-recommendations.html, updated
  2022-01-22): programs under GPL-3.0-or-later; libraries for a free format competing with
  restricted ones may use a lax licence such as Apache-2.0 to help adoption (the page adds that for
  Ogg Vorbis this won little); documentation: GFDL for large works, the GNU all-permissive licence
  for short ones, CC0 for small code examples; data for one program: that program's licence.
- GPL FAQ #WhyNotGPLForManuals: the GPL can be used for a manual but is designed for programs; the
  GFDL suits manuals better. #GPLHardware: any copyrightable material can be licensed under the
  GPL. FSF licence list: the GPL can be used for non-software data where the "source code" can be
  identified (https://www.gnu.org/licenses/license-list.html).
- Compatibility (FSF licence list, revision 2026-04-22, same as 06 §4): Expat is compatible with
  the GPL; Apache-2.0 with GPL-3.0, not GPL-2.0; CC0 is compatible but not recommended for software
  because it grants no patent licence, and recommended for non-software works; CC BY 4.0 is
  compatible with all GPL versions and should not be used for software; CC BY-SA 4.0 is one-way
  compatible with GPL-3.0. A permissively licensed schema can therefore still ship inside the
  GPL program (inference).
- OSI FAQ: the OSI does not recommend CC0 for software and did not approve it, because CC0 4(a)
  leaves patent rights unlicensed (https://opensource.org/faq).
- Comparable projects: the JSON Schema specification repository is licensed under BSD-3-Clause or
  AFL-3.0 at the user's choice (README of `json-schema-org/json-schema-spec`); the OpenAPI
  Specification under Apache-2.0 (`OAI/OpenAPI-Specification`, `LICENSE`); SchemaStore under
  Apache-2.0, with no licence rule for contributed or externally hosted schemas in its
  `CONTRIBUTING.md` (`SchemaStore/schemastore`); the Fluent specification and grammar under
  Apache-2.0 (`projectfluent/fluent`, `LICENSE`). KDE's policy names no licence for specifications;
  its documentation is CC-BY-SA-4.0, uncopyrightable files CC0-1.0, other copyrightable data the
  code terms (https://community.kde.org/Policies/Licensing_Policy).
- Contributor coverage: CLA 1.0 § 2 grants a licence to sublicense contributions; § 9 says they
  are distributed under GPL-3.0-or-later and that the grant allows distribution "under another
  licence approved by the Open Source Initiative" should the Project change its licence (`CLA.md`).
  CC0 is not OSI-approved (OSI FAQ), so a CC0 choice would fall outside that wording; whether § 2
  alone covers a permissive licence for part of the project is for O-56 (inference).

### 5. Extensions that use only the extension interface (O-31)

- GPL FAQ #GPLPlugins: fork and exec with simple communication gives separate programs; dynamic
  linking with function calls and shared data structures gives one combined program, an extension
  of both; calling only a plug-in's `main` is a borderline case; shared memory with complex data
  structures is close to dynamic linking (https://www.gnu.org/licenses/gpl-faq.html#GPLPlugins).
- #GPLAndPlugins: if program and plug-ins form one combined program, the plug-in must be under the
  GPL or a GPL-compatible free licence; a program separate from its plug-ins makes no requirement.
  #NFUseGPLPlugins and #GPLPluginsInNF state the reverse cases.
- #IfInterpreterIsGPL: a program run by a plain interpreter is data to it; where the interpreter
  offers bindings to GPL facilities, programs using them must be released in a GPL-compatible way.
  #InterpreterIncompat: such a program is effectively linked to those facilities.
- #MereAggregation: pipes, sockets and command-line arguments usually mean separate programs, but
  not when the semantics of the communication are intimate, such as exchanging complex internal
  data structures; where the line lies is a legal question that judges ultimately decide.
- Applied to the plan (inference): a sandboxed WebAssembly extension runs in the app's process,
  calls host functions through generated bindings and exchanges snapshots and command batches
  (08 §5.3, §5.6). In the FSF's reading that is one combined program. Under EU and German law the
  interface's ideas and principles are unprotected (Art. 1(2), § 69a(2)), so whether an extension
  that contains none of our code is a work based on Spurwerk is not settled by the FAQ.
- What is copied into every extension (inference): the bindings generated from our interface
  description and any development-kit crate compiled in (R-EXT-13, 08 §13). If they are GPL, every
  extension contains GPL code, whatever the plug-in reading. The FSF's own tools solve this with
  explicit permissions: Bison's parser text (#GPLOutput) and the GCC Runtime Library Exception 3.1,
  an additional permission under § 7 that lets code combined with the runtime be conveyed under
  terms of one's choice (https://www.gnu.org/licenses/gcc-exception-3.1.html).
- GPL-3.0 § 7 (https://www.gnu.org/licenses/gpl-3.0.txt): additional permissions are exceptions
  from one or more conditions; one applying to part of the Program applies to that part only; anyone
  conveying a copy may remove them; a contributor may add them to material they added, if they
  hold or can give the copyright permission.
- #LinkingOverControlledInterface and #GPLIncompatibleLibs: only the copyright holders can grant
  such an exception; for other authors' GPL code in the project their approval is needed; others
  who modify the program need not keep the exception. The FAQ's sample text, stated as an
  additional permission under § 7, covers independent modules that communicate only through a
  named interface and lapses for versions that change that interface.
- Precedent for the default: GNOME Shell (GPL-2.0-or-later) requires extensions, as derived works,
  to be distributed under compatible terms (https://gjs.guide/extensions/review-guidelines/review-guidelines.html).
- Companion programs (inference): a separate process over WebSocket is in the "usually separate"
  class of #MereAggregation; because the integration API carries the same read, write and event
  model as extensions (08 §12), the FAQ's "intimate communication" caveat applies.

### 6. Adopting a GPL-3.0-only source

- GPL-3.0 § 14: where the Program states a version "or any later version", the recipient may
  follow that version or any later one; where it names no version, any version ever published;
  a proxy named in the Program can accept later versions (https://www.gnu.org/licenses/gpl-3.0.txt).
  A GPL-3.0-only file offers no later version.
- GPL FAQ #AllCompatibility: copying GPLv3 code into a project under GPLv3-or-later is "OK";
  GPLv2-only into it is "NO". Footnote 2 states for the parallel case that GPLv2-only code keeps
  the combined work conveyable only under GPLv2 while the project depends on it
  (https://www.gnu.org/licenses/gpl-faq.html#AllCompatibility).
- Consequences (inference, from § 7, § 14 and the FAQ):
  - the product as a whole can be conveyed only under GPL-3.0 while the code is in it; our own
    files keep `GPL-3.0-or-later`, and removing the code restores the option;
  - a later GPL version cannot be used for the whole product without that code's authors;
  - the CLA's relicensing grant (CLA § 9) does not reach that code;
  - an O-31 permission for extensions does not cover that code; extensions combined with the whole
    product meet GPL-3.0-only parts the permission does not reach;
  - specifications and schemas are not affected as long as they contain none of that code.
- KDE handles version flexibility with a § 14 proxy: `LicenseRef-KDE-Accepted-GPL` lets KDE e.V.
  accept later versions (https://community.kde.org/Policies/Licensing_Policy). This helps only for
  code whose authors chose it.

## Differences from the plan

| # | File, section | What it says | What the sources say |
|---|---|---|---|
| 1 | `docs/adr/0006-ui-languages-as-fluent-language-packs.md` rule 8; `CONTRIBUTING.md` "Translations" | A translation of our catalogues is a derivative work; a shared pack carries GPL-3.0-or-later | Consistent with UrhG §§ 3, 23(1) and GPL § 0, § 5(c), but no legal source is cited, and it holds only as far as the source text is protected (§ 2(2)). Making a pack for oneself needs no permission (§ 23(1), GPL § 2) |
| 2 | `docs/adr/0010-themes-as-token-based-theme-packs.md` rules 8 and 12; `CONTRIBUTING.md` "Themes"; `docs/plan/06-licence-analysis.md` §6 last paragraph | The exported template holds all tokens with comments; a user theme carries the licence its author states | Holds for a theme of own values (§ 69a(2), Drupal FAQ). Incomplete: a theme that keeps our template comments or bundled values contains GPL material; the template's own licence is not stated; the FSF recommends permissive terms for templates (#WMS). A theme derived from another user's theme falls under that theme's licence |
| 3 | `docs/open-points.md` O-55 | Presents ADR-0006 and ADR-0010 as treating the two packs differently | The sources give one test (copied or adapted protectable expression) under which both ADRs are consistent (inference); the open part is the template licence |
| 4 | `docs/plan/08-extension-system.md` §14; ADR-0008 rule 12; `docs/plan/06-licence-analysis.md` §6 rule 6 | The extension interface is a binding to GPL facilities; extensions conveyed carry a GPL-compatible licence | Matches the FAQ (#GPLPlugins, #IfInterpreterIsGPL). Missing: the FAQ's own caveat that judges decide (#MereAggregation); the EU and German exclusion of interface ideas (Art. 1(2), § 69a(2)) |
| 5 | `docs/plan/08-extension-system.md` §5.6, §13; `docs/plan/03-requirements.md` R-EXT-13 | Development kit with generated bindings, Rust first | No document states the licence of the kit, the interface description or generated bindings, which are copied into every extension (#GPLOutput, GCC Runtime Library Exception) (inference) |
| 6 | `docs/open-points.md` O-31; `docs/plan/08-extension-system.md` §14 | A § 7 permission would allow extensions under any licence; the CLA allows it for contributions | § 7: anyone conveying a copy may remove the permission; the FAQ sample lapses for a changed interface. The CLA's words: § 2 grants sublicensing, § 9 speaks of GPL-3.0-or-later and OSI-approved licences; whether that covers adding a permission is uncertain |
| 7 | `docs/plan/08-extension-system.md` §12, §14; `docs/plan/06-licence-analysis.md` §5 way 1, §6 rule 6 | Companion programs are separate programs and choose their own licence | Sockets usually mean separate programs, unless the communication is intimate, such as complex internal data structures (#MereAggregation); the integration API shares the extensions' data model (inference) |
| 8 | `docs/open-points.md` O-62; `docs/adr/0016-one-main-repository-and-satellites.md` rule 4 | GPL-3.0-or-later "like the rest of the documentation" or a permissive licence | Both lawful. Not recorded in the plan: implementing the format needs no licence; the FSF recommends the GFDL or an all-permissive licence for documentation and a lax licence where adoption of a free format matters; comparable specifications use BSD-3-Clause/AFL-3.0 or Apache-2.0; CC0 and CC BY 4.0 are not meant for software |
| 9 | `CLA.md` version 1.0 § 9; `docs/open-points.md` O-56 | Contributions distributed under GPL-3.0-or-later; relicensing to another OSI-approved licence | CC0 is not OSI-approved (OSI FAQ), so CC0 for specifications or schemas would fall outside § 9's wording (inference); O-56 names O-62 but not this point |
| 10 | `docs/adr/0004-licence-and-third-party-data.md` Consequences | GPL-3.0-only code makes the product GPL-3.0 only while it is in it | Consistent with § 14 and FAQ footnote 2 (stated there for GPLv2-only). Not named: that code is outside any O-31 permission and blocks a later GPL version for the product |
| 11 | `docs/plan/06-licence-analysis.md` §1 "Legal sources" | The current EU text of Directive 2009/24/EC is unverified | Unchanged: Art. 1 and 4 were read again only as adopted (23 April 2009) on legislation.gov.uk; EUR-Lex and InfoCuria again served no content |

## Not reached or uncertain

- **CJEU C-393/09** (graphical user interfaces, 22 December 2010): EUR-Lex
  (https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62009CJ0393 and
  https://eur-lex.europa.eu/legal-content/EN/ALL/?uri=CELEX:62009CJ0393) and InfoCuria
  (https://infocuria.curia.europa.eu/tabs/redirect/juris/liste.jsf?num=C-393/09&language=EN) served
  no text. It would answer whether the look of a UI, and so a theme, can be a protected work under
  Directive 2001/29/EC. Only secondary summaries were seen; none is relied on.
- **CJEU C-5/08 (Infopaq)** on the originality of short text extracts: not read, because EUR-Lex
  and CURIA serve no content to this reader. It would answer whether single UI strings are
  protected.
- **Directive 2001/29/EC**, Articles 2 to 4: the legislation.gov.uk pages
  (https://www.legislation.gov.uk/eudr/2001/29/article/2/adopted) served no article text; the PDF
  (https://www.legislation.gov.uk/eudr/2001/29/pdfs/eudr_20010029_adopted_en.pdf) was not fetched.
  It would answer whether an adaptation right for non-software works is harmonised in the EU.
- **Current consolidated text of Directive 2009/24/EC**: only the version as adopted was read.
- **GNU gettext manual**, "PO Files" (https://www.gnu.org/software/gettext/manual/html_node/PO-Files.html):
  HTTP 429; the PDF manual was not fetched. It would show the default licence line of a PO header.
- **GNOME translation licensing:** no policy page found; only mailing-list threads, which are not
  policy. **Gtk and Qt theme licensing:** not read.
- **Removing "or later":** whether a translator may convey a pack under GPL-3.0-only was not
  checked at the source.
- **C-406/10** was not re-read; 06 §1 records it from the WIPO Lex record.
- Whether a court would follow the FSF's plug-in reading for an in-process WebAssembly sandbox, and
  whether CLA § 2 suffices for a § 7 permission or a permissive specification licence, are
  questions for counsel (O-23, O-56).

## Sources

All read on 2026-12-08.

- https://www.gnu.org/licenses/gpl-3.0.txt — GPL-3.0 §§ 0, 2, 5, 7, 14; version of 29 June 2007.
- https://www.gnu.org/licenses/gpl-faq.html — entries #GPLPlugins, #GPLAndPlugins, #NFUseGPLPlugins,
  #GPLPluginsInNF, #IfInterpreterIsGPL, #InterpreterIncompat, #MereAggregation, #WMS,
  #LinkingOverControlledInterface, #GPLIncompatibleLibs, #TranslateCode, #GPLOutput,
  #WhatCaseIsOutputGPL, #GPLRequireSourcePostedPublic, #WhyNotGPLForManuals, #GPLHardware,
  #FontException, #AllCompatibility; page dated 2026/01/13.
- https://www.gnu.org/licenses/license-list.html — compatibility of Expat, Apache-2.0, CC0, CC BY
  4.0, CC BY-SA 4.0, SIL OFL, ODbL; GPL for non-software data; revision 2026/04/22.
- https://www.gnu.org/licenses/license-recommendations.html — FSF licence recommendations for
  software, libraries, documentation, data for programs; updated 2022/01/22.
- https://www.gnu.org/licenses/gcc-exception-3.1.html — a § 7 additional permission in practice;
  version 3.1 of 31 March 2009.
- https://www.gesetze-im-internet.de/urhg/__2.html, https://www.gesetze-im-internet.de/urhg/__3.html,
  https://www.gesetze-im-internet.de/urhg/__23.html, https://www.gesetze-im-internet.de/urhg/__69a.html,
  https://www.gesetze-im-internet.de/urhg/__69c.html — works, adaptations, programs; UrhG as last
  amended by Art. 2 of the Act of 26 May 2026 (BGBl. 2026 I Nr. 157), per
  https://www.gesetze-im-internet.de/urhg/BJNR012730965.html.
- https://www.legislation.gov.uk/eudr/2009/24/article/1/adopted and
  https://www.legislation.gov.uk/eudr/2009/24/article/4/adopted — Directive 2009/24/EC Art. 1 and
  Art. 4, as adopted on 23 April 2009.
- https://opensource.org/faq — CC0 not OSI-approved; no date shown.
- https://github.com/json-schema-org/json-schema-spec (README, branch `main`) — BSD-3-Clause or
  AFL-3.0.
- https://github.com/OAI/OpenAPI-Specification (`LICENSE`, branch `main`) — Apache-2.0.
- https://github.com/SchemaStore/schemastore (`LICENSE`, `CONTRIBUTING.md`, branch `master`) —
  Apache-2.0; no rule for contributed schemas.
- https://github.com/projectfluent/fluent (`LICENSE`, branch `master`) — Apache-2.0.
- https://github.com/mozilla-l10n/firefox-l10n (`LICENSE`, branch `main`) — MPL-2.0 for Firefox
  localisations.
- https://community.kde.org/Policies/Licensing_Policy — translations, documentation, data, § 14
  proxy; last edited 15 August 2025.
- https://translationproject.org/html/whydisclaim.html — translator disclaimers; last updated
  2026-07-29.
- https://www.drupal.org/about/licensing — themes, code versus data; no date shown.
- https://wordpress.org/about/license/ — themes as derivative works; modified 2023-07-11.
- https://gjs.guide/extensions/review-guidelines/review-guidelines.html — GNOME Shell extension
  licence rule; footer © 2024.
- Repository documents read for context (unchanged): `AGENTS.md`; `docs/open-points.md` O-31,
  O-55, O-56, O-62; ADR-0004, ADR-0006, ADR-0008, ADR-0010, ADR-0016; `docs/plan/06-licence-analysis.md`
  §§ 1, 4 to 6; `docs/plan/07-modularity-and-extensibility.md` §4;
  `docs/plan/08-extension-system.md` §§ 5, 12 to 14; `CLA.md`; `CONTRIBUTING.md`.
