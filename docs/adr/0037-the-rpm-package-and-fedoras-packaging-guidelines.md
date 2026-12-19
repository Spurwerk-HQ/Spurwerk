# ADR-0037 — The RPM package and Fedora's Packaging Guidelines

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-19.

- **Status:** Accepted on 2026-12-19 by @greluc; supersedes ADR-0035 rule 4 on who reads Fedora's
  Packaging Guidelines and when
- **Date:** 2026-12-19
- **Deciders:** @greluc
- **Related:** R-NF-13 · R-SEC-6 · R-SEC-12 · O-12 · O-25 · O-40 · O-41 · O-51 · O-70 · ADR-0014 ·
  ADR-0017 · ADR-0026 · ADR-0035 · [04](../plan/04-architecture.md) §8, §12 ·
  [05](../plan/05-roadmap.md) M0b

## Context

ADR-0035 rule 4 builds the RPM package with `rpmbuild` and follows Fedora's Packaging Guidelines
where they apply to a package outside Fedora. Because agents do not pass bot checks, @greluc was to
open the guidelines himself in M0b. On 2026-12-19 he passed the bot check of Fedora's forge in the
app's browser pane, and the agent then read the sources:

- the guidelines in `forge.fedoraproject.org/packaging/guidelines`, branch `main`, commit
  `b23ee7d641` of 2026-12-14;
- the EPEL packaging guidelines in `forge.fedoraproject.org/epel/docs`, commit `e7f0bf8af2` of
  2026-10-19.

Neither repository states a licence for its text, so this ADR summarises in its own words.

The guidelines say, by file and section:

- **Scope:** they cover Fedora, and EPEL only together with the EPEL guidelines (`index.adoc`,
  "Applicability"). Our RPM targets Enterprise Linux 10 like an EPEL package, but goes to neither
  Fedora nor EPEL (O-41).
- **Rust** (`Rust.adoc`):
  - Rust code must be compiled with the flags of `%build_rustflags` ("Compiler flags").
  - Every bundled crate must be declared as `Provides: bundled(crate(<name>)) = <version>`
    ("Vendored dependencies").
  - The `License:` field covers every crate linked into the binaries ("License tags", and
    `LicensingGuidelines.adoc`, "License: field").
  - A project that is not a crate takes no `rust-` prefix ("Non-crate Rust projects").
- **Debug information and BRP scripts** (`index.adoc`):
  - A package builds a useful debuginfo package, or disables it with a reason in the spec file
    ("Debuginfo Packages").
  - The BRP scripts run at the end of `%install`. Each may be disabled, with a comment giving the
    reason; one of them normalises build metadata for reproducibility ("BRP (BuildRoot Policy)
    Scripts").
- **Desktop entry and AppStream:**
  - The desktop entry must pass `desktop-file-install` or `desktop-file-validate`
    (`desktop-file-utils`), with no vendor prefix (`index.adoc`, "Desktop Files").
  - An application should install its metainfo file into `%{_metainfodir}`, named like its desktop
    entry. The file must pass `appstream-util validate-relax` from `libappstream-glib`
    (`AppData.adoc`).
- **Versions:**
  - A pre-release is written with a tilde, which sorts it before the release (`Versioning.adoc`,
    "Handling non-sorting versions with tilde, dot, and caret").
  - `Release:` may be set by hand.
  - `%{?dist}` is mandatory in Fedora; the table of its values ends at RHEL 9 (`DistTag.adoc`).
- **Layout and checks** (`index.adoc`):
  - The Filesystem Hierarchy Standard applies: nothing goes under `/usr/local`, `/srv` or `/home`,
    and `/opt` is open only below `/opt/fedora` ("Filesystem Layout").
  - `rpmlint` runs on the binary and the source RPM ("Use rpmlint").
  - Tests run in `%check` where practical ("Test Suites").
- **udev:** there is no guidance on writing udev rules (`Systemd.adoc`).
- **EPEL:** every build-time and run-time dependency must be satisfiable from the RHEL base or EPEL
  (`epel-packaging.adoc`, "Package dependencies").

Our Linux build makes one program per architecture in the Rocky Linux 10 container, and the
AppImage, the DEB package and the RPM package ship that same program (ADR-0014 rule 3). Two builds
must give it bit for bit (O-51), and each package has its own SBOM (ADR-0035 rule 6).

## Decision

1. **The RPM ships the shared program.** `rpmbuild` compiles nothing; the program is the one in the
   AppImage and the DEB package. A comment in the spec file gives the reason it is not built with
   Fedora's `%build_rustflags`: one tested, bit-identical program per architecture.
2. **No debuginfo package, no stripping.** The spec file sets `%global debug_package %{nil}` and
   sets to `%{nil}` every BRP script that would strip or otherwise change the program, each with a
   comment giving the reason. The normalisation for reproducibility stays on as long as it leaves
   the program unchanged. M0b checks that the program in the RPM is byte-identical to the one in
   the DEB package and the AppImage.
3. **Bundled crates and the licence field.**
   - `cargo xtask` reads `cargo metadata --locked` for the program, the same data as its SBOM. From
     it, it writes into the spec file one `Provides: bundled(crate(<name>)) = <version>` for every
     crate linked into the program, without build-only and test-only dependencies.
   - The `License:` field is the SPDX conjunction (`AND`) of the licence expressions of those
     crates and of Spurwerk's own.
   - The licence texts are `%license` files.
4. **Checks.**
   - In the Rocky Linux 10 container:
     - `desktop-file-validate` checks the launcher entry;
     - `appstream-util validate-relax` checks `org.spurwerk.spurwerk.metainfo.xml` in
       `%{_metainfodir}`;
     - `rpmlint` checks the binary and the source RPM.
   - The three join the tool set of O-12. They come from Rocky Linux 10's own repositories, in the
     container pinned by digest. A tool that only EPEL offers goes back to @greluc as a new package
     source. How CI treats `rpmlint`'s warnings is set in M0b.
5. **The rest applies as written** where it fits a package outside Fedora:
   - The package name is `spurwerk`, without a `rust-` prefix (ADR-0017).
   - Pre-releases are written with a tilde: `1.0.0-alpha.N` becomes `Version: 1.0.0~alpha.N`, and
     likewise `~beta.N` and `~rc.N`, which sort before `1.0.0` (O-70).
   - `cargo xtask` sets `Release: <n>%{?dist}`. M0b reads the value of `%{dist}` in the container.
   - Files go only to the directories of the RPM macros, such as `%{_bindir}` and
     `%{_metainfodir}`.
   - The udev rule of ADR-0026 is not limited by the guidelines.
   - Dependencies follow the EPEL rule.
6. **Reading them again.** M0b reads both guidelines again at the source when it writes the spec
   file, and so does every later change to the spec file. @greluc passes the bot check in the
   browser pane, and the agent reads.

## Consequences

- **Two deviations from Fedora,** both stated in the spec file: the program is not compiled with
  `%build_rustflags`, and no debuginfo package is built. A submission to Fedora or EPEL would need
  a build from source; none is planned (O-41).
- **One program for three Linux packages:** its tests, SBOM and bit-identity check cover the RPM
  too.
- **No separate debug symbols for RPM users.** Whether the program carries debug information is one
  decision for all Linux packages.
- **Security scanners on Enterprise Linux see the bundled crates** through the `Provides`, as the
  SBOM shows them.
- **The tool set grows** by `desktop-file-utils`, `libappstream-glib` and `rpmlint`. Whether Rocky
  Linux 10 offers them itself is unverified until M0b.
- **Every reading of the guidelines needs @greluc** in the browser pane while the forge keeps its
  bot check.

## Alternatives considered

- **Building the RPM's program in `rpmbuild` with `%build_rustflags`** — not chosen by @greluc: a
  second program per architecture with its own tests, SBOM and bit-identity check, and
  `rust-srpm-macros` in Rocky Linux 10 is unverified.
- **A debuginfo package** — not chosen: extracting it strips the program, which then differs from
  the one in the DEB package and the AppImage.
- **Fedora's `%cargo_vendor_manifest` with its dependency generator** — not chosen: it needs
  `cargo-rpm-macros` from version 25 in Rocky Linux 10 (unverified) and a vendor directory, while
  `cargo xtask` already has the data of the SBOM.
- **Only Spurwerk's licence in `License:`** — rejected: it would hide the bundled code, against the
  guidelines.
- **Fewer checks** (no `rpmlint`, or none at all) — not chosen by @greluc.
