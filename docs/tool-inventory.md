# Tool inventory

> **Doc type:** Living reference — review of M0, proposals open. Last reviewed: 2026-12-24.

The languages and tools that M0 uses for editing, building, testing, checking, packaging and
releasing, each compared with the current guidance of its makers, as
[`development.md`](development.md#reviewing-best-practices) asks. The crates of the app are in
[04](plan/04-architecture.md) §10 and are not repeated here.

A **proposal** changes nothing until @greluc approves it. An approved one moves into
`development.md`; a rejected one is noted in the pull request and removed here.

Every version was read on 2026-12-23 at the source named in its row: GitHub releases, crates.io or
the program itself.

## 1. In use

| Tool | Version here | Latest stable | Source | Guidance read, and how we stand |
|---|---|---|---|---|
| Rust, Cargo, rustfmt, rustup's `rust-toolchain.toml` | 1.101.0-beta.7 (channel `beta-2026-12-18`) | 1.100.1; 1.101.0 is planned for 2026-12-24 | [rust-lang/rust](https://github.com/rust-lang/rust/releases) | A dated pin makes every machine and CI use one toolchain. The beta is a stopgap of O-76 and ends with the release of 1.101.0 |
| Clippy | 0.1.101 | Comes with the toolchain | [Clippy's book, CI](https://github.com/rust-lang/rust-clippy/blob/master/book/src/continuous_integration/README.md), [lint groups](https://github.com/rust-lang/rust-clippy/blob/master/book/src/lints.md) | Recommends `-Dwarnings` in CI, Clippy from the compiling toolchain, and single lints instead of the whole group `restriction`. All three hold |
| Google Rust Style Guide | Page of 2026-12-23 | – | [Style guide](https://google.github.io/styleguide/rustguide.html) | Read fresh at the start of M0's code |
| `cargo-deny` | 0.22.3 | 0.22.3 | [Its book, advisories](https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/advisories/cfg.md) | A yanked crate only warns by default; our supply-chain rule forbids it, so `deny.toml` sets `yanked = "deny"` |
| `actions/checkout` | 7.0.1, pinned by commit | 7.0.1 | [Secure use](https://docs.github.com/en/actions/reference/security/secure-use) | Pin to a full commit SHA, minimal token permissions, no untrusted code in a privileged trigger, inputs through environment variables. All hold in `check.yml` |
| gitleaks | 8.30.1 | 8.30.1 | [README](https://github.com/gitleaks/gitleaks) | **Its author calls it feature complete:** only security patches follow, and new work goes into Betterleaks. See proposal P4 |
| actionlint | 1.7.12 | 1.7.12 | [Usage](https://github.com/rhysd/actionlint/blob/main/docs/usage.md) | Runs ShellCheck on scripts when it is installed, as on the Ubuntu runner. It does not know the Ubuntu 26.04 labels yet, which `.github/actionlint.yaml` adds |
| zizmor | 1.33.1 | 1.33.1 | [Usage](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md) | Runs offline with the persona `pedantic`, stricter than the default |
| `cargo-fuzz` with `libfuzzer-sys` | 0.13.2 with 0.4.13 | 0.13.2 with 0.4.13 | [README](https://github.com/rust-fuzz/cargo-fuzz) | Asks for a nightly compiler because of the sanitizers; ADR-0018 runs it on the pinned toolchain with `--sanitizer none` |
| `actions/cache` | 6.1.0, pinned by commit | 6.1.0 | [Releases](https://github.com/actions/cache/releases) | Keeps the inputs of the fuzz targets; restoring and saving are separate steps |
| `actions/upload-artifact` | 7.0.2, pinned by commit | 7.0.2 | [Releases](https://github.com/actions/upload-artifact/releases) | Uploads the encrypted report of a crash, and hands packages from one job of `release.yml` to the next |
| `actions/download-artifact` | 8.0.2, pinned by commit | 8.0.2 (read 2026-12-23) | [Releases](https://github.com/actions/download-artifact/releases) | Fetches those packages; checks their digest itself |
| Rocky Linux 10 container | Digest in `check.yml` | – | [Image](https://hub.docker.com/r/rockylinux/rockylinux) | Pinned by digest; the digest needs renewing by hand. See proposal P2 |
| mdBook with `mdbook-i18n-helpers` | 0.5.4 with 0.4.0 | 0.5.4 with 0.4.0 | [mdBook](https://github.com/rust-lang/mdBook), [helpers](https://github.com/google/mdbook-i18n-helpers) | Installed with `--locked` at exact versions. We use a template of our own, so an update of mdBook is read for changes to its default template |
| Nu Html Checker | 26.12.22, npm package `vnu-jar`, pinned by checksum | 26.12.22 | [validator](https://github.com/validator/validator) | Its GitHub release `latest` moves, so CI takes the npm package, whose versions stay. In CI only |
| axe-core | 4.14.1, pinned by checksum | 4.14.1 | [axe-core](https://github.com/dequelabs/axe-core) | Runs in the Chrome of the runner over the built guide, without a test framework. In CI only |
| veraPDF | Image `verapdf/cli:v1.30.4` of 2026-12-17, pinned by digest in `xtask` | 1.30.4 (read 2026-12-24) | [Image](https://hub.docker.com/r/verapdf/cli) | Checks the PDFs in `cargo xtask check` wherever Docker runs Linux containers (ADR-0034). The tag was built again on 2026-12-20, so only the digest names what was checked; it is renewed by hand |
| diffoscope | Package `diffoscope-minimal` of the runner's Ubuntu | – | [diffoscope](https://diffoscope.org) | Installed only when the two builds of a release differ, to explain the difference (O-51) |
| Git | 2.56.1 on the owner's machine | 2.56.1 | [Git for Windows](https://github.com/git-for-windows/git/releases) | SHA-256 repositories need 2.30 or later (O-63) |
| GitHub CLI | 2.108.0 | 2.108.0 | [cli/cli](https://github.com/cli/cli/releases) | – |
| PowerShell | 7.7.1 | 7.7.1 | [PowerShell](https://github.com/PowerShell/PowerShell/releases) | The exit code of each native program is checked at once (`development.md`) |

Editors stay a free choice (`development.md`). rust-analyzer (release 2026-12-21) reads the pinned
toolchain; Visual Studio Code is at 1.151.1.

## 2. Decided candidates, not in use yet

They enter with the slice that needs them, and their version is read again on that day.

| Tool | Read on 2026-12-23 | For | Note |
|---|---|---|---|
| `egui_kittest` | 0.38.1 | Accessibility-tree and image tests | [Its README](https://github.com/emilk/egui/blob/main/crates/egui_kittest/README.md) sets a threshold per comparison and a number of pixels that may exceed it; `development.md` already asks for a fixed renderer, fonts and scale |
| `proptest` | 1.12.0 | Property tests | Its README says that it "sees passive maintenance"; it still released in October 2026 |
| `insta` | 1.49.0 | Snapshot tests | – |
| `criterion` | 0.8.2 | Benchmarks | – |
| `cargo-cyclonedx` | 0.5.10 | SBOM (O-46) | – |
| Cosign | 3.1.7 | Signatures (O-46) | 04 §10 names 3.1.6 of 2026-12-09 |
| `actions/attest` | 4.2.2 | Attestations (ADR-0035) | – |
| WiX Toolset | 7.0.1 | Windows installer (ADR-0035) | – |
| `flatpak-builder` | 1.4.12 | Flatpak (ADR-0035) | – |
| `appimagetool` | 1.9.1 | AppImage (ADR-0035) | Its GitHub page also offers a moving release `continuous`, which is never used |

## 3. Proposals

### P1 — Require pinned Actions in the repository's settings

GitHub can refuse every workflow that uses an Action without a full commit SHA, and can limit which
Actions run. Today the setting `sha_pinning_required` is off and all Actions are allowed (read
through GitHub's API on 2026-12-23).

- **Scope:** the Actions settings of `Spurwerk-HQ/Spurwerk`: require SHA pins, and allow only
  Actions by GitHub plus a list.
- **Benefit:** the rule holds even for a workflow that zizmor has not seen yet, and a new Action
  needs a visible decision.
- **Cost:** a few minutes once, and a change to the list per new Action.
- **Risk:** a workflow with an Action that itself calls an unpinned one stops working.
- **Verification:** a scratch branch with `actions/checkout@v7` is refused, and `check.yml` passes.
- Only @greluc can change the settings.

### P2 — Dependabot version updates for Actions, the container digest and crates

- **Scope:** `.github/dependabot.yml` for the ecosystems `github-actions`, `docker` and `cargo`,
  once a week, with a waiting period of some days for new releases.
- **Benefit:** pins stay current without anyone remembering them.
- **Cost:** pull requests to read; each crate update still needs the review of 04 §10.
- **Risk:** its commits carry no sign-off by a signer of the CLA, so the check of O-71 refuses them.
  Either @greluc takes each update over as a commit of his own, or the check gets an exception,
  which is a decision of its own. Whether Dependabot handles SHA-256 repositories is not proven
  (O-63).
- **Verification:** one update pull request on a scratch SHA-256 repository.

### P3 — A build cache for pull requests

- **Scope:** `Swatinem/rust-cache` 2.9.3, pinned by commit, in the job `check`; written only on
  `main`, and never used by a release build (ADR-0035 rule 6).
- **Benefit:** shorter runs. `cargo-deny` and all crates are compiled anew on five runners today.
- **Cost:** one more Action by a third party, and cache space.
- **Risk:** a poisoned cache could influence a check; it could not reach a release.
- **Verification:** compare the duration of three runs before and after, and check that a pull
  request writes nothing.

### P4 — Watch the successor of gitleaks

- **Scope:** none now. Read [Betterleaks](https://github.com/betterleaks/betterleaks) again before
  M1a: licence, checksums, SHA-256 repositories, and findings on the control key of O-63.
- **Benefit:** rules for new kinds of token keep coming.
- **Cost:** an hour.
- **Risk:** gitleaks still gets security patches, so waiting is safe.
- **Verification:** both programs over the same history, with the control key.

### P5 — Coverage as information

- **Scope:** `cargo-llvm-cov` 0.9.4 by hand for layers 0 to 2; no threshold and no upload to a
  service.
- **Benefit:** shows branches of a parser or an engine that no test reaches, which the
  security-review checklist asks for.
- **Cost:** one more tool in the set of O-12, and one more toolchain component, `llvm-tools`.
- **Risk:** a number that invites tests for its own sake; hence no threshold.
- **Verification:** the report of one crate is compared with a branch known to be untested.

**Not proposed.** `cargo-nextest` 0.9.154: the tests run for less than a second today, and it does
not run doctests. `cargo-machete` 0.10.1: the lint `unused_crate_dependencies` already covers it.
`cargo-mutants` 27.1.0: worth a look once the first engine exists.
