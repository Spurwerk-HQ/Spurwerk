# Security review: theme profiles and Flieder's readers

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Commit reviewed:** `2be115fef2294aad7d8edcfaa0741dce9901a8a8ada64ae00de8a6df54531d3d`.
  The fixes `89db967a`, `90284af6` and `e5bb7cb8` lay on another branch; the answers below hold with
  them.
- **Crates:** `theme` and `l10n`, and how they hand text of others to `flieder-design` 0.11.3
  (feature `theme-file`) and `flieder-i18n` 0.11.3; with them `shared-kernel` and
  `ui-kit/src/safety.rs`.
- **Entry points:** `spwk_theme::api::Pack::parse`, `check` and `install` for a
  `profile.theme.toml`; `spwk_l10n::api::Pack::parse`, `check` and `Translator` for messages.
- **Where the bytes come from:** packs of other people that the user installs or restores.
- **What an attacker controls:** the whole document of a theme with the extensions of other
  programs, its base, every token and the four shared palettes; the manifest and every message of a
  language.
- **Promises:** R-SEC-2, R-UI-5, R-UI-14, R-UI-16, R-SAFE-8, R-L10N-6, ADR-0006, ADR-0010, ADR-0071,
  ADR-0074; `docs/spec/theme-pack/2`, `docs/spec/language-pack/1` and `docs/design/system/`.

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, specified and tested limit | yes | `theme/src/limit.rs`, `l10n/src/limit.rs`, and the limits of `flieder-design` and `flieder-i18n` (`sources.rs`) below them; tests `the_document_limit_applies_to_the_complete_source`, `refuses_more_than_the_limits_allow`, `every_text_has_a_largest_length`, `a_chain_of_themes_has_a_largest_length`, `stops_at_a_circle_of_references`, `refuses_what_would_exhaust_the_parser`, `a_message_has_a_largest_length`, `a_message_grows_by_what_it_refers_to` |
| The limit is applied before memory is allocated or work begins, also to the unpacked size | yes | `theme` checks the size and, with `check_toml_depth` (`e5bb7cb8`), the depth before any TOML is parsed; Flieder then counts nodes, keys and extensions. `l10n` goes through every file with `outline::read`, without recursion, before the Fluent parser sees it. |
| Arithmetic on values from the input is checked | yes | Ranges refuse numbers that are not finite (`refuses_values_of_the_wrong_form`); `size_limits.rs` bounds lengths and text sizes. No pack can choose the number of decimals of a number, because `l10n` registers no function for that. |
| Waits on a peer have a deadline, queues a fixed length | does not apply | The part has no peer. |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/theme.rs` checks, reads and installs a profile, fails if a theme is not `is_safe`, and goes through the four shared modes; `language.rs` reads a pack and formats its messages. Both are listed in `fuzz/Cargo.toml`. |
| The corpus holds a valid sample of each kind and every input that once failed | yes | `fuzz/corpus/theme/` and `fuzz/corpus/language/`. The coverage was not measured. |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | An ID works as a name on every platform, and IDs that differ only in their capitals collide (`an_id_names_a_folder_on_every_platform`, `the_installation_reserves_names_across_letter_case`). The crates open no file. |
| Files are written only below the data root or where the user chose, first under a temporary name | does not apply | The crates write no file; see the record of the installed packs. |
| Messages name a file without the user's folder | yes | Errors name the file within the pack and its line; tests `names_the_line_of_a_problem`, `a_wrong_pack_is_refused_with_file_line_and_reason` |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No token, key, password or pairing code in a log, error, `Debug` output or export | does not apply | Neither a theme nor a language holds a secret. |
| Secrets are compared in constant time and removed from memory | does not apply | As above. |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The part adds none. |
| Text from the input is shown as text | yes | Plain lines for every text of a manifest, quoted and cut names in errors, also in those of Flieder's readers (`a_message_quotes_a_name_with_escapes_and_cut`); a message that shows nothing falls back (`a_message_without_a_usable_text_falls_back`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | A refused profile is refused as a whole and the others stay; tests `a_theme_that_does_not_end_at_the_default_is_refused`, `replacing_a_base_with_its_descendant_would_break_reload`, `the_registry_rejects_bad_envelopes_and_preserves_optional_foreign_data` |
| No input ends in a panic; a failure never delays the emergency stop | yes | None found by reading. Both Flieder crates forbid `unsafe`. `outline::read` keeps the texts away at which the Fluent parser would panic (`refuses_a_wrong_escape`). The stop path does not exist at this commit, so its half cannot be answered. |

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
| Every crate was read for native code, build scripts, `unsafe` and advisories | no | 04 §10 names `flieder-design`, `flieder-i18n`, `fluent-bundle` and `toml`; the workflow `check.yml` runs `cargo-deny`. This review did not run it. It read the theme documents of `flieder-design` and the catalogue, loader and limits of `flieder-i18n`, not the other crates in full. |

## Findings

- **T1: a theme could take the safety controls out of sight.** Fixed in `682df008`. The guard covers
  the default of a profile and its four shared modes; the target `theme` asks for it.
- **T2: states that mean opposites could look alike.** Fixed in `682df008`; test
  `states_that_mean_opposites_look_different`.
- **T3: the track-power control had no protected colours.** Fixed in `682df008`; test
  `track_power_stays_legible`.
- **T4: lines of errors took work that grew with their square.** Fixed: `Pack::parse` reports the
  first problem, and a check lists at most 1,000 (`a_long_list_of_problems_is_cut_and_says_so`).
- **T5: texts of a manifest and names in errors were unchecked.** Fixed in `cde2a219` with
  `b10fe5d2`.
- **T6: an ID could be the name of a device.** Fixed in `cde2a219` with `0f996b98`.
- **L10: references could make a message costly to format.** Fixed in `90284af6`: a message with all
  that it refers to has at most 16 KiB.
- **F1: the depth of a document could be taken for too low after a mistake in it.** Fixed in
  `e5bb7cb8`.
- **F2: a message above the limit of `90284af6` fell back without a word to its translator.** Fixed
  in `d88400c0`: the report names it.

## Not covered

- How a theme looks in the running app: colours and sizes were judged by the code and its tests.
- The widgets of `flieder-egui`.
- Whether a translation tells the truth.
- Any measurement; nothing was built or run.

## Result

open: @greluc closes the review
