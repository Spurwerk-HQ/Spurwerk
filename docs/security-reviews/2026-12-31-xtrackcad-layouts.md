# Security review: xtrackcad-layouts

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crates:** `import-xtrackcad`, the half that reads layouts, with `zip-reader` for archives and
  `layout-import`, which makes a Project of the result.
- **Entry points:** `XtrackcadLayoutImporter::read` in
  `crates/import-xtrackcad/src/layout_importer.rs`, then `LayoutImport::new`; both are called by
  `crates/app/src/catalogue_keeper.rs` on the file worker thread.
- **Where the bytes come from:** a file that the user opens (`.xtc`, `.xtce`, `.xti`, `.bkp`,
  `.ckp`).
- **What an attacker controls:** the archive with its directory, names and sizes, and every line of
  the layout: version, layers, track with ends and paths, drawings, notes, vehicles and numbers.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-IO-2, R-IO-17, R-SEC-2, R-NF-22; ADR-0018, ADR-0061, ADR-0069; the limits in
  [04](../plan/04-architecture.md) §6.2.

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

The review read the code and its tests. It built nothing and ran neither tests nor fuzz targets nor
`cargo deny`.

## Checklist

Paths are relative to `crates/` unless they begin with `docs/`, `fuzz/` or `.github/`.

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, specified and tested limit | yes | Named, in 04 §6.2 and tested: size and unpacked size (`layout_importer.rs`, `archive.rs`), files (`MOST_FILES`), objects, layers and steps (`layout/reader.rs`), lines of a record (`layout/record.rs`), in `layout_limit_tests.rs`, `layout_tests.rs`, `archive.rs`. What is drawn (`the_drawings_of_a_file_have_a_limit_of_curves`) and vehicles (`a_layout_has_a_limit_of_vehicles`) |
| The limit applies before allocation and to the unpacked size | yes | For the size, the archive (`a_layout_has_a_limit_of_unpacked_bytes`, `an_archive_has_a_limit_of_files`), the paths of track and the drawings, which count while they are read |
| Arithmetic on values from the input is checked | yes | `words.rs` refuses numbers that are not finite or beyond `LARGEST`; `curve_point` and `curve_length` in `geometry/src/reach.rs`; `a_line_too_short_for_its_place_is_left_out` in `layout_limit_tests.rs` |
| Every wait has a deadline, queues have a fixed length | does not apply | The importer waits for nobody and has no queue |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point and runs on the pull request | yes | `fuzz/fuzz_targets/xtrackcad_layout.rs` with `check_layout_importer` in `fuzz/src/lib.rs`, which also makes the Project and saves it; `fuzz/Cargo.toml`, `.github/workflows/fuzz.yml` |
| The corpus holds a valid sample of each kind and every input that once failed | no | `fuzz/corpus/xtrackcad-layout/` holds six versions, an archive, drawings and a far line. The inputs behind findings 1, 3 and 5 are unit tests, not corpus files |
| It ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system | yes | The archive is read in memory and its names only choose the layout (`archive.rs`); the name of a note's document is shown without folders (`file_name` in `layout/note.rs`) and never opened |
| Files are written only below the data root or where the user chose, first under a temporary name | does not apply | The importer writes nothing |
| Messages name a file without the user's folder | yes | `a_file_that_is_no_layout_is_refused` in `app/src/model_thread/tests/layouts.rs`: the notice holds the file's name |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error, a `Debug` output or an export | does not apply | The part handles none |
| Secrets are compared in constant time | does not apply | The part handles none |
| Host names, addresses, user names and paths stay out of exports and logs | yes | `file_name` in `layout/note.rs` drops the folders of a document; `app/src/log/event.rs` takes fixed messages only |
| Text from the input is shown as text | yes | `Storable` in `layout-import/src/storable.rs`, `a_text_loses_what_disguises_it` in `storable_tests.rs`; messages clean their arguments (`Argument::Text` in `l10n/src/value.rs`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `read` and `LayoutImport::new` return values. `a_file_that_is_no_layout_is_refused` checks the notice; no test compares the state before and after |
| No input ends in a panic or delays the emergency stop | yes | No panicking call outside tests, lints `unwrap_used` and `indexing_slicing`; property test `damage_never_ends_the_program` in `layout_tests.rs`; for memory see "Limits". The emergency-stop path does not exist yet |

### Network services and connections

| Point | Answer | Evidence |
|---|---|---|
| Off by default and bound to loopback | does not apply | The part offers no service |
| Peers authenticate, attempts are limited | does not apply | The part has no peers |
| The destination is in the data-flow inventory | does not apply | The part opens no connection (04 §9.3) |
| TLS follows ADR-0046 | does not apply | The part opens no connection |

### Dependencies

| Point | Answer | Evidence |
|---|---|---|
| Every added crate was read for native code, build scripts, `unsafe` and advisories | yes | From outside only `glam`, `zip` and `thiserror`; 04 §10 names `glam` and `zip` with their features. `cargo deny` runs in `.github/workflows/check.yml`; it was not run in this session |

## Findings

1. The curves of a path were built before they were counted. Fixed in `86dc4a0e`: the steps are
   counted first, for a piece and for the file.
2. One drawing without anything to see refused a whole layout. Fixed in `86dc4a0e` and `6fba943c`:
   it is left out and told.
3. Texts longer than a Project stores were imported, and the Project could not be saved. Fixed in
   `6fba943c`: they are cut or left out and told.
4. Control characters and bidirectional overrides stayed in the texts. Fixed in `4a9618cc`.
5. Many layers cost time with the square of their number. Fixed in `86dc4a0e` with a limit of 1,000
   layers.
6. Limits were neither tested nor documented. Fixed in `86dc4a0e` and with the table in 04 §6.2.
7. The directory of an archive was opened before its files were counted. Fixed in `6ddfc1da`.
8. Open: the inputs behind findings 1, 3 and 5 are unit tests and no files of the corpus.
9. Open: no test compares the state of the app before and after a refused layout.
10. Open: a pull request that changes only a shared crate other than `layout-import` and
    `zip-reader`, such as `geometry` or `track`, does not start this fuzz target; the daily run
    covers it.
11. The drawings of a layout had no limit. Fixed in `9c306eed` for every importer.
12. The end of an archive could name another directory than the one that was checked. Fixed in
    `c8008c17`.
13. A piece that reached further than a plan refused the whole layout. Fixed in `5b13ced6`:
    it is left out and told.

## Not covered

- Linux and macOS, and measurements of time and memory: the costs were judged from the code.
- The sources of the dependencies, `zip` among them.
- Layouts of real users.

## Result

open: @greluc closes the review
