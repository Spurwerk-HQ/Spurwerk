# Release checklist

> **Doc type:** Living reference — current. Last reviewed: 2026-12-25.

How a pre-release and a release are made and checked (O-70, R-SEC-6, R-SEC-12). A pre-release
closes every accepted milestone; release 1.0 closes M9 ([05](../plan/05-roadmap.md) §2, M9).

The person who releases is @greluc: only he creates tags, approves a run of the `release`
environment and publishes. An agent prepares the pull request and checks results; it creates no
tag and no release without his yes for that action.

Copy this file's checklists into the pull request of the release and tick each point there with its
evidence: a link to the CI run, the recorded result or the issue. A point whose check does not
exist yet is written down as "not yet built" with its milestone, never ticked.

## 1. Version and tag

| What | Rule (O-70) |
|---|---|
| After a milestone before M9 | `1.0.0-alpha.N` |
| The first pre-release after every milestone before M9 is accepted | `1.0.0-beta.1` |
| Before release 1.0, in M9 | `1.0.0-rc.N` |
| A fix to a pre-release | The next number of the same kind |
| After 1.0 | Semantic Versioning 2.0.0; only the latest minor version gets security fixes |
| Tag | A signed annotated tag `v<version>` on `main` |

## 2. For every pre-release and release

"From" names the milestone that builds what the point checks.

### Before the tag

| | Step | How its result is checked | From |
|---|---|---|---|
| ☐ | Every pull request of the milestone is merged and `main` is green | The workflow `Check` passed on the commit to be tagged, on every runner | M0b |
| ☐ | The milestone's acceptance is met, or @greluc moved a point by a change to 05 | Each acceptance point of 05 has its evidence in the pull request | M0b |
| ☐ | The definition of done holds (05 §2) | Each point of 05 §2 is answered in the pull request | M0b |
| ☐ | The version stands in the workspace manifest and `Cargo.lock` | `cargo run --locked --package spwk-app --bin spurwerk-headless` prints it | M0b |
| ☐ | The fragments are folded into `CHANGELOG.md` with `cargo xtask changelog <version>`; the link references follow O-70 | `changelog.d/` holds only its README; every link of the new section opens | M0b |
| ☐ | Benchmarks of every performance target built so far run on the reference hardware in the [reference profile](reference-profile.md), three runs each | Every run meets its target, and no median is more than 10 % worse than the last recorded result, unless @greluc accepts it with the result | M0b |
| ☐ | The emergency-stop suite runs on the reference hardware | Every scenario stays within 50 ms (R-SAFE-11, O-45); the result is recorded | M0c |
| ☐ | Every new parser and network service has its [security review](security-review.md) | A record in `docs/security-reviews/` names it; no vulnerability is open | M0b |
| ☐ | The minimum versions are re-checked at the vendors (O-40) | The dates in 03 §4.17 are of this release; a version without security updates is raised | M0b |
| ☐ | The user guide covers the new workflows in English and German | The guide's checks pass and no German entry is missing or fuzzy | M1a |

### The tag and the workflow

| | Step | How its result is checked | From |
|---|---|---|---|
| ☐ | @greluc creates and pushes the tag: `git tag -s v<version> -m "Spurwerk <version>"` | `git verify-tag v<version>` succeeds and GitHub shows the tag as verified | M0b |
| ☐ | The release workflow builds and packages every target | Every job is green, and its first step accepted the tag as `v<version>` | M0b |
| ☐ | The second build on another hosted image gives the same bytes (O-51) | The comparison job reports no difference; a mismatch stops the release | M0b |
| ☐ | Every package passes install, update, uninstall and leftover checks (ADR-0015) | The job of each platform, architecture and format is green | M0b |
| ☐ | @greluc approves the run of the `release` environment after the points above, for the signing and the scan at once | The signing job ran once, for this tag | M0b |

### After signing, before publishing

The workflow leaves a draft of the release with every file and the notes. @greluc publishes it after
these points.

| | Step | How its result is checked | From |
|---|---|---|---|
| ☐ | Every package has a CycloneDX 1.7 SBOM of its own (O-46) | The SBOM validates against the CycloneDX schema and names the parts Cargo does not know | M0b |
| ☐ | No data of another project or manufacturer is in an artefact (O-23) | The contents of each package are listed and compared with the SBOM and 06 §7 | M0b |
| ☐ | Every shipped file, every SBOM and both checksum files have a Sigstore bundle | On a machine that did not build them, the verification commands of the release notes succeed for each file with the public key in `release-keys/` | M0b |
| ☐ | `SHA256SUMS.txt` and `SHA3-512SUMS.txt` list every other asset | Recomputed sums match, and no asset is missing from the lists | M0b |
| ☐ | Every package has a provenance and an SBOM attestation | `gh attestation verify <file> --repo Spurwerk-HQ/Spurwerk` succeeds | M0b |
| ☐ | The VirusTotal results are in the release notes | The table has a row per native package; a detection, a failed upload or a missing result is named and does not stop the release (ADR-0035 rule 6) | M0b |
| ☐ | The release notes hold the changelog section, the legal notice, how to open the app without operating-system code signing (O-11), what was not tested (O-40, O-74) and the verification commands | Read once in full by @greluc | M0b |

### After publishing

| | Step | How its result is checked | From |
|---|---|---|---|
| ☐ | One package per platform is downloaded from the release page and started | The window opens and shows the released version | M0b |
| ☐ | The specifications, schemas and the user guide stand under their versioned paths (ADR-0016) | The workflow `Website` is green, the addresses of `https://spurwerk.org/` in the release notes open, and the checks of the [website](website.md) pass | M0b |
| ☐ | A new pull request restores `[Unreleased]` in `CHANGELOG.md` | Its link compares the new tag with `HEAD` | M0b |

A pre-release is published as a GitHub pre-release, a product of its own with its own data folder
(ADR-0035 rule 2, ADR-0015 rule 5). Its notes say that no other version opens its files.

## 3. In addition for release 1.0

These are the points that the acceptance of M9 names. None of them applies to an alpha or beta
version; the release candidate that becomes 1.0 is checked against all of them.

| | Point of M9 | How its result is checked |
|---|---|---|
| ☐ | Every **M** requirement is checked against its acceptance test, conditional ones where their condition holds; every **S** requirement is met or moved | A row per requirement in the pull request names its test or the change to 03 and 05 |
| ☐ | The editions of the conformance target are checked at their sources (ADR-0012 rule 3) | Edition and date are recorded; @greluc decided on each newer one |
| ☐ | The accessibility review against the conformance target | The report holds every criterion with its evidence |
| ☐ | Screen-reader tests on each platform as far as testers are available (O-74), and @greluc's check of the [app](app-screen-reader.md) (O-73) | The filled-in checklist; each finding is an issue, which does not hold 1.0 up |
| ☐ | The conformance statement is published (R-UI-27) | It names what was not tested and claims conformance only when every applicable criterion is met |
| ☐ | Every document kind of 03 §4.14 that belongs to the release is present and validated (R-IO-12) | veraPDF passes for each |
| ☐ | @greluc's check of a [layout book](pdf-check.md) with every document kind (O-73) | The filled-in checklist; each finding is an issue, which does not hold 1.0 up |
| ☐ | The format register is checked against the latest editions (R-IO-14) | Edition and date in 04 §6.1; @greluc decided on each newer one |
| ☐ | The minimum versions are re-checked (O-40) | As in section 2 |
| ☐ | The starter packs of the starter set are read again and new ones captured (ADR-0039 rule 8) | The list with the date it was read |
| ☐ | The reproducible build is verified and the SBOM and signatures are checked (R-SEC-6, R-SEC-12) | As in section 2 |
| ☐ | The emergency-stop budget is met on the reference hardware (R-SAFE-11) | As in section 2 |
| ☐ | Every class of stop input that 1.0 supports passed an opt-in run on real equipment (O-69) | A record per run under the [hardware-test procedure](hardware-test.md); its model is in the hardware compatibility list |
| ☐ | No third-party data is in any release artefact (O-23) | As in section 2 |
| ☐ | Install, update, uninstall and leftover checks pass on every platform and architecture | As in section 2, for every row of the [test machines](test-machines.md) |
| ☐ | Both builds pass the Depot acceptance tests of M2 and M6 again (R-COL-13) | The versions of Spurwerk, Depot and the contract are recorded; a missing result blocks 1.0 |
| ☐ | The final security review covers every parser, every network service and the sandbox's host interface (O-70) | A record of this version per part; an outside reviewer is sought and not required |

## 4. When something fails

- Nothing is published, and a published version is never replaced. The fix is merged, and the
  release starts again from section 1 with the next number.
- A tag that has been pushed stays. Deleting it needs @greluc's yes for that action.
- A signing key that may have leaked is replaced by @greluc; the old key stays listed in
  `release-keys/` with the end of its validity (O-46).
- A vulnerability found after publishing goes into a private security advisory first
  (`SECURITY.md`).
