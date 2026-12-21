# ADR-0041 — Photos and documents of the Collection: formats, sizes and metadata

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-21.

- **Status:** Accepted on 2026-12-21 by @greluc, decided on 2026-12-20 under O-87; it supersedes
  the words "with its bytes unchanged" and the last sentence of ADR-0023 rule 2; how HEIC is read
  (rule 1) is superseded by ADR-0051
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-COL-1 · R-COL-8 · R-COL-12 · R-SEC-2 · R-IO-13 · R-IO-14 · R-NF-17 · O-87 ·
  ADR-0005 · ADR-0013 · ADR-0015 · ADR-0023 · ADR-0029 · [04](../plan/04-architecture.md) §6,
  §6.1, §11 · [Depot contract 0.1.0-draft.2](../spec/depot/0.1.0-draft.2/README.md)

## Context

The Collection keeps photos per item (R-COL-1) and documents per item (R-COL-8). ADR-0023 rule 2
stores each photo beside the container, with its bytes unchanged and named by the SHA-256 of its
content, and leaves to M6 whether an import removes metadata such as the place a photo was taken.
It says nothing about documents.

A photo's embedded metadata can hold the place and time it was taken, the camera's serial number
and the owner's name. It would travel into backups, into exports and, with the Depot interface
(ADR-0029), to another service. Images attached to a Project already lose their embedded metadata
except orientation and colour profile (04 §6).

Under O-87 @greluc decided on 2026-12-20 that photos and documents travel in both directions
between Spurwerk and Depot, and which formats, sizes and metadata rules apply. The rules belong
to every photo and document of the Collection, whether the user imports it directly or it comes
from Depot, so they are recorded here and not in ADR-0029.

The media types below are those registered with IANA (registry updated 2026-12-17, checked
2026-12-20).

## Decision

1. **Photo formats.** The Collection accepts photos as JPEG (`image/jpeg`), PNG (`image/png`),
   WebP (`image/webp`, RFC 9649) and HEIC (`image/heic`), up to 20 MiB per photo. HEIC is read
   with a decoder chosen and verified at source before M6: a pure-Rust decoder that passes a check
   with real photos from current phones is chosen first; only if none passes, a native decoder
   (libheif with libde265) with its row in the native-code register (04 §11) and @greluc's prior
   approval of that library. Changed by @greluc on 2026-12-21, while this ADR was Proposed, from
   "a native decoder". Any other format is refused
   with a message that names the accepted ones.
2. **Photo metadata.** An import and every send to Depot remove a photo's embedded metadata except
   its orientation and its colour profile, as for images attached to a Project (04 §6). The image
   data itself is neither decoded nor encoded again; the orientation stays as a minimal metadata
   entry. The photo is stored as written after the removal and named by the SHA-256 of that
   content. Before the import the app says which metadata it removes.
3. **Document formats.** The Collection accepts documents as PDF (`application/pdf`), DOCX
   (`application/vnd.openxmlformats-officedocument.wordprocessingml.document`), XLSX
   (`application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`), ODT
   (`application/vnd.oasis.opendocument.text`) and ODS
   (`application/vnd.oasis.opendocument.spreadsheet`), up to 50 MiB per document. Each is stored
   byte for byte in a documents folder beside the container, named by the SHA-256 of its content,
   and the app says that it keeps the file unchanged.
4. **No macros, no rendering.** A macro-enabled format is refused, and so is a document whose
   package holds macros or scripts. Which package parts mark them is read in ECMA-376 and OASIS
   ODF before the check is written. Spurwerk checks a document's type by its content, not by its
   name, and neither renders nor interprets it. The user opens it with the operating system's
   program for its type, through the portal in the Flatpak.
5. **Untrusted input.** The type checks, the metadata removal and the HEIC decoder read photos and
   documents as untrusted input. They work under explicit limits, including a bound on the pixel
   count before any image is decoded, and each has a fuzz target (R-SEC-2).
6. **Formats the app writes.** Every photo format that the app writes after removing metadata has
   its row in the format register (04 §6.1), with its edition read at the source before its writer
   is written (R-IO-13, R-IO-14). Documents are stored, not written, and stay outside the register.
7. **Like the photos of ADR-0023.** A record refers to its documents by their hash. A document file
   is removed under the same rule as a photo file (ADR-0023 rule 2), and backups take the
   documents that the saved Collection refers to (ADR-0023 rule 6, R-NF-17).
8. **Depot.** Receipts and warranty files read from Depot follow rules 3 to 5 and stay read-only.
   The Depot contract carries the same types and sizes as upload limits.

## Consequences

- The privacy of a photo no longer depends on the user remembering to strip it before an import,
  and what leaves the computer with a photo is what the app showed the user.
- A photo in the Collection is no longer byte-identical to the file the user chose; the original
  stays where the user keeps it.
- The HEIC decoder is pure Rust where one passes the check, otherwise native code. On 2026-12-21
  `heic-decoder` 0.1.1, `heic-rs` 0.1.5 and `heif-oxide` 0.3.0 (MIT OR Apache-2.0) were the
  pure-Rust candidates, young and untested against real photos; `libheif-rs` 3.1.0 needs libheif
  and libde265 (C++, LGPL-3.0-or-later); `heic` 0.2.1 is AGPL-3.0-only and ruled out. The patent
  terms of HEVC apply to every decoder and must be read at source before one is chosen. If no decoder passes, a new ADR changes rule 1 for HEIC; it is not dropped
  silently.
- The format register gains rows for JPEG, WebP and HEIF next to PNG before M6 (04 §6.1).
- The data root gains a documents folder beside the photo folder (04 §8.1), and backups grow with
  the documents they carry.
- The macro check needs the package structure of OOXML and ODF, read from their specifications.
  A document that cannot be checked is refused.

## Alternatives considered

- **Keep the photo bytes unchanged** — the place a photo was taken would reach backups, exports and
  Depot without the user seeing it.
- **Encode every photo again** — removes all metadata, but loses quality and colour information
  each time a photo travels.
- **Convert HEIC to JPEG on import** — needs the same decoder, loses quality and wide-gamut colour,
  and the user would no longer get the original format back from Depot.
- **Refuse HEIC** — the user would have to convert every HEIC photo from a camera or phone first;
  @greluc chose to read HEIC, with a pure-Rust decoder first.
- **Render documents in the app** — a PDF or office renderer is a large attack surface for a
  feature the system's own programs already offer.
- **Record the rules in ADR-0029** — they would bind only Depot, and a photo the user imports
  directly would stay unregulated.
