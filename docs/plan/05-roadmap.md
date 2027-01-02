# Roadmap

> **Doc type:** Living plan — proposed. Last reviewed: 2027-01-02.

The milestones from the first code to release 1.0. They replace the phases of the
[initial plan](00-initial-plan.de.md) §5, which were cut by layer ([01](01-review.md) F22): every
milestone from M0b on ends in something a user can do, and M0a ends in the decisions and the
design system that the code depends on. Requirements are in [03](03-requirements.md), the
architecture in [04](04-architecture.md), open decisions in the [register](../open-points.md).
Milestones have no dates. Their order of acceptance is binding, and their scope moves only by a
change to this document. Three milestones have parts (M0a and M0b, M1a and M1b, M8a to M8c); a
name without a letter means all its parts, so "in M0" means by the end of M0b.

## 1. Overview

```mermaid
flowchart LR
    M0a["M0a<br/>decisions, spikes,<br/>design system"] ==> M0b["M0b<br/>walking skeleton"]
    M0b ==> M1a["M1a<br/>plan a layout"]
    M1a --> M1b["M1b<br/>themes, translations,<br/>backups"]
    M1a ==> M2["M2<br/>heights, checks, build<br/>documents, Depot links"]
    M2 ==> M3["M3<br/>electrical design"]
    M3 ==> M4["M4<br/>control and<br/>Virtual layout"]
    M4 ==> M5["M5<br/>real hardware: Z21, JMRI,<br/>Spurwerk Link"]
    M5 --> M6["M6<br/>Collection, decoders,<br/>two-way Depot exchange"]
    M5 ==> M7["M7<br/>automation,<br/>operations"]
    M1a --> M8d["M8d<br/>track systems of<br/>the starter set"]
    M2 --> M8a["M8a<br/>3D, benchwork, CAD"]
    M5 --> M8b["M8b<br/>boosters,<br/>packages"]
    M7 ==> M8c["M8c<br/>extensions,<br/>user scripts"]
    M8b --> M8c
    M8c ==> M9["M9<br/>release 1.0"]
    M1b --> M9
    M6 --> M9
    M8a --> M9
    M8d --> M9
```

The thick arrows are the critical path: M0a, M0b, M1a, M2, M3, M4, M5, M7, M8c and M9. It
carries the risks that decide whether the product works: the canvas and the PDF path (the M0a
spikes, M1a), the emergency-stop path (the M0a spike, M4), the electrical analysis (M3), the
operation runtime and the virtual layout (M4), the first real hardware (M5) and code from outside
the app that drives trains (M8c). The other milestones depend on it only where the arrows show:
their work may start once those milestones are accepted, and their acceptance keeps the order of §3.

**The foundation of operation is built ahead.** The operation runtime, the emergency-stop path with
its fault-injection suite, throttles, accessories, the feedback list and the protocol monitor belong
to M4, but are built right after M0b, on a fake backend, and accepted with M4
([ADR-0067](../adr/0067-z21-and-jmri-backends-in-m5-the-foundation-of-operation-in-m4.md)). Until a
backend exists, the app connects to no hardware.

**The starter set has a milestone of its own.** Its track systems wait for the track makers, and
M1a does not ([ADR-0088](../adr/0088-the-starter-set-in-a-milestone-of-its-own.md)).

**Pre-releases.** The build of every milestone before M9 is a pre-release (03 §2): signed, with an
SBOM and reproducible like a release (R-SEC-6, R-SEC-12), but with provisional data formats; its
packages are those of ADR-0035, and on Windows its installer is a product of its own
(`org.spurwerk.spurwerk.prerelease`). R-NF-6, R-NF-16 and the accessibility conformance statement
of R-UI-27 apply from release 1.0. A pre-release is named `1.0.0-alpha.N`; once every milestone
before M9 is accepted, `1.0.0-beta.N`; and at the end of M9 `1.0.0-rc.N` (O-70). Pre-releases share
no data: each keeps its data root in a folder of its own and opens no file that another
pre-release wrote, and a format version is frozen only from 1.0.0 (ADR-0016 rule 3). Release 1.0.0
opens no data of a pre-release either.

**Spurwerk Depot.** Added 2026-12-17 (O-86). M2 delivers search and linking. M6 requires
two-way exchange on the desktop and in the headless build. M9 repeats the tests as a condition
of release. The general integration API (O-33) and distribution of the full operating server
(R-NF-9, R-NF-12) stay after 1.0. Each pre-release uses a separate Depot inventory (O-70).

## 2. Definition of done (every milestone)

- [Development and review](../development.md) checks pass. Each change preserves module
  boundaries, introduces no technical debt and has the applicable tests and documentation
  in the same commit. The PR description reflects the latest diff and verification results.
- `cargo xtask check` passes natively on Windows and Linux on x86-64 and arm64 and on macOS on
  Apple Silicon, for the feature sets `full`, `headless` and `minimal`: format, Clippy with the
  workspace lints, rustdoc, tests, the architecture test, `cargo-deny`, licence headers.
- Domain and engine code is written test-first, with property tests for geometry, topology and the
  electrical analysis and snapshot tests for parsers and exports; persisted formats live in the
  data root and have migration tests from every earlier version (R-NF-14, R-NF-16); from M1b,
  which builds backup and restore, every new part of the data root is covered by backup and
  restore, the update and the leftover checks (ADR-0015); every new implementation of an extension
  point passes that extension point's contract suite (R-EXT-2).
- Every new parser of untrusted input has limits and a fuzz target (R-SEC-2), which runs on every
  pull request that touches the parser and in the scheduled daily fuzz run (04 §12, ADR-0018); a
  crash blocks the merge. Every new parser and network service gets a security review in the
  milestone that builds it: @greluc reviews it against the checklist in the runbook, and an agent
  session without the context in which the code was written reviews it as well; the review is
  recorded in `docs/security-reviews/`, and a vulnerability stays a private security advisory until
  it is fixed (O-70); M9 is the final pass.
- For every UI change, check the [Flieder UI contract](../design/shared-components.md).
  Implement, test and document each missing capability there first, even for one consumer.
  A pending release permits preparation only. Before integration, record the reviewed release
  and the library tests that cover the required behaviour (ADR-0071).
- Every new UI text is in the `en-GB` catalogue with a translator comment and in `de-DE`; a
  changed meaning gets a new message ID (ADR-0006); every new UI element takes its look from design
  tokens, each new token has a comment in the default theme and a value in every bundled theme that
  passes the contrast check (ADR-0010); every new UI element follows the design system, which
  changes first where it lacks something (ADR-0012), and every new `ui-kit` component appears in
  the gallery; every new command is reachable by keyboard and readable by a screen reader, and the
  accessibility-tree tests pass; no state is shown by colour alone (R-UI-5).
- As soon as the emergency-stop path is on `main` (ADR-0067), every change passes its
  fault-injection suite in CI against its CI bound, the run on the reference hardware
  checks the latency budget before every pre-release and
  release (R-SAFE-11, ADR-0011, O-45), and every change to the path, its crates or a backend's
  priority lane is reviewed by @greluc.
- A new network destination, a new data category sent to one, or a dependency that opens
  connections enters the data-flow inventory (04 §9.3) with @greluc's approval before the code.
- Every file the milestone writes conforms to its edition in the format register (04 §6.1) and
  passes its conformance tests; every new document kind of R-IO-12 gets its PDF export as PDF 2.0
  with PDF/A-4, PDF/UA-2 and WTPDF, validated in CI (R-IO-13, R-IO-14, ADR-0013).
- Every new or changed format or interface that others read or write has its specification and
  schema in `docs/spec/`; a released version is never changed, and the format guard passes
  (ADR-0016).
- Benchmarks of every performance target built so far (R-NF-3 from M0b, R-NF-1 from M1a, R-NF-10
  from M3, R-NF-20 from M4, R-NF-24 from M5, R-NF-21 from M8a) run on the reference
  hardware (A2, O-52) as three runs each that @greluc records per milestone and before every release, never on a self-hosted runner
  (O-68): every run meets its target, and a median more than 10 % worse than the last recorded
  result fails unless @greluc accepts it with the result (04 §12). R-NF-19 is a deterministic test
  in CI.
- The documents the milestone touches are updated in the same commits, a new or moved requirement ID
  in the coverage table of §4 included; user-visible changes have `changelog.d/` fragments; the user
  guide covers the new workflows (R-DOC-1) in English and German (R-L10N-4) and follows the
  accessibility standard (R-DOC-9, ADR-0019).
- No real hardware in tests; hardware tests are opt-in and visibly skipped.

## 3. Milestones

### M0a — Decisions, spikes and the design system

**Usable result:** none for users yet. The decisions the code depends on are made and recorded,
the riskiest assumptions are tried in spikes, and the design system exists. M0a writes no product
code.

- In this order:
  1. The reference hardware and the test machines (A2, O-52, O-73; decided 2026-12-08, 03
     §4.17); the research of UI and UX practice and of the accessibility standards and laws in
     `docs/design/` (R-UI-22); the conformance target was decided from the accessibility research
     on 2026-12-08 (O-36).
  2. Spikes, each against its exit criterion; a spike that measures does so on the reference
     hardware in the reference profile, and the first one writes into the runbook how each setting
     of the profile is applied (the plan canvas spike, 2026-12-18):
     - plan canvas: a synthetic layout of the size of A3 pans and zooms at the R-NF-1 target; met
       on 2026-12-18 (O-7, 04 §7.2);
     - 3D view: the same layout extruded, its frame rate recorded for R-NF-21 (O-52); met on
       2026-12-18 (O-7, 04 §7.3);
     - docking (O-16): a panel undocked to a second monitor and the layout restored (R-UI-2) on
       Windows, and under Wayland and X11 in the Linux virtual machine, where a part it cannot
       show on two monitors is recorded as not verified; the macOS part waits for a Mac (O-74);
       met on 2026-12-19 on Windows and X11, under Wayland with the compositor's placement and
       without restore to a monitor, which the M0 stack cannot do there (O-88), and
       `egui_tiles` chosen (ADR-0033, 04 §7.1); @greluc decided on 2026-12-20 that this meets
       R-UI-2 under Wayland (O-89, ADR-0040); measured on 2026-12-20 in
       [#164](https://github.com/Spurwerk-HQ/Spurwerk/issues/164): XWayland keeps positions,
       drop and restore, the pointer's enter resolves a drop under Wayland on Mutter, and full
       screen on a chosen monitor works under Wayland, XWayland and X11 (ADR-0040 accepted);
     - text layout for right-to-left and complex scripts (O-28) and run-time theme switching
       (O-34): both questions answered;
     - AccessKit (O-37): canvas nodes and an announcement read by Narrator and NVDA on Windows,
       checked by @greluc by script, and by Orca in the Linux virtual machine, judged against the
       conformance target; VoiceOver waits for a Mac (O-74);
     - emergency-stop path: a latch thread and priority lanes to a fake TCP peer and a fake serial
       peer, with a blocked UI thread and a full queue; the time from input to the peer's wire is
       recorded against the budget of O-45, and the design goes into ADR-0011; met on 2026-12-19
       with fake UDP, TCP and serial peers: in the design of ADR-0011 rules 3 and 4 every stop
       reached its peer within 11 ms of the input and every watchdog's stop within 15.7 ms of its
       deadline, and the budget counts to the stop's arrival (O-45);
     - PDF (O-39): one tagged PDF 2.0 file that the chosen validator accepts with the PDF/A-4,
       PDF/UA-2 and WTPDF profiles, and whether that validator has PDF/A-4e profiles (O-42); met
       on 2026-12-19: a writer of our own on `pdf-writer` 0.16.0 wrote one test page that veraPDF
       1.30.4 accepted with PDF/A-4, PDF/UA-2 and WTPDF at both levels, and as PDF/A-4f with
       embedded CSV and as PDF/A-4e; veraPDF has the profile `4e`; `krilla` 0.8.2 passed PDF/A-4
       only (ADR-0034);
     - Flatpak (O-49): the permissions of ADR-0014 rule 3 tried with the file-chooser portal, the
       accessibility bus and the settings portal; met on 2026-12-19 on Debian 13 with GNOME 48.7:
       the portal's grants for Projects, a backup folder and import folders last across restarts
       and reboots, atomic save and backup rotation work in them, and the settings portal needs no
       permission; screen readers need `--talk-name=org.a11y.Bus`, which ADR-0014 rule 3 now
       names; a Project the file manager hands over loses its access once the document portal
       stops, and the app cannot keep it from inside the sandbox, so the recent-Projects list asks
       for it again in the file-chooser portal (O-90, verified and decided on 2026-12-20);
     - AppImage (O-25): built for x86-64 and arm64 with a dated release of the type 2 runtime,
       started with and without FUSE, and run as the portable version with its data folder next
       to the file (ADR-0015 rule 4); met on 2026-12-19 on the hosted runners, in containers of
       Debian 13, Ubuntu 26.04 and Rocky Linux 10 and on a Debian 13 desktop: the AppImage starts
       mounted with FUSE and with `--appimage-extract-and-run` without it, and the app finds the
       data folder through `APPIMAGE`; ADR-0014 rule 3 now names the `continuous` runtime pinned
       by digest, the fallback's leftover folder is documented (ADR-0015 rule 9), and a FAT32
       drive cannot run it (R-NF-13).
  3. ADR-0001 and ADR-0002 accepted or replaced (O-7), ADR-0033 with ADR-0001; all three accepted
     on 2026-12-20 with the results of the spikes, ADR-0002's rules aligned with 04 §3.1 and 07
     §2.2; ADR-0003 accepted on 2026-12-20, its rules aligned with 04 §3.3 and §3.5, ADR-0011,
     ADR-0025, ADR-0031 and ADR-0032; ADR-0005 accepted on 2026-12-20, its rules aligned with
     ADR-0013, ADR-0016, ADR-0017, ADR-0020, ADR-0023 and ADR-0024 and the profiles of its
     attachments, archive and frames added; ADR-0007 accepted on 2026-12-20, its rules aligned
     with ADR-0025, ADR-0026, ADR-0029 and ADR-0031, the `headless` set separated from the server
     variant and switching at run time added; ADR-0011 accepted on 2026-12-20, its rules aligned
     with O-33, O-48, ADR-0033, R-SAFE-12 and the design system and rule 11 added for the end of
     supervision (R-SAFE-13); ADR-0012 accepted on 2026-12-20, its rules aligned with O-34, O-37,
     O-83, ADR-0001 and the design system, with newer editions of the standards, text scaling
     below 1.0, the screen-reader check before 1.0 and the form of the conformance statement
     decided; ADR-0013 accepted on 2026-12-20 together with ADR-0034, its rules aligned with
     ADR-0022 and ADR-0034, with newer editions, files outside the format register, the export
     check, alternative texts of the user's images, CSV, SVG and PNG and the check of PDFs before
     1.0 decided; ADR-0014 accepted on 2026-12-20, its rules aligned with ADR-0007, ADR-0011,
     ADR-0025, ADR-0026, ADR-0037 and ADR-0038, with the headless build shipped as
     `spurwerk-headless` in every desktop package except the AppImage, the window's libraries as
     recommended dependencies of the DEB and RPM packages, `--device=all` kept for the Flatpak and
     the server variant's rules and minimum versions (O-75) left for after 1.0; ADR-0015 accepted
     on 2026-12-20, its rules aligned with ADR-0014, ADR-0017, ADR-0026 and ADR-0038, with the
     removal of a pre-release, deletion under the lock, backup targets, a portable data folder that
     cannot be written and data roots chosen by override decided.
     ADR-0006, ADR-0010, ADR-0016, ADR-0017 and ADR-0018, whose rules hold with any UI toolkit,
     were accepted on 2026-12-09, and ADR-0004 and ADR-0019 to ADR-0024 on 2026-12-10; the SHA-256
     checks of the tools in M0a (O-63) do not hold up ADR-0016, because a tool that fails them is
     replaced. ADR-0008 was accepted on 2026-12-23 with version 1 of the extension interface
     (ADR-0059); ADR-0009 follows with O-33 after 1.0.
  4. Version 1 of the design system with the design-token set and the values of every bundled
     theme (R-UI-23), reviewed by @greluc together with the research (R-UI-21); written and
     reviewed on 2026-12-09 (ADR-0012 rule 1).
- Also decided or fixed in M0a: the toolchain pinned to the minimum Rust version 1.101 once it is
  released (2026-12-24), raised from 1.100.1 on 2026-12-09 (O-76); every crate of M0 and
  M1 verified at source (version, licence, native code, `unsafe` surface), `zstd` against its
  register row (04 §11), done on 2026-12-21 with the dependency set and its native-code rows
  decided the same day; every other candidate of 04 §10, those after 1.0 included, verified at
  source in M0 as well and again before the milestone that first uses it (decided 2026-12-21); the fuzz toolchain and the fuzz durations, decided on 2026-12-09 (O-15,
  ADR-0018); the test machines of the desktop minimum versions, decided on 2026-12-08 (O-40), set up
  and named in the runbook as the platform table of 03 §4.17 lists them; the data-root locations,
  the uninstall, the folders of pre-releases and the autosave defaults, decided on 2026-12-09
  (O-43); the application identifiers, decided on 2026-12-09 (O-44, ADR-0017); the media type and
  the platforms' file-type identifiers of `.spwk` and `.spwkpkg`, decided on 2026-12-20 (O-91,
  ADR-0038); the tools for the
  CycloneDX SBOM, the Cosign signatures and reproducible builds verified at the source, with the
  release key, the SBOM edition, the transparency log and the second build decided on 2026-12-09
  (O-46, O-51); the user guide's tool chain, decided on 2026-12-10, built once with its theme,
  translation and checks, and a guide page opened at its anchor from the app on every platform, in
  the Flatpak and in the portable version (O-47, ADR-0019); the licence of shared packs, decided on
  2026-12-09 (O-55); the base URI of the published schemas and the licence of specifications and
  schemas, both decided on 2026-12-09 (O-61, O-62); the names of the data-root override,
  hardware-test and real-layout variables and of the portable marker, the changelog `xtask` and the
  workspace lint set, all fixed on 2026-12-09 (04 §8.1, §12; ADR-0015); the CI runners, the place of
  the second build, the benchmark runs and the DCO and CLA check, decided on 2026-12-09 (O-68,
  O-71); the version scheme, the tags, the support window and the security reviews, decided on
  2026-12-09 (O-70); every tool that reads the Git data verified against the repository's SHA-256
  object format: the checkout in CI, gitleaks and signed tags on 2026-12-20, when GitHub's secret
  scanning was switched on without proof that it covers SHA-256 commits, and the DCO and CLA check
  when it is built in M0b (O-63).
- Fixed for the milestones after it: the runbook with the release checklist and the security-review
  checklist (O-70), the checklist for the screen-reader pass through the user guide (ADR-0019), the
  checklist for @greluc's screen-reader check of the app before 1.0 (O-73), the
  hardware-test procedure and the equipment @greluc provides for it, named in O-69; the benchmark
  tolerance, with the values and measurement of every performance target, decided on 2026-12-19
  (O-52, 04 §12).

**Acceptance:** every decision above is recorded in its ADR or in the register; every spike has a
written result against its exit criterion; the research and version 1 of the design system are in
`docs/design/` and reviewed by @greluc.

### M0b — Walking skeleton

**Usable result:** the application starts on all five desktop targets, shows the workbench with
its five empty workspaces in English and German, built from the design system, usable with a
keyboard and exposed to screen readers through AccessKit, and saves and opens an empty Project.

- Cargo workspace with the layer-0 to layer-4 skeleton crates (`spwk-` prefix), workspace lints,
  `clippy.toml`, `rust-toolchain.toml`, `deny.toml`; `xtask` with the architecture test and the
  licence-header check; CI with Actions pinned by full commit SHA and the checks of 04 §12, the DCO
  and CLA check verified against the SHA-256 object format once it is built (O-63, O-71); the
  signed release pipeline with a CycloneDX SBOM per package, Cosign signatures, attestations,
  `SHA256SUMS.txt` and `SHA3-512SUMS.txt`, the VirusTotal scan and jobs with least privilege
  (R-SEC-6, O-46, ADR-0035
  rule 6), reproducible release builds checked in CI by a second build (R-SEC-12, O-51); @greluc
  creates the release key and the `release` environment with its secrets, among them the API key
  of the VirusTotal account he uses for p4kx (ADR-0036), and publishes the public key in
  `release-keys/`, `SECURITY.md` and on spurwerk.org and the minimal supply-chain tool set (O-12).
- Project container with a manifest entry per part and schema versions (ADR-0005), atomic save
  through the platform's file service; the Project reader's limits, their values sized from A3, and
  its fuzz target (R-SEC-2); its ZIP and Zstandard in the profiles of ADR-0005 rules 5 and 6 and its
  JSON (I-JSON profile), checked against the format register (04 §6.1, R-IO-14); the compression
  level fixed by measuring save time and file size on the reference hardware; version 1 of its
  specification and schemas in `docs/spec/` and the format guard in CI (ADR-0016 rules 2 and 3).
- Workbench (R-UI-1 to R-UI-4): the five workspaces, the docking layout over one or several
  monitors kept per user, under Wayland as ADR-0040 rule 1 states with the drop by the pointer's
  enter of rule 2, the XWayland setting with its X11 probe (ADR-0040 rule 3), configurable
  shortcuts, UI scale from 80 to 200 %; every window in full screen on a chosen monitor
  (R-UI-30), its interaction first in the design system (12 §1); the menu bar, in the window on
  Windows and Linux and native on macOS, both from one description (ADR-0056).
- Accessibility (R-UI-24): AccessKit in `ui-kit`, the first design-system components with their
  accessibility nodes, keyboard operation and visible focus, no state by colour alone (R-UI-5),
  the accessibility-tree tests in CI (R-UI-27).
- Languages (ADR-0006): `l10n` with typed message IDs and the `xtask` catalogue checks, the
  bundled `en-GB` and `de-DE` packs, user packs from the data root with per-message fallback,
  formatting conventions from the manifest, language switch without restart, the pack loader's
  fuzz target.
- Themes (ADR-0010): `theme` with typed token IDs, the Dark theme as the commented default
  theme, the Flieder UI style mapping used by `ui-kit`, the `xtask` theme checks, theme switch
  without restart, the theme loader's fuzz target.
- Installation and data (ADR-0015, 04 §8.1): the data root on every platform with its override and
  folder layout, an override accepted only as a missing or empty folder or a data root, and the
  list of overrides in the default data root; settings in the data root with their schema version
  and migration; local logs in the data root (R-NF-22); the lock against a second instance on the
  same data root, taken by `spurwerk-headless` too and by every deletion of a data root (R-NF-23,
  ADR-0015 rule 10); a portable data folder that cannot be written stops the start (ADR-0015
  rule 4); the installers and portable builds of ADR-0035 per platform and
  architecture: on Windows the portable ZIP, and the per-user MSI with the `PATH` helper on
  msi-path-guard 0.1.0, its support crate, the WiX archive pinned by digest, its own minimal
  dialog set, the static MSVC runtime checked in the PE imports, and the checks of ADR-0043
  rule 7 (rollback refused when disabled, repair, the rollback probe, downgrade and other-CPU
  refusals with the x64 MSI's launch condition on arm64, the folder cases, the raw `PATH`, the
  install through the dialogs, and the dry run on pull requests); on macOS a ZIP of the app, as ADR-0035 rule 3 asks where two DMGs differ; on Linux the Flatpak, the AppImage, the desktop DEB
  package and the RPM package (ADR-0014 rule 3); `spurwerk-headless` in every one of them except
  the AppImage, and the DEB and RPM packages also installed and started without their recommended
  dependencies, with the libraries the programs link and load checked (ADR-0014 rules 1, 3 and
  8); the RPM's spec file after ADR-0037 with Fedora's
  and EPEL's guidelines read again at the source, and the checks that the RPM's program is
  byte-identical to the DEB package's and that Rocky Linux 10 offers `desktop-file-utils`,
  `libappstream-glib` and `rpmlint`; update over the previous build; uninstall with the question
  about the data root, and the in-app command that removes all Spurwerk data where there is no
  uninstaller of ours (macOS, the Linux packages, the portable builds; ADR-0015 rule 6), with a
  pre-release removing only its own folder and the overrides offered; the leftover checks in CI
  against the accepted list of each platform and format, with a pre-release removed beside a
  release and a removal while another process holds the lock (R-NF-13 to R-NF-16, R-NF-23); the
  checks of ADR-0035 whether the MSI, the DMG, the Flatpak bundle and the AppImage are
  bit-identical between two builds (O-51), and the mapping of pre-release versions onto the MSI's
  `ProductVersion`.
- File types (ADR-0038): the IANA templates of both media types, drafted from the Project
  specification and ADR-0024's envelope and submitted by @greluc, answered before the first
  installer registers `.spwk`; `.spwk` registered by every installer with the identifiers and the
  magic of ADR-0038; its checks: on Windows that ICE38 accepts one key-path value per component,
  that uninstall leaves exactly the extensions' default values and the `PATH` helper's journal
  (ADR-0043 rule 4), whether Windows Installer refreshes the shell or the `PATH` helper has to
  (msi-path-guard 0.1.0 has no `SHChangeNotify` mode), and what a double-click does with only
  a pre-release installed; in the Flatpak that the file-type icons are exported.
- Components (ADR-0007, 07 §2): crate metadata and the architecture test that reads it;
  `ports-component`, `ports-platform` and `ports-storage` with the first ports (04 §3.3);
  component descriptors and the declarative form model; the
  contract-suite structure in `testkit`; the feature sets `full`, `headless` and `minimal` built in
  CI (R-EXT-1, R-EXT-2, R-EXT-3 at build time).
- Before the first pre-release: the trademark registers searched again, above all for the goods
  and services of the application "spuerwerk GTM", and the result put to @greluc (O-67).

**Acceptance:** a pre-release built from a signed tag installs and starts as a native program on
Windows and Linux (Wayland and X11) on x86-64 and arm64 and on macOS on Apple Silicon, each at the
minimum version of the platform table on the machines the runbook names, or at the oldest version a
test machine runs where none runs the minimum (03 §4.17, O-40); a second, independent build of the
same tag gives bit-identical files on every platform (O-51), and the SBOM and the signatures verify;
installing a newer build of the same pre-release over the previous one keeps the settings, and a
later pre-release starts with a data folder of its own and leaves the earlier one untouched (O-70);
uninstalling with "delete my data", or the in-app removal command where there is no uninstaller,
leaves nothing the leftover check finds, and removing a pre-release deletes only its own folder;
the portable build runs from a removable drive and writes nothing outside its folder
(on Windows and Linux; corrected 2026-12-20: macOS has no portable version, ADR-0035 rule 3); the
architecture test fails on a deliberately wrong dependency and on a crate without metadata; the
`minimal` build starts; an empty Project round-trips, and a Project whose part exceeds the reader's
limits is refused; the format guard fails on a deliberate change of a frozen schema version and on a
writer that no longer matches its schema; a synthetic test pack placed in the data root appears in
the language selector with its completeness, and its missing messages show in `en-GB`; a synthetic
theme that sets one token changes the look without a restart, and the `xtask` check fails on a
colour literal in view code; the logs hold no user name or path; the workbench is operated with the
keyboard alone, and its accessibility-tree tests pass (manual screen-reader checks: O-74); the cold
and the warm start meet R-NF-3 on the reference hardware, recorded as the first benchmark run.

### M1a — Plan a layout

**Usable result:** a user plans a layout with free track or with the articles of their XTrackCAD
installation, or opens a layout of XTrackCAD, WinTrack or AnyRail or an OMRIF plan as a Project, prints
it, gets a parts list and exports it as OMRIF.

- Geometry (lines, arcs, clothoids, Béziers); the Catalogue model and its data sets (ADR-0054)
  with their specification, validator and geometry tool, every entry with its origin and licence
  (R-LIB-1); XTrackCAD parameter-file import. The track systems of the starter set come in M8d.
- XTrackCAD layout import (`.xtc`, `.xtce`, `.xti`, `.bkp`, `.ckp`; R-IO-2) of the format versions 1 to 13: track with
  its connections and the gaps in its rails, layers, drawings, labels and notes. A track piece without a matching article is embedded as free track with all its
  paths (R-IO-17, ADR-0061). The Project keeps the heights
  that the layout sets, buildings as drawings of their outline, roadbed, bridges, hidden track, table
  edges and benchwork timber, and the user chooses which vehicles go into the Collection
  ([ADR-0069](../adr/0069-imported-layouts-keep-heights-structures-and-vehicles-from-m1a-on.md)). Both XTrackCAD imports start from the example crate
  [`spike/import-xtrackcad`](../../spike/README.md), whose section "Before adoption" lists what is
  missing: free track with more than one path, a limit
  for the ends of one object, the fuzz targets, and tests with real `.xtce` files.
- WinTrack plan import (`.tra`; R-IO-8a,
  [ADR-0062](../adr/0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md)): track with its
  connections, layers and drawings; article numbers as suggestions that the user confirms, library
  objects without a name as markers, and a piece without a matching article as free track, as for
  XTrackCAD, with the heights of its ends (ADR-0069). It starts from the example crate
  [`spike/wintrack-import`](../../spike/README.md) and reads format version 7.1; plans of WinTrack
  9.0 and later follow once O-96 has checked them
  ([ADR-0064](../adr/0064-the-wintrack-import-reads-format-7-1-first.md)).
- AnyRail plan import (`.any`; R-IO-8b,
  [ADR-0068](../adr/0068-import-of-anyrail-plans-in-m1a-from-plan-files-alone.md)) and the articles of the
  track in such plans; OMRIF import and export (R-IO-3).
- Rocrail plan import, first stage (R-IO-11): the user chooses which locomotives and cars of a plan go
  into the Collection, and the preview counts everything else by kind.
- Heights of track ends, set directly, with the grade of every stretch on the plan (R-TRK-7 without the
  target grade and the profile), and roadbed, bridges and hidden track (R-TRK-15).
- The Collection store (ADR-0023) with the basic data of vehicles: manufacturer, article number, name,
  railway company, road number, dimensions and a note, to view, change and delete, with autosave
  (R-COL-10 in part, ADR-0069).
- Track plan editing: sectional track and turnouts by snapping, free track, flex track, parallel
  track, easements, join and split, layers, drawing objects and notes with embedded attachments,
  snapping and exact input in metric and imperial units (R-UI-8); selection and measuring tools,
  locks and copying between Projects (R-TRK-20); the sectional-track aids (R-TRK-22); undo and
  redo; autosave that the user switches on and off and configures (interval and versions kept,
  10 minutes and 5 versions by default), with crash recovery and the ring of earlier versions
  (R-NF-7, ADR-0015 rule 8).
- 2D canvas with retained buffers, level of detail and spatial index.
- First checks (minimum radius, unconnected endpoints; the maximum grade follows with heights in
  M2); the parts list with the rail joiners and insulated joiners the connections imply (R-BLD-1);
  PDF, SVG and PNG export with print preview; CSV export of lists, and CSV import of the user's
  prices for the parts list and of a parts list of the user's own, which opens beside that of the
  plan (R-IO-7, R-BLD-1).
- PDF export (ADR-0013): the document model; PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF from the
  writer of our own on `pdf-writer` that the M0a spike proved, with font subsets, validated by
  veraPDF in CI (ADR-0034, O-39); the plan view, the track plan to scale and the
  parts lists of track and turnouts as the first documents (R-IO-12, R-IO-13).
- Importers, exporters and check rules as components behind their extension points, each with its
  contract suite (07 §3); every import with its preview of recognised, placed and unmatched
  pieces (R-IO-17).
- Accessible plan canvas: focusable track pieces, the object list and the inspector as the
  accessible alternative (R-UI-25); the user guide follows the accessibility standard (R-DOC-9).

**Acceptance:** a synthetic layout of the size of A3 pans and zooms at the R-NF-1 target; a layout
planned with imported XTrackCAD parameter files holds only references to their entries, reopens
identically on the same machine after those files change, and on a machine without them shows each
such piece as a placeholder with the offer to import (O-23); synthetic `.xtc` and `.xtce` files under
our licence import with every Track piece connected, with their heights, buildings and
benchwork, the vehicles only into the Collection, the preview names everything not taken over, and
an opt-in test does the same with the samples of an installed XTrackCAD; synthetic `.tra` files import
with every joint, layer, height and drawing, a file of an unknown format version is refused with a message that
names it, and an opt-in test does the same with the user's own plans; the format of the
Catalogue's data sets has a published JSON Schema; a saved Project holds no user name, host name or
absolute path (R-SEC-3); a small layout is planned with the keyboard alone, and the
accessibility-tree tests of its views pass; the exported track plan
and parts list pass the PDF/A-4, PDF/UA-2 and WTPDF validation (the human checklist of reading
order, headings, table headers and alternative texts with a screen reader, ADR-0013 rule 7: O-74);
a document whose export check has an open finding is not written as PDF, and one with a photo of
the user's keeps the alternative text stored with it (ADR-0013 rules 9 and 10);
the exported SVG, PNG and CSV pass their conformance tests; after a forced crash the autosave
snapshot restores the last edits, and with autosave off nothing is written.

### M1b — Themes, translations and backups

**Usable result:** the user switches between the bundled themes or makes their own, a translator
adds a language without a new release, and all data and settings so far are backed up and
restored on another computer.

- Translator tools: template export, pack check, install from a folder or ZIP file, reload; the
  user-guide chapter "Adding a language" and the "Translations" section of `CONTRIBUTING.md`
  updated to the real workflow (R-L10N-5, R-L10N-7, R-L10N-8, R-DOC-6).
- Themes: the bundled Light, High contrast light, High contrast dark and Dimmed themes; following
  the operating system's light, dark, high-contrast and reduced-motion settings; user theme packs
  from a folder or ZIP file; template export, gallery, theme check, reload; the user-guide chapter
  "Creating a theme" and the "Themes" section of `CONTRIBUTING.md` (R-UI-10, R-UI-15, R-UI-16,
  R-UI-17, R-UI-26, R-DOC-8).
- Backup and restore of all data and settings so far (settings, Catalogue, the user's prices,
  packages, chosen Projects) as one archive, restored in full or in parts on another platform or
  between the installed and the portable version, with integrity check and a safety copy of the
  current state first; the uninstaller's offer of a backup uses it (R-NF-17, ADR-0015 rule 7).

**Acceptance:** a user theme pack installs from a ZIP file and inherits every token it does not
set, and a pack below AA for a safety token falls back to its base values; the theme check reports
a syntax error with file and line, and the gallery shows every component in every state; the app
follows a change of the operating system's light, dark, high-contrast and reduced-motion settings
where the platform reports them (O-34); a translation template, filled in and checked, installs
from a ZIP file and reloads without a restart, and the pack check reports a variable that differs
from `en-GB` with file and line; a backup of settings and Projects restores on another platform, a
damaged backup changes nothing, and a restore is undone from the safety copy taken before it.

### M2 — Heights, checks and building documents

**Usable result:** a multi-level layout with grades and a helix is checked for clearance with the
user's real vehicles, and its 1:1 templates and shopping list are printed.

- Set a target grade and print the profile (the rest of R-TRK-7; heights and their percentages are in
  M1a). Check grades live against the Project and gauge limits (R-CHK-1, R-CHK-1a).
- Helix assistant, room, benchwork outline, background image, tunnels with their portals,
  reusable track groups, display modes and the height slice
  (R-TRK-21); the automatic connection (R-TRK-23); the benchwork outline assistant (R-TRK-24);
  manufacturer pier systems and helix kits (R-TRK-25).
- Vehicles with mass, current draw, address and a speed profile, beside the basic data of M1a, entered
  by hand or taken from their vehicle type, and trains as compositions of them (R-COL-10, R-COL-5).
- Plan checks with vehicle envelopes, track centres, height clearance, aisle
  width, reverse curves, usable track lengths, rule tables; findings with fixes; joints and flex
  track, graded thresholds with severities and ignored findings, vertical alignment, and the
  operational design notes (R-CHK-11 to R-CHK-13, R-CHK-15); the standard trains of each scale
  for the checks until the user has entered vehicles (R-SIM-16).
- Catalogue search with fit filters and favourites (R-LIB-5); structures, vehicle types and the
  vehicle articles of the starter set in the Catalogue: the vehicles of @greluc's own layouts and
  every current starter pack of the starter set's track makers as a set article with its contents
  and the vehicle articles the makers link to it, the list read when captured (R-LIB-7, ADR-0039).
- 1:1 templates on tiled pages; trains and spare articles in the Collection store (ADR-0023), which M1a
  begins, covered by backup and restore, the update and the leftover checks (R-NF-17, ADR-0015);
  shopping list, by pack and by the dealer the
  user assigns (R-BLD-14); planning from the owned articles (R-LIB-10).
- @greluc decided the Depot design under O-87 on 2026-12-20 (ADR-0029, the
  [contract](../spec/depot/0.1.0-draft.2/README.md) and 04 §9.3 D7), and accepted ADR-0029 on
  2026-12-21; O-14 and O-54 were decided the same day (R-SEC-4, ADR-0046), and the JMRI backend
  of M5 uses TLS where JMRI offers it from the first build with that provider (ADR-0031). Review the
  [draft checks and release-pair evidence](../spec/depot/0.1.0-draft.2/checks.md), and measure
  the contract's starting limits against the real service (ADR-0029 rule 12). Bind the credentials
  to a key per pairing with DPoP ([ADR-0050](../adr/0050-depot-credentials-bound-to-a-pairing-key.md),
  O-94): publish the profile as a new contract version before the first real connection, and run the
  ADR's M2 checks of the key store, replay protection and load; a failed one returns to @greluc.
  Test the agreed [lifetimes](../spec/depot/0.1.0-draft.2/authorisation.md) on both builds.
  Include both clients in the [authorisation checks](../spec/depot/0.1.0-draft.2/authorisation-checks.md). Publish the
  versioned interface, schemas, examples and validators from the main repository under ADR-0016
  for use by both products.
- Optional Depot access (R-COL-11) with separate read permission, search, preview and local
  links. The internal Depot port passes its contract suite (R-EXT-1, R-EXT-2). Its own setting
  switches the component on or off from M2, before the general component list in M5 (R-EXT-3).
  Planning a Track piece never counts as installing it.
- Pairing by device code on the desktop and in the headless build; credentials in the operating
  system's store (ADR-0029 rules 4 and 6). `spurwerk-headless serve` and
  `spurwerk-headless console` with their internal protocol, its limits and fuzz target, and the
  security review of the service and its peer check (ADR-0029 rule 13, O-70).
- Buildings of an imported layout matched to the articles of the Catalogue of structures (R-IO-17,
  ADR-0069 rule 3).
- Project templates.
- The open article database (R-LIB-9): `Spurwerk-Articles`, with one data set
  per manufacturer (ADR-0053 rule 8, ADR-0054), opened to contributions under ADR-0055: the pull
  request template with its declaration, the form for value reports and the CI checks of its rule 8.
  Its first release for the community, under the ODbL with its contents under the DbCL, comes with
  the first track systems of M8d.

**Acceptance:** a corpus of synthetic layouts with known clearance and grade faults reports every
fault and no false finding;
a 1:1 template printed to PDF keeps every dimension within ±0.5 mm; the shopping list equals the
parts list minus the spare articles of the Collection; a train longer than a siding meant for it is
reported (R-CHK-10); a Collection of the size of A3 loads and saves on the reference hardware within
the limits fixed in M2 (ADR-0023).

For R-TRK-7 and R-CHK-1a, a rise of 25 mm over 1,000 mm along the centre line in plan gives
+2.5 % on a straight, a curve and a full turn of a helix. Reversing the path gives −2.5 % and
the same findings. Entering +2.5 % reproduces the rise. A path that climbs and returns to its
starting height must still flag a short stretch over the limit. A missing height or zero
horizontal distance gives no percentage.

Test a stricter Project limit and a stricter gauge limit. In each case, check grades just
below, at and just above the lower limit. Only the last triggers a warning, even if the plan
rounds it to the limit. A rule for a different gauge or track use must have no effect. If no
gauge limit applies, show that the gauge check is unavailable and still test the Project limit.
Changing a height, length, gauge or limit must update or clear the warning.

For R-COL-10 and R-CHK-2, save and reopen a synthetic Vehicle with different lengths over
buffers and couplings. Verify that a tunnel clears its lowered pantograph but obstructs the
raised one. Test an opening that is wide enough on straight track but too narrow on a curve.
An unknown height gives no assurance of clearance. A change of coupling affects only that
Vehicle.

With Depot off by default, the component starts no thread, opens no connection and shows no UI.
With read access to a test inventory, the user distinguishes two vehicles of the same article,
links one and reopens the saved Collection with only that vehicle linked. A restricted purchase
record never appears in search results or previews. Linking spare track leaves the stock count
unchanged. A user with read access alone cannot write to Depot. Pairing completes with a device
code from the desktop and from the headless console. The credential and the pairing's signing key
are found only in the operating system's store, or in the file only the user can read after
confirming it; a portable installation on a FAT or exFAT volume refuses persistent pairing. A copied
credential without its key and a repeated proof are refused (ADR-0050). Another operating-system user
cannot connect to the console, and a second console is refused while one is connected.

### M3 — Electrical design

**Usable result:** the user wires the planned layout for two-rail DCC, three-rail AC or DC and
sees live where it is dead, shorted or needs a reversing section and how much voltage it loses;
wiring, feeder and address lists are printed.

- Conductor model, design objects, live topological analysis with reversing detection and
  Turnout-position-dependent checks, power districts and feedback sections.
- Quantitative analysis: voltage drop over wire and rail resistance and booster load from the
  current draw of the vehicles (R-ELC-10); the DC operation analysis per switch state (R-ELC-12).
- Overlays readable without colour; wiring views filtered by kind and mirrored as seen from below
  (R-ELC-14); wire-gauge recommendation.
- Accessory wiring: turnout motors, signals, accessory decoders with address assignment and the
  warning on duplicate addresses (R-ELC-13).
- The Catalogue of turnout motors, signals and accessory decoders, with those of @greluc's own
  layouts and the most common ones for the track systems of the starter set; wiring, address plan
  and parts lists take their values from it (R-LIB-11). The aspects of each signal article follow
  with the signal systems in M4.
- Wiring documentation and the address plan of accessory and feedback addresses (locomotive
  addresses follow with the Collection in M6); parts lists with feeder wire, connectors and
  accessory decoders (R-BLD-1); calculators; the drill holes of feeders, turnout motors,
  uncoupling tracks and signals on the 1:1 templates (R-BLD-15).

**Acceptance:** a corpus of known wiring faults (shorts across frogs, missing gaps at district
boundaries, reversing loops without a reversing section, dead sidings) is reported completely
with the causing turnout positions; the voltage drops and booster loads of a reference network
match a hand calculation within 1 %; a DC layout with two throttles shows the feeding throttle of
every section for each switch state; the wiring of a turnout motor, a light signal and an
accessory decoder of the starter set takes their currents and addresses from the Catalogue, and an
accessory decoder that occupies several addresses holds each of them in the address plan; an edit
on a large layout updates the analysis within the R-NF-10 target.

### M4 — Control configuration and the Virtual layout

**Usable result:** without any hardware, the user drives trains on the planned layout, sets
routes on a generated control panel and watches German signals show the right aspects; a train
bridging a gap between districts trips the simulated booster.

- Blocks, routes, interlocking, signal systems as data (German Hp/Vr, Ks, Hl, Sh, Zs) with the
  aspects each signal article of the Catalogue can show (R-LIB-11), Control panel, throttles,
  touch operation of both (R-UI-6); panel fronts for building as SVG and PDF (DXF follows with the
  DXF writer in M8a).
- The value of R-NF-20 was decided by @greluc on 2026-12-19 (O-52). The effect of the emergency
  stop (O-38), its latency budget and its watchdog limits (O-45) were set by @greluc on 2026-12-10.
- The foundation of operation, built ahead of the milestone (§1, ADR-0067):
  - `hal` with capability descriptors (R-HW-1) and its first ports: track power, driving and
    functions, accessories by address, feedback states and the RailCom addresses a command station
    reports (R-HW-14), and the emergency stop; the `hal` contract suite in `testkit`, passed by a
    fake backend.
  - The operation runtime core on a thread of its own: commands from the UI as messages, events
    back, time through the `Clock`; no track power at startup (R-SAFE-2); the emergency stop when
    supervision ends: quitting and disconnecting with a confirmation, a logoff or shutdown of the
    operating system, and a connection lost after 3 s without an answer, with the stop sent again
    when the link returns (R-SAFE-3, R-SAFE-13).
  - The emergency stop on its own path (ADR-0011), built from the M0a spike: the latch on its own
    thread with a channel per input and its deadlines on a high-resolution timer; for every backend
    a lane thread that takes the connection from its queue writer at the next frame boundary, at
    most 20 ms of frames below the app, and a hand-off that never waits on one lane; the latch and
    lane threads above normal priority, with the way to raise them without privileges checked on
    Windows, in the Linux virtual machine and on macOS once a Mac is there (O-74); the stop to the
    locomotives before track power off (O-38); queued drive and track-power commands dropped until
    the release; the latch state published to the runtime and the UI; the on-screen control, the
    keyboard shortcut and the notice shown while no input outside the UI thread is enabled; the UI
    and runtime watchdogs, and the port for a command station's own connection watchdog; a stop
    that a backend reports triggers the emergency stop on a channel of its own (ADR-0032); the
    fault-injection suite in CI against its CI bound (R-SAFE-8 to R-SAFE-11, O-45). On macOS no
    menu item carries a key of the stop, and a quit from the Dock triggers it without asking
    (ADR-0056 rules 4 to 6).
  - Software throttles with function keys, several at once, operated by keyboard and screen reader
    (R-CTL-2, R-UI-24); accessories by address; a feedback list with every reported input and its
    state; the protocol monitor, which shows what any backend sends and receives (R-HW-20).
  - The safety statement in the user guide with the limits of the emergency stop and the need for a
    physical stop within reach (R-SAFE-6, R-SAFE-11).
- The operation runtime and `hal` extended by the ports of the control configuration; the virtual
  layout with vehicle dynamics from the speed profiles of M2 and the electrical simulation; fault
  injection on the Virtual
  layout (R-SIM-10); trains on the 2D plan; collision and derailment detection; the test drive in
  the Plan workspace without control configuration (R-SIM-16).
- Feedback on the virtual layout: every vehicle with a decoder identified per feedback section,
  wagons included, and current without an address shown as occupied, not identified (R-HW-23);
  the order of a train's vehicles taken from its composition and checked against the
  identification (R-HW-25); every signal reporting its shown aspect and failed lamps, with a
  mismatch handled as a fault (R-HW-24).
- Emergency stop on the virtual layout: the path above (ADR-0011) with the virtual layout as a
  backend of its own; the fault-injection suite extended by the virtual layout, including a
  simulation model that misses its deadline (04 §5.3) (R-SAFE-8 to R-SAFE-11).
- Accessible control panel: focusable panel elements, announcements of occupancy, signal aspects
  and the emergency stop (R-UI-24, R-UI-25).
- Spurwerk Link (ADR-0026, R-HW-22): the specification 0.1 in `docs/spec/link/` with its CDDL,
  examples, test vectors, the USB descriptors that identify a device's Spurwerk Link interface
  (ADR-0042 rule 3) and the generated Wireshark dissector (ADR-0027), the feature for a stop
  input a person operates and a cause for every stop a device reports among them (ADR-0032);
  `spwk-link` with its fuzz targets, built for the device target as well; `link-device-sim` on the
  virtual layout;
  `link-conformance` in CI; the first `0.x` release of `spwk-link` on crates.io through a tag
  @greluc creates.

**Acceptance:** interlocking tests cover every conflict class of 04 §4.3; for each German signal
system the aspect table matches the interlocking states (R-CTL-8); a scripted train bridging a gap
between power districts trips the simulated booster (R-SIM-2); the emergency stop reaches the
Virtual layout within the budget under each of these faults: blocked UI thread, hung runtime, full
command queues and high load, and after it no queued drive command reaches the virtual layout; the
stop also reaches the fake backend within the budget under each of these faults and with a peer
slower than the commands sent to it, the stop to the locomotives goes out before track power off,
and after it no queued drive or track-power command reaches the wire until the release; the budget
is met on the reference hardware (O-45, O-52); with the UI thread blocked for 3 s or the runtime for
1 s, the watchdog triggers the stop; a stop that the backend reports reaches the latch within the
budget, while the confirmation of our own stop triggers nothing new (ADR-0032); the app starts
without track power; with track power on, a confirmed quit and a logoff of the operating system each
bring the stop to the backend within the budget before the connection closes, a connection silent
for 3 s triggers it, the cut peer receives it when its link returns, and no train resumes on its own
(R-SAFE-13); the throttles and the stop control pass the accessibility-tree tests; with
lost feedback, a stuck turnout and a decoder that ignores a command, the runtime reports a fault
instead of a confirmed command (R-SAFE-4); with a failed signal lamp or a reported aspect that
differs from the commanded one, the interlocking treats the signal as showing its most restrictive
aspect (R-HW-24); the identified vehicles of a scripted train, wagons included, match the train in
every feedback section it passes (R-HW-23), and a wagon placed out of order, a missing wagon and a
wagon outside the composition each raise the warning without changing the composition (R-HW-25);
the reaction latency with 50 trains meets R-NF-20; the
announcements of occupancy, signal aspects and the emergency stop pass the accessibility-tree
tests; the virtual layout runs a scripted session deterministically in fast-forward; the Spurwerk
Link conformance suite passes against `link-device-sim`, the generated CDDL and Wireshark
dissector equal the checked-in ones, every test vector decodes and re-encodes byte for byte, and
the Noise handshake interoperates with the independent implementation.

### M5 — Real hardware

**Usable result:** the user connects Spurwerk to a Z21 on the LAN, switches track power, drives
locomotives and stops everything with the emergency stop, then does the same through JMRI and the
command station JMRI is connected to; and the same control panel and throttles drive a real layout
through Spurwerk Link devices over USB or the LAN, several of them at once and together with a Z21
or JMRI (ADR-0026, ADR-0031, ADR-0067).

- Before the Z21 and JMRI backends: their equipment of O-69 named in the runbook (the Z21 START
  newGen, the black Z21 once @greluc has it, a JMRI instance connected to a Z21); recorded traffic
  captured on it by @greluc or with his yes per capture, kept as test data without host names or
  addresses of his network; the crates for UDP and WebSocket verified at the source (04 §10); the
  Z21 protocol PDF kept outside the repository under the decision of O-21.
- `transport` with UDP and WebSocket, each with its priority write path; `backend-z21` (R-HW-4),
  then `backend-jmri` (R-HW-3) with power, throttles, turnouts and sensors, and with signal masts,
  reporters and memories as objects of the control configuration; each with limits and a fuzz target
  for every message it parses (R-SEC-2), its messages decoded in the protocol monitor (R-HW-20) and
  a component descriptor (R-EXT-1, R-EXT-2); the peer of each emulated in `testkit` from recorded
  traffic, so that the contract and fault-injection suites run in CI; the poll rate of a backend
  whose protocol has no heartbeat of its own fixed here; the command station's own connection
  watchdog where the Z21 or JMRI offers one.
- Stops the hardware reports (ADR-0032): each backend's stop-report reader recognises a stop that
  the Z21 or the command station behind JMRI holds and Spurwerk did not send (its stop key, the
  stop of a handheld throttle plugged into it, a short circuit it holds, a track-power-off by
  another JMRI client); in the connection settings the user confirms that a stop key of the command
  station is within reach, and only then does it count as a stop input outside the UI thread
  (R-SAFE-10).
- Connection dialog with the host and port the user enters, without discovery, on the trusted LAN
  segment of A5 (R-HW-15), with a link to the safety statement.
- Before the Spurwerk Link backend: the native-code rows of 04 §11 for `nusb` and the
  stop-device crates
  approved; recorded traffic
  captured, by @greluc or with his yes per capture, on the Spurwerk Link equipment of O-69 named
  in the runbook: a test bench with a command station and one section node with a RailCom
  detector on an H0 two-rail track, its stop loop with buttons, a locomotive decoder and a wagon
  decoder, and an accessory node with a light signal that reports its aspect and lamp faults.
- Backend: `backend-link` over USB and over TCP with a Noise session (R-HW-22); the pairing over
  USB with the key in `store-secrets`; object-to-backend map; feedback with the RailCom addresses
  of every detector, locomotives and wagons identified per section (R-HW-23), the reported state
  of every accessory and the shown aspect and lamp faults of every signal (R-HW-24); connections to devices the user
  confirmed, with mDNS discovery while the connection dialog is open (O-50); the protocol monitor
  (R-HW-20); no frame to a USB device before its descriptors show the Spurwerk Link interface, and
  the test IDs of pid.codes only through their setting (ADR-0042 rules 3 and 4, O-84); on Linux
  the udev rule in the DEB and RPM packages from the first release after a Spurwerk Link device
  has a product ID of pid.codes, and in the Flatpak the devices opened through `--device=all`,
  with enumeration and hot-plugging checked in the sandbox (R-NF-13, ADR-0042 rules 5 and 6).
- The end of supervision for Spurwerk Link devices: quitting, disconnecting and a lost connection
  trigger the emergency stop (R-SAFE-3, R-SAFE-13); simulated hardware with the capabilities of a
  chosen device; mixed real and simulated hardware; commissioning assistant.
- Hardware compatibility list with each tested command station, device, JMRI version and backend
  capability (R-DOC-4); the safety statement extended by the part of the JMRI path outside
  Spurwerk's control and by the physical stops of the supported devices, such as the Z21's own
  stop key (R-SAFE-6, R-SAFE-11).
- Emergency stop on real hardware: the stop lane of Spurwerk Link, proven by the contract suite and
  the conformance suite; the device's connection watchdog with the heartbeat of O-45; the stops a
  device holds and reports, read by the stop-report reader of `backend-link`, and the stop inputs
  a device states (ADR-0032); USB push buttons and foot switches as stop devices outside the UI
  thread, a lost one triggering the stop (R-SAFE-8 to R-SAFE-11, O-69).
- Handheld throttles of Spurwerk Link behind the device they are plugged into, with their stop key
  as an emergency-stop input of its own, and the same throttle in `link-device-sim` (R-CTL-24).
- Backends as components with the `hal` contract suite; the component list with switching at run
  time (R-EXT-3, R-EXT-4).
- Third-party cameras in the desktop app (ADR-0044): RTSP 1.0 over TCP and MJPEG over HTTP and
  HTTPS, entered by hand or confirmed from mDNS discovery, credentials in `store-secrets`, a
  pinned certificate where the trust store fails; the camera panel, a camera at a place on the
  plan, the train camera with its vehicle's throttle (R-HW-26, R-HW-27); snapshots and
  recordings (R-HW-28); pure-Rust decoders for H.264, H.265 (Cargo feature `hevc`, in no release,
  O-93) and MJPEG with their size limits and
  fuzz targets, one thread per camera that contains a decoder's panic or hang, and recordings by
  stream copy into fragmented MP4 (ADR-0047); the benchmark of the camera view (R-NF-24); camera
  snapshots as PNG and camera recordings in folders the user chooses,
  with their metadata, length and free-space limits and the notice about people (ADR-0048); video
  on threads of its own, apart from the stop path and the operation runtime (ADR-0011).

**Acceptance:** `backend-z21` and `backend-jmri` pass the `hal` contract suite and the
fault-injection suite against their emulated peers and the recorded traffic, within the budget on
the reference hardware (O-45, O-52); a stop that the emulated Z21 or JMRI reports reaches the latch
within the budget with the UI thread blocked and a full command queue, while the stop Spurwerk sent
and the peer confirms triggers nothing new (ADR-0032); a confirmed disconnect brings the stop to the
emulated peer before the connection closes (R-SAFE-13); every parser refuses input beyond its
limits; the architecture test fails on a crate outside a backend that names a Z21 or JMRI message;
the connection dialog passes the accessibility-tree tests; opt-in hardware tests pass on the Z21
START newGen and through JMRI connected to a Z21, with @greluc's yes per run, and on the black Z21
once he has it; if a Z21 does not accept the protocol from a computer, the compatibility list says
so and the test runs on a Z21 that does; `backend-link` passes the shared contract tests and the
conformance suite against
recorded traffic and `link-device-sim`, the emergency stop ahead of a full queue included; two
devices run at once with the object-to-backend map (R-HW-12); against recorded traffic a wagon
with a decoder is identified in its section and a signal's reported aspect and lamp fault reach the
interlocking (R-HW-23, R-HW-24); real and simulated hardware run mixed against recorded traffic
(R-SIM-8); an IP connection without a valid pairing is refused, and neither the stop lane nor
track power is accepted outside a session; opt-in hardware tests and the conformance suite pass
on the equipment of O-69 that the runbook names, with @greluc's yes per run; a cut connection
triggers the emergency stop in tests, and the device emulator stops after 1 s without
a heartbeat; with the UI thread blocked, a simulated USB stop device and the stop key of a
handheld throttle in `link-device-sim` still stop the virtual layout, unplugging an enabled stop
device stops it too, and a train whose throttle is unplugged brakes to a standstill (R-CTL-24); a
stop that one device holds and reports stops the other device, while a short circuit it clears by
its own retries stops nothing else (ADR-0032); the
Wireshark dissector decodes the recorded USB traffic, checked by @greluc (ADR-0027); against
emulated RTSP and MJPEG cameras in tests, a camera view, a train camera with its throttle, a
snapshot and a recording work, their files carry no metadata beyond what ADR-0048 allows, a
recording ends at its length and at the free-space floor and stays playable, a changed
certificate stops the stream until the user pins it again, a camera without TLS outside the
configured hosts is refused, and in the fault-injection suite a flooding and a hanging camera
delay neither the emergency stop nor the runtime (R-HW-26 to R-HW-28, R-SAFE-11); a build
without the Cargo feature `hevc` shows an H.265 camera's text notice and no picture, CI builds and
tests with and without it, and no release artefact contains it; the camera view meets R-NF-24 on
the reference hardware; before a release whose artefacts
contain the H.264 decoder, @greluc has the legal advice on the four questions of ADR-0047 rule 7
(O-93).

### M6 — Collection and decoders

**Usable result:** the user manages their rolling stock, imports the JMRI roster, reads and writes
Decoder CVs with symbolic panes, keeps CV backups and profiles locomotive speeds; a virtual run
brakes like the real model.

- Collection inventory with photos and documents as files beside the Collection (ADR-0023), CSV,
  reports and maintenance; photos and documents in the formats and sizes of ADR-0041, photos
  without their metadata except orientation and colour profile, documents byte for byte and
  without macros; HEIC photos kept with their metadata removed at container level in every build
  and shown only by builds with `hevc`, whose HEIC decoder is chosen, a pure-Rust one first and a
  native one only with its approval for 04 §11 (ADR-0051), and the photo formats' rows in
  04 §6.1 verified; wish list, sales, further item types and user-defined fields; locomotive
  addresses in the address plan and decoders in the parts lists.
- Two-way exchange with Depot (R-COL-12, R-COL-13) on the desktop and in an installable
  headless build, `spurwerk-headless` in the desktop packages (ADR-0014 rule 1). Both let the
  user authorise access, link and unlink records, create and edit items, exchange photos and
  documents in both directions, save, review conflicts and revoke access. Files travel in pieces
  that resume after an interruption (ADR-0029 rule 8). The guide covers both workflows.
- Keep approved changes with the saved Collection and distinguish a local save from acceptance
  by Depot. Recheck permissions before sending. Reconcile pending work after a crash or restore
  before retrying. Keep credentials out of backups and logs (R-NF-17, R-NF-22).
- Backups take in the Collection's photos and documents; automatic backups that the user switches
  on and off and configures (schedule or on closing, target folder, contents, how many are kept),
  with every failure reported (R-NF-17, R-NF-18, ADR-0015 rule 7).
- Decoder definitions from the user's JMRI installation or a download the user starts (O-60); CV
  programming in service mode and on the main; CV backups with history; identification; speed
  profiling and matching.
- Decoder behaviour from CVs in the virtual layout; the value of R-NF-19 was decided on 2026-12-19
  (O-52).
- Prepared for the milestones after it: the draft of version 1 of the extension interface (ADR-0059)
  compared with the model as built, and corrected where they differ.

**Acceptance:** importing a JMRI roster and its decoder definitions from a test installation
(synthetic files under our licence) reproduces every CV; a CV write is never sent to real hardware
without the user's action; a synthetic decoder with known speed-table and momentum CVs stops in the
Virtual layout within the R-NF-19 tolerance of the point computed from its CVs (R-SIM-4); speed
profiling on the virtual layout reproduces a synthetic profile (R-DEC-6); a CV backup restores to a
Decoder unchanged (R-DEC-4); a failed automatic backup to a missing folder is reported (R-NF-18); a
Collection with photos and documents restores from a backup; a synthetic photo with a location in
its metadata keeps only its orientation and colour profile after the import, and a synthetic
document with a macro is refused (ADR-0041).

**Depot acceptance (R-COL-11 to R-COL-13).** Run the desktop and headless builds concurrently
with separate data roots and grants against a running Depot service with synthetic stock. Use
the production adapter. Complete each step through the desktop controls and again through
the headless controls without the desktop. Create an owned item in Spurwerk, edit it in Depot
and verify the saved result in Spurwerk. Repeat with the roles reversed. Round-trip the
permitted R-COL-10 dimensions and clearance profiles with their units, configuration and
source. A field outside the grant stays private and unchanged. Verify that an autosave sends
nothing and a lost reply followed by a restart and retry creates no duplicate.
Resolve competing moves of one wagon with a single confirmed location. Revoke one grant
while an edit is pending. Verify that the edit stays unsent and the other grant still works.
Unlink without losing either record. Upload a synthetic 50 MiB document, interrupt the
transfer and resume it; a wrong SHA-256 fails the upload. Interrupt and resume a download.
Purchase, warranty and receipt data arrive read-only and cannot be sent back.
With Depot slow or unreachable, verify local editing,
availability marked as stale and uninterrupted operation on the Virtual layout. Run the
emergency-stop fault-injection suite within the R-SAFE-11 budget.

### M7 — Automation and operations

**Usable result:** trains run automatically from block to block, by destination, from staging or
by timetable, while the user drives other trains by hand; a whole operating session runs on the
Virtual layout in fast-forward and shows its conflicts.

- Automatic train control with brake and stop points; **mixed operation** with control modes per
  Train, hand-over at standstill or an accepted block boundary, manual with protection;
  destinations, staging, train attributes, train tracking with estimated positions where
  feedback is missing, train numbers in the panel, deadlock avoidance, shuttle trains; event rules
  without programming; driving with simulated train mass.
- Timetables, train graph, timetable documents, fast clock with hardware clocks, car forwarding,
  session log; turntables and transfer tables.
- Operating sessions in fast-forward, capacity and conflict analysis, recording and replay.
- The event rules run on the `rules` extension point that user scripts implement in M8c (O-32), with
  conditions whose answer comes later, and the control mode **script** in the runtime (ADR-0059, whose
  draft of the extension interface was decided on 2026-12-23).

**Acceptance:** over a corpus of scenarios and property tests with fault injection, automation
never drives into an occupied block or past a signal at danger and treats unconfirmed commands as
faults (R-SAFE-4); a manual train holding a block is never entered by an automatic train;
automatic stops meet R-NF-19; a timetable session on the fast clock runs every train to its stops
in order and the train graph shows it; car forwarding produces switch lists that move every car of
a synthetic layout to its destination; the capacity analysis reports a known conflict of a test
timetable; a recorded session replays to the same result; an event rule with a condition that answers
late, fails or never answers does not act and does not delay the runtime.

### M8a — 3D, benchwork and CAD

**Usable result:** the user walks through the layout in 3D with terrain and structures and builds
the benchwork from cut lists and DXF files.

- Edit track heights and grades in 3D with the percentages and warnings from M2. Check both
  gauges on shared track (R-TRK-7a, R-CHK-1a, R-TRK-16).
- 3D view, terrain with its contour lines in the 2D plan (R-SCN-9), structures; trains in 3D with
  cab view; the 3D view mirroring live operation; the value of R-NF-21 was decided on 2026-12-19
  (O-52).
- Benchwork designer, roadbed DXF, DXF export and import, control panel fronts as DXF (R-BLD-12);
  the building checks against the benchwork (R-CHK-14).
- Turnout designer, modules, dual-gauge and three-rail track, catenary, with their conductors in
  the electrical analysis (R-ELC-1); Catalogue editor (R-LIB-4).

**Acceptance:** the 3D view of a large layout with terrain meets R-NF-21 on the reference
hardware; the DXF files pass their conformance tests and an independent DXF reader reads the same
geometry back; the cut list of a synthetic benchwork matches its frames; a dual-gauge test layout
is analysed without false findings.

Raise a shared endpoint in 3D and verify the grades on both sides in the plan, profile and
3D view. Set different limits for the two gauges on shared track and verify that the warning
identifies only the gauge whose limit is exceeded. Undo and redo must restore the corresponding
values and findings. Repeat the edit by keyboard through the object list and inspector and
verify the direction, percentages and warning in the accessibility tree (R-UI-25).

### M8b — Boosters, packages and themes

**Usable result:** the user manages boosters per power district, installs track-library and theme
packages, and makes a theme in the theme editor.

- Booster management (R-HW-13); automatic locomotive registration with DCC-A through Spurwerk
  Link (R-DEC-7), with the vehicle article from data space 7 (R-DEC-9); further signal systems and
  the signal system editor; import of control-program projects and command-station vehicle lists
  whose format is documented (O-21).
- Lighting scenes with a day and night cycle; physical control panels; game controllers as
  Throttles, with a button of each assignable as a stop device outside the UI thread (R-CTL-20,
  R-SAFE-10, O-69); passenger information.
- Theme editor, separate themes for the plan canvas and the control panel, theme packs with fonts
  and icon sets, themes as packages (R-UI-18 to R-UI-20).
- Language packs with their own fonts, and right-to-left and complex scripts as far as O-28
  allows (R-L10N-9).
- Packages (ADR-0008, ADR-0024): the `.spwkpkg` envelope with its `manifest.json`, the index signed
  with minisign that pins every package by SHA-256 and size, and their specification in
  `docs/spec/`; the `.spwkpkg` file type in every installer, with the identifiers of ADR-0038; the
  project's package index as a satellite repository with the data packages, its signing key in a
  protected environment and its
  address under `spurwerk.org` (ADR-0016 rule 5, O-30), with packages of third-party data only under
  ADR-0020 rule 2 (O-23); the data package kinds of 07 §4.2, track libraries among them; the
  user-guide chapter "Packages and extensions" (R-EXT-5, R-LIB-8, R-DOC-7).

**Acceptance:** booster management and DCC-A registration pass the contract tests and the
conformance suite against `link-device-sim`, the emergency stop ahead of a full queue
included; with the UI thread blocked, the stop button of a simulated game controller triggers the
emergency stop, and losing that controller does too (O-69); an index
with a broken signature or a version lower than the last one accepted, a package whose size or
SHA-256 differs from its index entry and a package over its size limits are refused, and the package
parser's fuzz target runs in CI; a theme made in the theme editor passes the theme check and
installs as a theme pack; a language pack with its own font shows its script.

### M8c — Extensions and user scripts

**Usable result:** the user installs an extension that adds a check, an importer, an exporter, an
assistant or a list, from a file or a package index, and runs a script that drives trains and
switches routes on the Virtual layout through the interlocking.

- The sandbox in `extension-host` with a process per extension (ADR-0057, ADR-0058) and version 1 of
  the extension interface (ADR-0059, `docs/spec/extension/`), with the check of its fallbacks and
  defaults in CI; capabilities with their grant dialog, declared UI with origin marks, safe mode and
  quarantine (R-EXT-7 to R-EXT-12, R-EXT-17, R-EXT-18, R-EXT-21, R-SEC-9, R-SEC-10).
- Stage 1 of 08 §15: extensions for plan-check rules, importers, exporters, assistants and lists,
  and facets on any object (R-EXT-6a, R-EXT-14a).
- User scripts in the Python subset shipped with the app (08 §5.5), run by Monty from bytecode the
  release build compiles (ADR-0058), driving and switching only
  through the runtime and the interlocking while the user has switched them on for the operating
  session (R-AUT-9, R-EXT-16, R-SEC-7, R-SAFE-7); as actions and as conditions of event rules.
- Extensions in the project's package index under the policy of 08 §10.2, extensions from indexes
  of third parties marked as such, and revocation when the user refreshes an index (O-30,
  R-EXT-19).
- The development kit with Rust bindings, templates, harness and developer mode; the developer
  guide "Writing an extension" and the generated API reference (R-EXT-13, R-DOC-7).

**Acceptance:** for every extension kind of stage 1 a sample extension passes its extension point's
contract suite inside the sandbox; a hostile test extension that tries to reach files or the
network, exceed its memory or time limits, loop for ever, crash its process, make its compilation
hang or return an invalid edit is stopped without affecting the app, the operation runtime or a
running session, and one that fails repeatedly is quarantined; the conformance suite of the Python
subset passes and the checker refuses every feature outside it; over a corpus of scenarios on the
Virtual layout a script never drives into an occupied block or past a signal at danger, and when it
fails or is switched off the runtime stops the trains it directed, and a train the user takes back
refuses its further commands; in the fault-injection suite a stop request from an extension reaches
the emergency-stop latch within the latency budget while the extension host is saturated
(R-SAFE-11); a version the index revokes is switched off when the index is refreshed; a Project with
the facets of a removed extension opens and keeps that part unchanged.

### M8d — The track systems of the starter set

**Usable result:** a user plans with the track libraries that come with the program, without an
import.

- The track makers that have not answered get their follow-up, and for each it is settled which
  sources its systems may use (ADR-0053).
- `Spurwerk-Articles` before the first capture: its checks, source register and deny list, the notices
  of the ODbL and the DbCL, and the removal of a data set from the history tried on a scratch SHA-256
  repository and written into the runbook (ADR-0055 rules 4, 5, 11 and 14).
- The 19 track systems of ADR-0030, each complete or left out under its rule 6, once every
  manufacturer has answered or left its follow-up unanswered (R-LIB-2,
  [ADR-0088](../adr/0088-the-starter-set-in-a-milestone-of-its-own.md)).
- The package build takes a pinned release of `Spurwerk-Articles` (ADR-0054 rule 11), which is also
  its first release for the community (R-LIB-9).

Its work may start after M1a and runs beside the other milestones.

**Acceptance:** every track system of the starter set is complete under ADR-0030 rule 4 and ADR-0053
rule 7 or its absence is decided and named in the release notes; every value names its source, and
provisional values show as such; the install, update and leftover checks pass with the starter set on
every package format; loading the whole starter set is measured on the reference hardware and
recorded.

### M9 — Release 1.0

**Usable result:** a released, signed 1.0 with its user guide, in English and, as far as R-L10N-4
is met, in German.

- User guide complete with tutorials, context help, migration guides (TrainController,
  XTrackCAD, JMRI, LiveRail); guided first start.
- The layout book that combines chosen documents in one PDF; every document kind of R-IO-12
  present and validated; the format register checked against the latest editions, a newer one
  decided by @greluc (R-IO-12 to R-IO-14, ADR-0013 rule 1); @greluc's check of a layout book
  with every document kind with NVDA on the release candidate that becomes 1.0, whose findings
  become issues without holding 1.0 up (ADR-0013 rule 7, O-73).
- Startup target; the update check (R-SEC-11); accessibility review against the conformance target
  (O-36), its editions checked at their sources (ADR-0012 rule 3), with screen-reader tests on each
  platform as far as testers are available (O-74) and @greluc's check of the critical workflows
  with NVDA, Narrator and Orca on the release candidate that becomes 1.0, whose findings become
  issues without holding 1.0 up (O-73); the accessibility conformance statement, a report per
  criterion in the user guide that names what was not tested and claims conformance only when every
  applicable criterion is met (R-UI-27, ADR-0012 rule 6); the user-guide chapter "Accessibility"
  (R-DOC-9); the final security review of every parser, network service and
  the sandbox's host interface, with an outside reviewer where one can be found (O-70); no
  third-party data in any release artefact (O-23); packages of the desktop variant per platform
  (ADR-0035) with installer, portable version on Windows and Linux, update and clean uninstall
  (R-NF-13 to R-NF-16); every
  package published as a GitHub release artefact (O-41); minimum versions re-checked (O-40); what
  winit and egui support under Wayland checked again, and a drop or restore they now offer taken
  over, and the drop by the pointer's enter checked on KWin (ADR-0040 rule 2); whether an egui release gives floating panel windows an AccessKit adapter checked again, and the fix taken over if so (O-92, ADR-0049); the starter packs
  of the starter set read again and new ones captured (ADR-0039 rule 8); signed
  artefacts without operating-system code signing, explained in the user guide (O-11).
- Real runs of the stop inputs (O-69): the Spurwerk Link handheld throttle, a USB push button or
  foot switch and a game controller each pass one opt-in run on real equipment @greluc provides,
  with his yes per run, and the hardware compatibility list names the models (R-DOC-4).
- Repeat the M2 and M6 Depot acceptance tests with the release candidates and fresh, isolated
  data. Record the versions of Spurwerk, Depot and their contract. A missing or failed result on
  either build blocks 1.0 (R-COL-13).
- Every **M** requirement met, every conditional **M** requirement whose condition holds in 1.0
  (03 §2), and every **S** requirement met or moved after 1.0 by a change to 03 and this table.

**Acceptance:** the release checklist in the runbook (written in M0) passes. It holds at least:
every M requirement checked against its acceptance test; the editions of the conformance target
checked at their sources, a newer one decided by @greluc (ADR-0012 rule 3); the accessibility
review against the conformance target, with screen-reader tests on each platform as far as
testers are available (O-74) and @greluc's check on the release candidate (O-73), and the
conformance statement published (R-UI-27); every document kind of the list in
03 §4.14 that belongs to the release present and validated (R-IO-12), and @greluc's check of a
layout book with every document kind on the release candidate (ADR-0013 rule 7, O-73); the format
register checked against the latest editions, a newer one decided by @greluc (R-IO-14, ADR-0013
rule 1); the minimum versions re-checked (O-40); the starter packs of the starter set read again
and new ones captured (ADR-0039 rule 8); a reproducible build
verified and the SBOM and signatures checked (R-SEC-6, R-SEC-12); the emergency-stop budget met on
the reference hardware (R-SAFE-11); every class of stop input that 1.0 supports passed an opt-in
run on real equipment and its model is in the hardware compatibility list (O-69); no third-party
data in any release artefact (O-23); install,
update, uninstall and leftover checks passed on every platform and architecture.

### Flieder acceptance across milestones

For R-UI-10 and R-UI-14 to R-UI-27 check the [host and shared API boundary](../design/shared-components.md)
at each UI milestone. Verify touch and precise input, fixed preferences, System, all four palettes,
Dimmed, custom accents, motion, catalogue fallback and the independent stop where present.
For R-DOC-9 and R-IO-12 check each applicable screen edition and the light paper proof.
Track native and assistive-technology evidence separately from automated contrast tests.

For [O-105 and O-106](../open-points.md) exercise schema 2 with fresh synthetic
profiles. Test duplicate IDs, portable paths, size limits and an interrupted
write. Switch palettes independently, round-trip personal values and unknown
extensions, and verify warnings and protected fallbacks. For O-107 test both
wrapped and scrolling menus with keyboard, touch and the accessibility tree at 400 × 300 dip.
Check disabled commands, interrupted Alt presses and the single Tab stop before changing the menu bar.

## 4. Requirement coverage

Every requirement of 03 and its milestone. "After 1.0" holds the **C** requirements, the
conditional **M** requirements whose trigger comes after 1.0 (03 §2), and anything moved out of
1.0. An ID listed twice is delivered in parts; withdrawn IDs are not listed.

Corrected 2026-12-17: unconnected endpoints in M1a belong to R-CHK-5 alone. The table also
includes the accessible alternative for the 3D view in M8a (R-UI-25).

Changed 2026-12-18 (@greluc, ADR-0031): the column M0c added; R-HW-3 and R-HW-4 moved from "After
1.0" into 1.0, and the first `hal` ports, the operation runtime core and the emergency-stop path
moved from M4 to M0c.

Changed 2026-12-18 (@greluc, O-69): R-SAFE-10 is delivered in parts in M5 (USB stop devices), M8b
(game-controller stop buttons) and M9 (a real run of each class of stop input), and R-DOC-4 in M9
with the models of the stop inputs.

Changed 2026-12-19 (@greluc, O-42): R-IO-15, real 3D in PDF, withdrawn and removed from M8a.

Changed 2026-12-19 (@greluc, O-52): R-NF-3 is first measured in M0b, where the benchmark run
starts, and met by the whole app in M9.

Changed 2026-12-20 (@greluc, O-89): R-UI-30, full screen on a chosen monitor, added in M0b.

Changed 2026-12-20 (@greluc, ADR-0044): R-HW-26 to R-HW-28, third-party cameras, added in M5, and
R-HW-29, the server's camera relay, after 1.0.

Changed 2026-12-22 (@greluc, O-52, ADR-0047): R-NF-24, the performance target of the camera view,
added in M5.

Changed 2026-12-24 (@greluc): the import of XTrackCAD layouts (R-IO-2) moves from M2 to M1a, except
heights, buildings, roadbed, bridges, benchwork and vehicles, which stay in M2; the import of
WinTrack plans (R-IO-8a) moves from after 1.0 to M1a, its heights
and grades to M2, without the legal review of O-21 (ADR-0062).

Changed 2026-12-24 (@greluc): the CSV import of R-IO-7 for the parts list belongs to M1a, as the
table already said and the text of M1a did not: the user's prices, kept in the data root and part
of the backup from M1b, and a parts list of the user's own. The shopping list (R-BLD-14) stays in
M2.

Changed 2026-12-25 (@greluc, ADR-0067): the column M0c removed. The first `hal` ports, the operation
runtime core, the emergency-stop path, throttles, accessories, feedback and the protocol monitor are
in M4, built ahead of it; the Z21 and JMRI backends with their connection dialog, all of R-HW-3
included, are in M5.

Changed 2026-12-25 (@greluc, ADR-0068, ADR-0069): the import of AnyRail plans (R-IO-8b) is added in M1a;
OMRIF import and export (R-IO-3) move from M8a to M1a; the heights of imported layouts, their buildings,
roadbed, bridges, benchwork and vehicles move from M2 to M1a, and with them the heights and percentages
of R-TRK-7, the track beds of R-TRK-15 and the Collection store with the basic data of vehicles.

| Area | M0a | M0b | M1a | M1b | M2 | M3 | M4 | M5 | M6 | M7 | M8a | M8b | M8c | M8d | M9 | After 1.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-TRK | | | 1–6, 7 (heights, percentages), 10, 12, 14, 15 (roadbed, bridges, hidden track), 20, 22 | | 7 (target grade, profile), 8, 13, 15 (tunnel portals), 19, 21, 23–25 | | | | | | 7a, 9, 11, 16, 18 | | | | | 17 |
| R-LIB | | | 1, 3, 6, 9 (format of the data sets) | | 5, 7, 9 (open to contributions), 10 | 11 (without signal aspects) | 11 (signal aspects) | | | | 4 | 8, 9 (import as package) | | 2, 9 (its data sets) | | |
| R-CHK | | | 1 (radius), 5 | | 1 (grade), 1a (per gauge), 2–4, 6–13, 15 | | | | | | 1a (dual gauge), 14 | | | | | |
| R-ELC | | | | | | 1 (two- and three-rail), 2–14 | | | | | 1 (catenary, dual gauge) | | | | | |
| R-SIM | | | | | 16 (standard trains for the checks) | | 1–3, 5 (2D), 10, 13, 16 (test drive) | 8, 12 | 4 | 6, 7, 9 | 5 (3D) | | | | | 11, 14, 15 |
| R-BLD | | | 1 (track and joiners) | | 2, 5, 14 | 1 (wiring parts), 6, 7 (accessory and feedback addresses), 13, 15 | 12 (SVG, PDF) | 8 | 1 (decoders), 7 (locomotive addresses) | | 3, 4, 12 (DXF) | | | | | 9–11 |
| R-SCN | | | | | | | | | | | 1–3, 7, 9 | | | | | 4–6, 8, 10 |
| R-COL | | | 10 (basic data of vehicles) | | 4, 5, 10, 11 | | | | 1–3, 6, 8, 12, 13 | | | | | | 13 (release check) | 7, 9 |
| R-DEC | | | | | | | | | 1–6 | | | 7, 9 | | | | 8 |
| R-HW | | | | | | | 1, 2, 14 (list of the reported inputs), 20 (panel), 22 (specification, protocol crate, device emulator), 23–25 (virtual layout) | 3, 4, 12, 14, 15, 20 (Z21, JMRI, Spurwerk Link), 22 (backend), 23–25 (real hardware), 26–28 | | | | 13 | | | | 5–10, 16–19, 21, 29 |
| R-CTL | | | | | | | 1, 2, 5–8 | 24 | | 11, 12, 22, 23 | | 9, 10, 17, 19, 20 | | | | 3, 4, 13–16, 18, 21, 25–27 |
| R-AUT | | | | | | | | | | 1–8, 11–13 | | | 9 | | | 10, 14 |
| R-OPS | | | | | | | | | | 1–4, 6, 9 | | 8 | | | | 5, 7 |
| R-IO | | 14 (Project file) | 1–3, 5, 7, 8a, 8b, 12 (first documents, then each with its milestone), 13, 17 | | 17 (buildings matched to articles) | | | | 4 | | 6 | 11 (documented formats) | | | 12 (layout book), 14 (register review) | 8, 9, 10, 11 (undocumented formats), 16 |
| R-UI | 21–23 | 1–5, 14, 24 (prepared), 27 (automated checks), 30 | 7, 8, 25 (plan canvas) | 10, 15–17, 26 | 11 | | 6, 24 (announcements), 25 (control panel) | | | | 25 (3D view) | 18–20 | | | 9, 24 (conformance review), 27 (screen-reader tests, statement) | 12, 13, 28, 29 |
| R-L10N | | 1–3, 5 (data root), 6 | | 5 (install), 7, 8 | | | | | | | | 9 | | | 4 | |
| R-NF | | 3 (first benchmark run), 4, 5, 13 (formats of ADR-0035), 14, 15, 16 (settings), 22, 23 | 1, 2, 6–8 | 17 (settings, Catalogue, prices, packages, Projects, Collection) | | 10 | 20 | 24 | 17 (Collection photos), 18 | 19 | 21 | | | | 3, 13 (release packages of ADR-0035), 15, 16 (release check) | 9, 11, 12 (with R-NF-9) |
| R-SEC | | 1, 2, 6, 12 | 3 | | 4 (Depot) | | | 4 (JMRI, Spurwerk Link) | | | | | 7, 9, 10 (extensions) | | 11 | 5 (with the first network service), 8, 10 (companion programs, with R-EXT-20) |
| R-SAFE | | | | | | | 2, 3, 4 (runtime confirmation by feedback), 5, 6, 8–11, 13 (fake backend, virtual layout) | 3, 6, 8–11, 13 (Z21, JMRI, Spurwerk Link, USB stop devices) | | 4 (automation) | | 10 (game-controller stop buttons) | 7 (extensions) | | 10 (real runs of the stop inputs) | 7 (companion programs), 12 |
| R-DOC | | 1 (the chapters of each milestone from here on) | 3, 9 | 6, 8 | | | | 4 (Z21, JMRI, Spurwerk Link) | | | | 7 (packages) | 7 (developer guide, API reference) | | 1 (complete, with tutorials), 2, 4 (models of the stop inputs), 5, 9 (chapter "Accessibility") | 7 (integration API) |
| R-EXT | | 1, 2, 3 (build) | | | 1–3 (Depot port and switch) | | | 3 (run time), 4 | | | | 5 | 6a, 7–13, 14a, 16–19, 21 | | | 6, 14, 15, 20 (stages 2 to 4 in 08 §15) |

Requirements met from their milestone onwards stay binding for every later one (for example
R-UI-3, R-UI-5, R-UI-21 to R-UI-24, R-L10N-1, R-SEC-2, R-EXT-1, R-EXT-2 and R-SAFE-*). The hard
requirements R-SAFE-8 to R-SAFE-11 are never traded against the scope of a milestone.

## 5. Hardware backend order

Decided by @greluc (O-17), after the virtual layout (M4) and JMRI (M5): DCC-EX first, then Z21, both
in M5; then BiDiB in M8b, under the conditions of its terms (ADR-0021, O-21); then LCC and the
further systems of full native parity (R-HW-18, O-19) after 1.0 (O-26), reachable through the JMRI
backend until then. R-HW-19 follows by demand.

Changed 2026-12-10 by @greluc (O-21): LocoNet over TCP, Märklin CS2/CS3 and ECoS, planned for M8b,
moved after 1.0, because the research does not show that the terms of their specifications allow a
backend under GPL-3.0-or-later; until then they too are reached through the JMRI backend.

Changed 2026-12-10 by @greluc
([ADR-0025](../adr/0025-no-third-party-programs-or-command-stations-before-1-0.md)): before
1.0 real hardware is reached only through Spurwerk Link
([ADR-0026](../adr/0026-spurwerk-link-for-our-own-devices.md)), in M5. Every third-party
backend comes after 1.0 and is optional, in the order above: JMRI, DCC-EX, Z21, BiDiB, then LCC
and the further systems.

Changed 2026-12-18 by @greluc
([ADR-0031](../adr/0031-z21-and-jmri-backends-before-1-0.md)): the Z21 first and JMRI second, both
in M0c and part of 1.0; Spurwerk Link in M5. After 1.0, optional: DCC-EX, BiDiB, then LCC and the
further systems, reachable through the JMRI backend until then.

Changed 2026-12-25 by @greluc
([ADR-0067](../adr/0067-z21-and-jmri-backends-in-m5-the-foundation-of-operation-in-m4.md)): the Z21
first and JMRI second stay part of 1.0, but come in M5 together with Spurwerk Link.
