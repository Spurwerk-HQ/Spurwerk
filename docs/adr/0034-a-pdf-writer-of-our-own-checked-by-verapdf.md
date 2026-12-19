# ADR-0034 — A PDF writer of our own on `pdf-writer`, checked by veraPDF

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-19.

- **Status:** Proposed; the choices were made by @greluc on 2026-12-19 (O-39), and the ADR is
  accepted together with ADR-0013
- **Date:** 2026-12-19
- **Deciders:** @greluc
- **Related:** R-IO-12, R-IO-13, R-IO-15 · O-12, O-39, O-42, O-68, O-74 · ADR-0013, ADR-0016 ·
  [04](../plan/04-architecture.md) §3.5, §6.1, §10, §11, §12 · [05](../plan/05-roadmap.md) M0a, M1

## Context

ADR-0013 makes every PDF a PDF 2.0 file that conforms at once to PDF/A-4 (PDF/A-4f with embedded
data, PDF/A-4e with a 3D model), to PDF/UA-2 and to WTPDF at its accessibility and reuse levels.
It leaves the library and the validators to a spike of M0a and an ADR (rules 7 and 8, O-39). The
research of 2026-12-08 found no released Rust crate that writes PDF/UA-2 or WTPDF, and veraPDF as
the only validator of all four that runs in headless Linux CI without a commercial licence
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/pdf-writers-and-validators/docs/research/pdf-writers-and-validators.md)).

Checked again at the sources on 2026-12-19:

- `krilla` 0.8.2 (2026-06-04) is still its latest release. Its `main` branch writes the root
  `Document` in the PDF 2.0 namespace and custom XMP metadata, but depends on Git revisions of
  `pdf-writer` and other crates; PDF/UA-2 is not merged (krilla issue #449 is open).
- `pdf-writer` 0.16.0 (2026-12-14, MIT OR Apache-2.0, Rust 1.88) is its latest release. It
  writes the PDF 2.0 structure roles (`FENote`, `Sub`, headings), the PDF 2.0 list numbering,
  namespaces and associated files, has no 3D or rich-media annotation type, and validates nothing.
- veraPDF 1.30.4 publishes the CLI image `verapdf/cli:v1.30.4` (2026-12-17, amd64 and arm64, about
  52 MB compressed). It lists the profiles `4`, `4f`, `4e`, `ua2` (PDF/UA-2 with ISO/TS 32005),
  `wt1a` and `wt1r`.

The PDF spike of 2026-12-19
([results](https://github.com/Spurwerk-HQ/Spurwerk/blob/spike/pdf/spike/README.md#pdf)) wrote one
tagged A4 test page with headings, a paragraph, an ordered list, a table with a header row, a
vector drawing with an alternative text and two artifacts. It wrote the page with `krilla` 0.8.2
and with about 630 lines of our own on `pdf-writer` 0.16.0, and checked each file with that image:

- **krilla** passed PDF/A-4 only. PDF/UA-2 failed on clause 5 (no PDF/UA identification), 8.2.4
  (28 structure elements in no namespace), 8.2.5.2 (the root `Document` not in the PDF 2.0
  namespace) and 8.11.2 (no `DisplayDocTitle`); WTPDF also failed on 6.1.2 and 6.1.3 (no
  declarations). krilla 0.8.2 offers no setting for any of them.
- **The writer of our own** passed PDF/A-4, PDF/UA-2 and both WTPDF levels in one file. So did a
  variant claiming PDF/A-4f with the table embedded as CSV, an associated file with
  `AFRelationship Data`, and a variant claiming PDF/A-4e without any 3D content. It embedded the
  font whole, shaped no text and compressed nothing.
- veraPDF checks only the rules a machine can verify. The checks of PDF/UA-2 that need a person
  wait for testers with screen readers (O-74).

## Decision

1. **Writer.** `export-print` writes PDF with a writer of our own on `pdf-writer`. It writes the
   structure tree in the PDF 2.0 namespace with marked content and a parent tree, the XMP metadata
   with the PDF/A-4 and PDF/UA-2 identification and the WTPDF declarations, the sRGB output
   intent, the embedded fonts with their `ToUnicode` maps, and the associated files of PDF/A-4f. It
   renders the `document` of ADR-0013 rule 5, so no crate outside `export-print` knows PDF.
   `krilla` is not used.
2. **Fonts, compression and images.** Fonts are embedded as subsets. The crates that read and
   subset fonts, compress streams and decode raster images are chosen with the dependency set of
   M0 and M1 and verified at their source like every candidate (04 §10). A crate with native code
   needs its row in the native-code register first (04 §11).
3. **Validator.** veraPDF's CLI image `verapdf/cli`, pinned by its digest, checks the PDFs in CI
   on a Linux runner of O-68. veraPDF joins the tool set of O-12 for this check and for
   nothing else; it is a tool of CI and of developers and never ships with the app. A new veraPDF
   version comes in by a pull request that changes the digest and names the version.
4. **What is checked.** The conformance tests write every bundled document kind from a synthetic
   test Project. On every pull request that changes `export-print` or a document kind (in
   `document` or `document-builder`), veraPDF checks each of these files against the PDF/A-4
   profile the file claims (`4`, `4f` or `4e`) and against `ua2`, `wt1a` and `wt1r`. A failed rule
   fails the check.
5. **On a developer's machine.** `cargo xtask check` runs the same check when Docker is available
   and otherwise reports visibly that it skipped it. CI always runs it.
6. **krilla once more.** When `krilla` publishes a release that writes PDF/UA-2, the spike's test
   pages are written with it once more and checked against the same four profiles. If they pass,
   a new ADR proposes moving `export-print` onto `krilla`; until then this decision stands.

The checks that need a person stay as ADR-0013 rule 7 says.

## Consequences

- The PDF export of M1 starts from a path that passed every profile of ADR-0013 rule 3, and it does
  not wait for an upstream release.
- Structure, metadata, fonts, images, colour and compression are our own code and need our own
  tests; veraPDF finds a mistake only once a document kind exercises it.
- The writer can add what later document kinds ask of PDF/UA-2 (structure destinations, `Ref` on
  `TOCI` and notes, `FENote`, `Sub`, MathML) without waiting for a library.
- Font subsetting, the placing of shaped text and raster images are work for M1 that `krilla`
  would have done, and their crates enlarge the dependency set.
- CI runs a Java application in a container. A developer without Docker relies on CI for PDF
  conformance.
- veraPDF has a PDF/A-4e profile. Whether a file with a U3D annotation passes `4e`, `ua2`, `wt1a`
  and `wt1r` together stays open in O-42, and `pdf-writer` has no type for that annotation, so the
  writer writes it as plain dictionaries.

## Alternatives considered

- **`krilla` once it writes PDF/UA-2** — not chosen: no release date is known, and ADR-0013
  releases no PDF without the full profile, so the PDF export of M1 would wait for it. Rule 6 keeps
  the option open.
- **`krilla` 0.8.2 now, with PDF/UA-2 added on top** — rejected: krilla writes the structure tree
  and the XMP metadata itself, and no setting or layer of ours can add the identification, the
  namespace, `DisplayDocTitle` or the declarations.
- **`krilla`'s `main` branch or a fork of it** — rejected: the supply-chain rules allow no Git
  dependencies, and a fork on crates.io would need an ADR of its own (ADR-0016 rule 8) and would be
  ours to maintain.
- **An upstream contribution of PDF/UA-2 to `krilla`** — rejected: its maintainer expects outside
  contributions to be hard to merge, and the Typst team is writing its own.
- **`printpdf`, `lopdf` or another crate** — rejected: none writes tagged structure with the
  conformance ADR-0013 needs (research of 2026-12-08).
- **veraPDF through its installer and a Java runtime on the runner** — rejected: more moving parts
  than one image pinned by digest.
- **A commercial validator (callas pdfaPilot, axesPAC) or PAC 2026** — rejected: licence costs, or
  a Windows program without a command line.
- **No validator in CI** — rejected: ADR-0013 rule 7 and 04 §12 require an independent validator.
- **Docker as a requirement of `cargo xtask check`** — rejected: every contributor would need
  Docker for a check that CI runs anyway.
