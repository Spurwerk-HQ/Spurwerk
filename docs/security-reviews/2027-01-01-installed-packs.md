# Security review: installed packs

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Commit reviewed:** `2be115fef2294aad7d8edcfaa0741dce9901a8a8ada64ae00de8a6df54531d3d`.
  The fixes `89db967a`, `90284af6` and `e5bb7cb8` lay on another branch.
  `c8008c17` followed, and every answer below holds with all of them.
- **Crates:** `user-packs`, `zip-reader`, the callers in `app` (`user_packs.rs`, `pack_work.rs`,
  `kept_packs.rs`, `language_fonts.rs`), and in `l10n` the font of a language and `check.rs`; with
  them `ports-storage` (names), `shared-kernel` (plain lines) and `ui-kit/src/font.rs`.
- **Entry points:** `unpack` for a ZIP file and `read_folder` for a folder that the user chose,
  `read_packs` for the packs in the data root at every start, `check_font` and `find_font` for the
  font of a language, `spwk_l10n::api::check` for the report to a translator.
- **Where the bytes come from:** files of other people that the user installs, a restored backup,
  and fonts of the system that a language names.
- **What an attacker controls:** every byte of the archive or folder, so the names, sizes, manifest,
  texts and the font. The user chooses the file and confirms the installation.
- **Promises:** R-SEC-2, R-L10N-6, R-L10N-7, R-UI-16, R-NF-14, ADR-0006, ADR-0010, ADR-0074;
  `docs/spec/language-pack/1` and `docs/spec/theme-pack/2`.

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, specified and tested limit | yes | `user-packs/src/archive.rs` (`MAX_ARCHIVE_ENTRIES`), `font.rs` (`MAX_REACH`, `MOST_TIME`), `app/src/user_packs.rs` (`LANGUAGES`, `THEMES`); tests `limits_hold_for_what_comes_out`, `the_files_of_a_group_have_a_largest_size_in_all_packs`, `the_first_pack_too_many_is_named`, `a_font_with_endless_glyphs_is_refused`, `a_font_that_takes_too_long_is_refused` |
| The limit is applied before memory is allocated or work begins, also to the unpacked size | yes | `unpack` counts each file and the whole pack while it unpacks, and `read_packs` reads no file that does not fit into what is left. `zip_reader::open` asks for the number of files and the size of the directory first, of the one directory that is read (`a_last_end_that_names_no_directory_is_refused`, `the_number_of_files_has_a_limit`, `the_directory_has_a_limit_for_each_file`). |
| Arithmetic on values from the input is checked | yes | Saturating and checked sums in `archive.rs` and `directory_end.rs`. No test uses the largest value of each type. |
| Waits on a peer have a deadline, queues a fixed length | does not apply | The part has no peer. |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/pack.rs` unpacks an archive and reads it as a theme and as a language, with smaller limits than the app; `font.rs` calls `check_font`. Both are listed in `fuzz/Cargo.toml`. The folder in `read_folder` and the drawing of a font are not reached (I3). |
| The corpus holds a valid sample of each kind and every input that once failed | yes | `fuzz/corpus/pack/` (stored, deflated in a folder, language, name twice, many zeros) and `fuzz/corpus/font/` (unchanged, directory, growing, parts). The coverage was not measured. |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | A name is one plain part that works on every platform (`is_file_name`, `is_portable`); tests `names_that_lead_elsewhere_or_stand_twice_are_refused`, `one_name_cannot_stand_twice`, `new_names_cannot_shadow_another_pack_or_a_device`. The name of a font of the system is only compared with the names inside the fonts (`find_font`). |
| Files are written only below the data root or where the user chose, first under a temporary name | yes | `library.rs` writes the whole pack beside the old one and then renames; tests `a_failed_update_leaves_the_old_version`, `an_interrupted_update_gives_the_old_version_back`, `a_new_folder_is_whole_or_not_there`. The folders are made, renamed and deleted in `user-packs` itself, not through the platform port. |
| Messages name a file without the user's folder | yes | No variant in `user-packs/src/error.rs` holds a path; `LanguageError` names the file within the pack and its line. |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No token, key, password or pairing code in a log, error, `Debug` output or export | does not apply | A pack holds no secret. |
| Secrets are compared in constant time and removed from memory | does not apply | As above. |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | The template for a new pack is fixed text, and the log names neither the pack nor its folder (`StartError` in `app/src/start_error.rs`). |
| Text from the input is shown as text | yes | Names, versions, licences and file names are plain lines (`is_plain_line`), names in errors are quoted (`quoted`), and sentences for the terminal are escaped (`89db967a`); tests `every_text_of_the_manifest_is_checked`, `a_message_quotes_a_name_with_escapes_and_cut` |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | A check writes nothing, and the installation uses the bytes that were checked; tests `a_failed_update_leaves_the_old_version`, `a_pack_with_a_problem_does_not_hide_the_others`, `a_pack_that_cannot_be_given_back_is_told` |
| No input ends in a panic; a failure never delays the emergency stop | yes | None found by reading. Fonts of languages are drawn without their programs (`a_fallback_runs_no_program_of_its_glyphs`). Packs are read on a thread of their own. The stop path does not exist at this commit, so its half cannot be answered. |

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
| Every crate was read for native code, build scripts, `unsafe` and advisories | no | 04 §10 names `zip`, `skrifa`, `toml`, `fluent-bundle` and `flieder-i18n`; the workflow `check.yml` runs `cargo-deny`. This review neither ran it nor read the crates in full; it read the parts of `zip`, `skrifa` and `flieder-i18n` that a pack reaches. |

## Findings

- **P1: a font was drawn in another form than it was checked.** Fixed in `b2fb0e68`: fonts of
  languages are drawn without the programs of their glyphs.
- **P2, L1: the files of a pack had no sum.** Fixed in `b2fb0e68` for one pack and in `61a4cdc9` for
  all installed packs together.
- **P3: a theme could take the safety controls out of sight.** Fixed in `682df008`; see the record
  of the theme profiles.
- **P4: looking through a font had no limit of time.** Fixed in `b2fb0e68`: it ends after five
  seconds.
- **P5, L2: the directory of an archive was read before its files were counted.** Fixed in
  `6ddfc1da`, `b2fb0e68` and `c8008c17`.
- **P6: two files with one name were accepted.** Fixed in `6ddfc1da`.
- **P7: names that do not work on every platform.** Fixed in `0d7d57a2` and `cde2a219` with the rule
  of `0f996b98`.
- **P8: texts of a pack could disturb those of the program.** Fixed in `cde2a219`, `fbd23c4e`,
  `0d7d57a2` and `89db967a`.
- **P9: the fuzz targets missed languages and whole fonts.** Fixed in `b2fb0e68`, apart from I3.
- **P10: no start without the chosen theme.** Fixed in `ea837489`: option `--default-theme`, which
  the user guide describes.
- **P11: two names that differ only in their Unicode form are both accepted.** Open. On a file
  system that takes them for one, the later file replaces the earlier one within the same pack.
- **P12: one folder that could not be given back hid all packs.** Fixed in `b2fb0e68`; test
  `a_pack_that_cannot_be_given_back_is_told`.
- **P13: entries that share data.** Accepted: every file counts with its full size, so nothing is
  gained; `limits_hold_for_what_comes_out` and the limits in `docs/spec/language-pack/1`.
- **I1: the check before an installation does not ask for the sums of all packs.** Open. A pack can
  be installed and then be refused at loading, with that reason.
- **I2: packs are read in the order of their names until the sum is reached.** Open. One large pack
  can leave others unread; each of them is named with the reason.
- **I3: the target `font` checks a font but does not draw it.** Open. The check and the drawing use
  two versions of `skrifa`.
- **I4: the time for a font is measured on the clock.** Open. A slow computer may refuse a large
  sound font that another one takes.

## Not covered

- How a font looks in the running app; nothing was built, run or measured.
- Linux and macOS, apart from reading the code for them.
- Whether a translation tells the truth.
- The sources of the dependencies in full.

## Result

open: @greluc closes the review
