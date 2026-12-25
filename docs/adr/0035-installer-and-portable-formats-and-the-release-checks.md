# ADR-0035 — Installer and portable formats of the desktop variant, their build tools and the release checks

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-26.

- **Status:** Accepted on 2026-12-19 by @greluc; rule 2 on where the `PATH` helper lives and rule 6
  on who creates the VirusTotal account superseded by
  [ADR-0036](0036-the-path-helper-under-greluc-and-the-shared-virustotal-account.md); rule 4 on who
  reads Fedora's Packaging Guidelines and when superseded by
  [ADR-0037](0037-the-rpm-package-and-fedoras-packaging-guidelines.md); the single registry value
  of rule 2 superseded by
  [ADR-0038](0038-media-types-and-file-type-identifiers-of-projects-and-packages.md), which writes
  one value per component; in rule 2, "its uninstall removes both" for the `PATH` entry and "no
  WiX extension that adds one" superseded by
  [ADR-0043](0043-the-windows-msi-with-msi-path-guard-after-p4kx.md), which also records the
  helper's first release; "with the linker's ad hoc signature" in rule 3 superseded by
  [ADR-0070](0070-the-macos-app-with-an-ad-hoc-signature-over-the-whole-bundle.md)
- **Date:** 2026-12-19
- **Deciders:** @greluc
- **Related:** R-NF-13 · R-NF-14 · R-NF-15 · R-NF-16 · R-NF-17 · R-SEC-6 · R-SEC-12 · O-11 · O-12 ·
  O-25 · O-40 · O-41 · O-46 · O-51 · O-58 · O-68 · O-70 · ADR-0004 · ADR-0014 · ADR-0015 ·
  ADR-0017 · ADR-0024 · [04](../plan/04-architecture.md) §8, §8.1, §11, §12 ·
  [05](../plan/05-roadmap.md) M0b, M9

## Context

O-25 asked which installer and portable formats, and which build tools, each platform and
architecture of the desktop variant uses; how the macOS portable version keeps its data folder next
to the app; and what identity the Windows installer has (ADR-0017). It was worked in the decision
map's ticket [Installer and portable formats (O-25)](https://github.com/Spurwerk-HQ/Spurwerk/issues/55).

Already decided: the four Linux formats (ADR-0014 rule 3, O-58) and the AppImage's runtime
(O-25, 2026-12-19); no operating-system code signing (O-11); Cosign with a release key and a
CycloneDX 1.7 SBOM (O-46); bit-identical release builds (O-51); the minimal supply-chain tool set
(O-12).

@greluc made these requests:

- **2026-12-08:** the Windows installer follows the WiX setup of
  [p4kx](https://github.com/p4kx-org/p4kx) above all, and of tallyline (O-25).
- **2026-12-19:** the release pipeline and CI take over p4kx's solutions for the VirusTotal scan,
  attestations and checksums, as far as they fit.

Checked at the sources on 2026-12-19:

- **WiX Toolset:**
  - 7.0.1 (2026-10-26) is the latest release. Its binaries are still under the OSMF EULA, which a
    build accepts with `-acceptEula wix7`.
  - `Package/@Scope` offers `perMachine` (the default), `perUser`, `perUserOrMachine` and, new in
    v7, `perMachineOrUser`. `Package/@Id` derives a stable UpgradeCode from the identifier.
  - WiX writes the creation and save times of the summary information from the build machine's
    clock and draws a random PackageCode; it does not read `SOURCE_DATE_EPOCH`
    ([wixtoolset/issues#8978](https://github.com/wixtoolset/issues/issues/8978), open).
  - FireGiant documents that `wix msi validate` may fail under the service accounts of hosted CI.
  - `util:RemoveFolderEx` is a custom-action DLL written in C++.
- **Windows Installer:**
  - A per-user component needs a registry value under `HKCU` as its key path (ICE38), and so does a
    shortcut that is not advertised (ICE43). Folders in the user profile need `RemoveFile` rows
    (ICE64).
  - `ProductVersion` is `major.minor.build`, at most 255, 255 and 65,535; an upgrade must change
    one of the three, and a fourth field is ignored (ProductVersion page, updated 2021-03-22).
  - A custom action of type 18 runs an installed EXE. The condition
    `REMOVE="ALL" AND NOT UPGRADINGPRODUCTCODE` holds only for an uninstall that is not part of a
    major upgrade, and `UILevel` 2 is a silent run.
- **p4kx** (Apache-2.0), read at v0.5.2:
  - It ships per-user MSIs for x64 and arm64 and puts its folder into the user's `PATH` with a Rust
    helper of its own, `p4kx-msi-path`, embedded in the MSI as a custom action. The helper keeps a
    journal under `HKCU`, writes the registry in transactions and has one `unsafe` call, which
    broadcasts `WM_SETTINGCHANGE` (p4kx's ADR-0354).
  - Windows Installer's `Environment` table failed p4kx's checks that keep the rest of `PATH`
    exactly as it was: it turned `REG_EXPAND_SZ` into `REG_SZ` and mishandled separators at the
    start, at the end or doubled, and an empty or absent `PATH`.
  - The helper took three releases to settle: 0.5.0 failed under the full UI, 0.5.1 fixed it with
    the basic UI but could undo a `PATH` write when the notification failed, and 0.5.2 runs the
    helper without a console.
  - Its release workflow (p4kx's ADR-0239) splits the work into jobs with least privilege, where
    only the publishing job may write to the repository; it adds provenance attestations and the
    SBOMs as signed predicates, publishes `SHA256SUMS.txt` and `SHA3-512SUMS.txt` over every other
    asset, and scans the native packages with VirusTotal on tags only, never on pull requests.
- **macOS:** Apple documents no way to make `hdiutil`'s output deterministic. An app opened from a
  ZIP or DMG without being moved runs translocated, and moving it with the Finder clears that
  (Apple's packaging article); Apple says translocation cannot be detected (O-25). A PKG leaves a
  receipt that only `pkgutil --forget` removes, and whether "Open Anyway" opens an unsigned PKG is
  not documented.
- **Linux tools:**
  - `dpkg-deb` 1.22.22 in Debian 13 honours `SOURCE_DATE_EPOCH` and has `--root-owner-group`.
  - `rpmbuild` 4.19.1.1 in Rocky Linux 10 writes the build host and build time unless the macros
    `%_buildhost` and `%use_source_date_epoch_as_buildtime` set them.
  - `flatpak-builder` 1.4.12 (2026-09-15, LGPL-2.1) has `--override-source-date-epoch`; Debian 13
    ships 1.4.4, Ubuntu 26.04 1.4.8 and Rocky Linux 10 1.4.7. Flathub's `org.flatpak.Builder` is
    marked unverified. Whether `flatpak build-bundle` is deterministic is not documented.
  - `appimagetool` 1.9.1 (2025-11-18, MIT) takes the runtime with `--runtime-file` and runs a
    statically linked `mksquashfs` 4.6.1 of its own.
  - Fedora's Packaging Guidelines answered an automated read only with a bot check, Red Hat's
    packaging guide for Enterprise Linux 10 with HTTP 403; Rocky Linux has no rules of its own for
    packages of third parties.
- **GitHub artifact attestations:**
  - `actions/attest` v4.2.2 (2026-08-04) makes provenance and SBOM attestations; the jobs need
    `id-token: write` and `attestations: write`. A CycloneDX SBOM must carry `bomFormat`,
    `serialNumber` and `specVersion`.
  - In a public repository they are signed through Sigstore's public instance and logged in the
    public Rekor log. Fulcio's certificate names the repository, the workflow, the ref, the commit,
    the trigger and the deployment environment, not a person.
  - `gh attestation verify` checks them, also offline with a downloaded bundle and trusted root.
- **VirusTotal public API v3:**
  - 4 requests a minute and 500 a day; files up to 650 MB through an upload URL.
  - Uploaded files join VirusTotal's dataset and may be shared with its partners and premium
    customers.
  - "The Public API must not be used in commercial products or services." The current terms of
    service could not be read: their page leads to Google Cloud's general terms, which do not name
    VirusTotal.

## Decision

1. **Formats per platform.**

   | Platform | Installer | Portable version |
   |---|---|---|
   | Windows, x86-64 and arm64 | Per-user MSI `Spurwerk-<version>-<arch>.msi` (rule 2) | ZIP `Spurwerk-<version>-<arch>-portable.zip` (rule 2) |
   | macOS, Apple Silicon | DMG `Spurwerk-<version>-aarch64.dmg` (rule 3) | None (rule 3) |
   | Linux, x86-64 and arm64 | Flatpak, DEB package, RPM package (ADR-0014 rule 3, rule 4) | The AppImage (ADR-0015 rule 4) |

   - `<arch>` is `x86_64` or `aarch64`, as in the AppImage's name (ADR-0017).
   - No further Linux format is planned for 1.0; each needs a new decision.
2. **Windows.**
   - **Tool:** WiX Toolset 7 at an exact version (7.0.1 on 2026-12-19), installed as a .NET tool.
     @greluc accepted the OSMF EULA for WiX 7 on 2026-12-19; the project has no revenue and pays no
     fee. CI passes `-acceptEula wix7`. A WiX release under changed terms needs his acceptance
     again.
   - The MSI holds no custom-action DLL of WiX's, and no WiX extension that adds one.
   - **Scope:** per user only, into `%LOCALAPPDATA%\Programs\Spurwerk`, without a UAC prompt, with a
     Start-menu shortcut.
   - **Registry and `PATH`:** the installer writes one value under `HKCU\Software\Spurwerk` as the
     key path of its components (ICE38, ICE43) and adds its folder to the user's `PATH`. Its
     uninstall removes both. The app itself writes nothing to the registry (ADR-0015 rule 2).
   - **The `PATH` helper:** a shared helper, built from p4kx's `p4kx-msi-path`, changes the user's
     `PATH` and keeps the rest of it exactly as it was.
     - It lives in an organisation of its own, which @greluc creates; its name is recorded here
       when it exists. Its licence is `MIT OR Apache-2.0`, which needs the consent of every
       copyright holder of the code taken from p4kx. p4kx and Spurwerk both use it.
     - It is published on crates.io. Spurwerk builds a pinned version with `--locked`, embeds it in
       the MSI as a custom action, and reviews it like any new dependency, its `unsafe` call
       included; Spurwerk's own crates stay free of `unsafe`.
     - Its `PATH` cases (an absent, empty or expanded `PATH`, separators at the edges or doubled,
       an entry already present) run in Spurwerk's MSI checks on x64 and arm64.
     - The MSI waits for the helper's first release. Until then the Windows builds are the portable
       ZIP only.
   - **Uninstall:** the MSI runs the installed `spurwerk.exe` with the in-app removal command of
     ADR-0015 rule 6 (a custom action of type 18), only when `REMOVE="ALL" AND NOT
     UPGRADINGPRODUCTCODE`, before the program files are removed. With the UI, the app asks whether
     to delete the data root, with "delete" preselected, and offers a backup first. A silent
     uninstall deletes it unless a documented property keeps it, named in M0b.
   - **Identity:** `Package/@Id` is `org.spurwerk.spurwerk` for x64 and arm64, so both share one
     UpgradeCode, which never changes (ADR-0017). Every release is a major upgrade. Downgrades are
     refused, and each MSI refuses to install on the other architecture (ADR-0014 rule 1).
   - **Pre-releases** are a product of their own, `org.spurwerk.spurwerk.prerelease`, with their
     own installation folder and Start-menu name, so a pre-release never upgrades or removes a
     release, nor the other way round. M0b fixes how `1.0.0-alpha.N`, `-beta.N` and `-rc.N` map
     onto the three fields of `ProductVersion`, so that each pre-release upgrades the one before
     (O-70).
   - **Bit identity:** `cargo xtask` sets every value that WiX would draw at random or from the
     clock: after the build it writes the summary information's times from `SOURCE_DATE_EPOCH` and
     derives the PackageCode from the package's inputs. M0b checks two builds of each
     architecture; if the MSI cannot be made bit-identical, O-51 goes back to @greluc. A fix offered
     upstream to WiX needs his yes.
   - **Checks:** CI validates every MSI with `wix msi validate`, which M0b first tries on the hosted
     runners. As in p4kx, CI installs the MSI, upgrades it from the previous release and to a build
     one patch version higher, uninstalls it, and fails on any leftover (ADR-0015 rule 9).
   - **Portable ZIP:** `cargo xtask` writes it: the program, its read-only resources and the marker
     `spurwerk.portable` (ADR-0015 rule 4).
3. **macOS.**
   - `cargo xtask` assembles the app bundle `org.spurwerk.spurwerk` (ADR-0017) with the linker's
     ad hoc signature (O-11). `hdiutil` makes the DMG, which holds the app and a link to
     Applications.
   - M0b checks whether two builds give the same DMG. If they do not, a ZIP of the app written by
     `cargo xtask` replaces the DMG.
   - **No portable version.** Gatekeeper may start the app translocated, where the folder next to
     it is not found until the user moves the app with the Finder, and the app cannot detect that.
     A user moves data between computers with backup and restore (R-NF-17), or points the app at
     another folder with `--data-root` (ADR-0015 rule 1).
4. **Linux build tools.**
   - **DEB:** `dpkg-deb` with `--root-owner-group`, in a Debian 13 container pinned by digest.
   - **RPM:** `rpmbuild` in the Rocky Linux 10 container that builds the programs (ADR-0014
     rule 8), with `%_buildhost` set to a fixed name, `%use_source_date_epoch_as_buildtime` and
     file times clamped to `SOURCE_DATE_EPOCH`. It follows Fedora's Packaging Guidelines where they
     apply to a package outside Fedora. @greluc opens them at the source in M0b, because agents do
     not pass bot checks.
   - **Flatpak:** `flatpak-builder` from Flathub's `org.flatpak.Builder`, pinned by commit, with
     `--override-source-date-epoch`; `flatpak build-bundle` makes the single-file bundle. M0b checks
     whether two builds give the same bundle.
   - **AppImage:** `appimagetool` 1.9.1, pinned by digest, with `--runtime-file` set to the pinned
     runtime of ADR-0014 rule 3. M0b checks whether two builds give the same AppImage.
5. **The tool set.** WiX Toolset 7, `hdiutil`, `dpkg-deb` with the Debian 13 image,
   `rpmbuild`, `org.flatpak.Builder` and `appimagetool` join the tool set of O-12, each pinned. A
   further packaging tool needs @greluc's approval.
6. **Release and CI, after p4kx.**
   - **Jobs with least privilege:** building and packaging per target, SBOMs, signing in the
     `release` environment (O-46), attestations, the scan, assembling the release, and publishing.
     Only the publishing job may write to the repository; only the attestation job has
     `id-token: write` and `attestations: write`. Checkouts keep no credentials, a release run
     first checks the tag against `v<version>`, and release builds use no cache.
   - **Attestations, in addition to Cosign:** `actions/attest` makes a provenance attestation for
     every package and attests each package's SBOM as a signed predicate, on release tags only.
     Cosign with the release key stays the signature that the user guide checks first (O-46).
   - **Checksums:** `SHA256SUMS.txt` and `SHA3-512SUMS.txt` list every other asset; each gets a
     Sigstore bundle of its own, signed with the release key.
   - **One SBOM per package:** `cargo-cyclonedx` runs for each program, and `cargo xtask sbom` adds
     the parts of that package that Cargo does not know, such as the AppImage runtime or the `PATH`
     helper in the MSI (ADR-0014 rule 8). M0b checks that each SBOM has the `serialNumber` that
     `actions/attest` needs and stays bit-identical between the two builds.
   - **VirusTotal:** on release tags only, never on pull requests, every native package is uploaded
     and scanned. A detection, a failed upload or an unfinished scan never stops the release; the
     release notes show each package's result, or that it is missing. The API key is a secret of
     the `release` environment. @greluc creates the account and the key, and checks the current
     terms of use when he does.
   - **Release notes:** the changelog section of the version, the legal notice, the scan table, how
     to open the app without operating-system code signing (O-11), and the commands that verify the
     Cosign bundles, the checksum files and the attestations. The full notes are kept as a release
     artefact.
   - These are destinations of CI, not of the app: GitHub's attestation service with Sigstore's
     public instance, and VirusTotal. The app's data-flow inventory (04 §9.3) is unchanged.

## Consequences

- **Windows installs without administrator rights,** and `spurwerk` runs from a terminal. There is
  no machine-wide install; an administrator installs it for each user.
- **The Windows installer depends on work outside this repository.** M0b's Windows MSI waits for the
  helper's first release, its organisation and its licence; the portable ZIP does not wait.
- **The installer writes two things outside the data root,** a registry value and the `PATH` entry,
  which R-NF-13 and ADR-0015 rule 2 now list and its uninstall removes.
- **A release and a pre-release installed side by side** both put their folder into the user's
  `PATH`, so `spurwerk` in a terminal starts the one found first; the user guide says so.
- **macOS has no portable version.** Users move data with backup and restore.
- **Three formats are not yet proven bit-identical:** the MSI, the DMG and the Flatpak bundle. M0b
  checks them; the DMG has a fallback, the others go back to @greluc under O-51.
- **The tool set grows** by the packaging tools and the attestations (O-12).
- **WiX's terms bind the project.** A fee would apply from US$10,000 of annual revenue (O-25), and a
  WiX release under changed terms needs @greluc's acceptance before CI takes it.
- **VirusTotal keeps the packages.** They are public anyway. Whether the public API's terms cover a
  release pipeline is open until @greluc reads them.
- **Attestations put the workflow's identity into a public log,** as keyless signing would have;
  they name no person. Users get two ways to verify a release.

## Alternatives considered

- **Inno Setup 7.1.1 or NSIS 3.13** — not chosen: @greluc asked to follow p4kx's WiX setup, Inno
  Setup's own Setup runs emulated on Arm64, and NSIS supports Arm64 only preliminarily (O-25).
- **MSIX** — out while O-11 rules out code signing (ADR-0015 rule 3).
- **WiX 3.14.1, which the hosted runners preinstall, and the tools that drive it** (`cargo-wix`,
  `cargo-dist`, `cargo-packager`) — rejected: WiX 3 has had no community security fixes since
  2025-02-06 (O-25).
- **A machine-wide or dual-scope MSI** — not chosen by @greluc: it needs administrator rights, and a
  major upgrade cannot cross the installation context (ADR-0015).
- **An MSI with only the registry key path and no `PATH` entry** — proposed, rejected by @greluc,
  who wants `spurwerk` in terminals.
- **`PATH` through Windows Installer's `Environment` table** — rejected: it failed p4kx's checks.
- **A copy of p4kx's helper inside Spurwerk** — rejected by @greluc: one shared helper serves both
  projects and keeps `unsafe` out of Spurwerk's workspace.
- **Removing the data root with `util:RemoveFolderEx`** — rejected: a C++ custom action that neither
  asks nor offers a backup (ADR-0015 rule 6).
- **One identity per architecture** — not chosen: one product on a computer, whichever
  architecture it runs.
- **Pre-releases under the release's identity** — not chosen: a pre-release would upgrade or remove
  a release.
- **The AppImage built by `cargo xtask` with `mksquashfs`, as in the AppImage spike** — proposed,
  not chosen by @greluc, who took `appimagetool`, the format's own tool.
- **`cargo-deb` 3.8.0 and `cargo-generate-rpm` 0.21.1** — not chosen: `dpkg-deb` and `rpmbuild` are
  the distributions' own tools.
- **`flatpak-builder` from a distribution's packages** — not chosen: the versions differ between
  Debian 13, Ubuntu 26.04 and Rocky Linux 10.
- **A PKG for macOS** — not chosen: it leaves a receipt outside the data root, and how an unsigned
  PKG opens is not documented.
- **A macOS portable version with its data folder next to the app** — rejected by @greluc:
  translocation hides the folder, and the app cannot tell.
- **A scan whose detection stops the release** — not chosen by @greluc: a false positive of one
  scanner would hold a release back.
- **No attestations (O-12 as it stood)** — changed by @greluc to add them next to Cosign.
- **`SHA256SUMS` alone and one SBOM per release (O-46 as it stood)** — refined by @greluc to the two
  checksum files and an SBOM per package, as in p4kx.
- **An agent reading Fedora's guidelines through the bot check** — not allowed; @greluc reads them.
