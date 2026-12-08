# PDF 2.0 writers and validators for PDF/A-4, PDF/UA-2 and WTPDF

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/13; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which Rust crates write tagged PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF (krilla's current support, pdf-writer, others), what is missing for PDF/UA-2, and which validators check PDF/A-4, PDF/A-4e, PDF/UA-2 and WTPDF (veraPDF and its profiles, other tools), with their licences and how they run in CI?

## Answer

- **No released Rust crate writes PDF/UA-2 or WTPDF with checked conformance today.** `krilla` 0.8.2 comes
  closest: PDF 2.0, validated PDF/A-4, PDF/A-4f and PDF/A-4e export, and a tagging API that writes some
  PDF 2.0 structure roles. Its only accessibility validator is PDF/UA-1, and that is capped at PDF 1.7, so it
  cannot be combined with PDF 2.0 or PDF/A-4.
- **What krilla lacks for PDF/UA-2** (from a third-party veraPDF run in krilla issue #449):
  - a PDF/UA-2 identification (`pdfuaid` part 2, rev 2024);
  - the root `Document` and `Title` in the PDF 2.0 namespace (fixed on `main`, not released);
  - structure destinations, `Ref` on `TOCI` and notes, `FENote` instead of `Note`, and a `Sub` tag;
  - the PDF 2.0 list-numbering values, MathML on formulas, and the WTPDF declaration.
  - The Typst team began its own PDF/UA-2 work in krilla on 2026-10-13. The maintainer says outside
    contributions are unlikely to be merged quickly.
- **`pdf-writer` 0.15.0** is a low-level writer underneath krilla. It has typed PDF 2.0 structure APIs
  (namespaces, PDF 2.0 roles, associated files) and can write any object, but it validates nothing. A tagging
  layer of our own would sit on it (inference). **`printpdf` 0.13.1 writes no tagged structure** and offers
  only PDF/A-1b, PDF/A-2b and PDF/X-1a. **`lopdf`** is an object-model library with no conformance modes.
  **`typst-pdf`** uses krilla and has the same limits: PDF/A-4, -4f and -4e, PDF/UA-1 only.
- **veraPDF 1.30.4** (2026-11-10) is the open-source validator for all four targets:
  - built-in profiles PDF/A-4, -4e and -4f, PDF/UA-1, PDF/UA-2 (alone and with ISO 32005), and WTPDF 1.0
    Accessibility and Reuse;
  - licensed GPL-3.0-or-later or MPL-2.0; profiles under CC BY 4.0;
  - a Java program (Java 8, 11, 17 or 21 for the installer), with official CLI container images
    `verapdf/cli` and `ghcr.io/verapdf/cli` (amd64 and arm64) that bundle a JRE;
  - reports in XML (the default), JSON, HTML, text or raw;
  - it checks only the machine-verifiable PDF/UA rules.
- **No other validator found fits headless Linux CI without a commercial licence.**
  - PAC 2026 is free but runs only on Windows 10 and 11, with no documented command line.
  - axesPAC (REST) and callas pdfaPilot CLI (Linux, `--level 4|4e|4f`) are commercial.
  - Acrobat Preflight could not be read (Adobe refused automated reading).
  - The Matterhorn Protocol 1.1 covers PDF/UA-1 only and states that it does not apply to PDF/UA-2.

| Crate (crates.io, 2026-12-08) | Version, date | Licence | PDF 2.0 | PDF/A-4 / 4f / 4e | Tagging | PDF/UA-2 | WTPDF | `-sys` crates |
|---|---|---|---|---|---|---|---|---|
| `krilla` | 0.8.2, 2026-06-04 | MIT OR Apache-2.0 | yes | validated / validated / validated, no 3D | yes, partly PDF 2.0 roles | no (UA-1 only, ≤ PDF 1.7) | no | none (lockfile at tag) |
| `pdf-writer` | 0.15.0, 2026-05-27 | MIT OR Apache-2.0 | typed PDF 2.0 APIs | no validation | low-level structure writers | no | no | none |
| `printpdf` | 0.13.1, 2026-12-03 | MIT AND BSD-3-Clause | not documented | no (A-1b, A-2b, X-1a only) | none | no | no | none among direct deps |
| `lopdf` | 0.48.0, 2026-12-04 | MIT | object model only | no | no | no | no | none among direct deps |
| `typst-pdf` | 0.15.1, 2026-07-17 | Apache-2.0 | yes (via krilla) | yes / yes / yes (no 3D) | yes | no | not mentioned | not walked |

| Validator | Licence or price | PDF/A-4, 4e, 4f | PDF/UA-2 | WTPDF | Headless Linux CI |
|---|---|---|---|---|---|
| veraPDF 1.30.4 | GPL-3.0+ OR MPL-2.0; free | yes (`4`, `4e`, `4f`) | yes (`ua2`; machine checks only) | yes (`wt1a`, `wt1r`) | yes: CLI script or Docker image |
| veraPDF Arlington | free, image `verapdf/arlington` | PDF object model, not PDF/A | no | no | yes |
| PAC 2026 (axes4) | free, own terms | no | limited PDF 2.0 support | not mentioned | no: Windows 10/11 GUI |
| axesPAC (axes4) | commercial, on request | not stated | PDF/UA, part not named | not stated | REST API; hosting not stated |
| callas pdfaPilot CLI | commercial, 14-day trial | yes (`--level 4`, `4e`, `4f`) | PDF/UA-1 found, UA-2 not | not found | yes: CLI on Linux |
| Acrobat Pro Preflight | not reached | not reached | not reached | not reached | not reached |

## Findings

### 1. Current editions of the standards

- **ISO 32000-2:2020**, "Document management — Portable document format — Part 2: PDF 2.0".
  - The PDF Association's resolved-errata site lists it, page last modified 2026-11-06
    ([pdf-issues 32000-2-2020](https://github.com/pdf-association/pdf-issues/blob/main/docs/32000-2-2020/index.md), 2026-12-08).
  - EVS shows it valid from 2020-12-11, replacing ISO 32000-2:2017, with no amendment listed
    ([evs.ee](https://evs.ee/en/iso-32000-2-2020), 2026-12-08).
- **ISO 19005-4:2020**, "... Part 4: Use of ISO 32000-2 (PDF/A-4)".
  - EVS: valid from 2020-11-17, no amendment listed ([evs.ee](https://evs.ee/en/iso-19005-4-2020), 2026-12-08).
  - The PDF Association's errata page (last modified 2023-10-06) says a formal dated revision is being
    prepared by ISO TC 171 SC 2 WG 5. It will take in the resolved errata and align the wording with PDF/X-6
    ([pdf-issues 19005-4-2020](https://github.com/pdf-association/pdf-issues/blob/main/docs/19005-4-2020/index.md), 2026-12-08).
- **ISO 14289-2:2024**, "... Part 2: Use of ISO 32000-2 (PDF/UA-2)".
  - EVS: valid from 2024-03-13, no amendment or later edition in its history
    ([evs.ee](https://evs.ee/en/iso-14289-2-2024), 2026-12-08).
  - The PDF Association's errata index names PDF/UA-2 as ISO 14289-2:2024
    ([pdf-issues index](https://github.com/pdf-association/pdf-issues/blob/main/docs/index.md), last modified 2026-11-18).
- **WTPDF 1.0**, "Well-Tagged PDF - Using Tagged PDF for Accessibility and Reuse in PDF 2.0".
  - The errata page exists, last modified 2024-05-29
    ([pdf-issues wtpdf-1](https://github.com/pdf-association/pdf-issues/blob/main/docs/wtpdf-1/index.md)).
  - The PDF Declarations JSON defines `http://pdfa.org/declarations/wtpdf#accessibility1.0` and `#reuse1.0`
    (plus "-validated" variants), and a `#pdfua2-validated` declaration. WTPDF relies on ISO 32000-2 and
    ISO/TS 32005
    ([pdf-declarations.json](https://github.com/pdf-association/pdf-declarations/blob/main/declarations/pdf-declarations.json), 2026-12-08).
  - The PDF Association's press release of 2024-03-11 calls WTPDF a free publication whose accessibility
    rules mirror PDF/UA-2 ([PR Newswire](https://prnewswire.com/news-releases/game-changing-new-free-specification-enables-interoperable-reuse-and-accessibility-for-pdf-302083581.html)).
  - The 1.0.0 date of February 2024 comes only from a search summary of the specification PDF (see "Not reached").
- **ISO/TS 32005:2023** (Tagged PDF nesting rules, which veraPDF's UA-2 and WTPDF profiles use) has resolved
  errata on the same site ([pdf-issues index](https://github.com/pdf-association/pdf-issues/blob/main/docs/index.md)).

### 2. Rust PDF crates on crates.io (API read 2026-12-08)

- `krilla` 0.8.2: newest and only 0.8.2 release, 2026-06-04, MIT OR Apache-2.0,
  <https://github.com/LaurenzV/krilla>, `rust_version` 1.92.
  - It builds on `pdf-writer` ^0.15.0, `subsetter` ^0.2.6 (feature `variable-fonts`), `skrifa`, `xmp-writer`
    and `flate2`.
  - Optional parts: `rustybuzz`, image decoders, `rayon`, `comemo`, and `hayro-write` for embedding PDF pages.
  - Default features: `raster-images`, `simple-text` ([crates.io API](https://crates.io/api/v1/crates/krilla/0.8.2)).
- `krilla-svg` 0.8.1, 2026-06-04, MIT OR Apache-2.0: SVG input via `usvg`/`resvg` and `fontdb`.
- `pdf-writer` 0.15.0, 2026-05-27, MIT OR Apache-2.0, <https://github.com/typst/pdf-writer>.
  - Normal deps: `bitflags`, `itoa`, `memchr`, `ryu`.
- `printpdf` 0.13.1, 2026-12-03, MIT AND BSD-3-Clause, <https://github.com/fschutt/printpdf>, `rust_version` 1.88.
  - Built on `lopdf` ^0.47.0.
  - Its default feature `html` pulls in `azul-layout` and `rust-fontconfig`.
- `lopdf` 0.48.0, 2026-12-04, MIT, <https://github.com/J-F-Liu/lopdf>, `rust_version` 1.88.
- `typst-pdf` 0.15.1, 2026-07-17, Apache-2.0, <https://github.com/typst/typst>.
  - Depends on `krilla` ^0.8.2 and `krilla-svg` ^0.8.1.
  - Enables `flate2` feature `zlib-rs`.
- Other crates turned up by a crates.io search for "pdf/ua", "pdf/a", "wtpdf" and "pdf 2.0". Only the
  metadata and the README were read:
  - `oxidize-pdf` 5.7.0 (2026-12-03, MIT): describes "PDF/A validation"; the README names no PDF/UA-2.
  - `normordis-pdf` 4.0.0 (2026-12-01, EUPL-1.2, 129 downloads).
    - Its README claims PDF/UA-2 and a default PDF/A-4f plus PDF/UA-2 mode.
    - Its CI checks PDF/UA-2 with veraPDF 1.30.2. PDF/A-4f is checked only on output from a separate krilla
      spike, which the README says does not validate its own renderer for PDF/A-4f.
  - `laminapdf` 0.9.0 (2026-12-04, MIT OR Apache-2.0): tagged PDF; no PDF/UA claim found in the README.
  - `pdf2` 1.8.0 (2026-11-18, Unlicense OR MIT): a PDF 2.0 reader and writer.
  - `pdfluent` 1.5.1 (2026-11-21, AGPL-3.0-only OR a commercial licence): PDF/A. The licence fit with
    ADR-0004 was not assessed.

### 3. krilla 0.8.2: documented support

Sources: README and source at tag `krilla-v0.8.2` (commit `3ffdf0588c`, 2026-06-04), read with `gh api`
on 2026-12-08.

- **PDF versions:** the README lists 1.4, 1.5, 1.6, 1.7 and 2.0. PDF 2.0 support came with PR #112
  (merged 2025-03-09).
- **PDF/A:** `validate.rs` defines archival validators A1_A, A1_B, A2_A, A2_B, A2_U, A3_A, A3_B, A3_U,
  **A4, A4F, A4E**.
  - A4, A4F and A4E require PDF 2.0 as both minimum and maximum version.
  - `PDF_A4.md` on `main` maps the clauses of ISO 19005-4 to how krilla meets each one.
  - Embedded files are forbidden in plain A-4 and allowed in A-4f.
  - For A-4e it states that krilla supports **none of the 3D features**.
  - Logical structure is optional under PDF/A-4, so krilla enforces no tagging in that mode.
- **PDF/UA:** the accessibility enum has only **UA1**.
  - Its minimum version is PDF 1.4 and its **maximum is PDF 1.7**. `PDF_UA1.md` says the same.
  - krilla 0.8.0 introduced several validators at once (one archival and one accessibility, PR #352). The
    builder fails when their version ranges do not overlap, so A4 (PDF 2.0 only) with UA1 (≤ 1.7) is refused
    (reading of `ValidatorsBuilder::finish`).
  - The Typst documentation says the same for Typst: PDF/UA-1 cannot be combined with PDF 2.0 or with PDF/A-4
    ([typst.app/docs/reference/pdf](https://typst.app/docs/reference/pdf/), Typst 0.15.1, 2026-12-08).
- **PDF/UA-2, WTPDF:** neither appears in the README, the source or the configure documents at the tag or on
  `main` (2026-12-08).
- **Tagging API** (module docs of `interchange/tagging`):
  - You switch tagging on in the serialise settings, build a `TagTree` of `TagGroup`s with `Tag`s, and mark
    content with `start_tagged`/`end_tagged` on a `Surface`.
  - Link annotations are added with `add_tagged_annotation`.
  - Every identifier must have exactly one parent, or the export fails. An unbalanced `start_tagged` panics.
  - The docs point to `typst-pdf` as a reference user.
  - In PDF 2.0 mode, 0.8.2 writes these in the PDF 2.0 namespace (`kind_2`): Part, Sect, Div, Caption, P,
    L/LI/Lbl/LBody, table roles, Span, Link, Annot, Figure, Formula, Form, NonStruct, Hn, Strong and Em.
  - Article, BlockQuote, TOC, TOCI, Index, Quote, Note, Reference, BibEntry and Code are written as PDF 1.7
    roles. `Title` is role-mapped as a custom name.
- **Fonts:**
  - The README claims subsetting of CFF- and TrueType-flavoured OpenType fonts, colour fonts included.
  - `PDF_A4.md` says fonts are always embedded with Identity-H, `ToUnicode` and `CIDToGIDMap`.
  - The `.notdef` glyph is refused, and the OpenType `fsType` field is checked for embedding rights.
- **Testing:** the README describes snapshot tests that are checked against the Arlington PDF model and
  veraPDF in CI, and visual tests in several viewers. CI (`.github/workflows/ci.yml` on `main`):
  - installs Java 17 (Temurin);
  - downloads the veraPDF dev installer 1.31.40 and veraPDF-Arlington 1.31.39 from `software.verapdf.org`;
  - installs them headless with IzPack auto-install XML files;
  - runs `verapdf --format text` on all `validate*.pdf` outputs without `--flavour`, so the flavour is
    auto-detected;
  - also runs `pdfcpu validate -m strict` (a fork) and Ghostscript.
- **`main` after 0.8.2** (commits up to 2026-12-08):
  - #450 (2026-10-08) writes the root `Document` and `Title` in the PDF 2.0 namespace.
  - Custom XMP metadata (#486), signature form fields (#479), and `Document::finish_relaxed` (#500).
  - `main` depends on git revisions of `pdf-writer`, `subsetter`, `xmp-writer` and `hayro-write`
    (workspace `Cargo.toml`), so it cannot be used under a crates.io-only rule until those are released (inference).

### 4. Known gaps for PDF/UA-2 and WTPDF

- **Krilla issue #449** (opened 2026-10-08, open; by a third party, who says the branch was written with an
  AI assistant). veraPDF 1.30.3's "PDF/UA-2 + Tagged PDF" profile was run on krilla's PDF 2.0 output. Failures
  ([#449](https://github.com/LaurenzV/krilla/issues/449)):
  - clause 5: no PDF/UA-2 identification;
  - 8.11.2: no `DisplayDocTitle`;
  - 8.2.5.2: the root `Document` is not in the PDF 2.0 namespace;
  - 8.8: destinations are not structure destinations;
  - 8.2.5.8: a `TOCI` has no `Ref`;
  - 8.2.5.14: `Note` is used instead of `FENote`;
  - 8.10.2.3: a widget without `Lbl` has no `Contents`.
  - Listed as not done:
    - the `NoteType` attribute;
    - the PDF 2.0 list-numbering values (8.2.5.25);
    - MathML on formulas, which the reporter says UA-2 requires and veraPDF does not check;
    - **the WTPDF declaration**.
  - A later comment adds that `P` inside `Code` breaks ISO 32005 nesting, and that a `Sub` tag is needed.
    krilla has no `Sub` tag.
  - The reporter's branch claims UA-2 conformance, alone and with PDF/A-4. It is not merged.
  - Maintainer reply (2026-10-08): someone who knows the PDF specification well must review PDF/UA-2 work,
    and review time is the bottleneck. An external contribution is unlikely to be merged easily.
  - A Typst team member replied (2026-10-13) that PDF/UA-2 had moved up in priority and that he would
    implement it from scratch, using the spec, examples and veraPDF.
  - Only #450 has been merged since.
- **Typst tracking issue #7006** ("PDF/UA-2", open, labels `pdf`, `tracking-issue`, `accessibility`) has no
  plan beyond the third-party prototype ([typst#7006](https://github.com/typst/typst/issues/7006), 2026-12-08).
- **What exists in `pdf-writer` 0.15.0** (source at tag `v0.15.0`), for a tagging layer of our own:
  - `StructElement::kind_2` with a PDF 2.0 namespace reference;
  - `namespaces`, `namespace`, `ref` attributes marked PDF 2.0+;
  - associated files with `AFRelationship`, including the PDF 2.0 relationships for schema data;
  - core writers for arbitrary objects (`Chunk::indirect`).
  - The crate docs say it neither allocates nor validates references, and point to the specification for
    validity. Its `AnnotationType` enum has no 3D or RichMedia annotation, so a U3D annotation for PDF/A-4e
    would have to be written as raw dictionaries (inference).
- **printpdf**: its README says it writes no tagged structure, and that PDF/UA and PDF/X-4 get only the
  identification and output intent
  ([README](https://github.com/fschutt/printpdf/blob/master/README.md), branch `master`, pushed 2026-12-05).
- **lopdf**: its README describes document manipulation, object streams and encryption, with no conformance
  modes ([README](https://github.com/J-F-Liu/lopdf), 2026-12-08).

### 5. Native code in the dependency trees

- **krilla and krilla-svg** (reachable set in `Cargo.lock` at tag `krilla-v0.8.2`, all workspace features,
  krilla's dev-deps `parley` and `pretty_assertions` excluded):
  - krilla reaches about 90 packages and krilla-svg about 110. **Neither reaches a `-sys` crate.**
  - The only binding crates are `libc` (through `parking_lot_core`, and `memmap2` for krilla-svg) and
    `windows-link`.
  - The lockfile does contain `yeslogic-fontconfig-sys`, `libdeflate-sys`, `core-foundation-sys`, `js-sys`,
    `linux-raw-sys` and `windows-sys`, but only through test and dev crates.
  - `flate2` resolves to `miniz_oxide`.
- **flate2** 1.1.11 (crates.io, 2026-11-06): the default features are `rust_backend` (`miniz_oxide`) and
  `runtime_detection`. `libz-sys` and `libz-ng-sys` are optional and come only with the `zlib*` features.
- **pdf-writer** 0.15.0: its four normal dependencies and their tree hold no `-sys` crate (its own
  `Cargo.lock` at `v0.15.0`, dev-deps excluded).
- **printpdf** 0.13.1 (crates.io dependency list):
  - No `-sys` crate among the direct dependencies.
  - `js-sys`, `web-sys`, `wasm-bindgen` and `getrandom` are limited to wasm targets.
  - The repository has no `Cargo.lock`, so the transitive tree (`allsorts-azul`, `azul-*`, `rust-fontconfig`)
    was not walked.
- **lopdf** 0.48.0: no `-sys` crate among the direct dependencies; transitive tree not walked (no lockfile).

### 6. veraPDF

- **Releases:**
  - Library v1.30.4 published on GitHub 2026-11-10 (notes dated 2026-11-09); v1.30.3 on 2026-10-09
    ([releases](https://github.com/veraPDF/veraPDF-library/releases)).
  - 1.30.3 and 1.30.4 fix several security advisories (XXE, local file disclosure through XSLT policies,
    resource exhaustion).
  - Odd minor versions (1.31.x) are development builds ([verapdf.org/software](https://verapdf.org/software/)).
- **Licence:**
  - Library and apps: GPLv3+ and MPLv2+ dual licence (README, LICENSE.GPL, LICENSE.MPL).
  - veraPDF REST: MIT since 1.30.
  - Validation profiles: CC BY 4.0 (profiles README).
- **Profiles on branch `rel/1.30`** (rule counts by `<rule` elements):

  | File | Flavour | Rules | Description |
  |---|---|---|---|
  | `PDF_A/PDFA-4.xml` | `PDFA_4` | 109 | ISO 19005-4:2020 |
  | `PDF_A/PDFA-4E.xml` | `PDFA_4_E` | 109 | ISO 19005-4:2020, Level E |
  | `PDF_A/PDFA-4F.xml` | `PDFA_4_F` | 109 | ISO 19005-4:2020, Level F |
  | `PDF_UA/PDFUA-1.xml` | `PDFUA_1` | 106 | ISO 14289-1:2014 |
  | `PDF_UA/PDFUA-2.xml` | `PDFUA_2` | 92 | ISO 14289-2:2024 |
  | `PDF_UA/PDFUA-2-ISO32005.xml` | `PDFUA_2` | 1728 | ISO 14289-2:2024 and ISO 32005 |
  | `PDF_UA/WTPDF-1-0-Accessibility.xml` | `WTPDF_1_0_ACCESSIBILITY` | 1724 | WTPDF 1.0 Accessibility |
  | `PDF_UA/WTPDF-1-0-Reuse.xml` | `WTPDF_1_0_REUSE` | 1711 | WTPDF 1.0 Reuse |

  - The profiles README marks the WCAG 2.2 profiles in the same folder as experimental. Read in context, that
    note covers WCAG, not UA-2 or WTPDF (inference).
  - Recent changes:
    - 1.30: `pdfuaid:rev` and `pdfaid:rev` validated.
    - 1.30.3: a rule that PDF/UA-2 and WTPDF require PDF 2.0; PDF/A-4 fixes.
    - 1.30.4: a UA-1/UA-2/WTPDF fix.
- **Coverage:** the veraPDF validation page says it performs only machine-verifiable checks for PDF/UA, and
  refers to the Matterhorn Protocol for the rest ([docs.verapdf.org/validation](https://docs.verapdf.org/validation/)).
  The same page lists PDF/A-4 without naming 4e or 4f.
- **Java:**
  - The apps README says the installer needs Java 8, 11, 17 or 21. The library README lists Java 8, 11, 17,
    21 or 25 for building.
  - 1.30 added Java 25 support and ended PDFBox support.
- **Command line** ([docs.verapdf.org/cli/validation](https://docs.verapdf.org/cli/validation/); page examples show 1.30.4):
  - `-f`/`--flavour` takes `4`, `4e`, `4f`, `ua1`, `ua2`, `wt1a`, `wt1r` (and the older PDF/A levels). `0`
    or no option means auto-detection from the XMP metadata.
  - With several claims based on the same PDF version, veraPDF validates against all of them by default.
    `-f` restricts the run to one profile.
  - `-df` sets the fallback flavour (default 1b). `-p` loads a custom profile.
  - `--format` takes `xml` (the default, the machine-readable report, also called `mrr`), `json`, `html`,
    `text` and `raw`. Other options: `--maxfailuresdisplayed`, `--recurse`, `--nonpdfext`, and parallel
    processes.
- **Exit codes** (`CliConstants.java` on the `integration` branch):
  - 0: all files conform to the selected profile(s);
  - 1: at least one does not;
  - 2: bad parameters;
  - 3: out of memory;
  - 4: no files;
  - 6: I/O error;
  - 7: parse failure;
  - 8: encrypted files;
  - 9: veraPDF exception;
  - 10: JAXB error;
  - 11 and 12: process start or interruption.
- **Containers:**
  - The CLI `Dockerfile` builds a jlink JRE from `amazoncorretto:11-alpine-jdk` on `alpine:3.24`. It runs as
    an unprivileged `verapdf` user with working directory and volume `/data`, and its entrypoint is the
    veraPDF CLI ([veraPDF-apps Dockerfile](https://github.com/veraPDF/veraPDF-apps/blob/integration/Dockerfile)).
  - Release tags push `verapdf/cli:<tag>` and `:latest` to Docker Hub, and `ghcr.io/verapdf/cli:<tag>` and
    `:latest` to GHCR, for linux/amd64 and linux/arm64 (workflows `push-dockerhub.yml`, `push-github.yml`).
  - Docker Hub shows `verapdf/cli:v1.30.4` (amd64, arm64; updated 2026-12-03), and also `verapdf/rest` and
    `verapdf/arlington` v1.30.4 ([Docker Hub API](https://hub.docker.com/v2/repositories/verapdf/cli/tags), 2026-12-08).

### 7. Other validators

- **PAC (axes4):**
  - The current build is 26.1.3.0 of 2026-12-02 ([release notes](https://pac.pdf-accessibility.org/en/resources/release-notes)).
  - It is free under axes4's General Terms, on Windows 10 and 11 with .NET Framework 4.8 or later. An MSI
    exists for silent installation ([download](https://pac.pdf-accessibility.org/en/download)).
  - Release 24.3.0.0 (August 2024) supports PDF 2.0 only to a limited extent. The newest notes do not
    mention PDF/UA-2.
  - PAC 2026 checks PDF/UA (part not named) and WCAG 2.2 AA
    ([introduction](https://pac.pdf-accessibility.org/en/resources/quickstart-guide/introducing-pdf-accessibility-checker-2026)).
  - No command-line or headless mode is documented, so it is not usable in Linux CI (inference).
- **axesPAC (axes4):** a REST API on the PAC engine with JSON results and batch processing. It covers the
  machine-verifiable PDF/UA and WCAG requirements (part not named). Price only on request; hosting not stated
  ([axes4.com](https://www.axes4.com/en/technology/axespac)).
- **callas pdfaPilot:**
  - Editions: desktop, server, CLI and SDK. The CLI runs on macOS, Windows and "virtually all Linux systems".
  - 14-day trial, then commercial licences through partners ([product page](https://www.callassoftware.com/en/pdfapilot)).
  - The CLI's `--level` takes `4`, `4e`, `4f` and older levels. The help has a section on PDF/UA-1
    validation; PDF/UA-2 and WTPDF were not found
    ([CLI help](https://help.callassoftware.com/m/62791/l/652752-pdf-a-specific-command-line-options), last updated 2023-09-05).
- **Adobe Acrobat Pro Preflight:** not reached (helpx.adobe.com answered 403).
- **Matterhorn Protocol (PDF Association):** version 1.1, which applies to PDF 1.7 and PDF/UA-1. It states
  that it does not apply to PDF 2.0 or PDF/UA-2. It has 31 checkpoints and 136 failure conditions, labelled
  deterministic or non-deterministic ([Tagged PDF School](https://taggedpdfschool.pdfa.org/matterhorn), 2026-12-08).
  No PDF/UA-2 counterpart was found.
- **Arlington PDF Model:**
  - The PDF Association's machine-readable model of PDF (Apache-2.0)
    ([repository](https://github.com/pdf-association/arlington-pdf-model)).
  - veraPDF ships an Arlington checker as an installer and as the image `verapdf/arlington`. 1.30 added
    auto-detection of the WTPDF extensions. It checks the object model against ISO 32000, not PDF/A or UA.

### 8. Running the validators in CI (inference unless sourced)

- **veraPDF in a container:**
  - Pin `verapdf/cli:v1.30.4` or `ghcr.io/verapdf/cli:v1.30.4` by digest, mount the export folder at `/data`,
    and run one call per flavour (`-f 4`, `-f ua2`, `-f wt1a`, `-f wt1r`), or one auto-detected call.
  - Use `--format json` or `xml` for a machine-readable report, and the exit code (0 or 1) as the gate.
  - The image carries its own JRE, so the runner needs no Java. It is still a Java tool outside the O-12 set.
- **veraPDF from the installer**, as krilla does: a JDK step, a download from `software.verapdf.org`, and an
  IzPack auto-install file. That downloads a tool at CI run time.
- **No other tool runs headless on Linux without a commercial licence:** PAC is Windows-only; pdfaPilot CLI
  and axesPAC are commercial.
- **The human-judgement PDF/UA-2 criteria stay manual** (ADR-0013 rule 7, O-74). The Matterhorn Protocol
  does not cover PDF/UA-2.

## Differences from the plan

1. **`docs/plan/04-architecture.md` §10, PDF row:** names `printpdf` 0.13.1 as a candidate next to krilla.
   - printpdf's README says it writes no tagged structure and supports only PDF/A-1b, PDF/A-2b and PDF/X-1a.
     Other standards get only the identification and output intent.
   - It cannot meet ADR-0013 rule 3 without a tagging and PDF/A-4 layer of our own (inference). The row should
     say so, or drop printpdf.
2. **`docs/open-points.md` O-39, ADR-0013 Context and 04 §10:** say krilla 0.8.2 "documented PDF 2.0,
   PDF/A-4 and PDF/UA-1". That is correct but incomplete:
   - krilla's PDF/UA-1 mode is limited to PDF 1.4–1.7, so in krilla it cannot be combined with PDF 2.0 or
     PDF/A-4.
   - 0.8.2 also has PDF/A-4f and PDF/A-4e validators. The A-4e mode supports none of the 3D features, which
     matters for O-42.
   - Since O-39 was written: the Typst team started PDF/UA-2 work in krilla (2026-10-13), and the maintainer
     considers external PDF/UA-2 contributions hard to merge. This bears on O-39's "upstream contribution
     where licence and maintainers allow".
3. **ADR-0013 Context** says veraPDF's documentation "lists PDF/A-4 without naming 4e".
   - The validation-rules page still does.
   - But the CLI validation page lists the flavours `4e` and `4f`, and the release profiles include
     `PDFA-4E.xml` and `PDFA-4F.xml`.
   - O-42's sub-question whether the O-39 validators check PDF/A-4e: veraPDF has a dedicated 4e profile.
     Whether one file can pass 4e, UA-2 and WTPDF together is still unconfirmed.
4. **O-39** calls veraPDF "a Java application outside the minimal tool set of O-12". That is still true, but
   veraPDF publishes official multi-architecture CLI images with a bundled JRE. Adopting it means one pinned
   container image, not a Java installation on the runner (inference). Worth recording when O-12 and O-39 are
   decided.
5. **04 §6.1, PDF row:** "ISO 32000-2:2020 with the PDF Association's errata collection 2 (2024)".
   - The PDF Association's resolved-errata page for ISO 32000-2:2020 was updated as late as 2026-11-06.
   - The named collection could not be checked (pdfa.org answered 403), so the reference may be outdated
     (uncertain).
6. **04 §6.1 and ADR-0013:** "ISO 19005-4:2020, a dated revision in preparation". This is confirmed by the PDF
   Association's errata page. A search summary (not a primary source) reports the revision at DIS stage, with
   voting closed 2026-01-09; not verified (see below).

## Not reached or uncertain

- **iso.org** (standard pages 75839, 71832, 82278) answered 403 to WebFetch. It was not retried. Editions are
  taken from EVS and the PDF Association's errata site.
- **pdfa.org** (`/resource/iso-32000-2/`, `/resource/well-tagged-pdf-wtpdf/`) answered 403. Not reached:
  - the WTPDF 1.0.0 publication date (February 2024), which comes only from a search-engine summary of the
    specification PDF;
  - the "errata collection 2".
- **WTPDF, PDF/UA-2 and Matterhorn texts** exist as PDFs, which were not opened.
- **ISO 19005-4 revision stage:** a search summary names ISO/DIS 19005-4.2, voting closed 2026-01-09.
  The ISO and national pages were not read (iss.rs refused the connection).
- **helpx.adobe.com** (Acrobat Preflight profiles, system requirements) answered 403. Acrobat's PDF/A-4,
  PDF/UA-2 and WTPDF support and its platforms are unknown.
- **The axes4 support forum** answered 403. A search summary says axes4 expects full PDF 2.0 and PDF/UA-2
  support in PAC around 2027; not verified.
- **callas:** PDF/UA-2 and WTPDF support in pdfaPilot not found. The CLI help page is from 2023-09-05.
- **GHCR:** the package listing needs a `read:packages` token. The GHCR tags are inferred from the publishing
  workflow, not seen.
- **Auto-detection of WTPDF:** whether veraPDF's validation (not Arlington) auto-detects a WTPDF PDF
  Declaration is not confirmed. Running `-f wt1a` and `-f wt1r` explicitly avoids depending on it.
- **Exit codes** were read from the `integration` branch, not the v1.30.4 tag.
- **Krilla issue #449** is a third-party report with an AI-written branch. Its failure list was not reproduced
  here, and the maintainers have confirmed only the namespace fix (#450).
- **Transitive trees** of `printpdf`, `lopdf`, `typst-pdf` and the "other crates" were not walked.
  `libc` and `windows-link` in krilla's tree were not read for build scripts.
- **No official veraPDF GitHub Action** was searched for.

## Sources

- crates.io API, `https://crates.io/api/v1/crates/<name>` and `/<version>/dependencies`: versions, dates,
  licences, repositories, dependency lists and features. Crates: krilla, krilla-svg, pdf-writer, printpdf,
  lopdf, typst-pdf, flate2, fontdb, and the search hits (2026-12-08).
- <https://github.com/LaurenzV/krilla> (via `gh api`): README, `crates/krilla/src/configure/validate.rs`,
  `PDF_A4.md`, `PDF_UA1.md`, `configure/README.md`, `interchange/tagging/mod.rs`, `Cargo.lock` at tag
  `krilla-v0.8.2`, workspace `Cargo.toml` and `.github/workflows/ci.yml` on `main`, v0.8.0 release notes,
  recent commits and open PRs.
- <https://github.com/LaurenzV/krilla/issues/449>: the PDF/UA-2 failure list, the maintainer reply, and
  the Typst team's start on UA-2.
- <https://github.com/typst/typst/issues/7006>: the Typst PDF/UA-2 tracking issue.
- <https://typst.app/docs/reference/pdf/>: Typst 0.15.1 standards; PDF/UA-1 cannot be combined with PDF 2.0
  or PDF/A-4; PDF/UA-2 not supported.
- <https://github.com/typst/pdf-writer> (tag `v0.15.0`): README, `src/lib.rs`, `src/structure.rs`,
  `src/annotations.rs`, `src/files.rs`, `Cargo.lock`. <https://docs.rs/pdf-writer/0.15.0/pdf_writer/>: crate docs.
- <https://github.com/fschutt/printpdf> README: no tagging, PDF/A-1b, A-2b and X-1a only.
- <https://github.com/J-F-Liu/lopdf> README: scope.
- <https://github.com/Normordis/normordis-pdf> README: PDF/UA-2 claim and CI scope.
- <https://github.com/veraPDF/veraPDF-library/releases> (v1.30.1, v1.30.3, v1.30.4): dates, validation
  changes, Docker architectures, security fixes.
- <https://github.com/veraPDF/veraPDF-apps> (`integration`): README (licence, Java, Docker), `Dockerfile`,
  `push-dockerhub.yml`, `push-github.yml`, `CliConstants.java`, `VeraCliArgParser.java`.
- <https://github.com/veraPDF/veraPDF-validation-profiles> (`rel/1.30`, README on `integration`): profile
  files, flavours, rule counts, CC BY 4.0.
- <https://docs.verapdf.org/cli/validation/>: flavours, auto-detection, multiple claims, report formats.
- <https://docs.verapdf.org/validation/>: standards listed; PDF/UA checks are machine-only.
- <https://verapdf.org/software/>: development and release numbering.
- Docker Hub API, <https://hub.docker.com/v2/repositories/verapdf/cli/tags> (also `rest`, `arlington`): tags,
  dates, architectures.
- <https://github.com/pdf-association/pdf-issues> (`docs/index.md`, `32000-2-2020`, `19005-4-2020`,
  `wtpdf-1`): edition identifiers, titles, the revision note for PDF/A-4, last-modified dates.
- <https://github.com/pdf-association/pdf-declarations>: WTPDF and PDF/UA-2 declaration URIs.
- <https://github.com/pdf-association/arlington-pdf-model>: licence and description.
- <https://evs.ee/en/iso-32000-2-2020>, <https://evs.ee/en/iso-19005-4-2020>,
  <https://evs.ee/en/iso-14289-2-2024>: titles, validity dates, history.
- PR Newswire release of 2024-03-11 (PDF Association): WTPDF is free and mirrors PDF/UA-2.
- <https://pac.pdf-accessibility.org/en/download>, `/en/resources/release-notes`, and the PAC 2026
  introduction page: platform, terms, versions, PDF 2.0 note.
- <https://www.axes4.com/en/technology/axespac>: axesPAC scope and sales model.
- <https://www.callassoftware.com/en/pdfapilot> and its CLI help page: editions, platforms, trial, `--level` values.
- <https://taggedpdfschool.pdfa.org/matterhorn>: Matterhorn Protocol 1.1 scope.
- Search-engine summaries (secondary, used only where marked): the ISO 19005-4 DIS stage, the WTPDF 1.0.0
  date, PAC's PDF/UA-2 timing.
