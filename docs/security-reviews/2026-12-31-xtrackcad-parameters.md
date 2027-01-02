# Security review: xtrackcad-parameters

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crate:** `import-xtrackcad`, the half that reads parameter files; with it `ports-interchange`
  for the result and `store-catalogue` where an accepted set is written.
- **Entry point:** `XtrackcadImporter::read` in `crates/import-xtrackcad/src/importer.rs`, called by
  `crates/app/src/catalogue_keeper.rs` on the file worker thread.
- **Where the bytes come from:** a file that the user picks for an import into the Catalogue
  (`.xtp`, `.cus`, `.xtq`).
- **What an attacker controls:** every line of the file: titles, names, scales, numbers, the count
  and order of the entries, their ends, track pieces and paths, and the names of other files.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-IO-1, R-IO-17, R-SEC-2, R-NF-22; ADR-0018, ADR-0020; the limits in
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
| Every length, count, depth and duration has a named, specified and tested limit | yes | `MOST_BYTES` and `MOST_ENTRIES` in `import-xtrackcad/src/parameter_file.rs`, `MOST_LINES` in `entry.rs`, `MOST_STEPS` in `track_body.rs`, `LARGEST` in `words.rs`, `FARTHEST` in `easement.rs`; 04 §6.2; tests in `limit_tests.rs`, `other_files_are_refused` in `parameter_file.rs`, `numbers_without_a_place_on_a_layout_are_refused` in `words.rs`. The format does not nest |
| The limit applies before allocation and to the unpacked size | yes | `ParameterFile::read` checks the size first; `track_body.rs` counts the steps before it keeps their curves; the format is not packed |
| Arithmetic on values from the input is checked | yes | `words.rs` refuses numbers that are not finite or beyond `LARGEST`; `an_easement_ends_within_the_reach_of_a_layout` in `limit_tests.rs`; `curve_point` and `curve_length` in `geometry/src/reach.rs` |
| Every wait has a deadline, queues have a fixed length | does not apply | The importer waits for nobody and has no queue |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point and runs on the pull request | yes | `fuzz/fuzz_targets/xtrackcad.rs`; `fuzz/Cargo.toml`, `.github/workflows/fuzz.yml` |
| The corpus holds a valid sample of each kind and every input that once failed | no | `fuzz/corpus/xtrackcad/every-line.xtp` and `every-object.xtp` hold every kind. The inputs behind findings 1 and 2 are unit tests in `limit_tests.rs`, not corpus files |
| It ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system | yes | The name of an included file is only listed as an entry left out (`XtrackcadImporter::read`); nothing opens it |
| Files are written only below the data root or where the user chose, first under a temporary name | does not apply | The importer writes nothing; an accepted set is stored by `store-catalogue` through the platform port |
| Messages name a file without the user's folder | yes | `files_that_cannot_be_imported_are_told` in `app/src/model_thread/tests/catalogue.rs`: the notice holds the file's name |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error, a `Debug` output or an export | does not apply | The part handles none |
| Secrets are compared in constant time | does not apply | The part handles none |
| Host names, addresses, user names and paths stay out of exports and logs | yes | The source of a set is tool, title and hash (`ThirdPartySource` in `importer.rs`), no path; `app/src/log/event.rs` takes fixed messages only |
| Text from the input is shown as text | yes | The texts of articles are cleaned (`Title::new` in `title.rs`) and messages clean their arguments (`Argument::Text` in `l10n/src/value.rs`). So are the title of the file and the names of entries that are left out (`what_a_file_calls_itself_and_its_parts_is_shown_as_it_is_written`, `the_name_of_an_entry_is_shown_as_it_is_written_up_to_a_limit`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `read` returns a value; `an_import_is_shown_before_it_changes_anything` in `app/src/model_thread/tests/catalogue.rs` |
| No input ends in a panic or delays the emergency stop | yes | No panicking call outside tests, lints `unwrap_used` and `indexing_slicing`; property test `no_file_brings_the_importer_down` in `tests.rs`. The emergency-stop path does not exist yet |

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
| Every added crate was read for native code, build scripts, `unsafe` and advisories | yes | From outside only `glam`, and `zip` for the layout half, both in 04 §10. `cargo deny` runs in `.github/workflows/check.yml`; it was not run in this session |

## Findings

1. Easements with a very small radius led far outside any layout and cost much time each. Fixed in
   `86dc4a0e` and `f3c4a71e`.
2. The ends and the ways of an entry had no limit, and their product was worked through. Fixed in
   `86dc4a0e`, with a test in `433b3b23`.
3. One name that was too long refused the whole import with a wrong reason. Fixed in `b5307bac`: the
   entry alone is left out and told.
4. The corpus lacked most kinds of lines. Fixed in `54902a75`.
5. Control characters and bidirectional overrides stayed in the names of articles. Fixed in
   `4a9618cc`.
6. The lookup of scales grew with the square of their number. Fixed in `86dc4a0e`.
7. Limits were neither documented nor tested. Fixed in `86dc4a0e` and with the table in 04 §6.2.
8. The title of the file and the names of other files and of entries that are left out were
   shortened but not cleaned. Fixed in `4d4e5e90`.
9. Open: the inputs behind findings 1 and 2 are unit tests and no files of the corpus.
10. Open: a pull request that changes only a shared crate, such as `geometry` or `catalogue`, does
    not start this fuzz target; the daily run covers it.

## Not covered

- Linux and macOS, and measurements of time and memory: the costs were judged from the code.
- The sources of the dependencies.
- Files of real collections.

## Result

open: @greluc closes the review
