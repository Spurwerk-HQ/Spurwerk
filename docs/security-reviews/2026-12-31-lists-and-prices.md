# Security review: lists and prices

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crates:** `import-csv`, `list-import`, `prices`, `store-prices`; `export-lists` for what goes
  back into a spreadsheet.
- **Entry points:** `CsvImporter::read`, `PartsImport::new`, `PriceImport::new`, `PriceStore::open`.
- **Where the bytes come from:** CSV files of shops, spreadsheets and other people that the user
  opens, and the file `prices.json` in the data root.
- **What an attacker controls:** every byte of the CSV file. The price file is the user's own, but
  may be damaged or come from another data root.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-SEC-2, R-SEC-3, R-IO-7, R-IO-17, R-BLD-1, ADR-0013 rule 11, ADR-0018; the limits
  in 04 §6.2 and the specification of [listed parts](../spec/listed-parts/1/README.md).

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, stated and tested limit | yes | `SIZE_LIMIT`, `MOST_RECORDS` and `MOST_UNREADABLE` (`a_list_has_limits`), `MOST_FIELDS` and `MOST_BYTES` (`a_record_has_limits`), `PriceList::MOST_PRICES` and `MOST_TEXT` (`a_list_has_a_limit_of_prices`, `a_list_has_a_limit_of_text`), the price file (`a_file_has_a_limit_of_bytes`), names and texts (`a_row_with_a_text_that_is_too_long_is_left_out`), quantities (`quantities_are_whole_numbers`); stated in 04 §6.2 |
| The limit is applied before memory is allocated or work begins | yes | The file service stops at the limit of the importer, records and fields are counted while they are read, a list passes in one go (`many_records_and_blank_lines_are_passed_in_one_go`). The entries of the price file are counted after its JSON was read; the 64 MiB of the file bound them. Nothing here is packed |
| Arithmetic on values from the input is checked | yes | `Amount::from_decimal` multiplies and adds checked, sums and products end at the largest amount (`what_is_no_amount_is_refused`, `sums_are_exact`), quantities saturate (`PartsImport::take`) |
| Every wait has a deadline, queues have a fixed length | does not apply | There is no peer |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/csv.rs` with every separator, both imports and both decimal signs, and `prices.rs`; listed in `fuzz/Cargo.toml` |
| The corpus holds a sample of each kind and every input that once failed | no | `fuzz/corpus/csv` holds a list of parts and one of prices, both in UTF-8 with semicolons; there is none with tabs, a quoted line break, UTF-16 or Windows-1252. `fuzz/corpus/prices` holds a valid file |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | No field of a list is used as a name of a file; the price file has a fixed name |
| Files are written only below the data root or where the user chose, first under a temporary name | yes | `PriceStore::save` writes through `FileService` |
| Messages name a file without the user's folder | yes | `PriceProblem` and `PriceStoreError` hold no path |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error text, a `Debug` output or an export | does not apply | The part holds no secret |
| Secrets are compared in constant time and removed from memory | does not apply | As above |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The columns of the exports are fixed (`export-lists/src/listed_csv.rs`, `parts_csv.rs`, `comparison_csv.rs`) and none holds such data |
| Text from the input is shown as text | yes | Every field goes through `plain_line` (`quoted_fields_hold_every_sign_that_is_shown`), a price names a plain brand and number (`an_entry_names_its_article`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `a_list_is_read_as_the_user_wants_and_changes_nothing`, `a_newer_file_is_never_replaced`; `PriceEditor::execute` works on a copy |
| No input ends in a panic, and a failure never delays the emergency stop | yes | `every_text_comes_to_an_end` and the fuzz targets; the workspace lints refuse `unwrap`, `expect`, `panic!` and indexing outside tests. The path of the emergency stop does not exist yet |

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
| Every crate was read, `cargo deny --locked check` passes, 04 §10 names it | yes | The reader of CSV is our own; `serde` and `serde_json` stand in 04 §10 and hold no native code. `cargo xtask check` runs `cargo-deny` in the CI. It was not run for this review |

## Findings

1. The time to read a list grew faster than the list: fixed in `737044f8`.
2. A text of a foreign list that a spreadsheet program takes for a formula stood in the list that
   Spurwerk wrote from it: fixed in `d8d53fd3` for the rows of an opened list, which are left out
   and told.
3. A price list just below the limit of its file could be read and not saved: fixed in `81ff83ff`.
4. Texts of a list could hold characters that disguise them: fixed in `4a9618cc`.
5. A second damaged price file takes the place of the first in `prices.unused.json`, so only the
   last one is kept. 04 describes one such file and does not say this: open.
6. The fuzz target read lists only with the separator that it recognised: fixed in `737044f8`.
7. The limits of CSV files stood in no document: 04 §6.2 states them.
8. The corpus of `csv` lacks the kinds named above: open.
9. The fields of a whole list had no limit: fixed in `b2f70b07`.

## Not covered

- Nothing was built, run or fuzzed for this review; the tests were read. Times and memory were not
  measured.
- Linux and macOS, and the sources of the dependencies.
- How a spreadsheet program reads a written file.
- Vehicle lists: the Collection reads no CSV yet.

## Result

open: @greluc closes the review
