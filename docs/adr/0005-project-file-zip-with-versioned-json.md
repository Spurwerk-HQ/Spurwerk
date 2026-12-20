# ADR-0005 — Project file: ZIP container with versioned, Zstandard-compressed JSON parts

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc. On acceptance its rules were aligned with
  ADR-0013, ADR-0016, ADR-0017, ADR-0020, ADR-0023 and ADR-0024, and the profiles of its
  attachments, archive and frames were added. The media type and file-type identifiers of rule 8
  are decided in [ADR-0038](0038-media-types-and-file-type-identifiers-of-projects-and-packages.md).
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-1, O-9, O-23, O-24, O-43, O-57, O-61, O-62, O-70, O-91 · A3 ·
  [01](../plan/01-review.md) F20 · [04](../plan/04-architecture.md) §2, §5.1, §6, §6.1, §10, §11 ·
  R-NF-6, R-NF-7, R-SEC-2, R-SEC-3, R-EXT-10, R-TRK-12, R-TRK-13, R-IO-14, R-DOC-3 · ADR-0004 ·
  ADR-0008 · ADR-0013 · ADR-0015 · ADR-0016 · ADR-0017 · ADR-0018 · ADR-0020 · ADR-0023 · ADR-0024

## Context

The initial plan leaves the Project format open ("JSON or SQLite"). A Project holds many facets
(track, electrical design, benchwork, control, scenery, timetables) and attachments (background
images, documents). It must open in every later version, be safe to read from strangers, and be
inspectable without the app. JSON of a large layout is verbose and compresses very well.
@greluc asked for the JSON to be compressed with Zstandard (RFC 8878). The Collection and the
Catalogue are separate scopes with other access patterns (04 §2) and are decided separately
(O-9, O-27); the Collection reuses this container (ADR-0023).

By its acceptance, later decisions had changed or added points that the first wording of this
record did not state:

- An entry of third-party data is never embedded; a Project keeps only a reference to it (O-23,
  ADR-0020 rule 1, 04 §2).
- Every JSON file follows the I-JSON profile with the solidus `/` unescaped, and every published
  schema is a JSON Schema 2020-12 (ADR-0013 rule 6, O-57).
- The schemas of a format are generated from the code, compared in CI with its specification in
  `docs/spec/` and frozen once released. They are published with `$id`s below
  `https://spurwerk.org/schemas/` under `MIT OR Apache-2.0` (ADR-0016 rules 2 to 4, ADR-0017
  rule 5, O-61, O-62).
- The Collection uses the same container and copies the compressed bytes of unchanged parts
  (ADR-0023 rule 1). Packages apply the archive limits and path rules of the Project file
  (ADR-0024 rule 1). The fuzz targets run without a sanitizer and rely on the limits enforced
  before decompression (ADR-0018 rule 2).
- A Project never contains code (R-EXT-10, 08 §9.2). Hardware connections, secrets and Depot
  connection details live outside it (R-SEC-3, 04 §2).

The first wording also left these points open:

- how attachments are named and what metadata they carry (R-SEC-3 forbids hidden metadata in a
  Project file);
- what the reader does with a damaged part or with an entry the manifest does not name;
- which features of ZIP and Zstandard a file may use;
- the file's media type.

On 2026-12-20 PKWARE served APPNOTE.TXT 6.3.11 at the address where O-57 had read 6.3.10. The new
edition is marked "PRELIMINARY" and revised 2026-11-06. Its change log names an extra field
`0x9101` with the marker 91, placeholders for compression method 92 and extra field `0x9903`, a
note on method 99 (LZFSE) and typos; none of them touches what a Project file uses. RFC 8878
recommends that decoders support a Zstandard window of up to 8 MB and that encoders stay within it
(§3.1.1.1.2); RFC 9659 makes that a requirement for HTTP only. RFC 8878 also notes that skippable
frames can carry tracking information (§3.1.2).

Decided by @greluc on 2026-12-20. The rules below:

- state these points;
- add the profiles of attachments, archive and frames;
- adopt APPNOTE 6.3.11;
- leave the media type and the platforms' file-type identifiers to O-91.

The container, its parts and `libzstd` are unchanged.

## Decision

We will store a Project as one ZIP file with the extension **`.spwk`** (O-1):

1. **Entries.** The archive holds:
   - `manifest.json`, uncompressed and first. It holds the format ID, the integer schema version of
     the container and the writing app version. It also has one entry per part, with the part's
     name, its own integer schema version and its owner: the core, or an extension's package ID and
     version. Each attachment has an entry with its name, media type and size. The file can thus be
     identified without a decompressor. Before 1.0.0 a pre-release opens only files whose writing
     app version is its own (O-70);
   - one part per facet and the embedded snapshot of the Catalogue entries the Project uses, each as
     JSON compressed into one Zstandard frame and named `<part>.json.zst`. An entry of third-party
     data is not embedded: the snapshot keeps only a reference to it, with its origin, article and
     version (ADR-0020 rule 1, 04 §2);
   - the data of each extension as its own part `ext/<package-id>.json.zst`, kept unchanged when the
     extension is missing or the part is damaged (R-EXT-10, ADR-0008);
   - the attachments of rule 3.

   A Project holds no code, no hardware connection, no secret and no Depot connection detail
   (R-EXT-10, R-SEC-3).
2. **JSON, schemas and versions.**
   - The manifest and every part are JSON in the I-JSON profile of 04 §6 (ADR-0013 rule 6).
   - A JSON Schema 2020-12 for the manifest and for each part is generated from the code and
     describes the decompressed JSON. CI compares it with the specification in `docs/spec/`, and the
     format guard freezes every released version (ADR-0016 rules 2 and 3).
   - The specification and the schemas are published under `MIT OR Apache-2.0`, with `$id`s below
     `https://spurwerk.org/schemas/` (ADR-0016 rule 4, ADR-0017 rule 5, ADR-0004 rule 12).
   - The container and each part migrate forward only, with a test from every released schema
     version.
3. **Attachments** (R-TRK-12, R-TRK-13) are named by the SHA-256 of their content, with an
   extension for their media type. The original file name is not stored; the part that uses an
   attachment holds its title.
   - An image loses its embedded metadata when it is attached (Exif, XMP, IPTC, comments and text
     chunks) without being encoded again; only its orientation and colour profile stay. Every image
     format the app accepts as an image is one it can clean in this way.
   - Every other file stays byte for byte, and the app says when it is attached that the file's own
     metadata travels with the Project.
4. **Reading.** The reader:
   - refuses a file that breaks the archive profile of rule 5 or the frame profile of rule 6, or that
     holds an entry the manifest does not name;
   - opens a Project whose core part is damaged (a failed CRC-32, Zstandard checksum or schema check)
     read-only and names the damaged parts. It offers to save a copy without them, never over the
     original, and offers the newest version in the autosave ring when the ring holds one;
   - opens a file newer than it supports read-only, with a clear message, and never downgrades it
     silently (R-NF-6);
   - bounds the archive size, the entry count, the compressed and decompressed size per part and in
     total, the Zstandard window, the JSON depth and the string lengths (R-SEC-2). It checks a
     frame's declared size against these bounds before decompressing, and decompresses as a stream
     that stops at the bound. It never uses a path from the archive as a file path. M0b sizes the
     values from A3;
   - shares its bounds and the name rules of rule 5 with the Collection (ADR-0023) and with
     packages, whose envelope also allows Deflate (ADR-0024 rule 1);
   - has a fuzz target that covers decompression (ADR-0018).
5. **Archive profile.** The archive follows APPNOTE.TXT in the edition the format register names
   (04 §6.1); since 2026-12-20 that is 6.3.11.
   - Every entry is stored (method 0).
   - Names are UTF-8 with the language encoding flag (bit 11) set. They are relative, use `/` as the
     separator, have no empty, `.` or `..` segments, and are unique.
   - No entry is encrypted. No entry has a data descriptor, a comment, or an extra field other than
     the ZIP64 extended information field (`0x0001`).
   - The archive has no comment and spans one disk.
   - ZIP64 records are written only where a count or a size needs them.
   - Every entry carries the date and time 1980-01-01 00:00, so the archive records no time of
     saving.
6. **Frame profile.** Each part is exactly one Zstandard frame, after RFC 8878 with RFC 9659 in
   the edition of 04 §6.1.
   - The frame declares its decompressed size and carries the content checksum.
   - It has no dictionary and no skippable frame.
   - Its window is at most 8 MB (2^23 bytes), as RFC 8878 §3.1.1.1.2 recommends.
   - `libzstd` writes the frames through the `zstd` crate (O-24), a registered native-code
     exception ([04](../plan/04-architecture.md) §11). `zstd-sys` builds the bundled `libzstd`
     with a C compiler. The `rust-backend` feature is not used, because it depends on a pre-release
     crate.
   - M0b fixes the compression level by measuring save time and file size on the reference
     hardware (A2).
   - Every conforming decoder reads these frames, so the implementation can change later without a
     migration.
7. **Saving.**
   - A save writes the whole container from an immutable snapshot (04 §5.1). It copies the
     compressed bytes of every unchanged part instead of compressing it again (as ADR-0023 rule 1).
   - The writer never writes a file that the reader would refuse: a save that would exceed a bound
     of rule 4 fails before anything is written, and the saved file stays as it was.
   - Saving is atomic through the platform's file service (a temporary file, then a rename), and the
     format crate handles byte streams only (04 §6). Autosave keeps a ring of versions in the data
     root (ADR-0015 rule 8, R-NF-7).
   - No user name, host name, absolute local path or other hidden metadata goes into the file
     (R-SEC-3).
8. **Media type.** The media type of `.spwk` and the file-type identifiers of each platform are
   decided with O-91, before the first installer registers the file type. These are the
   shared-mime-info type, the macOS uniform type identifier and the Windows ProgID.

## Consequences

- Project files shrink to a fraction of plain JSON. A broken part does not make the rest
  unreadable, and each part can be read without the others. With a damaged core part the Project
  can still be read and saved as a copy.
- Inspecting a file needs two standard tools (any unzip tool, then `zstd -d`), or the app; diffs
  work on the decompressed parts.
- A file to which someone added an entry with an archiver no longer opens. It opens again once the
  entry is removed.
- The ZIP library needs no compression codec, so it brings no native code. The only native code of
  the format is `libzstd`, and every build needs a C compiler for it.
- Reading untrusted files runs C code in `libzstd`. The bounds, the frame profile and the fuzz
  target cover it; the window bound also caps the memory a frame can ask for.
- The archive adds nothing that differs between two saves of the same Project, so tests can compare
  the bytes of saved files. The file system's own date is the only time of saving.
- Attaching an image needs a cleaner for each image format the app accepts. A document keeps
  whatever metadata it carries, and the app says so.
- The reader handles ZIP64 records; the bounds of rule 4 stay the upper limit.
- APPNOTE 6.3.11 is marked preliminary. The register's edition is read at the source again before
  the first writer and before every release (R-IO-14), and a later edition updates the register.
- Saving rewrites the whole container, although unchanged parts are copied as they are. For very
  large Projects with many attachments, attachments may later move to a side folder (a new ADR).
- Concurrent editing by several users is not supported by the format.

## Alternatives considered

- **ZIP entries with ZIP method 93 (Zstandard) instead of stored `.json.zst` entries** — one tool
  less for inspection in archivers that support method 93, but not every archiver does. The `zip`
  crate implements the method only through the `zstd` crate; its C backend is native code, and its
  Rust backend depends on a pre-release crate (`libzstd-rs-sys` 0.0.1-prerelease.2, checked on
  crates.io on 2026-12-07).
- **The pure-Rust `ruzstd`** — no native code and a complete decoder, but its encoder offers only
  its fastest level in 0.9.1 (checked on 2026-12-07); @greluc chose `libzstd` (O-24).
- **ZIP with Deflate** — readable by every archiver, but slower than Zstandard at comparable
  ratios.
- **SQLite as the Project file** — incremental and crash-safe, but binary, harder to inspect and to
  bound against hostile input, and bundled SQLite is native code.
- **A single JSON file, optionally `.json.zst`** — simplest, but no attachments and no partial
  reads.
- **A directory of files** — diffable and Git-friendly, but users move, mail and back up single
  files.
- **Attachments with their names and metadata as they are, or decided with the Collection's photos
  in M6** — simplest. But the place, camera and owner in a photo, or a person's name in a file name,
  would travel unseen with every shared Project (R-SEC-3).
- **Opening a Project with a damaged core part for editing without that part** — a save would drop
  the part. @greluc chose read-only with a copy.
- **Ignoring an entry the manifest does not name, or keeping it unchanged** — @greluc chose to
  refuse the file.
- **No ZIP64** — a smaller reader, but a hard ceiling of 65,534 entries and 4 GiB. @greluc allowed
  ZIP64 where it is needed.
- **APPNOTE 6.3.10, the last edition not marked preliminary** — @greluc adopted 6.3.11, because none
  of its changes touches this profile.
- **A window of up to 128 MB** — slightly better ratios at the highest levels, but more memory for
  every reader.
