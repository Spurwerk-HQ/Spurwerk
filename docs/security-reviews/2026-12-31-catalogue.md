# Security review: Catalogue data sets

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crates:** `format-article`, `catalogue`, `store-catalogue`; the program `spurwerk-articles`
  (`article-tool`), which uses them.
- **Entry points:** `DataSet::read` behind `CatalogueStore` (imported data sets), `read_published`
  and `read_published_folder` (our own data sets), `derive_geometry`.
- **Where the bytes come from:** JSON files in the data root that an import wrote, the data sets
  that come with the program, and data sets that a contributor proposes and a reviewer checks with
  `spurwerk-articles`. The article values also stand in the parts of a Project ([layout
  parts](2026-12-31-layout-parts.md)).
- **What an attacker controls:** every byte of such a file and its name.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-SEC-2, R-SEC-3, R-LIB-1, R-LIB-2, R-LIB-6, ADR-0018, ADR-0020, ADR-0054, ADR-0055;
  the limits in the [specification](../spec/catalogue/1/README.md).

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, stated and tested limit | no | Named, stated and tested: the endpoints, positions, ways and curves of a shape (`a_shape_has_so_many_parts`, `the_lists_of_a_shape_end_at_their_limits`), texts (`a_long_text_is_refused`), coordinates and lengths (`a_length_stays_within_reach`, `a_shape_stays_within_reach`), the gauge and the places of a turntable (`catalogue/src/gauge.rs`, `computed_geometry.rs`). The lists of articles, numbers, names, track systems and sources have no count of their own; the 64 MiB of the file bound them. The depth is that of `serde_json`, whose types here do not nest without end |
| The limit is applied before memory is allocated or work begins | no | The file service stops reading at `LIMIT` (`store-catalogue/src/store.rs`), the lists of a shape stop while they are read (`format-article/src/list.rs`, `a_list_ends_at_its_limit`) and an unknown member is refused before its value (`an_unknown_member_is_refused_before_it_is_read`). `spurwerk-articles` has the same limit (`a_file_beyond_the_limit_of_the_format_is_not_read`). The lists of articles, numbers, names, track systems and sources are read whole. Nothing here is packed |
| Arithmetic on values from the input is checked | yes | Lengths are finite and within reach before they are used (`format-article/src/values.rs`, `geometry/src/reach.rs`); the order of an import at its largest value in `it_keeps_the_rules_of_the_port` of `store-catalogue` |
| Every wait has a deadline, queues have a fixed length | does not apply | There is no peer |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/catalogue.rs`: reading through `survives_writing`, `can_be_planned_with` and the derived geometry; listed in `fuzz/Cargo.toml` |
| The corpus holds a sample of each kind and every input that once failed | yes | `fuzz/corpus/catalogue`: an imported and a published data set, one with its sources in another order, turntables and two refused shapes; tied to the code by `whole_samples_of_the_fuzz_target_are_data_sets` and `refused_samples_hold_a_value_out_of_range` |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | A data set is stored under its ID, a UUID; a file with another name is not used (`a_file_with_the_name_of_no_data_set_is_not_used`) |
| Files are written only below the data root or where the user chose, first under a temporary name | yes | `CatalogueStore` and `spurwerk-articles derive` write through `FileService` (`article-tool/src/data_set_file.rs`, `derive`) |
| Messages name a file without the user's folder | yes | The errors of `store-catalogue` name no path. `spurwerk-articles` repeats the argument that its user typed |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error text, a `Debug` output or an export | does not apply | The part holds no secret |
| Secrets are compared in constant time and removed from memory | does not apply | As above |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The format has no member for them (`store-catalogue/src/data_set.rs`; `the_published_schema_and_examples_are_those_of_the_code`) |
| Text from the input is shown as text | yes | `Text` takes only what `is_storable_text` allows (`a_long_text_is_refused`, `a_plain_text_may_have_several_lines`); `spurwerk-articles` prints every problem through `quoted` (`a_quoted_text_hides_nothing_and_stays_short`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `files_that_cannot_be_used_stay_and_are_told`, `a_folder_gives_what_can_be_used_and_the_reasons_for_the_rest`, `an_import_is_shown_before_it_changes_anything` |
| No input ends in a panic, and a failure never delays the emergency stop | yes | The workspace lints refuse `unwrap`, `expect`, `panic!` and indexing outside tests; a curve without a finite length is refused (`refused_samples_hold_a_value_out_of_range`). The path of the emergency stop does not exist yet |

### Network services and connections

| Point | Answer | Evidence |
|---|---|---|
| A service is off by default and bound to loopback | does not apply | The part offers no service |
| Peers authenticate, attempts are limited | does not apply | As above |
| The destination is in the data-flow inventory | does not apply | The part opens no connection |
| TLS follows ADR-0046 | does not apply | As above |

### Dependencies

| Point | Answer | Evidence |
|---|---|---|
| Every crate was read, `cargo deny --locked check` passes, 04 §10 names it | yes | `serde`, `serde_json` and `kurbo` stand in 04 §10 and hold no native code; `cargo xtask check` runs `cargo-deny` in the CI. It was not run for this review |

## Findings

1. A curve within the range of coordinates could have no finite length and end a computation with a
   panic: fixed in `f3c4a71e`.
2. The check of a shape looked for every endpoint of every way in a list: fixed in `024fb0a2`, which
   also limits the endpoints, positions, ways and curves of a shape.
3. Coordinates, lengths and gauges had no range: fixed in `0d9bb9ce`.
4. Texts of a data set could disguise what a message says: fixed in `4a9618cc`.
5. The fuzz target did not reach what is done with a data set after reading: fixed in `7bf2e97d`.
6. A data set was used from a file with any name: fixed in `ec658f18`.
7. `spurwerk-articles derive` wrote over its file in place, so an interrupted run could leave a
   part of it: fixed in `4e38dcef`.
8. `spurwerk-articles` read the files that it is given without a limit of bytes: fixed in
   `4e38dcef`.
9. Every article of a data set had copies of its sources: fixed in `802f3b96`, they are shared.
10. A data set was read differently after saving when its sources stood in another order. Fixed
    in `38f42626`, and the corpus holds such a data set.

## Not covered

- Nothing was built, run or fuzzed for this review; the tests were read.
- Linux and macOS, and the sources of the dependencies.
- The importers that make data sets of other programs' files have records of their own.
- Whether the values of our own data sets are right.

## Result

open: @greluc closes the review
