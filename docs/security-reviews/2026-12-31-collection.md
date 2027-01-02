# Security review: the Collection

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crates:** `store-collection` with `format-container`, `collection`, `rolling-stock`.
- **Entry points:** `CollectionStore::open` and `read_version`, both through `CollectionFile::read`.
- **Where the bytes come from:** the file `collection/collection.zip` in the data root and the
  versions that are kept beside it. Vehicles of an imported plan reach the Collection as
  `NewVehicle`.
- **What an attacker controls:** the whole file, if the user takes a data root or a backup from
  someone else; otherwise only damage.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-SEC-2, R-SEC-3, R-NF-7, R-NF-14, R-COL-10, ADR-0005, ADR-0018, ADR-0023; the
  limits in the [specification](../spec/collection/1/README.md).

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, stated and tested limit | yes | `Collection::MOST_VEHICLES` 10,000 (`no_more_vehicles_are_read_than_a_collection_holds`, `a_collection_beyond_its_limits_is_refused`), the lines and the note of a vehicle (`texts_have_a_greatest_length`), `Dimensions::LARGEST` (`sizes_are_those_of_a_model`), the archive and its parts (`more_entries_than_allowed_are_neither_written_nor_read`, `a_part_beyond_the_limit_is_not_stored`); all in the specification |
| The limit is applied before memory is allocated or work begins, also to the unpacked size | yes | The declared size of a frame is checked before decompression (`a_declared_size_beyond_the_bound_is_refused_unread`); `bounded_list` stops at the first vehicle too many (`a_list_stops_at_its_limit`). The texts of a vehicle are checked after they were read; the 64 MiB of the part bound them |
| Arithmetic on values from the input is checked | yes | An ID ends at 2^53 - 1 and has no next one then (`ids_end_where_json_would_round_them`); sizes are above zero and at most 10 m, which refuses what is no number (`Dimensions::are_sane`) |
| Every wait has a deadline, queues have a fixed length | does not apply | There is no peer |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/collection.rs`: a whole archive or its manifest and part; listed in `fuzz/Cargo.toml` |
| The corpus holds a sample of each kind and every input that once failed | yes | `fuzz/corpus/collection`: a whole, a newer, an extended and a cut-off archive and two assembled ones; `the_archives_of_the_fuzz_target_are_what_they_are_called`, `the_samples_of_the_fuzz_target_are_whole_files` |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | The archive is read in memory and its names are never paths (`refuses_names_that_leave_the_archive_or_repeat`); the file has a fixed name |
| Files are written only below the data root or where the user chose, first under a temporary name | yes | `CollectionStore::save` writes through `FileService` |
| Messages name a file without the user's folder | yes | `CollectionProblem` and `CollectionStoreError` hold no path |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error text, a `Debug` output or an export | does not apply | The part holds no secret |
| Secrets are compared in constant time and removed from memory | does not apply | As above |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The format has no member for them (`written_files_match_their_schemas_and_the_examples`) |
| Text from the input is shown as text | yes | `NewVehicle::new` takes only plain lines and a plain note (`a_text_other_than_the_note_has_one_line`, `a_plain_line_shows_what_it_holds`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `a_damaged_file_is_never_replaced`, `a_newer_file_is_shown_and_never_replaced`, `a_file_that_cannot_be_reached_is_never_replaced`, `a_version_is_read_only_if_it_is_whole` |
| No input ends in a panic, and a failure never delays the emergency stop | yes | `a_changed_file_never_panics` and the fuzz target; the workspace lints refuse `unwrap`, `expect`, `panic!` and indexing outside tests. The path of the emergency stop does not exist yet |

### Network services and connections

| Point | Answer | Evidence |
|---|---|---|
| A service is off by default and bound to loopback | does not apply | The part offers no service |
| Peers authenticate, attempts are limited | does not apply | As above |
| The destination is in the data-flow inventory | does not apply | The part opens no connection; the Depot interface (D7) does not exist yet |
| TLS follows ADR-0046 | does not apply | As above |

### Dependencies

| Point | Answer | Evidence |
|---|---|---|
| Every crate was read, `cargo deny --locked check` passes, 04 §10 names it | yes | `serde_json` and `zstd` stand in 04 §10, the native code of `zstd` in 04 §11; `cargo xtask check` runs `cargo-deny` in the CI. It was not run for this review |

## Findings

1. The vehicles were counted only after all of them had been read: fixed in `932114aa`.
2. The corpus held no real archive: fixed in `932114aa`.
3. Texts could hold marks that change the direction of the text around them: fixed in `4a9618cc`.
4. A file whose `lastId` is the greatest one is valid, and no vehicle can be added to it
   afterwards. The command is refused and nothing is lost: open.
5. `CollectionEditor` keeps every edit for undo without a limit of their number. No file reaches
   this, only the user's own edits: open.

## Not covered

- Nothing was built, run or fuzzed for this review; the tests were read.
- Linux and macOS, and the sources of the dependencies.
- Photos of the Collection, its CSV files and the Depot interface, which do not exist yet.

## Result

open: @greluc closes the review
