# Collection storage options: SQLite, pure-Rust stores and JSON files

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/24; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

How do SQLite through `rusqlite` with bundled SQLite (a native-code exception), the maintained pure-Rust stores and plain JSON files compare for the Collection (about 1,000 vehicles with photos, CV histories and maintenance records, A3) in version, licence, native code, migrations, atomic writes through the file service, and backup and restore?

## Answer

- **An on-disk database does not pass through the file service as the plan defines it.**
  - SQLite commits by writing pages in place behind a rollback journal or a WAL file. It never
    writes a temporary file and renames it.
  - Renaming or unlinking an open database file is "undefined and probably undesirable" (sqlite.org).
  - redb and fjall also commit inside their own files.
  - So an on-disk store needs a written exception to 04 §6 and to the byte-stream contract of
    `ports-storage` (04 §3.3) (inference).
  - The way round is to keep the database in memory and save it as one byte stream:
    `sqlite3_serialize` and `sqlite3_deserialize`, exposed by `rusqlite`'s `serialize` feature.
    That keeps the rule, but every save rewrites the whole file and SQLite's incremental writes go
    unused (inference).
- **SQLite through `rusqlite` 0.43.0** (2026-11-15, MIT):
  - `libsqlite3-sys` 0.40.0 bundles SQLite 3.54.1 as the C amalgamation (`sqlite3.c`, about
    9.6 MB) and compiles it with `cc`. The newest SQLite is 3.55.0 (2026-12-07). SQLite is public
    domain.
  - The file format is documented and has been backwards compatible since 3.0.0 (2004). The
    project intends to support it through 2050.
  - Consistent snapshots come from the backup API, `VACUUM INTO` and `sqlite3_serialize`. A raw
    file copy taken during a transaction "might contain some old and some new content, and thus be
    corrupt".
  - C-level advisories reach us through the bundled code, for example RUSTSEC-2026-0459
    (2026-11-09). Patched builds start at `libsqlite3-sys` 0.39.0.
  - Migration crates: `rusqlite_migration` 2.9.0 (Apache-2.0, `user_version`) and `refinery`
    0.10.0 (MIT; `refinery_schema_history` table, no down migrations).
- **Pure-Rust stores:**
  - **`redb` 5.0.1** (2026-12-02, MIT OR Apache-2.0) is the strongest: README "Stable and
    maintained", crash-safe and ACID, with a format description in its `docs/design.md`. But its
    stored encodings broke in 2.0, 3.0 and 5.0, and it has no backup API and no migration tooling.
  - **`fjall` 3.1.13** (2026-10-25, MIT OR Apache-2.0) is an LSM store. No format specification and
    no backup API were found, and by default writes reach only the OS buffers.
  - **`native_db` 0.8.2** has had no release since 2025-07-08. It still depends on `redb` ^2.1.4
    and pins `native_model` =0.4.20, whose optional serialiser `bincode` is unmaintained
    (RUSTSEC-2025-0141).
  - **`sled`** has had no stable release since 0.34.7 (2021-09-12). Its README says "sled is beta"
    and warns of format changes before 1.0.
  - **Turso** (`turso` 0.8.4, MIT; `limbo` is its abandoned former name) is pre-1.0 and "not yet
    100%" SQLite compatible. Its default features pull in the C allocator mimalloc.
- **Plain JSON (`serde_json` 1.0.157, 2026-12-07, MIT OR Apache-2.0)** fits the plan's rules as they
  stand.
  - It writes byte streams, needs no native code, and has the I-JSON row in 04 §6.1 and a schema
    version with forward-only migrations like the Project parts.
  - A backup is a copy through the storage port.
  - Cost: whole-file rewrites for one file per Collection, or no atomicity across files for one
    file per vehicle (inference).
- **Photos belong beside the data as files** for every option (inference):
  - SQLite reads BLOBs under about 100 KB faster from the database, and larger ones faster from
    separate files.
  - Base64 in JSON grows the data by a third.
  - In a database file they would inflate every serialised save and every backup snapshot.

| Option | Version (crates.io, 2026-12-08) | Licence | Native code | Migrations | Atomic writes through the file service | Backup and restore | Documented format |
|---|---|---|---|---|---|---|---|
| SQLite via `rusqlite` + `bundled` | `rusqlite` 0.43.0 (2026-11-15); `libsqlite3-sys` 0.40.0 (2026-11-11) with SQLite 3.54.1 | MIT; SQLite public domain | Yes: SQLite C amalgamation, built by `cc` | `rusqlite_migration` 2.9.0 (Apache-2.0) or `refinery` 0.10.0 (MIT) or own code on `user_version` | On disk: no (journal or WAL, in place). In memory with `serialize`: yes, whole file per save | Backup API, `VACUUM INTO`, `serialize`; never a raw copy while open | Yes: sqlite.org file-format page, stable since 3.0.0, support through 2050 |
| `redb` | 5.0.1 (2026-12-02) | MIT OR Apache-2.0 | No (`libc` bindings only) | None built in; type changes by copying tables (5.0 changelog); `Database::upgrade()` in 2.6 for the v3 format | On disk: no (own commit slots). In memory: `InMemoryBackend`, no documented byte export | No backup API found; `compact()`; copy only when closed (inference) | Described in `docs/design.md` (format v1 to v3); stored encodings changed in 3.0 and 5.0 |
| `fjall` | 3.1.13 (2026-10-25) | MIT OR Apache-2.0 | No (default `lz4_flex`, pure Rust) | None built in; "major version bump and a migration path" | No: journal plus LSM trees (inference) | No backup API found; read snapshots only | No specification found; `FormatVersion` V1 to V3 in the source |
| `native_db` | 0.8.2 (2025-07-08) | MIT | No | Model versions with `from` and `migrate()` | As `redb` | As `redb` | None; `redb` ^2.1.4 plus `native_model` encoding |
| `sled` | 0.34.7 (2021-09-12); 1.0.0-alpha.124 (2024-10-11) | MIT/Apache-2.0 | No by default (`zstd` optional) | Manual migrations promised before 1.0 | No | Not assessed | No; "beta" |
| Turso (`turso`) | 0.8.4 (2026-11-20); 0.9.0-pre.9 (2026-12-07) | MIT | Default feature `mimalloc` wraps a C allocator | Own SQL | As SQLite (inference) | Not verified | SQLite format, "not yet 100%" compatible, pre-1.0 |
| JSON files (`serde_json`) | 1.0.157 (2026-12-07) | MIT OR Apache-2.0 | No | Own: integer schema version, forward-only migrations in code (04 §6) | Yes: one byte stream per file | Copy through the storage port into the backup ZIP | RFC 8259 / I-JSON (04 §6.1) plus our own JSON Schema in `docs/spec/` |

## Findings

### 1. What the plan asks of the Collection store (repository, read 2026-12-08)

- **Data scope.** 04 §2 lists the Collection's contents: vehicles, decoders and CV backups, spare
  articles, photos, purchase data, maintenance records and speed profiles. There is one Collection
  per user, it lives in the data root and is handled by `store-collection`, and its format is O-9.
- **Storage contract.** 04 §3.3 defines `ports-storage` as "persistence of one scope of §2 as byte
  streams through the file service, with schema version and migrations".
- **Atomic writes.** 04 §6 says: "`format-project` and the stores read and write byte streams only".
  Every persisted scope has "atomic writes through the file service". The file service "writes a
  temporary file and renames it".
- **In-memory aggregate.** The Collection is an aggregate with commands, undo and redo, owned by
  the model thread, which publishes immutable snapshots (04 §4.5, §5.1). The model therefore works
  on an in-memory Collection; a database would serve persistence, not queries (inference).
- **Backup.** `backup` "writes the chosen parts through the storage port of each store" (04 §3.5).
  ADR-0015 rule 7 makes a backup a ZIP archive with a checksum per entry. Restore treats it as
  untrusted input with limits and a fuzz target, and saves the current state first. Rule 5 takes a
  safety copy before each migration after an update.
- **Formats and native code.**
  - ADR-0013 rule 2: no format without a published specification is written without an ADR of its
    own. 04 §6.1 has a JSON row but no row for SQLite or any store format.
  - 04 §11 names "`rusqlite` with bundled SQLite (if O-9 chooses it)" as a candidate for the
    native-code register.
- **Sizing and timing.** A3 says only "1,000 vehicles in the Collection". R-COL-1 adds photos and
  R-COL-3 adds maintenance records. O-9 is "Decided in M2 with ADR". In 05, M2 stores vehicles,
  trains and spare articles, and M6 adds photos and a restore test of "a Collection with photos".

### 2. SQLite through `rusqlite` with the `bundled` feature

1. **Versions.**
   - `rusqlite` 0.43.0 was published 2026-11-15 under MIT, with `rust-version` 1.89.0.
   - `libsqlite3-sys` 0.40.0 was published 2026-11-11 under MIT, with `rust-version` 1.88.0, and
     `links = "sqlite3"` (crates.io API).
   - At tag `v0.43.0` the bundled `sqlite3.h` defines `SQLITE_VERSION "3.54.1"`, source ID dated
     2026-10-16. The v0.42.0 release notes say "Bump bundled SQLite version to 3.54.1"
     (rusqlite repository and releases).
   - sqlite.org's chronology lists 3.55.0 on 2026-12-07 as the newest release. Its footer reads
     "last updated 2026-03-20", older than the rows it shows.
2. **Licence.**
   - sqlite.org/copyright: "All of the code and documentation in SQLite has been dedicated to the
     public domain by the authors". SQLite "does not require a license". Patches are accepted only
     with a public-domain affidavit. Page updated 2026-01-12.
   - The `rusqlite` README repeats that SQLite is public domain. The bundled SQLCipher variant is
     BSD-style and is not needed here.
3. **Native code for the register (04 §11).**
   - The `bundled` feature enables `cc` and `bundled_bindings` in `libsqlite3-sys`.
   - The crate ships `sqlite3/sqlite3.c` (9,582,521 bytes), `sqlite3.h` and pre-generated bindings.
   - Its `build.rs` compiles that file with `cc::Build`. No download was seen in the build script.
   - The bundled build sets, among other options, `SQLITE_DEFAULT_FOREIGN_KEYS=1`,
     `SQLITE_ENABLE_API_ARMOR`, FTS3/FTS5, JSON1, R-tree, STAT4 and `SQLITE_ENABLE_LOAD_EXTENSION=1`
     (`libsqlite3-sys/build.rs` at `v0.43.0`).
   - The published crate is 2,759,453 bytes (crates.io).
   - `rusqlite`'s default features are `cache` and `ffi-sqlite-wasm-rs`. The latter takes effect only
     on `wasm32-unknown-unknown`, where `sqlite-wasm-rs` (0.7.0, MIT, "bindings to the libsqlite3
     library") replaces `libsqlite3-sys` (`Cargo.toml` at `v0.43.0`).
   - A register row would read: `rusqlite` 0.43.0 with `libsqlite3-sys` 0.40.0, the SQLite 3.54.1
     amalgamation compiled by `cc`, MIT and public domain (inference).
4. **Security record.**
   - RustSec lists RUSTSEC-2026-0459 (issued 2026-11-09) for `libsqlite3-sys`, after
     CVE-2026-119375. SQLite before 3.54.0 can return uninitialised page-cache memory when a
     database is opened with a `-wal` file of a different page size.
   - Affected: `libsqlite3-sys` 0.6.0 to 0.38.2 with `bundled`. Patched: 0.39.0 and later.
   - Earlier advisories: RUSTSEC-2022-0090 (`libsqlite3-sys`); RUSTSEC-2021-0128 and
     RUSTSEC-2020-0014 (`rusqlite`).
   - The release notes of 0.41.0 to 0.43.0 list several use-after-free fixes in the FFI wrapper,
     for example `Connection::column_metadata` and `Session::apply`.
   - The exception therefore needs a re-check with every SQLite and `rusqlite` release
     (inference).
5. **File format and longevity.**
   - The file-format document describes the format "used by all releases of SQLite since version
     3.0.0 (2004-06-18)". A file with a write version above 2 must be treated as read-only (page
     updated 2025-12-25).
   - sqlite.org/lts: the developers intend to support SQLite "through the year 2050" and to keep
     the file format backwards compatible (updated 2025-05-31).
   - sqlite.org/locrsf: SQLite is a Library of Congress "Recommended Storage Format for datasets".
     As of 2018-05-29 the only others were XML, JSON and CSV.
6. **Atomic commit, journal and WAL.**
   - atomiccommit (updated 2026-04-21): in rollback mode SQLite copies original pages to a journal,
     overwrites the database in place, and commits by deleting the journal. The page never writes a
     temporary database and renames it. It warns about the case where "either the original database
     file or the hot journal have been moved or renamed".
   - File format: the journal or WAL is part of the database's state.
   - wal.html (updated 2026-08-25):
     - WAL mode adds `-wal` and `-shm` files and persists across connections.
     - It does not work on network filesystems.
     - The WAL "should be kept with the database when copying or moving it".
   - howtocorrupt:
     - §1.2: a copy taken during a transaction "might contain some old and some new content, and
       thus be corrupt".
     - §1.3 and §1.4: deleting or mispairing a hot journal.
     - §2.5: unlinking or renaming a database file in use is "undefined and probably undesirable".
     - §2.1: broken locks, "especially true of network filesystems".
     - §3.1: drives that "lie about syncing".
   - Conclusion: an on-disk SQLite file cannot be saved by the file service's temporary-file-and-
     rename. The file service must leave it alone, so §6 and `ports-storage` need an explicit
     database exception (inference).
   - Rollback-journal mode (`DELETE`) keeps one sidecar file only during a write. WAL keeps two
     while the database is open. Both must be known to the data-root layout and the leftover check
     (inference).
7. **The byte-stream route.**
   - sqlite.org/c3ref/serialize: `sqlite3_serialize` returns the bytes "that would be written to
     disk" for an in-memory database. It is absent only when SQLite is built with
     `SQLITE_OMIT_DESERIALIZE`, which the bundled build does not set.
   - The feature `serialize` exposes `Connection::serialize` (returns `Data`) and
     `Connection::deserialize`, `deserialize_read_exact` and `deserialize_bytes` (docs.rs
     `rusqlite` 0.43.0).
   - So the store can deserialize the Collection at start, work on an in-memory database, and hand
     the file service one byte stream per save (inference).
   - The costs (inference):
     - every save writes the whole database;
     - changes since the last save are lost in a crash, as with JSON;
     - SQLite's main gains over JSON shrink to SQL for migrations and a documented binary format.
8. **Backup and restore.**
   - The backup API produces a "bit-wise identical copy of the source database as it was when the
     copying commenced". It restarts if another connection writes, and it copies between files and
     in-memory databases (updated 2025-11-13).
   - `VACUUM INTO` writes "a consistent snapshot" into a file that must not exist or be empty. It
     can be "incomplete and corrupt" if interrupted (updated 2025-07-12).
   - `rusqlite`'s `backup` feature offers `Connection::backup` and `Connection::restore` to and from
     a path.
   - For ADR-0015 the store would hand `backup` either `serialize` output or a backup-API copy in a
     temporary file, never the live file (inference).
9. **Restore as untrusted input.**
   - sqlite.org/security §1.2 (updated 2026-07-10) advises the following for database files of
     uncertain provenance:
     - `PRAGMA trusted_schema=OFF`;
     - `PRAGMA integrity_check` or `quick_check`, rejecting any file with errors;
     - `cell_size_check=ON` and `mmap_size=0`;
     - `SQLITE_DBCONFIG_DEFENSIVE` and `sqlite3_limit()`.
   - Our own fuzz targets would exercise C code we do not maintain (inference).
10. **Migrations.**
    - **`rusqlite_migration` 2.9.0** (2026-11-23, Apache-2.0) requires `rusqlite` ^0.43.0.
      - It stores the schema version in SQLite's `user_version` ("just an integer at a fixed offset
        in the SQLite file").
      - It supports downward migrations, hooks, and SQL files from a directory (docs.rs).
    - **`refinery` 0.10.0** (2026-10-02, MIT; `refinery-core` 0.10.2, 2026-12-08, MIT OR
      Apache-2.0) supports `rusqlite` >=0.23, <=0.43.
      - It keeps a `refinery_schema_history` table and runs each migration in its own transaction
        (`set_grouped` for one).
      - It has no down migrations: "you have to generate a new one". It accepts SQL or Rust
        migrations (README, docs.rs).
    - Either fits the plan's forward-only rule. The tests "from every released version" (04 §6)
      would keep binary database fixtures or SQL scripts that build them (inference).

### 3. Pure-Rust stores

1. **`redb` 5.0.1** (2026-12-02, MIT OR Apache-2.0, `rust_version` 1.90).
   - The README calls it a "simple, portable, high-performance, ACID, embedded key-value store",
     "Crash-safe by default", with savepoints and rollbacks. It says the file format is "stable",
     with "a reasonable effort" at an upgrade path, and the status is "Stable and maintained".
   - Its only normal dependencies are `libc` and the optional `log` and `uuid`.
   - `docs/design.md` describes the on-disk layout: header, two commit slots and a "god byte",
     regions, B-tree pages and XXH3-128 checksums. It covers commits with one fsync by default
     (1PC+C) or two (2PC), and repair after an unclean shutdown. It lists format versions v1 to v3
     without naming which the body describes.
   - Changelog:
     - 2.0.0 (2024-03-22) "is not backwards compatible with 1.x".
     - 3.0.0 (2025-08-09) "Removes support for file format v2"; files are upgraded with
       `Database::upgrade()` in 2.6.
     - 5.0.0 (2026-11-18) changes the encoding of some `Option` types, and old tables "will fail to
       open". The recommended migration is to copy into a new table.
   - The `Database` API has `compact`, `check_integrity` and `close`, but no backup method.
     `backends` offers `FileBackend` and `InMemoryBackend` behind the `StorageBackend` trait, with no
     documented way to export the bytes (docs.rs).
   - A byte-stream save would need our own backend or a read of the whole in-memory store
     (inference).
2. **`fjall` 3.1.13** (2026-10-25, MIT OR Apache-2.0).
   - It is a "Log-structured, embeddable key-value storage engine" with keyspaces as separate LSM
     trees and optional optimistic or single-writer transactions.
   - By default writes reach OS buffers only, which "matches RocksDB's default durability".
     `PersistMode` syncs the journal.
   - "Future breaking changes will result in a major version bump and a migration path" (README).
   - The source defines `FormatVersion` V1 to V3, one per major release. No format specification,
     backup or export API was found; only a narrative block-format post on the project's blog.
   - Default feature `lz4` uses `lz4_flex` ("Fastest LZ4 implementation in Rust, no unsafe by
     default").
   - A store spread over a journal and LSM files cannot be written as one byte stream (inference).
3. **`native_db` 0.8.2** (2025-07-08, MIT).
   - It is built on `redb` and declares models with `#[native_model(id, version, from = …)]`.
     Existing data is migrated with `rw.migrate::<T>()` in a read-write transaction. The README says
     the API "is not yet stable".
   - Its normal dependencies are `redb` ^2.1.4 and `native_model` =0.4.20. `native_model` has
     optional `bincode` 1.3.3 and 2.0.0-rc.3, and `postcard`.
   - `bincode` 3.0.0 (2025-12-16) is a placeholder whose README says "Bincode is now unmaintained".
     RustSec RUSTSEC-2025-0141 (issued 2026-01-07) records it.
   - No release in 17 months while `redb` moved to 5.x (inference: maintenance has stalled).
4. **`sled`.**
   - The newest stable release is 0.34.7 (2021-09-12); the newest pre-release is
     1.0.0-alpha.124 (2024-10-11).
   - The README says: "if reliability is your primary constraint, use SQLite. sled is beta". It
     warns that "the on-disk format is going to change in ways that require manual migrations
     before the `1.0.0` release!".
   - rustsec.org has no package page for it (404).
5. **Turso, the pure-Rust SQLite rewrite.**
   - `turso` 0.8.4 (2026-11-20, MIT) is the newest stable; `0.9.0-pre.9` is from 2026-12-07.
   - The old `limbo` crate stopped at 0.0.22 (2025-06-19).
   - The README claims SQLite compatibility of dialect, file format and C API, "tracking SQLite
     version 3.50.4". It says compatibility is not yet 100%, "we have not yet reached 1.0", and
     recommends independent backups.
   - Default features are `mimalloc` and `fts`. `mimalloc` depends on `libmimalloc-sys` ("Sys crate
     wrapping the mimalloc allocator"), so the default build has C code (inference). The
     non-optional `turso_sync_sdk_kit` is described as a "Low-level C ABI for Turso Cloud sync".
   - `turso_core`'s normal dependencies include `libloading`, `tracing-subscriber` and `tantivy`
     (optional).
   - Pre-1.0 status and the size of the tree make it a poor fit for durable user data today
     (inference).

### 4. Plain JSON files

1. **Crate.**
   - `serde_json` 1.0.157 (2026-12-07, MIT OR Apache-2.0, `rust_version` 1.71) is already the 04
     §10 candidate.
   - Its README states "500 to 1000 megabytes per second deserialization and 600 to 900 megabytes
     per second serialization", depending on the data.
2. **Size and speed (inference).** Assume one vehicle with its maintenance entries and CV snapshots
   serialises to 10 to 50 KB; this is not measured, and A3 gives no figure.
   - 1,000 vehicles then make 10 to 50 MB of JSON.
   - Reading that takes in the order of 10 to 100 ms at the README's rates.
   - Rewriting it on every save is affordable if saves are batched after commands.
   - Zstandard, which the Project already uses, would shrink it further.
3. **One file per Collection (inference).**
   - One atomic temporary-file-and-rename per save, exactly as 04 §6 describes.
   - One schema version and one migration chain.
   - A multi-vehicle command (an import, a train composition) is atomic for free.
   - Cost: whole-file rewrites, and a merge or sync conflict covers the whole Collection.
4. **One file per vehicle (inference).**
   - Small writes, and sync conflicts stay per vehicle.
   - But a command that touches several vehicles is no longer atomic across files; it needs a
     manifest or generation scheme.
   - Thousands of small files load more slowly. sqlite.org/fasterthanfs reports small-blob reads
     about 35% faster from SQLite than from separate files, up to five times on Windows 10, and slow
     writes of many files under Windows anti-virus.
   - A middle way is one file per item type (vehicles, decoders, spare articles, maintenance)
     (inference).
5. **Migrations and versions.**
   - The plan's rules apply unchanged: an integer schema version per file and forward-only
     migrations with tests from every released version (04 §6).
   - An older app opens newer data read-only (R-NF-16).
   - Text fixtures make the migration tests easy to review (inference).
6. **Backup and restore.**
   - The `backup` crate copies the files through the storage port into the ZIP and checks them like
     every other JSON input (limits and fuzz target, R-SEC-2).
   - JSON text is portable across platforms (inference).
   - Copying the folder by hand is safe while the app is closed, because every file is replaced
     atomically (inference).

### 5. Photos

- sqlite.org/intern-v-extern-blob (updated 2022-04-18), measured with SQLite 3.7.8, finds: "For
  BLOBs smaller than 100KB, reads are faster when the BLOBs are stored directly in the database
  file." From 200 KB, separate files win at every page size.
- Camera and phone photos are usually far above 100 KB (inference), so files beside the data win
  on speed.
- They also keep a serialised database or a JSON file small, and let each photo be written once
  through the file service, under a content hash as its name (inference).
- In JSON, binary data would be Base64, which "represents 24-bit groups of input bits as output
  strings of 4 encoded characters" (RFC 4648 §4): a third larger.
- With files beside the store, the store must clean up orphaned photos, and a backup must take the
  photos with the records in one snapshot (inference).
- Placement and naming are part of the O-9 decision even though photos arrive only in M6
  (inference).

## Differences from the plan

| What the plan says (document, section) | What the sources say | Effect |
|---|---|---|
| "the stores read and write byte streams only"; every scope has "atomic writes through the file service" (04 §6); `ports-storage` persists a scope "as byte streams through the file service" (04 §3.3) | SQLite commits in place behind a journal or WAL, never by temp file and rename; renaming an open database is "undefined" (sqlite.org atomiccommit, howtocorrupt §2.5, wal). `redb` and `fjall` also commit inside their own files | An on-disk database needs a written exception to §6 and §3.3, or it runs in memory with `serialize` and `deserialize` (inference) |
| No format without a published specification is written without an ADR (ADR-0013 rule 2); the register has no row for the Collection format (04 §6.1) | SQLite has a published, stable file-format document. `redb` has a design document inside its repository whose encodings changed in 2.0, 3.0 and 5.0. No specification was found for `fjall` or `native_db` | SQLite or JSON need a row in §6.1; `redb`, `fjall` or `native_db` would also need an ADR under rule 2 (inference) |
| "`rusqlite` with bundled SQLite (if O-9 chooses it)" as a register candidate (04 §11) | `rusqlite` 0.43.0 and `libsqlite3-sys` 0.40.0 compile SQLite 3.54.1 (about 9.6 MB of C) with `cc`; C-level CVEs arrive as RustSec advisories (RUSTSEC-2026-0459) | The row's re-check needs to follow SQLite releases and RustSec, not only `rusqlite` updates (inference) |
| A backup takes the chosen parts and checks every checksum; restore treats the archive as untrusted input with limits and a fuzz target (ADR-0015 rule 7; 04 §3.5, §6) | A raw copy of a live SQLite file can be corrupt (howtocorrupt §1.2). Untrusted database files need `trusted_schema=OFF`, `integrity_check`, `cell_size_check` and other measures (sqlite.org/security §1.2) | With SQLite the storage port must hand `backup` a snapshot, and restore must add SQLite's own checks; the fuzz target would mostly exercise C code (inference) |
| A3: "1,000 vehicles in the Collection" (03 §2) | The ticket adds photos, CV histories and maintenance records; no source gives their number or size | The choice between one file and many, and between BLOBs and files, rests on volumes no assumption records; an A-row for photos per vehicle, photo size and CV-history depth would settle it (inference) |
| O-9 is decided in M2 (open-points); photos arrive in M6 (05) | Photo placement changes the format of every option (§5 above) | The M2 decision should fix where photos go, or reserve it for a later migration (inference) |
| A browser version stays possible (R-NF-11, 04 §8) | On `wasm32-unknown-unknown`, `rusqlite` swaps in `sqlite-wasm-rs` 0.7.0 ("bindings to the libsqlite3 library") | SQLite brings a second native dependency into a browser build; JSON through the file-service port does not (inference; `sqlite-wasm-rs` not read further) |

## Not reached or uncertain

- **`sqlite3_serialize` page date:** not shown. **howtocorrupt:** its last-updated line was not
  reported. **appfileformat** and **locrsf:** undated except locrsf's 2018-05-29 list date.
- **sqlite.org/chronology:** the footer ("last updated 2026-03-20") predates the rows it lists. The
  release of 3.55.0 on 2026-12-07 was not cross-checked on the download page.
- **`VACUUM INTO` first version:** not stated on lang_vacuum.html.
- **SQLite's own fuzzing and test coverage:** not read, so how much of the restore risk SQLite
  covers is not stated here.
- **`redb`:**
  - endianness and cross-platform portability of the file were not confirmed;
  - nor was which format version `docs/design.md` describes in full;
  - reading the bytes of an `InMemoryBackend` through `StorageBackend::read` is undocumented as a
    use.
- **`fjall`:**
  - the folder layout (journal and LSM files) was inferred from the README and the docs, not seen;
  - crash-safety guarantees beyond `PersistMode` were not found;
  - `lsm-tree`'s dependency `sfa` was not read.
- **Turso:**
  - whether `turso_sync_sdk_kit` opens connections when the `sync` feature is off was not verified
    (privacy gate);
  - nor whether `turso` builds without C code with default features off;
  - `COMPAT.md` was not read.
- **`native_db`:** the default serialiser of `native_model` 0.4.20 and its licence were not read.
  Whether `native_db` builds with `bincode` off is unknown.
- **`sqlite-wasm-rs`:** whether it compiles SQLite's C code to WebAssembly was not read.
- **`rusqlite_migration`:** whether each migration runs in a transaction is not stated on its
  docs.rs front page.
- **Not assessed:** other stores such as `heed` 0.23.1 (MIT, bindings to the C library LMDB),
  `persy`, `sanakirja`, `polodb`, and SQLite access through `sqlx` 0.9.1 (async, not needed here).
- **Size figures in §4.2** rest on an assumed record size, not on measurement.
- **Windows rename atomicity:** `std::fs::rename` documents `MoveFileExW` with a fallback to
  `SetFileInformationByHandle` but makes no statement on atomicity (doc.rust-lang.org, Rust
  1.100.1). This affects every option that goes through the file service and belongs to the M0
  verification of `platform-native` (inference).

## Sources

- crates.io API, `https://crates.io/api/v1/crates/<name>`, `/<version>` and `/<version>/dependencies`
  (2026-12-08): versions, dates, licences, `rust_version`, features and dependencies.
  - Crates: `rusqlite`, `libsqlite3-sys`, `rusqlite_migration`, `refinery`, `refinery-core`,
    `redb`, `fjall`, `lsm-tree`, `lz4_flex`, `native_db`, `native_model`, `bincode`, `sled`,
    `turso`, `turso_core`, `turso_sdk_kit`, `turso_sync_sdk_kit`, `limbo`, `limbo_core`,
    `mimalloc`, `libmimalloc-sys`, `sqlite-wasm-rs`, `serde_json`, `heed`, `sqlx`.
- <https://github.com/rusqlite/rusqlite> at tag `v0.43.0`, read 2026-12-08:
  - `Cargo.toml`: features and target-gated `sqlite-wasm-rs`;
  - `libsqlite3-sys/Cargo.toml` and `libsqlite3-sys/build.rs`: `cc` build and compile options;
  - `libsqlite3-sys/sqlite3/sqlite3.h`: SQLite 3.54.1;
  - the `sqlite3/` listing: amalgamation size;
  - `README.md`: `bundled`, `serialize`, `backup`, wasm, minimum SQLite 3.45.3, licences.
- <https://github.com/rusqlite/rusqlite/releases> (v0.41.0 to v0.43.0): bundled SQLite bump and
  use-after-free fixes; 2026-10-24 to 2026-11-15.
- <https://docs.rs/rusqlite/0.43.0/rusqlite/struct.Connection.html>: `serialize`, `deserialize`,
  `backup` and `restore` signatures.
- <https://docs.rs/rusqlite_migration/2.9.0/rusqlite_migration/>: `user_version`, downward
  migrations, hooks.
- <https://docs.rs/refinery/0.10.0/refinery/> and <https://github.com/rust-db/refinery> README:
  history table, transactions, no down migrations, drivers, MIT.
- sqlite.org, read 2026-12-08:
  - <https://sqlite.org/copyright.html>: public domain; updated 2026-01-12;
  - <https://sqlite.org/chronology.html>: 3.55.0 of 2026-12-07; footer 2026-03-20;
  - <https://sqlite.org/fileformat2.html>: format since 3.0.0, journal and WAL as state; updated
    2025-12-25;
  - <https://sqlite.org/lts.html>: support through 2050; updated 2025-05-31;
  - <https://sqlite.org/locrsf.html>: Library of Congress recommended format; undated;
  - <https://sqlite.org/atomiccommit.html>: in-place commit, rename warning; updated 2026-04-21;
  - <https://sqlite.org/wal.html>: sidecar files, network filesystems, copying; updated 2026-08-25;
  - <https://sqlite.org/howtocorrupt.html>: §1.2 to §3.2; date not captured;
  - <https://sqlite.org/backup.html>: online backup API; updated 2025-11-13;
  - <https://sqlite.org/lang_vacuum.html>: `VACUUM INTO`; updated 2025-07-12;
  - <https://sqlite.org/c3ref/serialize.html>: `sqlite3_serialize`; undated;
  - <https://sqlite.org/security.html>: untrusted database files; updated 2026-07-10;
  - <https://sqlite.org/intern-v-extern-blob.html>: BLOB crossover at about 100 KB; updated
    2022-04-18;
  - <https://sqlite.org/fasterthanfs.html>: small blobs versus files, Windows anti-virus; updated
    2025-11-13;
  - <https://sqlite.org/appfileformat.html>: advantages and limits as an application file format;
    undated.
- RustSec, read 2026-12-08:
  - <https://rustsec.org/packages/libsqlite3-sys.html> and
    <https://rustsec.org/advisories/RUSTSEC-2026-0459.html>: affected and patched versions;
  - <https://rustsec.org/packages/rusqlite.html>;
  - <https://rustsec.org/packages/bincode.html> and
    <https://rustsec.org/advisories/RUSTSEC-2025-0141.html>;
  - `https://rustsec.org/packages/sled.html`: 404.
- `redb`, read 2026-12-08:
  - <https://docs.rs/crate/redb/latest>: README, 5.0.1;
  - <https://docs.rs/crate/redb/5.0.1/source/CHANGELOG.md>: format changes in 2.0, 3.0 and 5.0;
  - <https://docs.rs/crate/redb/5.0.1/source/docs/design.md>: file format, commits, repair;
  - <https://docs.rs/redb/5.0.1/redb/>, `struct.Database.html`, `backends/index.html` and
    `backends/struct.InMemoryBackend.html`: API.
- `fjall`, read 2026-12-08:
  - <https://docs.rs/crate/fjall/latest>: README, 3.1.13;
  - <https://docs.rs/fjall/3.1.13/fjall/>: API and `PersistMode`;
  - <https://docs.rs/crate/fjall/3.1.13/source/src/version.rs>: `FormatVersion`;
  - <https://fjall-rs.github.io/post/block-format>: a narrative post found by search, not read.
- <https://docs.rs/crate/native_db/0.8.2> and <https://docs.rs/native_db/0.8.2/native_db/>: README,
  model migration, 2025-07-08.
- <https://docs.rs/crate/sled/0.34.7>: README status and format warning.
- <https://docs.rs/crate/bincode/3.0.0>: the unmaintained placeholder.
- <https://github.com/tursodatabase/turso> README (`main`, 2026-12-08): status, compatibility,
  licence.
- <https://github.com/serde-rs/json> README (`master`, 2026-12-08): throughput figures.
- <https://www.rfc-editor.org/rfc/rfc4648#section-4>: Base64 ratio.
- <https://doc.rust-lang.org/std/fs/fn.rename.html> (Rust 1.100.1): platform behaviour of
  `rename`.
- Repository files in the worktree (read-only, 2026-12-08):
  - `AGENTS.md`, `GLOSSARY.md`, `docs/open-points.md` (O-9, O-12, O-24, O-27, O-49);
  - `docs/plan/03-requirements.md` (A3, R-COL, R-NF-13 to R-NF-18);
  - `docs/plan/04-architecture.md` (§2, §3.3, §3.5, §4.5, §5.1, §6, §6.1, §8.1, §10, §11);
  - `docs/plan/05-roadmap.md` (M2, M6);
  - `docs/plan/07-modularity-and-extensibility.md` (storage and platform rows);
  - `docs/adr/0013-*.md`, `docs/adr/0015-*.md`.
