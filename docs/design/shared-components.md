# Flieder UI in Spurwerk

> **Doc type:** Living reference — binding integration target. Last reviewed: 2027-01-02.

[ADR-0071](../adr/0071-flieder-ui.md) sets [Flieder UI](https://github.com/greluc/flieder)
and the four common modes as the target. All participating applications will take their themes
and Fluent runtime from Flieder UI. [Spurwerk's design system](system/README.md) governs
the application. Apply the [repository checks](../development.md#shared-ui-and-repository-checks)
to every change.

## Implement and test in Flieder UI first

This rule covers fixes, custom widgets, variants, layouts, interaction patterns, theme
logic, Fluent helpers and accessibility behaviour, even if Spurwerk is the sole consumer.

1. Inspect the public API, examples and tests in Flieder UI. Record the required behaviour
   in Spurwerk's [component table](system/08-component-format.md) before implementation.
   Reuse an existing API when it meets the contract.
2. For a gap, start with a failing public API test in Flieder UI. Extend the smallest
   suitable component through typed options, roles or inputs. Implement the behaviour
   there and document the contract and an example. Keep railway types and wording out
   of the library. Test affected states, keyboard and pointer input, focus, AccessKit,
   scaling, the four modes and language fallback as applicable.
3. Record the library change, tests and compatible release in the Spurwerk review. If
   no release passes the checks below, prepare the component table, product data,
   messages and integration cases. Leave the feature pending and existing controls
   unchanged. A local copy, fork, direct egui replacement or override of styling,
   input handling or accessibility cannot bridge the gap.
4. Compose the reviewed API in Spurwerk with domain data, product messages and system
   adapters. Supply pack values and stable object identities through the supported API.
   Check the assembled view in the gallery, its accessibility tree and the application
   workflows. These checks complement the library tests.

For example, the table and tree must share keyboard navigation, selection and accessible
row handling in Flieder UI. Spurwerk supplies stable object IDs, column labels and
values. Adding a selection mode starts in Flieder UI even if no other application needs it.

## Where the parts meet

The `flieder/` workspace contains the following packages. Use these paths for source
review. Spurwerk dependencies follow the release checks below.

| Package | Source directory | Rust import |
|---|---|---|
| `flieder-design` | `crates/flieder-design` | `flieder_design` |
| `flieder-i18n` | `crates/flieder-i18n` | `flieder_i18n` |
| `flieder-egui` | `crates/flieder-egui` | `flieder_egui` |

Spurwerk assigns the shared responsibilities to the crates in its architecture.

| Spurwerk owner in [04 §3](../plan/04-architecture.md) | Shared responsibility | What stays in Spurwerk |
|---|---|---|
| `theme` | Named and custom themes, typed roles, four modes, accent pairs and contrast calculations from `flieder-design` | The commented Dark theme, TOML packs, inheritance, aliases, checks and safety fallbacks under [ADR-0010](../adr/0010-themes-as-token-based-theme-packs.md) |
| `l10n` | The `flieder-i18n` Fluent runtime and typed IDs from `flieder-design` for messages with the same meaning | The [Fluent language packs](../adr/0006-ui-languages-as-fluent-language-packs.md), railway terms, translator comments, formatting and live reload |
| `ui-kit` | All widgets, variants, styles, keyboard handling, focus and accessible feedback from `flieder-egui` | The [component tables](system/08-component-format.md), localised names, command routing, accessible canvas alternative and tests of the complete workbench |
| `platform-native` through `ports-platform` | Pass the resolved settings to the components | Reading changes to platform colours, text scale, reduced motion and keyboard conventions |

## Host integration at 0.12.0

Use the shared neutral high-contrast roles for feedback. Flieder distinguishes
the error marker (`Palette::error_marker`) from the text and background.
Use `Badge::width` when measuring a badge. Keep system colours, personal
profiles and protected railway roles separate.

[ADR-0087](../adr/0087-flieder-details-focus.md) requires stable object IDs
and view state when a detail pane replaces a collection. After scrolling
the preview or resizing the window, return to the active tree row or table
cell and check that the next arrow key moves from that object.

[ADR-0086](../adr/0086-flieder-document-paper.md) pairs the shared publication
stylesheet with the matching radio tokens. Check the paper and stripe colours
in the guide and on the website with independent screen and print settings.

[ADR-0085](../adr/0085-flieder-workspace-tabs.md) adopts the
[workspace tab rules](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/navigation.md).
At each scroll edge check the intersection of TabList and Tab bounds.
Show a complete symbol where a symbol and readable prefix do not fit.
Retain the full tooltip and accessible title. Scrolling alone preserves
selection. Supply logical text to Notice and Action so visual ordering
does not alter copying or accessible names.

[ADR-0082](../adr/0082-flieder-workspaces.md) adopts
[Design D](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/workspaces.md).
Resolve Automatic to Comfortable (36/8) until touch is confirmed. Touch alone
requires 48/12. On mixed input default to Touch but honour a desktop choice.
In [Compact](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/density.md#measure-once-per-layout)
allow 32 dip for actions, toggles and searches, 28 for other targets and 6 for gaps.
Keep at least 48 dip for emergency stop and power in every density.
Preserve the choice when capabilities change. Recompute layout for text size changes.

Compose `workspace::header` with the project title and `Bar::tabs` when
the measured labels, icons and project summary fit. Use `workspace::dock_area`
and `tiles::hosted` for the full remaining window. Place `Bar::panel_tabs_with`
and `navigation::tab_panel` inside one `workspace::panel_viewport` per tile.
Leave the menu transparent at rest. The shared header paints the whole row.
Allow a separate row for the menu below the touch threshold of 48 + 12 dip
plus its measured width. Keep 12 dip between the rows. Check 95, 96, 107 and
108 dip with a 48 dip menu. Keep the previous renderer for explicit gallery
states and profiles without a brand palette. Fit panel titles to the visible strip
without partial glyphs. Retain the full tooltip and accessible name even
on inactive tabs at the edge ([ADR-0084](../adr/0084-flieder-panel-titles.md)).

The host owns the detachable inspector, native windows and safety controls.
Keep stop and power outside the scrolling content.

Use Flieder's public APIs where they cover the product contract. The collection
API offers virtual rows and selection. Check the product's editing, focus, keyboard
and accessibility behaviour before replacing each existing specialised view.
Review `Collection::show_external` with stable row identities across sorting
and filtering. Match [Flieder's virtual row positions](https://github.com/greluc/flieder/blob/v0.12.0/crates/flieder-egui/tests/collections.rs#L54-L71).
Check the first and last row and the position of a focused object after sorting.
Use `cell_navigation` and `with_row_name` to expose the focused data cell
and every populated cell of its row. Preserve the active column when moving
vertically. Keep the original row target while reading a
[scrollable explanation](../adr/0077-flieder-menu-explanations.md).

Flieder 0.12.0 accepts an indexed projection without materialising all
keys. Exercise the product row model through `State::indexed` and
`IndexedFrame::show_external` in `table/tests/indexed.rs`. Check the current
cell, context target and external selection after reordering and filtering.
Check weighted and equal columns, the translated selection description and
the machine-readable state of rows and cells. Deselecting a row must clear
the description. Use the borrowed single-selection projection in the protocol monitor
even in narrow panels. Keep the same table identity, state and column
schema across width changes. Preserve specialised interactions and custom
palettes until they pass the same workbench checks. Use Flieder's selection width and leading gap in
both paths. Preserve the numeric face and emphasise the first text identifier.

Use `Action` for live commands and toggles with a portable palette.
Use `Action::shortcut` to announce a shortcut routed by Spurwerk.
Measure and draw in the same profile, without adding contour widths.
Check that a trailing “Close” fits without splitting the word after
“Standard”, “Primary” and “Delete”. Preserve default button semantics,
the focus identity of protected actions and system contrast.

Use `Edit::read_only` for single lines below a label. Editable fields need
the actual input response to reveal keyboard focus. Preserve host logic
for Enter, error announcements and the position of the label. Commands
can open a dialog without a persistent opener widget. Check that focus
returns after `dialog::form_at`. Retain the host's default action handling
and make all actions reachable where a pinned footer would hide the form.
Exercise the form with validation and focus return in `dialog/tests/shared.rs`.

Use the shared inputs with system colours as well as the standard palettes.
Check the additional pointer outline, simultaneous keyboard focus and the
bounds of wrapped radio groups in AccessKit. The check mark and the whole check box target have separate outlines.

When a standard input receives keyboard focus, scroll the bounds from
`ViewTheme::focus_rect` into view once. Use the actual response returned by
the check box, switch, shortcut, search or combo box.
Use `Choices::combo_response` with `with_hint` for profiles. On macOS, ⌘-period
closes the list first. Confirming the same profile ID retains its palette.
Use `Field::search_response` for immediate filtering and delayed announcements.
Keep host validation, command dispatch, reserved shortcuts and units in Spurwerk.
Use `Notice::show_actions` for persistent, non-safety notices and
`Queue::show_toast` for short messages. Read `Queue::is_empty` for keyboard
traversal. Closing a message must leave an identical successor reachable.
Keep the initial focus and the close action independent of the order in which
the notices arrive.

[ADR-0079](../adr/0079-flieder-context-menu.md) pins the responsive menu
API for O-107. Use `MenuSpace` to reserve a whole work target. Test one
Tab stop, left Alt cancellation, focusable unavailable commands, accessible
reasons, shortcut announcements and focus return from every entry path.
Use `focus_disabled` and `without_pointer_preselection`. On pointer opening
Enter must run no command. A title closes, a context menu stays open.
Use `disabled_with_tooltip` and localise `Bar::reason_actions` for menu entries
with reasons. Offer F1 and a help button when the tooltip cannot fit.
Escape must dismiss just the explanation and restore the same menu entry.

[ADR-0078](../adr/0078-flieder-menu-accessibility.md) accepts standard AccessKit
activation on main menu titles. Check both transitions of the expanded state.
Use `Bar::context_menu_for` with the original owner. Verify the entire visible
menu rectangle at the pointer and at the object in focus, including containment
of every entry when there is enough height. Use 4 dip only between context
menu entries at every density. Keep 48 dip targets at Touch density. Scroll to the last entry by wheel or End without activating it.

Keep native windows and `egui_tiles` 0.19.0 (ADR-0033). Use `tiles::hosted`
with `PanelLayout` and the existing window manager. Keep focus traversal,
title rows, panel IDs, tear-off and the protected drawing bounds in the host.
Leave the unrelated `dock` feature disabled.
A general press recogniser that rejects modal or covered controls cannot implement
the independent emergency stop. Preserve the dedicated path and the protected
controls, including the third compact track-power caption and the fixed release.

The operation prototype offers System, the four standard modes, Dimmed and personal
packs. The platform reader reports Windows contrast colours and the Linux portal's
contrast preference. System uses egui's light or dark signal if the reader cannot report
a scheme. With no preference the fallback is Dark. A fixed choice keeps its colours.
Text scale, cursor width and reduced motion apply independently when reported. Under
X11 the initial text factor is removed from display zoom. The macOS reader still lacks
native reports (O-74). A user pack that claims a bundled ID is reported and left on disk.
The independent stop still activates on press. At large text sizes, workspace labels
scroll horizontally with keyboard focus. Where the menu and status would displace the
controls, keep the safety row and band fixed above the scrolling work area. Follow
[the notice band rules](system/16-safety-controls.md) for compact captions, focus and
the separately scrollable reports.

## Previewing the control size

For R-UI-17 and [O-108](../open-points.md) use `density_picker::preview` for
five separate examples at rest, under the pointer, pressed, focused and
unavailable. The illustrated state must leave the real keyboard focus,
accessible focus and stored preference alone. Keep the interactive picker
in the settings.

## Personal theme profiles

[ADR-0074](../adr/0074-portable-theme-profiles.md) defines a single
`profile.theme.toml` using [schema 2](https://github.com/greluc/flieder/blob/v0.12.0/docs/portable-themes.md).
Use `flieder-design` with `theme-file` for parsing and writing. Validate
the optional product data under `org.spurwerk.spurwerk`. Check the profile
default, all four palettes, Dimmed, inheritance, aliases, reserved IDs,
unrecognised extensions, size limits and safety substitutions. Apply contrast
warnings separately from the non-negotiable safety checks.
For portable error text, try inherited colours first and then the personal
palette's default error colour for that mode. Require the same contrast on
every surface, including hover and press. Never save a replacement to the file.

## Shared Fluent runtime

Use `flieder-i18n` directly in `l10n`. The [headless build](../plan/07-modularity-and-extensibility.md)
can format a message without linking egui. Keep each pack's language tag, declarations,
numeric conventions, translator diagnostics and text direction warning in Spurwerk.

1. Preflight sizes, counts and nesting before parsing a resource. Validate canonical
   tags using [unic-langid 0.9.6](https://github.com/zbraniecki/unic-locale/tree/4f37b35b55ab2354319abe11db6e84fe83abe895/unic-langid).
   This is the version already used by fluent-bundle 0.16.0 and intl-memoizer 0.5.3.
   Its registry checksum, manifest, library and MIT and Apache-2.0 licences matched
   the source on 29 December 2026. It has no build script or native code.
2. Use `Catalogue::loader` with `Builtins::None`, `SharedLabels::Separate`, named
   in-memory resources, the host number formatter and directional isolation off.
   An absent `egui-*` reference or an unregistered `NUMBER` function must fail.
   Handle `Error::Source` both when adding resources and at `Loader::finish`.
   Keep the file, line, identifier and reason. A reference cycle or expansion
   beyond 16 KiB rejects the candidate before it can replace the active pack.
   Count a translation only when `Catalogue::location` supplies the product value.
   A term or a tooltip alone cannot stand in for the command.
3. Keep the ADR-0006 chain outside the individual catalogues. Resolve user overrides,
   the bundled pack of that language, configured fallbacks and finally `en-GB`.
   Format variables anew in the language of each candidate. On a missing, invalid,
   blank or excessively long result try the next pack. Test this with the Stop command.
4. Reserve `Catalogue::label` for explicitly shared controls. Product text uses typed
   IDs with `Catalogue::format`. Preserve comments, complete sentences, selection,
   focus and control identities when switching languages.

## Reading the same roles in different views

The [colour tables](system/03-colour-and-themes.md) define Dark, Light, High contrast dark
and High contrast light. Spurwerk also offers Dimmed for a darkened layout room and builds
System contrast from platform colours at run time. It never saves System contrast as a pack.
The workbench, plan canvas and control panel can each resolve their own theme. A shared
component receives the roles for its view without changing another view's style.

[ADR-0072](../adr/0072-flieder-brand-and-media.md) applies the shared palettes to the
four standard appearances. On first use follow System, with Dark as the fallback. Preserve
a fixed personal choice, including the accent. Resolve platform contrast colours only in
System. Keep the separate Dimmed profile. For ordinary controls use the mode's `accent` for
links, edges and focus, `accent_fill` for primary commands and `on_accent` for their labels.
A row uses `selection` with its own indicator. The deep brand field is reserved for identity.
Do not infer safety or occupancy from any of these roles.

Use the branded style for the standard modes. For the other profiles pass the resolved
surface and ink roles to the palette API. Respect any more specific host roles for safety,
per-view alternatives, custom packs and two-tone focus. Verify each after compositing.

A user pack with low contrast gets a warning. A failing safety token takes the first passing
value up the base chain. For [safety controls](system/16-safety-controls.md), require
presentation and input variants in Flieder UI before integration. An ordinary button
activates on release inside it. The emergency stop fires on press. Spurwerk supplies
reserved symbols and messages, owns the safety decisions and retains the
[independent emergency-stop path](../adr/0011-emergency-stop-on-an-independent-path.md).
The shared layer never dispatches or delays it. Spurwerk also keeps its own
[print style](system/17-print-style.md) and [brand](system/18-brand.md).

## Text selection and keyboard focus

Call `appearance::install` once per egui context before drawing any fields. It replaces
the text edit style provider and uses the experimental theme API of egui 0.38.1.
Recheck this dependency on upgrade. Apply the resolved palette with `appearance::apply`
when the view's palette changes. Keep the system's scaling and motion preferences.

Follow the [Flieder UI component contract](https://github.com/greluc/flieder/blob/v0.12.0/docs/components.md#selection-and-progress).
Marked text uses the control colour on the resolved accent. Test the marked range against
the field and check the outline of focused editable and read-only fields separately.
Switch modes with focus and a selection in place. Check that the caret, range and layout
survive. A selected row keeps its own `selection.fill`, `selection.on-fill` and leading
indicator. Preserve Spurwerk's two-tone focus rule on both light and dark surfaces.

## Fonts and fallback order

Choose one source for each [bundled face](system/04-typography.md). Flieder UI keeps
Noto Sans Regular and SemiBold under `crates/flieder-egui/assets/noto-sans/`. Leave the
optional `noto-sans` feature of `flieder-egui` off while `theme` embeds those faces.
When enabling the feature in a reviewed release, remove the corresponding local embeddings
in the same change. Keep the licence notices, Noto Sans Mono for numbers and IDs, the extra
faces from language packs and the platform text scaling rules.

Verify that the shared faces come first for body text and headings and that the host's
fallback order survives a language change. Test the narrowest panel with German labels and
check numeric columns in the monospaced face. A font change leaves the separate safety
text styles intact.

## Integration checks

1. **Before adoption**, review stable releases on crates.io under the
   [supply-chain rules](../../AGENTS.md). Check the licence, transitive dependencies, minimum
   Rust version and a single compatible egui version with AccessKit enabled. Compare with
   the 0.38.1 spike recorded in [ADR-0049](../adr/0049-floating-panel-windows-without-a-screen-reader-tree-until-egui-supports-it.md).
   Preserve existing behaviour until a compatible release passes review. Record the
   tested version, features and results before integration.
2. **Against M0b**, use the Dark theme and the two bundled languages. Activate a standard button with
   Space and Enter, cancel a pointer press outside it and inspect the name, role, action and
   focus order in each viewport's tree. Verify the docked alternative under ADR-0049.
   For [ordinary feedback](system/13-patterns.md), simulate two export completions in
   one frame. Check for two polite announcements in successive frames. A focus change alone
   must produce no duplicate. Preserve the message log.
3. **Against M1b**, exercise the [gallery and token checks](system/02-design-tokens.md) on
   the actual packs. Check the declared minima of 4.5:1 for text, 7:1 for high-contrast text
   and 3:1 for meaningful non-text features and focus. Check secondary cues, reduced motion,
   the 800 × 600 dip window and 320 dip panels at 100 % and 200 % in both languages.
   Switch to a partial `de-AT` pack and verify fallback to `de-DE` without changing stored
   values. Exercise the final `en-GB` fallback with an incomplete test pack.

## Source review on 29 December 2026

The [source register](../plan/06-licence-analysis.md) records the signed tags,
licence notices and permitted uses for Flieder 0.4.0 through 0.6.0. These
checksums identify the archives covered by the decisions of that date.
The [current review](#flieder-0120-source-review) governs builds.

Corrected 2026-12-30: restored the historical link target and checked each
archived package against its crates.io index entry.

| Package | SHA-256 |
|---|---|
| [flieder-design 0.4.0](https://crates.io/crates/flieder-design/0.4.0) | `e3c368a79bb66de963b57d8b4a9c75c5dfa39c052f4c2d4fb68008952bf3b0fc` |
| [flieder-design 0.4.1](https://crates.io/crates/flieder-design/0.4.1) | `b6e034c0334cdb11e407073e78735b00618d8828037c2befc06290f46b074b5f` |
| [flieder-design 0.5.0](https://crates.io/crates/flieder-design/0.5.0) | `09685a5cfce5e8ec7f8f9f99ff9d9c6413f68ffbffd06e605b8f84152826ca50` |
| [flieder-design 0.5.1](https://crates.io/crates/flieder-design/0.5.1) | `b3c169d639bd15a8da1fea51491a24516a07895e05c48c30aea2ede7287a87bd` |
| [flieder-design 0.6.0](https://crates.io/crates/flieder-design/0.6.0) | `58696be3d2db4bbba75c9a55ce4f9d0c97afc1d1e10e45fc0dd2cda5e7953cbe` |
| [flieder-i18n 0.4.0](https://crates.io/crates/flieder-i18n/0.4.0) | `d06d8fb9c637107c85dfee504eb04e0ae15bca00bd275cfc56c7864b3d8d0801` |
| [flieder-i18n 0.4.1](https://crates.io/crates/flieder-i18n/0.4.1) | `25e8aea58f584b8f5d39e58284315364dda39d1f948d35df798a2a0ae34228e8` |
| [flieder-i18n 0.5.0](https://crates.io/crates/flieder-i18n/0.5.0) | `71fec6f63801568076c940931098fb2d2335e7923d27079657b1b2eb5d9725fd` |
| [flieder-i18n 0.5.1](https://crates.io/crates/flieder-i18n/0.5.1) | `beff8c65cb546c2d90bdb5e7af0a770ce98996b0ad2cba7006acb9987d7a9363` |
| [flieder-i18n 0.6.0](https://crates.io/crates/flieder-i18n/0.6.0) | `bd80302e1171ccda43bfd3d8ea6dcf31bfe3130348433a9ccc961caa6365bd9b` |
| [flieder-egui 0.4.0](https://crates.io/crates/flieder-egui/0.4.0) | `bdec4f393412477080ef13fa75f9a670100db5a96fd5c05742d09a46eedef0d1` |
| [flieder-egui 0.4.1](https://crates.io/crates/flieder-egui/0.4.1) | `4587df0abd65e63d693d15a33e49f6e2e26219d91cbc32bec5d6a4ce335d289f` |
| [flieder-egui 0.5.0](https://crates.io/crates/flieder-egui/0.5.0) | `a08c4454e3467c095ccbc9d1bb5d1135cd8bde6c6c9414efb66d3ceba5cc00d7` |
| [flieder-egui 0.5.1](https://crates.io/crates/flieder-egui/0.5.1) | `9889291c9af9eec33e7c41d32dd02fe501f42ba094e71cea71dd958c4bc54e96` |
| [flieder-egui 0.6.0](https://crates.io/crates/flieder-egui/0.6.0) | `feee40608ffd1beb5de7500d05da63cd5c2c77da7400ad608a54e3201b4eb2c9` |

## Flieder 0.12.0 source review

On 2 January 2027 we verified the [signed tag](https://github.com/greluc/flieder/tree/v0.12.0)
at `20b60ff2c46bb496c7b4cbdf5cf09fc5e867ece67543cbb4d73e5ed2a790defc`. All 449 original files in the four registry archives
matched the tag byte for byte. The registry checksums are below.
Noto Sans Regular, SemiBold and OFL.txt match the host copies. Disable
Flieder's embedded fonts. The new dependency of flieder-i18n on fluent-syntax
uses the existing 0.12.0 package. No new native code, build scripts or
network clients enter the application. Retain the shared CSS and input
module from the same tag.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.12.0) | 1.99 | MIT OR Apache-2.0 | `1f2b684e64ca0d14f05b9630524d0d8e034a9fcdc2f259cd959e421d0a760092` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.12.0) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `974f0047a5ac3821592f0de6bfcff50313a4df1cbae8da7bea6f1da46aa2ba32` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.12.0) | 1.100 | MIT OR Apache-2.0 | `645e545c5407105f53b3d9eec69182ebe8fd802128a5256b077b566ab5b1815f` |
| [flieder-web](https://crates.io/crates/flieder-web/0.12.0) | 1.100 | MIT OR Apache-2.0 | `e29486b04cd8d1de1125bc0da11d960cf65af93ac1250357deb40da38b672f30` |

## Flieder 0.11.3 source review

On 31 December 2026 we checked the [signed tag](https://github.com/greluc/flieder/tree/v0.11.3)
at `0418f01c0f25187670a8cb895409c57147a91dec6c93d2023f036e49cbadc76e`. All 440 original files in the four registry archives
matched the source. The collection and detail views restore focus together.
The offline input module embeds the matching WebAssembly build.
Noto Sans Regular, SemiBold and OFL.txt match the host copies byte for byte.
Keep Flieder’s font embedding disabled. The release adds no external
dependencies, native code, build scripts or network clients.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.11.3) | 1.99 | MIT OR Apache-2.0 | `0b5e828e6adbadc8719325dcec7659e8369687c33b8dbedd8118fa194cc3933a` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.11.3) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `fae2899581d2329342cb08f01c79fce861f61cfdf4b5f31a3bbbc0b909368aac` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.11.3) | 1.100 | MIT OR Apache-2.0 | `e8172fe5e102dc3aa7b5172af3f5b8a9cb0386612f71ef9f9a986e0359c293fd` |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.3) | 1.100 | MIT OR Apache-2.0 | `810bc60efca4ab09d147cb1e36167be7a1949b9d04cde5a42f606902d58bd95d` |

## Flieder 0.11.2 source review

On 31 December 2026 we checked the [signed tag](https://github.com/greluc/flieder/tree/v0.11.2)
at `f4bc17b7e10a92e51266329a7d210469246be2a898c18ec2ca57e1f54e3982d1`. All 439 original files in the four registry archives
matched the source. The Rust sources and 72 egui assets are unchanged.
Noto Sans Regular, SemiBold and OFL.txt match the host copies byte for byte.
Keep Flieder’s font embedding disabled. The packages add no build scripts,
native code, unsafe blocks or network clients. The dependency graph is
unchanged apart from the Flieder versions.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.11.2) | 1.99 | MIT OR Apache-2.0 | `168198173d5f2c51c74d324cc95a7cd058bc147a4c7d3dac3d40e48f06316ed0` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.11.2) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `3204ce1ec511d38c6e2cdb2a9401b760596db73c1482cec4dfdf0d320ba0ad00` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.11.2) | 1.100 | MIT OR Apache-2.0 | `5f0cef18641365af69346df3457c5fa4531e3823a905a96ad4c397416818ce80` |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.2) | 1.100 | MIT OR Apache-2.0 | `837bbaae80e19f4f0cf37fe889bbd3f1c6365a386217b13bd8ad3e0c380b3aeb` |

## Flieder 0.11.1 source review

On 31 December 2026 we checked the [signed tag](https://github.com/greluc/flieder/tree/v0.11.1)
at `1ca0c5cc74230b1b3d68e997ae00cfa9239d381b4dc2b7443ed384d5b223e7d3`.
All 439 original files in the four registry archives matched the source.
The 72 egui assets are unchanged, including the 67 Tabler Outline SVGs.
Noto Sans Regular, SemiBold and OFL.txt match the host copies byte for byte.
Keep Flieder's font embedding disabled. The packages contain no build
scripts, native code, unsafe blocks or network clients. The handbook,
web bundle and print styles are unchanged.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.11.1) | 1.99 | MIT OR Apache-2.0 | `6e44803d498b53ea1f6f036a270cd88f43b0dd0d1bf051df5422570f0a0a90a0` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.11.1) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `40b52b6a42c28cd2e50c28a3c2e7c4271535c5ed0cfb7f8d45bbe18478f902e0` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.11.1) | 1.100 | MIT OR Apache-2.0 | `602573e559745368ab10173dce4fa76facd113055cf6a4e8b8bd135236970231` |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.1) | 1.100 | MIT OR Apache-2.0 | `722fa041320af0c7b5a48d5f9944c320ed5d14abada8587b170dad30103bfd8e` |

The three additional runtime packages are pure Rust. Their crates.io
archives and licence texts were checked on 31 December 2026. None adds
a build script, a native library or a network client. The one unsafe block
in unicode-bidi reinterprets a byte slice as transparent levels.
The existing unicode-segmentation 1.14.0 stays pinned.

| Package | Chosen licence | SHA-256 |
|---|---|---|
| [unicode-bidi 0.3.18](https://crates.io/crates/unicode-bidi/0.3.18) | MIT | `5c1cb5db39152898a79168971543b1cb5020dff7fe43c8dc468b0885f5e29df5` |
| [unicode-bidi-mirroring 0.4.0](https://crates.io/crates/unicode-bidi-mirroring/0.4.0) | MIT | `5dfa6e8c60bb66d49db113e0125ee8711b7647b5579dc7f5f19c42357ed039fe` |
| [unicode-linebreak 0.1.5](https://crates.io/crates/unicode-linebreak/0.1.5) | Apache-2.0 | `3b09c83c3c29d37506a3e260c08c03743a6bb66a9cd432c6934ab501a190571f` |

## Flieder 0.11.0 source review

On 31 December 2026 we checked the [signed tag](https://github.com/greluc/flieder/tree/v0.11.0)
at `7a6c462f7bc8f32a63c902ff9434dd2e8feb21d8fc51cb5f50bbfffe0ec394f5`.
All 430 original files in the four registry archives matched the source.
The 72 egui assets are unchanged, including the 67 Tabler Outline SVGs.
Noto Sans Regular, SemiBold and OFL.txt match the host copies byte for byte.
Keep Flieder's font embedding disabled. The packages contain no build
scripts, native code, unsafe blocks or network clients. The handbook,
web bundle and print styles are unchanged.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.11.0) | 1.99 | MIT OR Apache-2.0 | `9fafd07ac43c23d3e34b38d4d21b1aaeca9955a1f8b189d4f30db48b2accccc1` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.11.0) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `84d9b8737b85736bef083269c7d0ece5b921799585738273b28777b77389e652` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.11.0) | 1.100 | MIT OR Apache-2.0 | `9c8d615dc571ff13020f6784dbbf057a7bf17062b72a60bfab81a9faf03af384` |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.0) | 1.100 | MIT OR Apache-2.0 | `d9253f6fe22cb274b83adc1655f00a7694b360f7b180ccd9c9ecd692a3a0dc75` |

## Flieder 0.10.0 source review

On 30 December 2026 we checked [the signed release](https://github.com/greluc/flieder/tree/v0.10.0)
at `bed13bce2703f435ea4e3db2e9fcaa82b2da1ad79bbe58b631e69e2e6f027bee`. Its tree matches the reviewed release branch.
All 427 original files from the four registry archives matched byte for byte.
The 72 egui assets include the verified Noto Sans Regular and SemiBold and
their OFL.txt, identical to the host copies. The 67 Tabler Outline SVGs and
the MIT notice match 3.63.0. Keep font embedding disabled in Flieder.
The packages contain no build scripts, native code, unsafe blocks or network clients.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.10.0) | 1.99 | MIT OR Apache-2.0 | `aa8722efb6ae05726b9c15a43e5bfc2e9a07bf072acea2cdb2faf97ae619a05e` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.10.0) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `a9c466883b804b600d73d1dd1f43f727e256bf344b48bd98c7787b793b4be29e` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.10.0) | 1.100 | MIT OR Apache-2.0 | `fe2f01bd6ed900f116284dff480ea58ad1fbe8078ec3a9a1795621d78e56f481` |
| [flieder-web](https://crates.io/crates/flieder-web/0.10.0) | 1.100 | MIT OR Apache-2.0 | `3c28664253bf012c3fa9021d56d4fc0b58811218bc3d7bc877434448051e7a58` |

Use the first three packages on desktop. The web adapter is for browser hosts.
Use the MIT-licensed local input bundle with the two web styles followed by
`documents/site/layout.css` and `documents/site/publication.css`.
The sample article's column widths belong to the sample only. In the absence
of scripting or device reports use Comfortable until touch is confirmed.

## Source review on 30 December 2026

[Flieder UI v0.9.0](https://github.com/greluc/flieder/tree/v0.9.0) was the source for ADR-0082.
The signed tag points to `75c8795b6f243627a2f9065d6ec3d545ae721e903df2c6c20e743db257ef2e00`.
The merge and reviewed release branch have the same tree. All 383 original files
in the three crates.io archives match the tag byte for byte, including
the manifests, licences and all 66 resources. The table gives SHA-256 for
the unmodified archives. None of the three packages contains build scripts,
native code, unsafe blocks or network clients. Use one egui 0.38.1 with the
experimental style API.

| Package | Rust | Licence | SHA-256 |
|---|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.9.0) | 1.99 | MIT OR Apache-2.0 | `33b1a6ad416093168754b6ee6b3b1c18dadb4bbb90e6f42e105755d663ba62a2` |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.9.0) | 1.99 | MIT OR Apache-2.0 | `cd5b4670283eee0c97f3179b78431b8cda108a4af07d29c96c6cfe40b075e2f9` |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.9.0) | 1.100 | (MIT OR Apache-2.0) AND OFL-1.1 AND MIT | `62a6d4a3228e13275042e4d32c743f9d77e6c6fca0c4ea8d97c11ef6166f3444` |

O-117 limited the OFL-1.1 exception to the two verified faces in `flieder-egui`
0.9.0. [ADR-0089](../adr/0089-flieder-catalogue-import.md) sets the
current scope and review date. Regular, SemiBold
and OFL.txt are identical to the existing host copies. Leave the optional font
bundle disabled. All 61 Tabler SVGs and the MIT notice match the original
3.63.0 Outline archive. The 0.3.0 probe exercised all 47 public icons at 16,
20 and 24 dip at 100 %, 150 % and 200 %. All 423 masks had the expected
dimensions and visible ink.

For the `icons` feature, checked the additional crates.io checksums, source entry points
and licence files at the original revisions of
[egui_extras 0.38.1](https://github.com/emilk/egui/tree/4c9460b644b27168d16fdadf646f4390aab2250f/crates/egui_extras),
[enum-map 3.1.0](https://codeberg.org/sugar700/enum-map/src/commit/a09d924a4afde4e2864a1df7b1438a5e6cdf3e7e/enum-map),
[enum-map-derive 1.0.1](https://codeberg.org/sugar700/enum-map/src/commit/ccf562d340723530d54f7bdfeb1782b4ded803a7/enum-map-derive)
and [resvg and usvg 0.50.0](https://github.com/linebender/resvg/tree/5bdbae64eefadc4bf0caa56dcf91702037929086/crates).
All allow MIT or Apache-2.0. None require a build script or native library.
The array initialisation, slice conversion and iteration in enum-map use unsafe Rust.
Use only embedded, reviewed outlines through this adapter. Corrected 2026-12-29:
the desktop dependency tree contains only the 0.50.0 pair. The existing 0.51.0 pair
is used by the packaging tool in the application workspaces. Theme artwork remains
subject to ADR-0010 rule 10. Review the two versions together.

Recheck the [host acceptance matrix](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/host-acceptance.md)
in each application. Source and simulated checks cannot establish hardware or
screen-reader acceptance.

## Isolated check on 2026-12-28

A standalone Rust consumer used the design and Fluent crates from
[Flieder UI](https://github.com/greluc/flieder/commit/9f44cf88f3b45c83b59b8d8cfbd732afb971cf627c3acb5071a7c8b9ec8e501a)
and the
[Spurwerk M1b language packs](https://github.com/Spurwerk-HQ/Spurwerk/tree/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/l10n/languages).
Its dependency tree contained no egui. It loaded 20 FTL files in each of `en-GB` and
`de-DE`. All 1,524 message IDs per language produced non-empty text with each of two
synthetic numeric inputs. The 1,212 simple labels per language matched their source
values exactly.

Separate checks covered the Linux settings title, the singular and plural forms of the
low-contrast warning, a decimal comma through the host formatter and the shared Apply
label. A partial regional catalogue and a deliberately incomplete German pack exercised
the fallback from `de-AT` through `de-DE` to `en-GB`. The custom violet profile preserved
its fill with white text in all four common modes.

Using `Rgb::contrast` from the same revision, the check covered all 265 pairs with a
minimum in [the colour tables](system/03-colour-and-themes.md) and 285 in M1b.
Every pair passed its unrounded threshold. For two-tone focus the higher of the two
ratios applies. The five `flieder-egui` selection tests passed separately with all
features on Windows using Rust 1.101.0.

These checks cover the library boundary. The application still needs its own tests of
the pack loader, domain formatting, screen readers and rendered views.
