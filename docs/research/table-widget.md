# Table widget at source

> **Doc type:** Historical record — research findings for
> [macOS menu bar and table widget at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/223).
> Last reviewed: 2026-12-23.

## Question

Which crate, if any, should provide the table of the design system
([12 §5](../design/system/12-components-containers.md)) on egui 0.38.1, or should it be a widget of
our own in `ui-kit`?

The table needs two row heights, the states rest, hover, selected and focused, full keyboard
operation with type-ahead, the roles and states that screen readers need, the full row count while
only visible rows are drawn, all looks from design tokens, and speed at 100 000 rows. The Tree
(12 §6) is already a widget of our own and shares the table's rows.

## Method

Read on 2026-12-23: the source of the crates at the versions named here, crates.io, the GitHub
repositories, issues and pull requests, the RustSec advisory database, the source of NVDA and Orca,
and WAI-ARIA 1.2. Line numbers refer to the published version or tag. Nothing was built, run or
measured, so statements about behaviour come from reading code. What no primary source confirms is
marked **unverified**; estimates and calculations are marked as such.

## Answer

**Write the table as a widget of our own in `ui-kit`, on plain egui, and share its rows, selection
and keyboard code with the Tree.** No table crate creates table nodes for AccessKit, handles the
keyboard, holds a selection or identifies rows by object. Those are most of the work, and they would
be ours with any crate. A crate would save the column layout, column resizing and virtual scrolling,
the part egui itself already supports.

- **Fallback:** `egui_table` 0.12.0, if frozen columns or grouped headers become requirements. Our
  code can set roles on its row and cell nodes, but it splits a row across regions and gives the
  header no row.
- **Not:** `egui_extras`. Its rows are not nodes at all, and the pull request that adds them
  ([emilk/egui#8806](https://github.com/emilk/egui/pull/8806)) is open, unreviewed and in conflict.
- **Roles:** `Grid` > `Row` > `GridCell` and `ColumnHeader` for a table with selection;
  `ListBox` > `ListBoxOption` for a single-column list; `Table` > `Row` > `Cell` only for a table
  without selection.

Open risks:

1. AccessKit's adapters ignore row count, row index and column index, and offer no table interface
   on any platform ([AccessKit#871](https://github.com/AccessKit/accesskit/issues/871),
   [#29](https://github.com/AccessKit/accesskit/issues/29)). Our own widget does not change that.
2. On macOS, neither the row count nor the selected rows of a `Grid` reach VoiceOver.
3. The proposed focus model (one focus for the table, the current cell as active descendant) follows
   from the code but has not been tried with a screen reader.

**Decided by @greluc on 2026-12-23:** a widget of our own in `ui-kit`, with the roles named above.
The resolution is in [the ticket](https://github.com/Spurwerk-HQ/Spurwerk/issues/223).

## Findings

### 1. Candidates

| Crate | Version, date | egui | Licence | Result |
|---|---|---|---|---|
| [`egui_extras`](https://crates.io/crates/egui_extras) | 0.38.1, 2026-12-15 | ^0.38.1 | MIT OR Apache-2.0 | Real candidate |
| [`egui_table`](https://crates.io/crates/egui_table) | 0.12.0, 2026-12-02 | ^0.38.0 | MIT OR Apache-2.0 | Real candidate |
| [`egui-table-kit`](https://crates.io/crates/egui-table-kit) | 0.11.0, 2026-12-03 | ^0.38 | MIT | Out: carries its own table layout modelled on `egui_table`, has eleven dependencies and a `build.rs`; first released 2026-06-09, 24 versions since, 2 stars; its source sets no table roles and handles no keys |
| [`egui-selectable-table`](https://crates.io/crates/egui-selectable-table) | 0.10.0, 2026-12-07 | ^0.38 | MIT | Out: a layer on `egui_extras`, so it has the same missing row nodes; names no repository on crates.io. Its source was not read |
| [`egui_virtual_list`](https://crates.io/crates/egui_virtual_list) | 0.14.0, 2026-12-14 | ^0.38.0 | MIT | Out: a list with varying heights, without columns, header, keyboard or nodes; our rows have one height |
| [`egui_ltreeview`](https://crates.io/crates/egui_ltreeview) | 0.11.0, 2026-12-09 | ^0.38 | MIT | Out: a tree, which is already our own widget; it handles arrows, Space and Enter but contains no AccessKit code |
| [`shadcn-egui`](https://crates.io/crates/shadcn-egui) | 0.10.1, 2026-12-08 | ^0.38 | MIT | Out: a whole component library with its own look |
| `egui-data-table` 0.11.0, `egui_deferred_table` 0.4.0, `egui_tabular` 0.2.0, `egui-pop-views` 0.25.0, `crisol` 1.18.2, `ui-grid-egui` 1.0.8, `oxiui-table` 0.2.2 | 2026-07 to 2026-12 | ^0.35 to ^0.37 | mixed | Out: not for egui 0.38 |
| `egui_listview` 0.1.5, `egui-arbor` 0.2.1 | 2024, 2025 | ^0.27, ^0.31 | — | Out: not for egui 0.38, no recent release |

### 2. The two real candidates

| | `egui_extras` 0.38.1 | `egui_table` 0.12.0 |
|---|---|---|
| Licence | MIT OR Apache-2.0, both texts at the tag; either can be combined with GPL-3.0-or-later code | The same |
| `rust-version` | 1.95 | 1.95.0 |
| Features | Default only `mime_guess2`, can be switched off; `serde` persists widths | None; always enables egui's `serde` |
| Dependencies besides egui | `ahash`, `enum-map`, `itertools`, `log`, `profiling` | `serde`, `vec1` 1.12 (MIT OR Apache-2.0) |
| Native code, `build.rs` | No build script | No build script in the crate |
| `unsafe` | Workspace lint `deny` | Workspace lint `deny` |
| Upkeep | Released with every egui version | Follows each egui release; last change to the table on 2026-12-11 |
| RustSec | No entry | No entry; none for `vec1` |

The RustSec check looked up the crate names at commit `6c06395c4661` of 2026-12-23. The licence row
rests on the project's own rule (ADR-0004), which allows permissive sources.

### 3. Layout, ids, keyboard, selection, looks

| | `egui_extras` 0.38.1 | `egui_table` 0.12.0 |
|---|---|---|
| Virtual scrolling | `rows`: visible rows only, one height (table.rs 1218–1276). `heterogeneous_rows`: walks all heights every frame (1308–1364) | Visible rows and columns only, found by binary search (table.rs 411–422, 827–943); other heights through `row_top_offset` |
| Speed at 100 000 rows | No published measurement found | 390 µs per frame at rest, 408 µs scrolling, about 40 visible rows of 8 columns; figures of the open pull request [egui_crates#246](https://github.com/rerun-io/egui_crates/pull/246) for the state it builds on (0.12.0 plus two later changes), not repeated here |
| Sticky header, columns | Header only | Header rows with groups, and columns |
| Horizontal scrolling | Not its own (892) | Yes |
| Column widths | Resizable; state is private, saved only with `serde` | Resizable; `TableState` is public (57–75) |
| Row and cell ids | By row and column index (1498) | By index (898–903, 921–928) |
| Keyboard | None | None |
| Selection | A highlight per row (`set_selected`, 1517) | A fill per row (`is_row_selected`) |
| Looks | From `Visuals::table` (`TableStyle`), which our tokens reach | Fills from `TableStyle`; its lines, outline and corner radius are not drawn yet, and cell margins came after 0.12.0 |
| Ellipsis | A clipped column truncates | Text is set to extend (500); our cells would set truncation |

**Ids by index are a fault for us.** After sorting or filtering, the same id means another object, so
focus and the screen reader's position would stay on the row number. Our own `Ui` can take the
object's id (`UiBuilder::scope_id`). In `egui_table` that takes a second `Ui` in every cell, which
costs 110 to 140 µs more per frame by the measurements in that pull request. With cells painted
without a `Ui` of their own, the same frame takes 129 µs instead of 390 µs. So one `Ui` per cell is
the main speed question for our widget too.

**Precision.** egui scrolls in `f32`. At 100 000 rows the content is 2.4 million dip high with
`size.row-dense` (24) and 2.8 million with `size.control` (28). Between 2²¹ and 2²² an `f32` has steps
of 0.25, so scrolling moves in quarter-dip steps near the end (calculated). `egui_table` has an open
report of uneven rows above about 3.5 million rows
([egui_crates#180](https://github.com/rerun-io/egui_crates/issues/180)). Our widget should compute
each row's position relative to the first visible row, in `f64`, so that rows stay evenly spaced.

### 4. AccessKit nodes

#### What the crates create

- **`egui_extras`** has no AccessKit code. Each cell is a `Ui` that becomes a `GenericContainer`,
  which the adapters filter out; a row is no `Ui` and so no node. That matches the spike, where NVDA
  read the focused row as an unnamed "grouping". Our code could add row nodes and re-parent cell
  contents with `UiBuilder::accessibility_parent`, but would then build every node itself.
- **`egui_table`** has no AccessKit code either, but each row and cell is a `Ui`, and cells are
  children of their row. In `row_ui` and `cell_ui` our code can set role, index and selected through
  `Context::accesskit_node_builder(ui.unique_id(), …)`. Three limits remain:
  - `row_ui` runs once per scroll region (230–236), so with sticky columns one row becomes two nodes;
  - header cells have no common row (685–794) and are created after the body, so the header follows
    the rows in the tree;
  - resize handles sense click and drag (1058), which includes focus, so they probably become unnamed
    Tab stops. `egui_extras` does the same (1025).

#### What egui 0.38.1 offers

egui is sufficient for a virtualised table of our own:

- `UiBuilder` sets role, label and parent, and every `Ui` has a node.
- `Context::accesskit_node_builder` (context.rs 4239) gives access to every AccessKit property,
  including row count, row index, sort direction, selected and active descendant.
- `InputState::accesskit_action_requests` lets the widget answer Focus, Click and ScrollIntoView.
- `Response::widget_info` writes "selected" into `toggled` (response.rs 1063–1068), so our widget
  calls `set_selected` itself.
- AccessKit derives a name from child labels only for buttons, links, menu items, check boxes and
  radio buttons (consumer node.rs 731–746). Rows and cells need an explicit label.

**Focus.** egui drops the focus when the focused widget is not drawn (memory/mod.rs 658–666), so a
focused row that scrolls out of view loses it. The table should therefore hold one focus of its own
and name the current row or cell as active descendant, which AccessKit's consumer then reports as
focused (node.rs 89–105, tree.rs 541–546). The current row must be created even when it is out of
view. The table also locks the arrow keys with an `EventFilter`, or egui moves the focus with them.

#### What the adapters pass on

accesskit 0.25.2 has all roles and properties needed. The adapters used by egui 0.38.1 map:

| | Windows 0.35.3 | Linux: atspi_common 0.21.2 | macOS 0.27.3 |
|---|---|---|---|
| `Table` / `Grid` | Table / DataGrid | Table / Table | AXTable / AXTable |
| `Row` | DataItem | TableRow | AXRow |
| `Cell`, `GridCell` | DataItem | TableCell | AXCell |
| `ColumnHeader` | DataItem, ARIA role `columnheader` | ColumnHeader | AXCell |
| `ListBox` / `ListBoxOption` | List / ListItem | ListBox / ListItem | List / StaticText |
| Row count, row index, column index | Not read | Not read | Not read |
| Table or grid interface | None (node.rs 1332–1432) | None | No row count or index |
| Sort direction | ARIA property `sort` (514–525) | Not mapped | Not mapped |
| Position in set, size of set | Any role (682–693) | Any role, as `posinset` and `setsize` (395–427) | Not mapped |
| Selected | `GridCell`, `ListItem`, `ListBoxOption`, `TreeItem`, `Tab`, `MenuListOption`; **not `Row` or `Cell`** (647–667) | Any role (345–352) | Item roles only; not `Row`, `Cell` or `GridCell` (1055–1064) |

Two more limits come from the shared consumer 0.39.3:

- `Table` and `List` are not selection containers; `Grid`, `ListBox` and `Tree` are (974–991).
- A container lists only item-like nodes, and `Row` and `GridCell` are not among them (956–972). The
  list of selected items of a `Grid` is therefore empty on every platform, although each `GridCell`
  reports its own state on Windows and Linux. `ListBox` and `Tree` have no such gap.

#### What this means for the roles

| Case | Nodes | Reason |
|---|---|---|
| Table with selection | `Grid` (multiselectable) > `Row` > `GridCell`, `ColumnHeader`; selected on the row **and** on each of its cells; the active descendant is a cell | The only table form whose selected state reaches Windows. WAI-ARIA 1.2 lists `gridcell` and `row` for `aria-selected`, not `cell` |
| Single-column list | `ListBox` > `ListBoxOption` | Selection, container and position are all mapped on Windows and Linux |
| Table without selection | `Table` > `Row` > `Cell` | Nothing is lost |

- **Row count:** set `row_count` and `row_index` for later adapters. For today also set the size of
  the set on the `Grid` and the position in the set on rows and cells. NVDA 2026.3.2 reads both UIA
  properties for any role (NVDAObjects/UIA 2417–2439), and Orca 48.1 and 51.2 read `posinset` and
  `setsize`. Orca 48.1 speaks the position for a focused row, but its code for a table cell does not
  (speech_generator.py 3830–3934).
- **Selected:** the description "Selected" from 08 §2 stays necessary as a safeguard. In Orca 48.1
  the code for a table cell speaks only the unselected state.
- **Sort direction:** put it into the header's label or description in words as well, because Linux
  and macOS drop the property.

#### Upstream

| Item | State on 2026-12-23 |
|---|---|
| [emilk/egui#8700](https://github.com/emilk/egui/issues/8700), table roles for `egui_extras` | Open since 2026-10-12, no comments |
| [emilk/egui#8806](https://github.com/emilk/egui/pull/8806), adds the nodes, +307/−7 | Open since 2026-10-30, no review, conflicts with main. It uses `Table` and `Row` with ids by index, so Windows would still not report the selection |
| [AccessKit#871](https://github.com/AccessKit/accesskit/issues/871), adapters ignore row count and index | Open |
| [AccessKit#29](https://github.com/AccessKit/accesskit/issues/29), UIA tables with selectable rows | Open; a commenter offers a patch |
| [AccessKit#830](https://github.com/AccessKit/accesskit/pull/830), macOS table structure | Open. A comment of 2026-12-13 reports that VoiceOver calls a `Grid` with rows an empty table |

### 5. Our own widget, or a crate underneath

| Part | Own widget | On `egui_table` |
|---|---|---|
| Visible rows, vertical scrolling | Small, with `ScrollArea::show_viewport` | From the crate |
| Column layout, resizing, header, horizontal scrolling | Ours | From the crate |
| Roles, labels, indices, states | Ours | Ours, with the three limits above |
| Keyboard, focus, type-ahead, selection | Ours | Ours |
| Ids by object | Ours | Only with a second `Ui` inside each of the crate's cells |
| Tokens, indicator bar, focus ring | Ours | Ours in part; row lines wait for the crate |
| Sharing with the Tree | Yes | Only outside the crate's layout |
| Dependency | None | `egui_table`, `vec1`; an egui update waits for its release |

**Size (estimate):** 1 200 to 1 800 lines without tests, in several modules below 400 lines. For
comparison, `egui_table` has about 1 540 lines and `egui_extras`' table and layout about 2 030, all
without nodes, keyboard or selection model.

**Main risks:** column resizing and its accessible operation, focus with an active descendant, and
pointer selection with ranges. Columns, selection and keyboard logic can be tested without a window.
No code needs to be copied from the crates; if any is, it first needs a row in 06 §7.

### 6. Corrections the design system needs

1. **12 §5, roles.** `Table`, `Row` and `Cell` cannot carry the selected state to Windows. A table
   with selection needs `Grid`, `Row` and `GridCell`.
2. **12 §5, list.** `List` with `ListItem` gives Windows the state of an item but no selection
   container. A list with selection needs `ListBox` and `ListBoxOption`.
3. **12 §5, row count.** "The full row count" cannot reach a screen reader through `row_count` on any
   platform today. Position and size of the set carry it on Windows and Linux; macOS has no way.
4. **12 §5, sort direction.** The property reaches Windows only, so the header must say it in words.
5. **12 §5, egui row.** It names `egui_extras` 0.38.0; the statement still holds for 0.38.1.
6. **08 §2.** The list of roles whose selected state Windows receives is right. `Row` and `Cell` are
   not in it, which is worth stating.
7. **O-37** says the results were added to emilk/egui#8700. The issue has no comments; the spike's
   report mentions only a thumbs-up there.

## What stays to be tested

- The focus model with an active descendant, with NVDA, Narrator and Orca, and VoiceOver once a Mac is
  available (O-74).
- What each screen reader says for a selected and an unselected `GridCell`, for the position in the
  set, and for the sort direction. The code shows only what they can read, not what they speak:
  **unverified**.
- Whether position and size of the set on a `GridCell`, which WAI-ARIA does not foresee, confuse a
  screen reader: **unverified**.
- Frame time with 100 000 rows in our own widget, including sorting, filtering and type-ahead.
- Scrolling near the end of 100 000 rows at UI scales of 100 % and 200 %.
- That the resize handles of the crates are unnamed Tab stops: concluded from the code,
  **unverified**.

## Sources

All checked 2026-12-23.

| Source | Version or date |
|---|---|
| [egui_extras table.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui_extras/src/table.rs), [layout.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui_extras/src/layout.rs) | 0.38.1, 2026-12-15 |
| egui [context.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/context.rs), [memory/mod.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/memory/mod.rs), [ui_builder.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/ui_builder.rs), [response.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/response.rs), [scroll_area.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/containers/scroll_area.rs), [table_style.rs](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/style/table_style.rs) | 0.38.1, 2026-12-15 |
| [egui_table table.rs](https://github.com/rerun-io/egui_crates/blob/egui_table-v0.12.0/crates/egui_table/src/table.rs) | 0.12.0, 2026-12-02 |
| [accesskit lib.rs](https://docs.rs/accesskit/0.25.2/accesskit/) | 0.25.2 |
| [accesskit_consumer node.rs](https://github.com/AccessKit/accesskit/blob/accesskit_consumer-v0.39.3/accesskit_consumer/src/node.rs) | 0.39.3, 2026-12-06 |
| [accesskit_windows node.rs](https://github.com/AccessKit/accesskit/blob/accesskit_windows-v0.35.3/adapters/windows/src/node.rs) | 0.35.3, 2026-12-06 |
| [accesskit_atspi_common node.rs](https://github.com/AccessKit/accesskit/blob/accesskit_atspi_common-v0.21.2/adapters/atspi-common/src/node.rs), used by accesskit_unix 0.24.2 | 0.21.2, 2026-12-06 |
| [accesskit_macos node.rs](https://github.com/AccessKit/accesskit/blob/accesskit_macos-v0.27.3/adapters/macos/src/node.rs) | 0.27.3, 2026-12-06 |
| [NVDA UIA objects](https://github.com/nvaccess/nvda/blob/release-2026.3.2/source/NVDAObjects/UIA/__init__.py) | 2026.3.2, 2026-12-02 (2026.3.3 followed on 2026-12-20) |
| Orca [ax_utilities.py](https://github.com/GNOME/orca/blob/48.1/src/orca/ax_utilities.py), [speech_generator.py](https://github.com/GNOME/orca/blob/48.1/src/orca/speech_generator.py) | 48.1; attributes also in [51.2](https://gitlab.gnome.org/GNOME/orca/-/blob/51.2/src/orca/ax_utilities.py), 2026-11-21 |
| [WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/), `aria-selected`, `aria-rowcount`, `aria-setsize` | Recommendation, 2023-06-06 |
| [RustSec advisory database](https://github.com/rustsec/advisory-db) | Commit `6c06395c4661`, 2026-12-23 |
| [crates.io](https://crates.io/) pages of the crates in §1, and the issues and pull requests linked above | 2026-12-23 |
| Results of the project's AccessKit spike: branch `spike/accesskit` and [issue 42](https://github.com/Spurwerk-HQ/Spurwerk/issues/42) | 2026-12 |
