# ADR-0005 — Project file: ZIP container with versioned, Zstandard-compressed JSON parts

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-10.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-1, O-9, O-24, O-57, O-61, O-62 · [01](../plan/01-review.md) F20 ·
  [04](../plan/04-architecture.md) §2, §6, §10, §11 · R-NF-6, R-NF-7, R-SEC-2 · ADR-0008 ·
  ADR-0015

## Context

The initial plan leaves the Project format open ("JSON or SQLite"). A Project holds many facets
(track, electrical design, benchwork, control, scenery, timetables) and attachments (background
images, photos); it must open in every later version, be safe to read from strangers, and be
inspectable without the app. JSON of a large layout is verbose and compresses very well.
@greluc asked for the JSON to be compressed with Zstandard (RFC 8878). The Collection and the
Catalogue are separate scopes with other access patterns (04 §2) and are decided separately
(O-9, O-27); the Collection reuses this container (ADR-0023).

## Decision

We will store a Project as one ZIP file with the extension **`.spwk`** (O-1) whose entries are all
**stored** (ZIP method 0, no ZIP compression), containing:

- `manifest.json`, **uncompressed**: format ID, integer schema version of the container, writing
  app version, and one entry per part with its name, its own integer schema version and its
  owner (the core, or an extension's package ID and version), so the file can be identified
  without a decompressor; before 1.0.0 a pre-release opens only files whose writing app version
  is its own (O-70);
- one part per facet and the embedded snapshot of the Catalogue entries the Project uses, each as
  JSON compressed into a single Zstandard frame and named `<part>.json.zst`;
- the data of each extension as its own part `ext/<package-id>.json.zst`, kept unchanged when the
  extension is missing (ADR-0008);
- attachments as they are (images and photos are already compressed).

We will also:

- generate and publish a JSON Schema per part; the schema describes the decompressed JSON;
- migrate each part forward only, with a test from every released schema version; a newer file
  opens read-only with a clear message;
- save atomically through the platform's file service (temporary file, then rename), while the
  format crate handles byte streams only, and keep a ring of autosave versions in the data root
  (ADR-0015 rule 8);
- bound the archive size, entry count, compressed and **decompressed** size per part and in
  total, the Zstandard window size, JSON depth and string lengths; decompress as a stream that
  stops at the bound; never use a path from the archive as a file path; fuzz the reader including
  the decompression;
- write no user names, host names or absolute local paths into the file;
- compress and decompress with the C library `libzstd` through the `zstd` crate (O-24), a
  registered native-code exception ([04](../plan/04-architecture.md) §11): `zstd-sys` builds the
  bundled `libzstd` with a C compiler; the `rust-backend` feature is not used, because it depends
  on a pre-release crate. The format does not depend on the choice: every conforming decoder
  reads every conforming frame, so the implementation can change later without a migration.

## Consequences

- Project files shrink to a fraction of plain JSON; a broken part does not make the rest
  unreadable, and each part can be read without the others.
- Inspecting a file needs two standard tools (any unzip tool, then `zstd -d`), or the app; diffs
  work on the decompressed parts.
- The `zip` crate needs no compression codec, so it can be used without its default features and
  without native code; the only native code of the format is `libzstd`, and every build needs a C
  compiler for it.
- `libzstd` compresses at every level, so saving can trade speed for size; reading untrusted files
  runs C code, which the limits above and the fuzz target cover.
- Saving rewrites the whole container; for very large Projects with many photos, attachments may
  later move to a side folder (a new ADR).
- Concurrent editing by several users is not supported by the format.

## Alternatives considered

- **ZIP entries with ZIP method 93 (Zstandard) instead of stored `.json.zst` entries** — one tool
  less for inspection in archivers that support method 93, but not every archiver does, and the
  `zip` crate implements the method only through the `zstd` crate, whose C backend is native code
  and whose Rust backend depends on a pre-release crate (`libzstd-rs-sys` 0.0.1-prerelease.2,
  checked on crates.io on 2026-12-07).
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
