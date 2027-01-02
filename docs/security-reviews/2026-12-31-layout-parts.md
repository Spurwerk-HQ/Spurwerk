# Security review: the parts of a layout

> **Doc type:** Historical record — agent part done, review open. Last reviewed: 2027-01-02.

The checklist is [`../runbook/security-review.md`](../runbook/security-review.md).

## The part

- **Crates:** `format-project` with `format-container`, `project`, `track` and `geometry`; what is
  done with an opened layout at once: `plan-check`, `ui-canvas` and `document-builder`.
- **Entry points:** `ProjectFile::read` (the storage port), the readers of the parts for settings,
  articles, track and drawings; then the checks, the canvas and the plan of an export.
- **Where the bytes come from:** Project files (`.spwk`) that anyone could have written, and the
  versions that autosave keeps in the data root.
- **What an attacker controls:** every byte of the file: archive, manifest, compressed parts,
  numbers, texts and references between objects.
- **Commit reviewed:** `6a422e15ba5c5948c71b2844c6093cd2d490bebf5d899931fa06e5cfdc3bb323`.
  The fixes named under "Findings" followed, and every answer below holds with them.
- **Promises:** R-SEC-2, R-SEC-3, R-NF-7, R-TRK-2, R-TRK-12, R-CHK-5, ADR-0005, ADR-0018,
  ADR-0061; the limits in the [specification](../spec/project/1/README.md).

## Reviewers

- Claude Opus 5.6 (agent session without the context of the code)
- @greluc: open

## Checklist

### Limits

| Point | Answer | Evidence |
|---|---|---|
| Every length, count, depth and duration has a named, stated and tested limit | no | Named, stated and tested: archive, manifest and parts (`contents_beyond_the_limits_are_refused_before_they_are_unpacked`), figures and path curves (`a_list_is_read_up_to_its_limit`), curves of all pieces (`a_plan_has_room_for_so_many_curves`), layers (`a_plan_has_room_for_so_many_layers`), the parts of all drawing objects (`a_plan_has_room_for_so_many_drawn_parts`), numbers (`values_have_a_range`), findings and work of the checks (`a_full_report_says_that_there_is_more`, `a_run_ends_with_its_work_and_says_so`), points of the track on the canvas (`a_plan_has_so_many_points`). The numbers of pieces, connections and heights have no limit of their own; the 64 MiB of a part bound them |
| The limit is applied before memory is allocated or work begins, also to the unpacked size | yes | For reading: the declared size of a frame and the sum of all parts are checked before decompression (`a_declared_size_beyond_the_bound_is_refused_unread`, `check_sizes`), lists stop at their limit and an unknown member is refused before its value (`an_unknown_member_is_refused_before_it_is_read`). What is computed from an opened layout counts before it is built: the points of one view of the canvas and the buffers of its tiles (`ui-canvas/src/view_points.rs`, `room_left.rs`), the work of the checks (`geometry/src/curve/work.rs`) and of the heights (`track/src/heights.rs`), and the lines of an export (`document-builder/src/room.rs`) |
| Arithmetic on values from the input is checked | yes | Numbers are finite and within reach (`values_have_a_range`, `nothing_beyond_reach_belongs_to_a_plan`), a curve has a finite length (`a_bezier_without_a_finite_length_is_damage`); an ID ends at 2^53 - 1 (`ids_end_where_json_would_round_them`) |
| Every wait has a deadline, queues have a fixed length | does not apply | There is no peer |

### Fuzz target

| Point | Answer | Evidence |
|---|---|---|
| A target feeds raw bytes into the outermost entry point | yes | `fuzz/fuzz_targets/project.rs`: a whole archive or its parts, then the checks, the plan of an export and writing; listed in `fuzz/Cargo.toml`. It does not reach `ui-canvas` |
| The corpus holds a sample of each kind and every input that once failed | yes | `fuzz/corpus/project`: an empty and a small layout, an archive with an image and a part of an extension, and three refused inputs; `whole_samples_lead_past_the_first_check`, `refused_samples_break_only_the_track_plan`, `a_sample_is_an_archive_with_an_image_and_a_part_of_an_extension` |
| The target ran for an hour on the reviewed commit | yes | On `b36cfb0bfb9074da62bb9afa86f46ebcd787ab8cd5a8bef8445830e20704ed14`, which holds the fixes, on 2027-01-02 without a stop: [run](https://github.com/Spurwerk-HQ/Spurwerk/actions/runs/53253482432) |

### Paths and files

| Point | Answer | Evidence |
|---|---|---|
| No path from the input reaches the file system as it is | yes | The archive is read in memory and its names are never paths; `refuses_names_that_leave_the_archive_or_repeat` |
| Files are written only below the data root or where the user chose, first under a temporary name | yes | `NativeFileService::save` writes beside the target and renames; `format-project` only makes bytes |
| Messages name a file without the user's folder | yes | `ReadError` and `WriteError` hold no path |

### Secrets, personal data and logging

| Point | Answer | Evidence |
|---|---|---|
| No secret in a log, an error text, a `Debug` output or an export | does not apply | The part holds no secret |
| Secrets are compared in constant time and removed from memory | does not apply | As above |
| Host names, addresses, user names and paths stay out of exports and shared logs | yes | `a_file_tells_nothing_about_its_writer`; an event of the log holds only fixed words and numbers (`app/src/log/event.rs`) |
| Text from the input is shown as text | yes | Every text of a part goes through `is_storable_text` (`values_have_a_range`, `a_plain_line_shows_what_it_holds`); XML is escaped (`markup_and_control_characters_do_no_harm`); the version of a foreign program is shown only if it is one (`a_pre_release_opens_only_its_own_files`); a link is a page of the web (`only_pages_of_the_web_have_an_address`) |

### Errors and state

| Point | Answer | Evidence |
|---|---|---|
| A refused input leaves nothing changed | yes | `a_file_that_is_no_project_leaves_the_open_one`, `a_damaged_file_is_only_copied`, `a_damaged_part_leaves_the_others` |
| No input ends in a panic, and a failure never delays the emergency stop | no | Reading: `a_changed_file_never_panics`, `no_bytes_make_it_panic` and the workspace lints, which refuse `unwrap`, `expect`, `panic!` and indexing outside tests. For the canvas nothing shows it, because no fuzz target reaches it. If the thread for files ends all the same, the window says so (`the_window_goes_on_and_says_that_nothing_can_be_saved`). The path of the emergency stop does not exist yet |

### Network services and connections

| Point | Answer | Evidence |
|---|---|---|
| A service is off by default and bound to loopback | does not apply | The part offers no service |
| Peers authenticate, attempts are limited | does not apply | As above |
| The destination is in the data-flow inventory | does not apply | The part opens no connection; a link goes to the web browser on the user's command (04 §9.3) |
| TLS follows ADR-0046 | does not apply | As above |

### Dependencies

| Point | Answer | Evidence |
|---|---|---|
| Every crate was read, `cargo deny --locked check` passes, 04 §10 names it | yes | `serde_json`, `kurbo`, `glam`, `lyon` and `zstd` stand in 04 §10, the native code of `zstd` in 04 §11; `cargo xtask check` runs `cargo-deny` in the CI. It was not run for this review |

## Findings

1. A curve could have no finite length and end a computation with a panic: fixed in `f3c4a71e`.
2. Coordinates and lengths had no range: fixed in `0d9bb9ce`.
3. The dashed lines of pieces without a shape grew with their length: fixed in `49e9dd5e`.
4. The grid of an export grew with the size of the plan: fixed in `84c3e63a`.
5. Every pair of near loose ends gave a finding: fixed in `ced5c2e4`.
6. The check for overlaps had no end that depends on its work: fixed in `ced5c2e4` and `f0991604`.
7. Reading, checking and drawing searched lists for every object: fixed in `024fb0a2`, `49e9dd5e`
   and `ced5c2e4` for reading, the checks and the canvas.
8. Lists were read whole before they were counted: fixed in `024fb0a2`.
9. Track on hidden layers and track beyond any screen was turned into points: fixed in `49e9dd5e`.
10. Texts could hold characters that disguise them: fixed in `4a9618cc`.
11. The corpus lacked whole archives and refused inputs: fixed in `7bf2e97d`.
12. All pieces together could have any number of curves: fixed in `a5a4d8ce`.
13. The program did not say when its thread for files had ended: fixed in `467fb6af`.
14. No fuzz target reaches `ui-canvas`: open.
15. The drawing objects of a plan could have any number of parts, and a plan any number of
    layers: fixed in `b51207d8` and `20527ccd`.
16. Drawing objects on the canvas took as many points as their curves asked for, and the work for
    an area grew with the square of its edge: fixed in `c8f6ec9a` and `26f3c2f6`.
17. A buffer for the graphics card could be larger than the device takes: fixed in `c23a803a`.
18. The work of the check for overlaps did not follow the curves, and the heights between the set
    ones had no limit of work: fixed in `e4631de0` and `aed36192`.
19. An export drew a large object whole on each of its pages: fixed in `c380dbcc`.
20. The images of a preview held up a save: fixed in `e556652d`. An image that is being decoded
    is finished first.

## Not covered

- Nothing was built, run or fuzzed for this review; the tests were read. Times and memory were
  estimated, not measured.
- Linux and macOS, graphics drivers, and the sources of the dependencies.
- The importers of other programs' layouts have records of their own, and so have
  [images](2026-12-31-images.md) and the [Catalogue](2026-12-31-catalogue.md).

## Result

open: @greluc closes the review
