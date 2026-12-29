# Flieder UI in Spurwerk

> **Doc type:** Living reference — binding integration target. Last reviewed: 2026-12-29.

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

## Implementation boundary at 0.2.0

Flieder enables `NUMBER` and adds missing `egui-*` labels on construction. A product pack
can therefore resolve a reference that should have failed and selected the next translation.
Keep the existing concurrent Fluent renderer and its diagnostics. Use `flieder-i18n` only
in compatibility tests until the shared catalogue supports a host-only namespace and
opt-in built-ins. Repeat the invalid-reference and emergency-stop fallback tests on upgrade.

The kit uses Flieder's text field provider, branded egui style and motion policy.
When pack colours differ it keeps the host visuals and uses the shared layout policy.
The desktop has no simultaneous pointer capability report. Its safe default is 48/12.
Only known precise input enables 36/8 or explicitly requested 28/6. The existing controls
provide keyboard, focus, domain and AccessKit behaviour pending the matching variants.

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

## Target for the shared Fluent runtime

Use `flieder-i18n` directly in `l10n` alongside the renderer-independent `flieder-design`.
The [headless build](../plan/07-modularity-and-extensibility.md) includes `l10n`, so
neither dependency may pull in egui. Only `ui-kit` uses the widget adapter. Its optional
`fluent` feature exposes the same runtime as `flieder_egui::i18n`. Pass the resolved
messages to components and keep UI dependencies out of the operation runtime.

1. Check each local language pack before building a runtime catalogue. Keep the existing
   limits on sizes, counts and nesting, the right-to-left script warning and the rules
   for fonts and archives. Keep the parser tests and fuzz target.
2. Build each catalogue from the pack's FTL resources using `Catalogue::try_new_with_options`.
   Use the pack's language tag, the adapter's numeric formatter and its setting for
   directional isolation. Keep dates, units and number conventions with the pack.
3. Preserve the message lookup order of ADR-0006. A user override wins, followed by
   the bundled pack of the same language, the pack's fallback languages and finally
   `en-GB`. Link catalogues with `Options::fallback` for missing product IDs. If a
   translation fails to format, is blank or exceeds the output limit, apply Spurwerk's
   fallback checks before presenting it.
4. Use `Catalogue::label` for shared keys. For existing product messages, including
   `settings-language`, keep the typed ID and use `Catalogue::format`. Preserve
   translator comments, user overrides and whole sentences with variables. A language
   change keeps focus and control identities stable. Apply the pack's overrides to
   shared labels before the runtime fills in missing labels from its built-in set.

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

Follow the [Flieder UI component contract](https://github.com/greluc/flieder/blob/main/docs/components.md#selection-and-progress).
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

[Flieder v0.2.0](https://github.com/greluc/flieder/tree/v0.2.0) is the common source.
The SHA-256 checksums in the crates.io index matched all three downloaded archives.
The 29 Rust source files matched the tag after line-ending normalisation. The manifests
disable build scripts. The libraries introduce no native code, unsafe blocks or network
clients. The adapter enables egui 0.38.1 experimental styling. Leave its optional Fluent
feature disabled while the catalogue is under test. The underlying versions are
fluent-bundle 0.16.0, intl-memoizer 0.5.3 and unic-langid 0.9.6.

| Registry package | Licence | Minimum Rust |
|---|---|---|
| [flieder-design](https://crates.io/crates/flieder-design/0.2.0) | MIT OR Apache-2.0 | 1.99 |
| [flieder-i18n](https://crates.io/crates/flieder-i18n/0.2.0) | MIT OR Apache-2.0 | 1.99 |
| [flieder-egui](https://crates.io/crates/flieder-egui/0.2.0) | (MIT OR Apache-2.0) AND OFL-1.1 | 1.100 |

The OFL part covers the existing Noto Sans Regular and SemiBold files. Keep the
version-specific permission of O-103 under review until 31 March 2027 at the latest.
Shared styling does not supply a virtual table or tree with the product's keyboard and
accessibility behaviour, the native menu bridge, or a press-to-stop action. Preserve the
working controls until the upstream public API is available and the local suite passes.
Source review alone confers no release or accessibility approval.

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
