# ADR-0013 — Written formats follow their standards; PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-19.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-IO-5, R-IO-12 to R-IO-15 · R-UI-7 · R-UI-24 · R-DOC-3 · R-SEC-3 · R-BLD-1 ·
  R-BLD-5 · R-SCN-1 · O-12 · O-39 · O-42 · O-57 · O-73 · O-74 · ADR-0005 · ADR-0006 · ADR-0010 ·
  ADR-0012 · ADR-0034 · [04](../plan/04-architecture.md) §3.5, §6.1, §10, §12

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

@greluc asked on the same day for "real 3D in PDF" as an export option the user chooses. Checked at
the sources on 2026-12-07:

- PDF 1.7 introduced 3D with U3D; PDF 2.0 added PRC, and ISO extensions add STEP AP242
  (ISO/TS 24064) and glTF 2.0 in RichMedia annotations (ISO/TS 32007) (PDF Association, "PDF 3D
  Formats"). U3D is ECMA-363, 4th edition of June 2007, free from Ecma. PRC is ISO 14739-1:2014,
  sold by ISO, with a dated revision in preparation.
- PDF/A-4e allows a 3D stream only with the subtype U3D or PRC (veraPDF rule 6.1.6.1-3, citing
  ISO 19005-4:2020 Annex B). veraPDF's validation profiles contain the PDF/A-4e rules; its
  documentation lists PDF/A-4 without naming 4e. Corrected 2026-12-08: only its page on validation
  rules does so; its command-line documentation names the flavours `4e` and `4f`, and veraPDF
  1.30.4 ships the profiles `PDFA-4E.xml` and `PDFA-4F.xml` (O-42). Whether one file can conform
  to PDF/A-4e, PDF/UA-2 and WTPDF at once could not be confirmed at a source (pdfa.org and iso.org
  refused automated reading of the relevant pages).
- Adobe Acrobat and Acrobat Reader turn the autoplay of 3D content off by default "due to security
  vulnerabilities"; the reader trusts the document once or always, or enables it in the
  preferences. Mozilla's pdf.js closed 3D support as unlikely to be implemented. Support in other
  viewers was not verified.

## Decision

We will write every file format to its published standard and make every PDF archivable and
accessible:

1. **Format register.** 04 §6.1 lists every format the app writes with its standard or
   specification, the edition, the date it was checked and the validator. A writer conforms fully
   to that edition. When a newer edition appears, the register is updated and the writer follows
   it; reading older editions keeps working.
2. **No format without a specification.** A format without a published standard or specification
   is not written without an ADR of its own.
3. **PDF profile.** Every PDF is PDF 2.0 and conforms at once to PDF/A-4, to PDF/UA-2 and to WTPDF
   at its accessibility and reuse levels. On request a PDF is PDF/A-4f and embeds the document's
   data as CSV or JSON. The 3D view is exported as an image unless the user chooses the 3D option
   of rule 9.
4. **PDF content.** Fonts are embedded, under licences that allow it; text stays text and drawings
   stay vectors; the tag structure, reading order, headings, tables, lists and the document
   language come from the document model; every figure has an alternative text generated from
   the model and translated like every UI text (ADR-0006); colours use an sRGB output intent and
   the print style (ADR-0010); metadata names the title, the app and the date, never a user name,
   host name or path unless the user enters an author (R-SEC-3).
5. **Document model.** Exporters build a typed document (sections, headings, paragraphs, tables,
   figures with alternative text, page templates, scale) that knows nothing of PDF. Its types live
   in the layer-1 crate `document`, and `document-builder` (layer 2) builds it from the model
   ([04](../plan/04-architecture.md) §3.3, §3.4). The PDF writer, the SVG writer and the print
   preview (R-UI-7) render the same document, so tags and preview cannot drift apart.
6. **JSON.** Every JSON file follows RFC 8259 and ECMA-404 in the I-JSON profile: UTF-8, unique
   member names, numbers within binary64, integers outside ±(2^53−1) as strings, and the solidus
   `/` unescaped, as ECMA-404 allows; erratum 5318 to RFC 8259 is not followed (O-57). Every
   published schema is a JSON Schema in the current version (2020-12 until a newer stable release),
   and every written file validates against its schema in the tests.
7. **Validation.** Every writer has conformance tests with an independent validator where one
   exists: veraPDF for PDF/A-4, PDF/UA-2 and WTPDF, a JSON Schema validator for JSON, others as the
   register names. veraPDF runs in CI in its pinned container image (ADR-0034, O-39, O-12). The
   criteria of PDF/UA-2 that need a human are checked per release with a screen reader on each
   bundled document kind once a tester with a screen reader is available (O-74); until then the
   release's conformance statement names the document kinds not checked by a human.
8. **Library.** The PDF library must write PDF 2.0, PDF/A-4, PDF/UA-2 and WTPDF. Whether a crate
   does, and how a gap is closed (an upstream contribution where licence and maintainers allow, or
   a tagging layer of our own), is verified in the PDF spike of M0a and decided with an ADR before
   the first PDF export (O-39): ADR-0034 takes a writer of our own on `pdf-writer`. No PDF is
   released that misses the profile of rule 3.
9. **Real 3D in PDF.** On request a PDF that shows the 3D view embeds the model as an interactive
   3D annotation in U3D or PRC (O-42), with the camera views the user chose. Such a file conforms to
   PDF/A-4e instead of PDF/A-4, and still to PDF/UA-2 and WTPDF. The annotation's appearance is a
   2D view of the model, and it carries an alternative text from the document model, so a viewer
   without 3D shows the picture and a screen reader reads the description. The file contains no
   JavaScript. No 3D PDF is released before O-42 confirms that the three profiles combine and the
   validators check them. The user guide names the viewers that show 3D and that some ask the
   reader to allow it.

## Consequences

- PDFs from the app can be archived for decades, read by screen readers and reused by other
  software, and other tools read every written file without surprises.
- PDF 2.0 is newer than PDF 1.7, and some older readers and services handle PDF/A-4 and PDF 2.0
  features less well; the archiving and accessibility gain is worth that.
- The document model, generated alternative texts and validated tagging are real work for every
  document kind; a document cannot be added as a quick drawing.
- PDF/UA-2 may need work in the PDF library first, and validators may add a Java tool to CI.
- The register must be kept current, and a new edition of a standard means work on the writer.
- The 3D option needs a U3D or PRC writer (whether a library offers one is part of O-42), and it
  reaches fewer readers: Acrobat plays 3D only after the reader allows it, and pdf.js not at all.
  The 2D appearance keeps such a PDF useful everywhere.

## Alternatives considered

- **PDF 1.7 with PDF/A-2 or PDF/A-3 and PDF/UA-1** — wider support in readers and libraries
  today, but not the current standards, and PDF/UA-2 and WTPDF require PDF 2.0.
- **Printing through the operating system's PDF printer** — no work, but no control over tags,
  fonts, archiving or metadata, and different results on each platform.
- **Plain JSON without the I-JSON profile** — allowed by RFC 8259, but duplicate names, large
  integers and other encodings break other readers.
- **Following only de facto behaviour of popular readers** — quick, but files would fail
  validation and archives.
- **glTF in PDF (ISO/TS 32007) for the 3D option** — a modern format the app already writes, but
  PDF/A-4e names only U3D and PRC, so the file would no longer be archivable.
- **No 3D in PDF** — simpler, and the image of the 3D view stays; rejected because @greluc asked
  for the option.
