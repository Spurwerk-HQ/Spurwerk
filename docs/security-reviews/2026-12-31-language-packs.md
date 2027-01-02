# Security review: language packs

> **Doc type:** Historical record — closed. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Commit reviewed:** `04272553027815ac74bce140642af625b5547a5fc2daba488f6ea79b0bc4748d`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Crates:** `l10n`; with it `data-root` (`pack_folder.rs`), `shared-kernel` and the callers
  `app/src/user_packs.rs` and `app/src/start_error.rs`.
- **Entry points:** `read_packs` for the folders, `Pack::parse` for the manifest and the catalogues,
  `Translator::text` and `Translator::text_with` for the messages.
- **Where the bytes come from:** folders with `language.toml` and Fluent files that the user puts
  into `languages` in the data root, usually from other people. At this commit there are no ZIP
  packs and no fonts in packs.
- **What an attacker controls:** the names of the folders and files, the manifest with its fallbacks
  and separators, and every message, also one that replaces a bundled message.
- **Promises:** R-SEC-2, R-L10N-1, R-L10N-6, ADR-0006, ADR-0018; the limits in
  [04](../plan/04-architecture.md) §7.6.

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: closed on 2027-01-02

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, specified and tested limit | yes | `l10n/src/limit.rs`; tests `a_message_grows_by_what_it_refers_to`, `all_packs_together_have_a_largest_size`, `refuses_what_would_exhaust_the_parser`, `a_message_has_a_largest_length`, `a_pack_has_a_largest_number_of_messages`, `a_manifest_nests_only_so_deep`, `every_text_of_the_manifest_is_checked`, `the_first_pack_too_many_is_named` |
| The limit is applied before memory is allocated or work begins, also to the unpacked size | yes | A file that does not fit into what is left for all packs is not read. Reading is bounded first: `outline::read` checks length, nesting and number of messages before the Fluent parser runs (`repeated_messages_count_and_are_counted_before_the_file_is_parsed`), and the manifest is checked by `check_toml_depth`. Nothing is packed. |
| Arithmetic on values from the input is checked | yes | A pack holds no numbers for calculations; counts are compared, not multiplied. Numbers of the app keep their value in every pack (`a_number_keeps_its_value_in_every_language`). |
| Waits on a peer have a deadline, queues a fixed length | does not apply | The part has no peer. |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/language.rs` parses a pack, formats its messages and checks that a control keeps its text and a number its digits; listed in `fuzz/Cargo.toml`. The run on the pull request was not looked up. |
| The corpus holds a valid sample of each kind and every input that once failed | yes | `fuzz/corpus/language/` (`forms.txt`, `manifest.txt`, `messages.txt`, `two-files.txt`). The coverage was not measured. |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | The tag and the fallbacks work as names on every platform (`is_portable` in `manifest.rs`) and are only compared; `pack_folder.rs` skips links and hidden folders. |
| Files are written only below the data root or where the user chose, first under a temporary name | does not apply | The part writes no file. |
| Messages name a file without the user's folder | yes | `LanguageError` names the file within the pack and its line; test `a_wrong_pack_is_refused_with_file_line_and_reason`. |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No token, key, password or pairing code in a log, error, `Debug` output or export | does not apply | A pack holds no secret. |
| Secrets are compared in constant time and removed from memory | does not apply | As above. |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The log names neither the pack nor its folder (`StartError` in `app/src/start_error.rs`). |
| Text from the input is shown as text | yes | Sentences for the terminal stay in one line, with an escape for every control character and mark of direction (`89db967a`); plain lines in the manifest (`every_text_of_the_manifest_is_checked`), escaped names in errors (`a_message_quotes_a_name_with_escapes_and_cut`), and a fallback for a text that shows nothing (`a_message_without_a_usable_text_falls_back`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | A refused pack is not offered and the others stay; tests `packs_of_the_user_are_offered_or_refused_with_their_reason`, `a_pack_with_a_problem_does_not_hide_the_others` |
| No input ends in a panic; a failure never delays the emergency stop | yes | None found by reading. `outline::read` refuses what the Fluent parser cannot take (`refuses_a_wrong_escape`, `stops_where_the_parser_would_start_anew`). The stop path does not exist at this commit, so its half cannot be answered. |

### Network services and connections

| Point | Answer | Evidence |
|---|---|---|
| Off by default and bound to loopback | does not apply | The part opens no connection. |
| Peers authenticate, attempts are limited in rate | does not apply | As above. |
| The destination is in the data-flow inventory | does not apply | As above. |
| TLS follows ADR-0046 | does not apply | As above. |

### Dependencies

| Point | Answer | Evidence |
|---|---|---|
| Every crate was read for native code, build scripts, `unsafe` and advisories | no | 04 §10 names `fluent-bundle`, `toml` and `serde`; the workflow `check.yml` runs `cargo-deny`. This review neither ran it nor read the sources of the crates in full; it read the parts of `fluent-bundle` and `fluent-syntax` that a pack reaches. |

## Findings

- **L1, L2: size and entries of ZIP packs and fonts.** They do not apply: neither exists at this
  commit.
- **L3: repeated messages made the start slow.** Fixed in `fbd23c4e`: messages count each time they
  appear, and they are counted before the file is parsed.
- **L4: a label could show nothing.** Fixed in `f4cc512f`: such a text falls back to the next
  language.
- **L5: separators could falsify numbers.** Fixed in `fbd23c4e`: only listed separators are taken,
  and the two must differ. Test `a_number_keeps_its_value_in_every_language`.
- **L6: marks for internal use reached the screen.** Fixed in `f4cc512f`; test
  `a_number_in_the_message_itself_is_written_as_the_language_does`.
- **L7: texts of the manifest were unchecked.** Fixed in `fbd23c4e`.
- **L8: a manifest without its schema, and long numbers.** The schema is read first since `fbd23c4e`
  (`a_newer_manifest_is_refused_with_that_reason`). A long number in a message grows only by its
  separators, which the length of a message bounds.
- **L9: the files of all folders had no sum.** Fixed in `d8125498`: all language packs together hold
  at most 16 MiB. Test `all_packs_together_have_a_largest_size`.
- **L10: references could make a message costly to format.** Fixed in `90284af6`: a message with
  everything it refers to has at most 16 KiB, and a larger or circular one falls back like a missing
  one. Tests in `l10n/src/expansion.rs`. Its author is not told at this commit.
- **L11: names of folders reached the terminal unescaped.** Fixed in `89db967a`.
- **L12: a label with a mark for internal use could still show nothing.** Found by the fuzz target after
  @greluc had closed the review, and fixed: a text is checked after its marks are taken out. Test
  `a_message_without_a_usable_text_falls_back`; the corpus holds such a pack.
  @greluc confirmed on 2027-01-02 that the review stays closed.

## Not covered

- Languages written from right to left beyond the notice that the app shows for them.
- Whether a translation tells the truth: a pack can say something else than the source message.
- The sources of the dependencies in full, and any measurement; nothing was built or run.

## Result

passed after fixes in `fbd23c4e`, `f4cc512f`, `d8125498`, `90284af6` and `89db967a`. @greluc closed
the review on 2027-01-02.

## Scope note, 2027-01-02

The fallback for cyclic and oversized patterns above describes the reviewed
revision. [ADR-0089](../adr/0089-flieder-catalogue-import.md) requires Flieder
0.12.0 to reject those packs at import. Missing references still fall back.
Flieder now measures the patterns alone, so `l10n/src/expansion.rs` and its tests, named under
L10, are gone; `l10n/src/bundled/flieder.rs` tests what is rejected.
This note does not extend the review to the new revision.
