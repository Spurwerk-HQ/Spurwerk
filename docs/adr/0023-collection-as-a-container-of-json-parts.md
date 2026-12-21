# ADR-0023 — The Collection as a container of JSON parts, saved explicitly, with its photos beside it

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-21.

- **Status:** Accepted on 2026-12-10 by @greluc; the words "with its bytes unchanged" and the last
  sentence of rule 2 superseded by [ADR-0041](0041-photos-and-documents-of-the-collection.md)
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** O-9, O-24, O-43, O-62 · A2, A3 · R-COL-1 to R-COL-10 · R-DEC-4 · R-NF-7 · R-NF-11 ·
  R-NF-14 · R-NF-16 · R-NF-17 · R-NF-23 · ADR-0005 · ADR-0013 · ADR-0015 · ADR-0016 · ADR-0017 ·
  [04](../plan/04-architecture.md) §2, §3.5, §5.1, §6, §8.1 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/collection-storage-options/docs/research/collection-storage-options.md)

## Context

The Collection is what the user owns: vehicles, decoders with their CV backups, spare articles,
photos, purchase data, maintenance records and speed profiles. There is one per data root, shared
by every Project (04 §2). It is an aggregate with its own command history, owned by the model
thread, which publishes immutable snapshots (04 §4.5, §5.1); the app works on it in memory, so its
store only persists it. Every store reads and writes byte streams, and the file service saves them
as a temporary file that it renames (04 §6).

The research of 2026-12-08 compared SQLite, pure-Rust stores and JSON files; the versions were
checked again on crates.io on 2026-12-10 and are unchanged. SQLite (`rusqlite` 0.43.0 with the
bundled SQLite 3.54.1, about 9.6 MB of C code), `redb` 5.0.1 and `fjall` commit inside their own
files, and sqlite.org calls renaming an open database undefined, so an on-disk database needs an
exception to the file service or runs in memory and is saved whole. `redb`'s stored encodings broke
in 2.0, 3.0 and 5.0, and it has no backup API. JSON (`serde_json` 1.0.157) fits the plan's rules as
they stand. Photos larger than about 100 KB read faster as separate files than from a database
(sqlite.org), and Base64 in JSON makes them a third larger. A3 named only 1,000 vehicles, and no
document said whether two running instances may share a data root.

O-9 was scheduled for M2. @greluc decided it on 2026-12-10, ahead of M2, with a benchmark in M2.

## Decision

We will store the Collection as a container of JSON parts in the data root, saved by the user, with
its photos as files beside it:

1. **One container file** in the Collection folder of the data root, built like the Project file
   (ADR-0005): a ZIP archive with stored entries only, an uncompressed `manifest.json` (format ID,
   the container's schema version, writing app version, and one entry per part with its name,
   schema version and owner), and one part per item type (vehicles, decoders with their CV backups,
   spare articles, maintenance records and the further item types of R-COL-8), each as JSON in the
   I-JSON profile (04 §6) in one Zstandard frame, written with `libzstd` (O-24). Every part has an
   integer schema version and forward-only migrations with tests from every released version; a
   newer file opens read-only. The reader shares the Project format's limits and fuzz target. A
   save copies the compressed bytes of an unchanged part instead of compressing it again.
2. **Photos beside the container:** each photo is a file in a photo folder next to the container,
   with its bytes unchanged and named by the SHA-256 of its content, written once through the file
   service; a record refers to its photos by that hash. A photo file is removed only when neither
   the saved Collection, nor a version in its autosave ring, nor the command history of the running
   app refers to it. Whether an import removes metadata such as the place a photo was taken is
   decided in M6.
3. **Saved explicitly:** the user saves the Collection with a command of its own, and saving a
   Project saves the Collection too when it has unsaved changes. Changes from operation (run hours
   and distances, R-COL-3) and from extensions with `collection.edit` (08 §7) count as edits: they
   leave the Collection unsaved and can be undone. The app shows that the Collection is unsaved and
   asks about it on exit together with the Projects. A save writes an immutable snapshot of the
   model thread in the background, so the UI never waits for it, and a failed save is reported and
   leaves the saved Collection as it was.
4. **Autosave as for a Project** (R-NF-7, ADR-0015 rule 8): the same switch, interval and ring
   size; a snapshot of the unsaved Collection goes into the autosave folder, never over the saved
   Collection, and after a crash the app offers the newest snapshot as the unsaved state.
5. **A published format:** a JSON Schema per part is generated from the code, compared in CI with
   the specification in `docs/spec/` and published under `MIT OR Apache-2.0` (ADR-0016 rules 2 to 4,
   ADR-0004 rule 12), at the schema address of ADR-0017 rule 5.
6. **Backups** take the saved container and the photos it refers to as one state (ADR-0015
   rule 7); a restore reads them as untrusted input like a Project.
7. **A benchmark in M2** loads and saves a Collection of the size of A3 on the reference hardware
   (A2), against limits fixed in M2. If it fails, a new ADR replaces this one.

Only one running app uses a data root at a time (ADR-0015 rule 10, R-NF-23), so no other instance
overwrites a saved Collection.

## Consequences

- No native code beyond `libzstd`, which is already registered (04 §11), and no row for
  `rusqlite`; a browser version stays possible (R-NF-11).
- The Collection reuses the Project container's reader, writer, limits and fuzz target, and its
  parts follow the JSON rules of 04 §6.
- Every save rewrites the container, although unchanged parts are copied as they are; the benchmark
  in M2 shows whether that is fast enough.
- A command that touches many items, such as an import or a train composition, is saved atomically,
  because the whole Collection is one file.
- After an operating session the Collection holds new run hours and distances and is unsaved until
  the user saves it or a Project.
- Users and other programs can read a Collection with the published schema; a released schema
  version never changes, so every change is a new version.
- Photos make the store responsible for removing unreferenced files, and backups grow with the
  photos they carry.

## Alternatives considered

- **SQLite on disk** — writes only what changed, but needs an exception to the file service and the
  storage port, journal or WAL files in the data root, the backup API for backups and SQLite's own
  checks for restored files, and 9.6 MB of C code with its advisories.
- **SQLite in memory, saved through `serialize`** — keeps the file service, but still rewrites the
  whole file and brings the same C code; its gain over JSON is mostly SQL for migrations.
- **`redb` or another pure-Rust store** — no C code, but stored encodings that broke in three major
  versions, no backup API, no byte export and no published format.
- **One plain JSON file, one file per item type or one file per vehicle** — a plain file cannot copy
  an unchanged part; split files lose the atomic save of a command over several items, and
  thousands of small files load slowly on Windows.
- **Saving shortly after every change or at the autosave interval** — @greluc chose an explicit save
  like a Project's, with autosave against crashes.
- **Photos inside the container** — every save and every backup would carry them, and in JSON as
  Base64 they would be a third larger.
