# Check of exported PDFs

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

The criteria of PDF/UA-2 that a program cannot judge (ADR-0013 rule 7). veraPDF has already
validated every document kind in CI; a file that fails there is not checked here. @greluc runs this
check once before 1.0, on the release candidate that becomes 1.0, with NVDA on Windows (O-73). Once
a tester is available, every bundled document kind is checked per release (O-74). A finding does not
hold 1.0 up.

## 1. Platforms and screen readers

| Platform | Screen reader and viewer | Who |
|---|---|---|
| Windows 11 | NVDA with a PDF viewer that passes on tags; note both versions | @greluc, before 1.0 |
| Linux and macOS | Orca and VoiceOver | **Waits for testers and a Mac (O-74)** |

## 2. The layout book

1. Open the sample Project with content for every facet: track on two levels, wiring, feeders,
   addresses, vehicles, a parts list and a timetable. It holds no personal data.
2. Export a layout book that combines **every document kind of the release**. Take the list from
   [03](../plan/03-requirements.md) §4.14, not from memory. *Check: the contents page names each
   kind.*
3. Export it a second time in German.
4. Run veraPDF on both files as CI does. *Check: PDF/A-4, PDF/UA-2 and WTPDF pass.*

## 3. Steps, for each document kind

The critical workflow is: find a document in the book, read it, and take a value from it to the
layout.

| | Step | Expected |
|---|---|---|
| ☐ | **Reading order:** read from the first to the last page of the kind | The order matches the meaning; running headers and page numbers do not interrupt |
| ☐ | **Headings:** go from heading to heading, and use the bookmarks | Every section is reached; levels have no gap; bookmarks carry the same words |
| ☐ | **Table headers:** go through a table cell by cell, also after a page break | The right row and column headers are read with each cell |
| ☐ | **Alternative texts:** read every drawing, symbol and photo | The text gives what the picture is there for: a plan names its area and scale and where the same facts stand as a table. Decoration is silent |
| ☐ | **Language:** listen to both files | The voice fits the language; names in another language are marked |
| ☐ | **Links:** follow a cross-reference and come back | The link names its target |
| ☐ | **Values:** look up one value, such as a feeder's address | The value and its unit are read correctly |
| ☐ | **Colour:** print one page in greyscale | No state is lost |

## 4. Recording findings

One table in the pull request of the release with the columns document kind, language, step, what
was found, and issue. Record the platform, screen reader, viewer and their versions, never a person.
Each finding becomes an issue with the label `accessibility`, created with @greluc's yes, and
appears in the conformance statement, which also names every document kind that nobody checked for
this release.

**The result is checked** by comparing the table with the list of document kinds: each kind has an
answer to every step in both languages.
