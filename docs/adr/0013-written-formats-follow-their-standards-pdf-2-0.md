# ADR-0013 — Written formats follow their standards; PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, together with ADR-0034, with its rules aligned on
  acceptance with ADR-0022 and ADR-0034, and newer editions, files outside the register, the
  export check, alternative texts of the user's images, CSV, SVG and PNG and the check of PDFs
  before 1.0 decided
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-IO-5, R-IO-7, R-IO-12 to R-IO-14 · R-NF-22 · R-UI-7 · R-UI-24 · R-UI-27 ·
  R-DOC-3 · R-SEC-3 · R-BLD-1 · R-BLD-5 · R-SCN-1 · O-12 · O-36 · O-39 · O-42 · O-57 · O-73 ·
  O-74 · ADR-0005 · ADR-0006 · ADR-0010 · ADR-0012 · ADR-0022 · ADR-0023 · ADR-0034 ·
  [04](../plan/04-architecture.md) §3.3 to §3.6, §6.1, §10, §12

## Context

@greluc asked on 2026-12-07 for a PDF export of everything worth printing or keeping: a view of
the layout, the track plan, parts lists for track and decoders and more. The PDFs are to follow
every standard that applies, in its latest version: PDF 2.0, the archiving standard and the
accessibility standards including Well-Tagged PDF. Every other file format the app writes, JSON
first, is to conform fully to its standard as well.

Checked at the sources on 2026-12-07:

- PDF 2.0 is ISO 32000-2:2020, the second edition; the PDF Association offers it at no cost with
  its errata collection 2 of July 2024.
- PDF/A-4 is ISO 19005-4:2020 and is based on PDF 2.0. It has no conformance levels a, b and u,
  but two optional profiles: PDF/A-4f allows embedded files of any type, PDF/A-4e adds 3D, rich
  media and JavaScript for engineering documents. A dated revision is in preparation.
- PDF/UA-2 is ISO 14289-2:2024 and requires PDF 2.0. Its file-format requirements are identical to
  the accessibility conformance level of Well-Tagged PDF (WTPDF) 1.0.0 of February 2024, which the
  PDF Association publishes; WTPDF also has a conformance level for reuse.
- veraPDF validates PDF/A-4, PDF/UA-2 and WTPDF; it is a Java application.
- `krilla` 0.8.2, the PDF candidate in 04 §10, documents PDF 1.4 to 2.0 and validated export for
  PDF/A-1 to PDF/A-4 and PDF/UA-1; no support for PDF/UA-2 was found. Corrected 2026-12-08: its
  validated export also covers PDF/A-4f and PDF/A-4e, the latter without any 3D feature, and its
  PDF/UA-1 mode is limited to PDF 1.4 to 1.7, so it cannot be combined with PDF 2.0 or PDF/A-4
  (O-39).
- Checked in the PDF spike on 2026-12-19 (O-39, ADR-0034): with veraPDF 1.30.4 a writer of our
  own on `pdf-writer` 0.16.0 wrote one tagged PDF 2.0 file that passed PDF/A-4, PDF/UA-2 and WTPDF
  at both levels, and variants claiming PDF/A-4f and PDF/A-4e passed too; `krilla` 0.8.2 passed
  PDF/A-4 only.
- JSON is RFC 8259 (STD 90, December 2017), which references ECMA-404 normatively; I-JSON
  (RFC 7493, Standards Track, March 2015) is a stricter profile: UTF-8, no surrogate or
  noncharacter code points, no duplicate member names, numbers within IEEE 754 binary64.
- Checked on 2026-12-08 (O-57): ECMA-404 is in its 2nd edition (December 2017). RFC 8259's
  erratum 5318, verified on 2026-05-28, drops the unescaped solidus `/` from the RFC's grammar,
  while ECMA-404 §9 and section 7 of the RFC allow it.
- JSON Schema: json-schema.org names 2020-12 as the current version; a stable release is planned.

Checked at the sources again on 2026-12-20, for the acceptance:

- ISO 32000-2:2020 was confirmed at its systematic review on 2026-03-05. The PDF Association's
  Errata Collection 3 (dated 2026-06-01, published 2026-06-18) replaces collection 2 completely
  and holds the errata resolved up to 1 June 2026. Amendment 1 to ISO 32000-2:2020, which takes a
  subset of them, has been approved for registration as FDIS since 2025-11-07.
- The revision of PDF/A-4, ISO/DIS 19005-4.2 (edition 2), was approved for registration as FDIS on
  2026-12-15 and is not published.
- ISO 14289-2:2024 has no amendment or revision. ISO/TS 32005:2023, which veraPDF's `ua2` profile
  applies, was confirmed on 2026-12-14, and its second edition was cancelled the same day.
- WTPDF 1.0.0 is still current; the PDF Association announces a dot release once tooling defects
  in its file are fixed.
- veraPDF 1.30.4 (the image `verapdf/cli:v1.30.4` of 2026-12-17), `pdf-writer` 0.16.0 and
  `krilla` 0.8.2 are still the latest stable releases, and no `krilla` release writes PDF/UA-2.
- ECMA-404 is in its 3rd edition (December 2026). Its editors' repository `tc39/ecma404` shows
  only editorial changes since the 2nd edition: the white space of the grammar documented, a goal
  symbol JSONText as in RFC 8259, defined terms and print styles; clause 9 still lets the solidus
  stand unescaped. RFC 8259 and RFC 7493 are neither obsoleted nor updated, and JSON Schema
  2020-12 is still the current version.
- RFC 4180 (CSV) allows only printable US-ASCII in its grammar and other character sets through
  the `charset` parameter of its media type (§3). Its revision draft, which would have made UTF-8
  the default, expired in 2025. Microsoft documents that Excel opens a UTF-8 CSV file correctly
  when it carries a byte order mark and otherwise points to its import, and that Excel splits
  fields at the list separator of the Windows region settings, which is `;` in German.
- PNG Third Edition defines the keywords `Title` and `Description` and the `iTXt` chunk with a
  BCP 47 language tag (§11.3.3).
- EN 301 549 V4.1.1 clause 5.10 treats the app as an authoring tool for its documents: within what
  its output format can carry, it supports conforming content, keeps accessibility information
  through transformations and offers a repair where its own check finds a failure (design research
  01 §3.2, O-36).

@greluc asked on the same day for "real 3D in PDF", the model of the 3D view as an interactive 3D
annotation, as an export option the user chooses. He dropped it on 2026-12-19 (O-42, R-IO-15
withdrawn); the facts it rested on are under "Alternatives considered".

## Decision

We will write every file format to its published standard and make every PDF archivable and
accessible:

1. **Format register.** 04 §6.1 lists every format the app writes with its standard or
   specification, the edition, the date it was checked and the validator. A writer conforms fully
   to that edition. Each edition is read at its source before the first writer of its format and
   before every release. A newer edition becomes an open point and is adopted only by @greluc's
   decision, which changes the register, records which readers stay compatible and makes the
   writer follow it; a release conforms to the edition the register names and does not wait for a
   newer one. Reading older editions keeps working.
2. **No format without a specification.** A format without a published standard or specification
   is not written without an ADR of its own. Rules 1 and 2 cover every file the app writes for
   people or for other programs: exports, interchange files, the Project, the Collection,
   packages, settings and schemas. Files that only the app reads, such as the lock file of the
   data root and caches, are outside them. Logs are UTF-8 text with one event per line, in a line
   format of our own that 04 describes (R-NF-22).
3. **PDF profile.** Every PDF is PDF 2.0 and conforms at once to PDF/A-4, to PDF/UA-2 and to WTPDF
   at its accessibility and reuse levels, in the editions the register names. On request a PDF is
   PDF/A-4f and embeds the document's data as CSV or JSON. The 3D view is exported as an image.
4. **PDF content.** Fonts are embedded, under licences that allow it (ADR-0022); text stays text
   and drawings stay vectors; the tag structure, reading order, headings, tables, lists and the
   document language come from the document model; every figure has an alternative text, generated
   from the model and translated like every UI text (ADR-0006) or, for the user's own images,
   entered by the user (rule 10), and a figure marked decorative is written as an artifact; colours
   use an sRGB output intent and the print style (ADR-0010); metadata names the title, the app and
   the date, never a user name, host name or path unless the user enters an author (R-SEC-3).
5. **Document model.** Exporters build a typed document (sections, headings, paragraphs, tables,
   figures with alternative text, page templates, scale) that knows nothing of PDF. Its types and
   the export check of rule 9 live in the layer-1 crate `document`, and `document-builder`
   (layer 2) builds it from the model ([04](../plan/04-architecture.md) §3.3, §3.4). The PDF
   writer, the SVG writer, the PNG writer and the print preview (R-UI-7) render the same
   document, so tags and preview cannot drift apart.
6. **JSON.** Every JSON file follows RFC 8259 and ECMA-404 in the I-JSON profile: UTF-8, unique
   member names, numbers within binary64, integers outside ±(2^53−1) as strings, and the solidus
   `/` unescaped, as ECMA-404 allows; erratum 5318 to RFC 8259 is not followed (O-57). Every
   published schema is a JSON Schema in the version the register names (2020-12), and every
   written file validates against its schema in the tests.
7. **Validation.** Every writer has conformance tests with an independent validator where one
   exists: veraPDF for PDF/A-4, PDF/UA-2 and WTPDF, a JSON Schema validator for JSON, others as the
   register names. veraPDF runs in CI in its pinned container image (ADR-0034, O-39, O-12). The
   criteria of PDF/UA-2 that need a person are checked by a checklist of the runbook: reading
   order, headings, table headers, alternative texts and language. Until testers join (O-74),
   @greluc checks once, on the release candidate that becomes 1.0, a layout book that holds every
   document kind of the release, with NVDA on Windows; a finding becomes an issue, appears in the
   conformance statement and does not hold 1.0 up (O-73). Once a tester with a screen reader is
   available, every bundled document kind is checked per release; until then each release's
   conformance statement names the document kinds no person checked for it.
8. **Library.** The PDF library must write PDF 2.0, PDF/A-4, PDF/UA-2 and WTPDF. ADR-0034 takes a
   writer of our own on `pdf-writer`, after the PDF spike of M0a showed that no released crate
   writes PDF/UA-2 (O-39). No PDF is released that misses the profile of rule 3.
9. **Export check.** Before a document is written, the export dialog shows the findings of the
   export check: a missing title or document language and a figure without an alternative text
   that is not marked decorative, each with its fix in the dialog. A PDF is written only when no
   finding is open. An SVG or PNG export shows the same findings with the same fixes and may be
   written anyway, as it claims no conformance.
10. **The user's own images.** A photo or other image of the user's in a document, such as a
    Collection photo on a data sheet or the cover image of a layout book, gets a suggested
    alternative text generated from the model where the model knows what it shows, for example
    the vehicle of a Collection record. Otherwise the user enters one or marks the image
    decorative. The text or the mark is stored with the image, in its Collection record
    (ADR-0023) or with the Project's attachment (ADR-0005), changed there by a command with undo,
    and used again by every later export.
11. **CSV.** Every CSV file follows RFC 4180 with UTF-8 as its character set (RFC 4180 §3): a
    header row, the comma as separator, CRLF line breaks, quoted fields where a field holds a
    comma, a quotation mark or a line break, numbers with a decimal point and the unit in the
    column header, and no byte order mark. The user guide shows how to open such a file in
    spreadsheet programs through their import, such as Excel's "Data › From Text/CSV".
12. **SVG and PNG.** Every SVG and PNG carries the accessibility information its format can hold
    (EN 301 549 5.4, 5.10): an SVG the document's title, its language as `xml:lang` and the
    alternative text of each figure as `<title>` and `<desc>`; a PNG the title and the alternative
    text as `iTXt` chunks with the keywords `Title` and `Description` and the language tag, and
    never the keyword `Author`.

## Consequences

- PDFs from the app can be archived for decades, read by screen readers and reused by other
  software, and other tools read every written file without surprises.
- PDF 2.0 is newer than PDF 1.7, and some older readers and services handle PDF/A-4 and PDF 2.0
  features less well; the archiving and accessibility gain is worth that.
- The document model, generated alternative texts and validated tagging are real work for every
  document kind; a document cannot be added as a quick drawing.
- A PDF with the user's own photos waits until each has an alternative text or is marked
  decorative; the stored text saves asking twice.
- CI runs veraPDF as a Java application in a container (ADR-0034).
- The register must be kept current, a new edition of a standard means a decision and work on the
  writer, and every release checks the editions first.
- A CSV file opened by a double-click in Excel with German region settings shows each row in one
  column and its umlauts garbled; the import of the spreadsheet program reads it correctly.
- Logs and the app's internal files stay outside the register, so their formats can change
  without a decision.
- A PDF shows the 3D view only as a picture; a reader cannot rotate the model.

## Alternatives considered

- **PDF 1.7 with PDF/A-2 or PDF/A-3 and PDF/UA-1** — wider support in readers and libraries
  today, but not the current standards, and PDF/UA-2 and WTPDF require PDF 2.0.
- **Printing through the operating system's PDF printer** — no work, but no control over tags,
  fonts, archiving or metadata, and different results on each platform.
- **Plain JSON without the I-JSON profile** — allowed by RFC 8259, but duplicate names, large
  integers and other encodings break other readers.
- **Following only de facto behaviour of popular readers** — quick, but files would fail
  validation and archives.
- **Following a newer edition without a decision, or holding a release until it is adopted** —
  rejected on 2026-12-20: a new edition can change what readers accept, so @greluc decides it,
  and the edition the register names is a fixed target for a release, as for the standards of
  ADR-0012.
- **Writing a PDF with open findings of the export check** — rejected: the file would miss
  PDF/UA-2, which R-IO-13 requires of every PDF.
- **Asking for the alternative text of the user's images at every export** — rejected: the same
  photo would be described again for every document.
- **CSV with a byte order mark, or a second variant with `;` and a byte order mark for Excel** —
  rejected on 2026-12-20: a byte order mark lies outside RFC 4180's grammar and breaks readers
  that do not expect it, it does not help Excel with German region settings, which splits at `;`,
  and a variant with `;` is not RFC 4180.
- **Logs as JSON Lines, or every internal file in the register** — rejected: JSON Lines has no
  specification by a standards body, logs are read by people, and files only the app reads have no
  other reader to agree with.
- **Blocking SVG and PNG exports with open findings** — rejected: EN 301 549 5.10 asks the tool to
  make accessible content possible, and an SVG or PNG claims no conformance.
- **Real 3D in PDF** — on request, the model of the 3D view as an interactive 3D annotation with
  the camera views the user chose, under PDF/A-4e instead of PDF/A-4 and still PDF/UA-2 and WTPDF
  (R-IO-15). @greluc asked for it on 2026-12-07 and dropped it on 2026-12-19 (O-42). Checked at
  the sources:
  - PDF/A-4e allows a 3D stream only with the subtype U3D or PRC (ISO 19005-4:2020 Annex B, veraPDF
    rule 6.1.6.1-3), so glTF in PDF (ISO/TS 32007) would not be archivable. U3D is ECMA-363, whose
    4th edition of June 2007 is still the current one (checked 2026-12-19); PRC is
    ISO 14739-1:2014, sold by ISO, with a revision in preparation.
  - No crate on crates.io writes U3D: the only U3D crate, `u3d` 0.1.0, reads it. `pdfcer-3d`
    0.193.0 writes PRC, and `pdf-writer` 0.16.0 has no type for a 3D annotation (checked
    2026-12-19).
  - veraPDF 1.30.4 has the profile `4e`, but its one rule for the 3D stream tests the subtype, not
    the U3D or PRC content; `ua2` and `wt1a` ask a 3D annotation for a `Contents` entry (rules at
    tag v1.30.4, checked 2026-12-19). A file with a 3D annotation was never validated.
  - Acrobat and Acrobat Reader turn the autoplay of 3D content off by default; Mozilla's pdf.js
    closed 3D support as unlikely to be implemented.
