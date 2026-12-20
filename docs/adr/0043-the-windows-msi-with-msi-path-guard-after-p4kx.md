# ADR-0043 — The Windows MSI with msi-path-guard 0.1.0, after p4kx's installer

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc; supersedes, in ADR-0035 rule 2, "its uninstall
  removes both" for the `PATH` entry and "no WiX extension that adds one", and widens the
  accepted leftovers of ADR-0015 rules 2, 6 and 9
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-NF-4 · R-NF-13 · R-NF-14 · R-NF-15 · R-SEC-6 · R-SEC-12 · O-11 · O-12 · O-25 ·
  O-51 · ADR-0004 · ADR-0014 · ADR-0015 · ADR-0017 · ADR-0022 · ADR-0035 · ADR-0036 · ADR-0038 ·
  [04](../plan/04-architecture.md) §8, §8.1, §11, §12 · [05](../plan/05-roadmap.md) M0b ·
  [06](../plan/06-licence-analysis.md) §7

## Context

ADR-0035 rule 2 modelled the Windows MSI on p4kx at v0.5.2 and left it waiting for the first
release of the shared `PATH` helper, which ADR-0036 placed under @greluc's account. On 2026-12-20
@greluc asked to take the installer of [p4kx](https://github.com/p4kx-org/p4kx) and the first
release of [msi-path-guard](https://github.com/greluc/msi-path-guard) as the model, and to adopt
the differences he chooses.

Checked at the sources on 2026-12-20:

- **msi-path-guard 0.1.0**, tag `v0.1.0` at Git SHA-256 `6fe786c42f8e…`, published 2026-12-20:
  - Its history is the extraction of p4kx's helper `p4kx-msi-path` into a library. Every commit
    of that helper, and of p4kx, is by @greluc, so the consent ADR-0035 rule 2 asked for is his.
  - `MIT OR Apache-2.0` in `LICENSE-MIT`, `LICENSE-APACHE` and the SPDX lines of its files ("the
    P4KX contributors"). On crates.io as 0.1.0, not yanked, with `rust-version` 1.100.1; on
    Windows it depends on `windows-sys` 0.61.2, `winreg` 0.56.0 with transactions and `getrandom`
    0.4.3.
  - Each product writes a small binary that fixes its installer ID and calls
    `msi_path_guard::run`. The helper is built with the static MSVC runtime as a Windows GUI
    program for the package's architecture and runs from the MSI's `Binary` table, even after the
    program files are gone.
  - The WiX include `path-guard.wxi` and the script `Set-PathGuardPackageCode.ps1` ship in the
    release asset `msi-path-guard-0.1.0-wix.zip` (22,835 bytes; SHA-256 `b13520d7c9b9…` as GitHub
    reports it), made from the tag with `git archive`, not in the crate. The include needs
    `MajorUpgrade` scheduled `afterInstallInitialize`, refuses a run with rollback disabled and
    suppresses `AppSearch` and `FindRelatedProducts` in the UI sequence. The script copies the
    MSI's actual PackageCode into a private property after linking and before validation, signing
    or hashing.
  - One installer ID and one folder per independently installed product. The ID names the journal
    `HKCU\Software\<id>-Installer\PathOwnership` in the 64-bit registry view, written in registry
    transactions. It binds each run to ProductCode, PackageCode, a sequence and a random nonce,
    holds the `PATH` values before and after the last change, and stays after uninstall by design
    (its ADR 0001).
  - An entry already in `PATH` is borrowed and never removed. An entry the helper inserted is
    removed again, restoring the original bytes when nothing else changed. Two identical entries
    make it refuse.
  - After commit and after rollback a separate action sends `WM_SETTINGCHANGE` with
    `Environment` to at most 1,024 top-level windows within 1,500 ms; its failure is ignored. Its
    direct Windows calls sit in one adapter file, pinned by SHA-256 in its own checks (its
    ADR 0002). It has no `SHChangeNotify` mode.
  - Its CI built and checked an example MSI with WiX 7.0.1 and `wix msi validate`, and ran
    rollback, install, repair, major upgrade and uninstall on the hosted runners `windows-2025`
    (x64) and `windows-11-arm`; the run at the tagged commit passed.
- **p4kx** on its default branch. Its files license it `MIT OR Apache-2.0`; ADR-0035 named
  Apache-2.0 alone.
  - Per-user MSIs for x64 and arm64 with WiX 7.0.0: basic UI only (`LIMITUI`), `ARPNOMODIFY`,
    `MajorUpgrade` scheduled `afterInstallInitialize` (`crates/p4kx-gui/wix/main.wxs`).
  - Uninstall removes the empty program folder even when it existed before the install, and keeps
    foreign files and the folder's permissions. ICE64 cannot follow that, so validation accepts
    exactly that pair of ICE64 errors and fails on every other error (p4kx's ADR-0348,
    `msi-ice-validation.ps1`).
  - Its programs use the dynamic MSVC runtime, whose DLLs ship beside them with an inventory and
    Microsoft's notice; only the helper is static.
  - Its MSI checks (`check-msi.ps1`): install, a refused run with `DISABLEROLLBACK`, repair, a
    rollback probe (a modified copy of the next MSI that fails before `InstallFinalize`; the
    shipped MSI has no test action), upgrade, a refused downgrade, the other CPU's MSI, an upgrade
    from an old release, existing-folder cases and the raw `PATH` restored exactly. They run only
    on GitHub-hosted runners. A pull request that touches the release workflow or its scripts
    builds and assembles the packages without attestations or scan (p4kx's ADR-0239).
  - On arm64 the x64 MSI may replace the arm64 installation; Windows Installer itself refuses the
    arm64 MSI on x64 (p4kx's ADR-0348).
  - Since its v0.5.0 a release tag is published only once every native package has a completed
    VirusTotal report (p4kx's ADR-0239).
- **WiX 7.0.1, UI extension** (`src/ext/UI` at tag `v7.0.1`): the dialog sets WixUI_InstallDir,
  WixUI_Advanced and WixUI_Mondo call `ValidatePath` in WiX's C++ custom-action DLL `uica.dll`;
  WixUI_Minimal and WixUI_FeatureTree do not. WixUI_Minimal's first page shows the licence with an
  "I accept" checkbox.

Measured against ADR-0035, the plan had no installer ID and no crate for the helper's binary, no
source for the WiX files, no order for the PackageCode steps, no upgrade schedule, dialogs, folder
handling or C runtime, and a shorter list of lifecycle checks; and the journal and a borrowed
entry contradicted R-NF-15.

## Decision

1. **The helper.** We will use **msi-path-guard 0.1.0** from crates.io as the `PATH` helper of
   ADR-0035 rule 2 and ADR-0036. @greluc approves its native-code row (04 §11).
   - A support crate of Spurwerk's workspace, named in M0b, has two binaries, each a call of
     `msi_path_guard::run` with its installer ID. It has no `unsafe`, keeps the workspace lints and
     is built with `--locked`, the static MSVC runtime and the Windows GUI subsystem for the MSI's
     architecture.
   - Installer IDs: **`Spurwerk`** for the release product `org.spurwerk.spurwerk` and
     **`SpurwerkPrerelease`** for the pre-release product `org.spurwerk.spurwerk.prerelease`
     (ADR-0035 rule 2). An ID never changes once a release carries it (ADR-0017 rule 6).
   - The MSI no longer waits for the helper; it still waits for IANA's answer before it
     registers `.spwk` (ADR-0038 rules 1 and 7).
   - A newer helper version is taken in like any dependency update, with its rows in 04 §11 and
     06 §7 checked again.
2. **The WiX files.** CI downloads `msi-path-guard-0.1.0-wix.zip` from the `v0.1.0` release,
   pinned by SHA-256, and uses `path-guard.wxi` and `Set-PathGuardPackageCode.ps1` unchanged;
   neither is committed.
   - M0b pins the digest after checking it against the release's `SHA256SUMS`, signed with
     @greluc's key, and checks that both files equal those at the tag.
   - The archive's version is always the crate's. The source has a row in the register of cleared
     sources (06 §7).
3. **The last steps of the MSI build.** After `wix build`, `cargo xtask` writes the summary
   information's times and the derived PackageCode (ADR-0035 rule 2). The script then stamps that
   PackageCode, `wix msi validate` runs, and then come the checksums, the SBOM and the signatures.
   The helper binary is part of the MSI's bit-identity check (O-51).
4. **What uninstall leaves.** Besides the extensions' default values (ADR-0038 rule 5), the MSI's
   uninstall leaves:
   - the helper's journal `HKCU\Software\Spurwerk-Installer\PathOwnership`, for a pre-release
     `HKCU\Software\SpurwerkPrerelease-Installer\PathOwnership`, which holds the `PATH` values
     before and after the last change and which the helper needs across installations;
   - an entry for the program folder that was in `PATH` before the install, which the helper
     borrowed and which stays the user's.
   - The leftover check accepts exactly these, and the user guide names them with what the journal
     holds. This supersedes "its uninstall removes both" in ADR-0035 rule 2 for the `PATH` entry
     and widens the accepted items of ADR-0015 rules 2, 6 and 9; R-NF-13 and R-NF-15 say so.
5. **MSI authoring, after p4kx.**
   - `MajorUpgrade` scheduled `afterInstallInitialize`, without same-version upgrades. A run with
     rollback disabled is refused.
   - `ARPNOMODIFY`: Windows' list of apps offers no Modify; repair stays.
   - **Dialogs:** a minimal dialog set of Spurwerk's own, built from the standard dialogs of WiX's
     UI extension, with no licence page and no folder choice. The MSI carries none of WiX's
     custom-action DLLs: the UI extension is used only for dialogs that call none, and M0b checks
     the built MSI's `Binary` and `CustomAction` tables. This supersedes "no WiX extension that
     adds one" in ADR-0035 rule 2; the MSI still holds no custom-action DLL of WiX's.
   - **Program folder:** uninstall removes the empty folder `%LOCALAPPDATA%\Programs\Spurwerk`, and
     the empty `Programs` above it, even when they existed before the install, and keeps foreign
     files and the folders' permissions. An upgrade neither recreates nor removes them. `wix msi
     validate` runs every ICE and accepts only the two ICE64 errors this causes, after checking the
     compiled tables; any other error fails the build.
   - **CPU:** the x64 MSI refuses arm64 Windows through a launch condition of its own, because
     Windows Installer does not refuse it there; the arm64 MSI is refused on x64 by Windows
     Installer (ADR-0014 rule 1).
6. **C runtime.** Every Windows program, `spurwerk.exe`, `spurwerk-headless.exe` and the helper,
   links the MSVC runtime statically (`-C target-feature=+crt-static`). No runtime DLL ships in the
   MSI or the portable ZIP; M0b checks each program's PE imports.
7. **Lifecycle checks.** CI runs on x64 and arm64, besides install, the upgrades, uninstall, the
   leftover check and the `PATH` cases of ADR-0035 rule 2:
   - a run with rollback disabled, refused before the helper changes anything;
   - repair;
   - a rollback probe: a separately named, modified copy of the next MSI that fails after its
     installation script and before `InstallFinalize` and leaves files and `PATH` as they were. The
     shipped MSI holds no test action;
   - a downgrade, refused, and the other CPU's MSI, refused;
   - the folder cases: empty and with a foreign file, before the install and after uninstall, with
     the folders' permissions unchanged;
   - the raw `PATH` value restored exactly, its registry type and bytes included;
   - an install through the dialogs of rule 5, with the helper.
   - These checks run only on a GitHub-hosted runner of the MSI's architecture, and only when an
     opt-in variable carries the run's ID and attempt, so they never change the `PATH` or registry
     of a developer's computer.
   - The release workflow also runs on a pull request that touches it, its scripts or the packaging
     sources, as a dry run: it builds, checks and assembles the packages, without signing,
     attestations, the scan or publishing.

## Consequences

- M0b can build the MSI now; its first release that registers `.spwk` still waits for IANA.
- Spurwerk's workspace gains a support crate without `unsafe`; msi-path-guard's `unsafe` adapter
  stays in its crate, as ADR-0035 wanted.
- Two things of the installer stay after uninstall: the journal, which holds the user's `PATH`
  values, and an entry the user had before. R-NF-13, R-NF-15 and the user guide name them.
- The pinned WiX archive is one more build input outside crates.io, checked by digest like the
  AppImage runtime. A new helper version needs a new digest and its register rows checked again.
- ADR-0038 rule 5 stands: if M0b finds that Windows Installer does not refresh the shell, a
  `SHChangeNotify` mode is added to msi-path-guard, which 0.1.0 does not have.
- No licence page: the GPL asks for no acceptance to run the program. The licence and the
  third-party notices, the helper's included, ship in the installation (ADR-0022).
- A dialog set of our own is more WiX authoring than `LIMITUI`. p4kx's helper once failed under
  the full UI (ADR-0035), so the install through the dialogs is a check of its own.
- With the static runtime no Microsoft runtime DLL, inventory or notice ships, and the programs
  grow by the runtime. A fix to the MSVC runtime reaches users only with a new release.
- The MSI checks change the user's `PATH` and registry, so they need a disposable hosted runner and
  never run on a developer's computer.
- ADR-0035 rule 6 on VirusTotal stands.

## Alternatives considered

- **Recording the helper, but approving it after M0b's review** — not chosen by @greluc.
- **The two WiX files committed, with a row in 06 §7** — not chosen by @greluc, who took the pinned
  download.
- **WiX actions of our own for the helper's commands** — not chosen: they would duplicate the
  include that the helper's checks cover.
- **One installer ID for release and pre-release** — not possible: msi-path-guard needs a distinct
  ID for each product with its own folder.
- **A msi-path-guard mode that deletes the journal after a final uninstall, with R-NF-15
  unchanged** — not chosen by @greluc: the helper keeps the journal by design, so the leftover is
  named instead.
- **Basic UI only (`LIMITUI`), as p4kx and msi-path-guard's example** — not chosen by @greluc, who
  wants dialogs.
- **WixUI_Minimal** — not chosen by @greluc: it shows the GPL with an "I accept" checkbox.
- **WixUI_InstallDir with `uica.dll`** — not chosen: a C++ custom action of WiX's, which ADR-0035
  rule 2 keeps out.
- **The Visual C++ runtime DLLs beside the programs, as in p4kx** — not chosen by @greluc: the
  static runtime ships no DLL and needs no inventory.
- **The x64 MSI replacing the arm64 installation on arm64, as in p4kx** — not taken: Spurwerk runs
  no program emulated (R-NF-4, ADR-0014 rule 1).
- **A completed VirusTotal scan before a tag is published, as in p4kx since v0.5.0** — not chosen
  by @greluc: a scan never stops a release (ADR-0035 rule 6), and its limits are shared with p4kx
  (ADR-0036).
- **ADR-0035's shorter list of MSI checks, or no dry run on pull requests** — not chosen by
  @greluc.
