# SHA-256 object format support and the DCO and CLA checks (O-63, O-71)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/10; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which tools that read or write the repository's Git data support the SHA-256 object format today: Git clients (2.30 or later), common editors and IDEs, `actions/checkout` (an object-format input or `GIT_DEFAULT_HASH`) or a plain `git clone` step, signed tags, the SBOM and reproducible-build tooling, and the candidate DCO and CLA checks (a GitHub App, CLA-Assistant, a workflow); and what is the current status of GitHub's SHA-256 support?

## Answer

`Spurwerk-HQ/Spurwerk` is a SHA-256 repository. Both GitHub's REST endpoint and the local clone say so. GitHub has offered SHA-256 repositories as a public preview since 2026-12-03. Its documentation names only a few limits:

- a repository's format cannot be changed after it is created;
- there is no push or fetch between SHA-1 and SHA-256 repositories, and forks keep the format of the original;
- you need Git 2.30 or later, and Git 2.41 or later to clone an *empty* SHA-256 repository;
- tools must accept 40- and 64-character IDs.

GitHub's pages say nothing either way about Codespaces, Dependabot, code scanning, secret scanning or Pages.

The plan's main worry about CI is out of date. `actions/checkout` still has no object-format input, but since **v6.0.3** it detects the format itself and runs `git init --object-format=sha256`. It detects the format from a 64-character commit SHA, or else from the `GET /repos/{owner}/{repo}/hash-algorithm` endpoint. v7.0.1 contains this code. `GIT_DEFAULT_HASH` was the workaround before v6.0.3. A plain `git clone` also works, because clone always takes the remote's format. Every GitHub-hosted runner image checked ships Git 2.56.x.

GPG-signed commits in this repository carry the `gpgsig-sha256` header. GitHub reports them as verified. Signed tags and SSH signatures were not tested.

The weak points are tools built on Git libraries rather than on the `git` executable:

| Tool | What is wrong | Status |
|---|---|---|
| libgit2 1.9.x | SHA-256 only behind an experimental build switch that is off by default | 2.0 is at rc.1 |
| JGit 8.0 / EGit | Groundwork only | |
| go-git v5 | No support | v6 is in beta |
| gix (gitoxide) | SHA-256 is an opt-in Cargo feature | |
| GitHub Desktop 3.7.2 | No support | Draft PR open |
| VS Code 1.149 (stable) | Graph and copy-ID defects | Fix merged for 1.150 |
| JetBrains 2026.3 | Some gaps were fixed; others are still reported; no official statement | Partial |
| `cargo package` (cargo 1.100) | Uses gix with SHA-1 only, so it would likely skip `.cargo_vcs_info.json` and the dirty check (inferred from the source, not run) | |

cargo-cyclonedx, Cosign, actionlint and cargo-deny do not read the repository's own Git data. zizmor 1.33.1 reports 64-character pins as unpinned. The fix is merged but not yet released.

The DCO and CLA candidates:

- **DCO App:** reads pull-request commits through the GitHub API, treats SHAs as opaque strings and stores no signatures.
- **A workflow of our own** (`git log` / `%(trailers)`): uses only the `git` executable.
- **CLA-Assistant (hosted):** the only candidate that stores signatures outside the repository: in a Cosmos DB on Azure in Europe. It also asks for `emails: read` and `gists: write`, which concerns the privacy gate.
- **contributor-assistant/github-action:** archived and read-only since 2026.

None of these four has a reported SHA-256 problem, and none was tested here against a SHA-256 repository.

| Tool | Version checked | SHA-256 status | Evidence |
|---|---|---|---|
| Git (CLI) | 2.56.1 (2026-10-26); 2.98.0-rc1 (2026-12-07) | Supported since 2.29.0 (2020-10-19); no SHA-1 interoperability; Git 3.0 default switch undated | [RelNotes 2.29.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.29.0.adoc), [git-init](https://git-scm.com/docs/git-init), [BreakingChanges](https://git-scm.com/docs/BreakingChanges) |
| GitHub.com | public preview from 2026-12-03 | Works; limits listed above | [Changelog](https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/), [About repositories](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories#about-sha-256-repositories) |
| `actions/checkout` | v7.0.1 (2026-07-20) | Auto-detects since v6.0.3; v5.1.0 and v4.4.0 do not | [CHANGELOG](https://github.com/actions/checkout/blob/main/CHANGELOG.md), [PR #2439](https://github.com/actions/checkout/pull/2439) |
| Hosted runner images | images of 2026-11-27 to 2026-11-30 (Windows 11 arm64 2026-10-06) | Git 2.56.1, Windows 11 arm64 2.56.0 | [runner-images](https://github.com/actions/runner-images) |
| VS Code | 1.149.0 (2026-12-02) | Defects; fix merged 2026-12-04, milestone 1.150.0 | [#227281](https://github.com/microsoft/vscode/issues/227281) |
| JetBrains IDEs | IntelliJ IDEA 2026.3.1 (2026-12-03) | Partial; code knows both formats; no documentation | [GitObjectFormat.kt](https://github.com/JetBrains/intellij-community/blob/master/plugins/git4idea/backend/src/repo/GitObjectFormat.kt), YouTrack |
| Visual Studio | — | Not reached | — |
| GitHub Desktop | 3.7.2 (2026-12-04) | Not supported; draft PR #23313 | [docs](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories#about-sha-256-repositories), [PR #23313](https://github.com/desktop/desktop/pull/23313) |
| Eclipse EGit / JGit | JGit 8.0.0 (tag 2026-12-02) | Groundwork (`ObjectFormat`, `@since 8.0`); no evidence it opens SHA-256 repositories | [ObjectFormat.java](https://github.com/eclipse-jgit/jgit/blob/master/org.eclipse.jgit/src/org/eclipse/jgit/lib/ObjectFormat.java) |
| libgit2 | 1.9.7 (2026-08-13); 2.0.0-rc.1 (2026-10-14) | 1.9: `EXPERIMENTAL_SHA256`, off by default; 2.0 makes it supported | [changelog](https://github.com/libgit2/libgit2/blob/main/docs/changelog.md), CMakeLists |
| gitoxide (`gix`) | 0.91.0 (2026-11-22) | Opt-in `sha256` feature; `compatObjectFormat` rejected | [extensions.rs](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/src/config/tree/sections/extensions.rs) |
| go-git | 5.19.4 / 6.0.0-beta.2 (2026-12-02) | v5: no; v6 beta: yes | [COMPATIBILITY.md](https://github.com/go-git/go-git/blob/main/COMPATIBILITY.md) |
| GPG-signed commits | this repository, 2026-12-08 | `gpgsig-sha256`; GitHub `verified: true` | REST API, local clone |
| Signed tags, SSH signing | — | Not tested | — |
| `cargo package` / `publish` | Rust 1.100.1 (cargo 0.101.0) | gix with only `sha1`; likely treats the repository as "no VCS" (inferred) | [vcs.rs](https://github.com/rust-lang/cargo/blob/rust-1.100.0/src/ops/cargo_package/vcs.rs) |
| cargo-cyclonedx | 0.5.10 (2026-11-10) | Does not read the repository's Git data | [Cargo.toml](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/Cargo.toml) |
| Sigstore Cosign / Fulcio | 3.1.6 / 1.10.2 | Does not read Git data; Fulcio copies the `sha` claim as a string | [principal.go](https://github.com/sigstore/fulcio/blob/main/pkg/identity/github/principal.go) |
| GitHub secret scanning | — | Not documented; disabled on the repository | REST API |
| gitleaks | 8.30.1 | `git log -p` via the CLI; SHA parsed without a fixed length; untested | [sources/git.go](https://github.com/gitleaks/gitleaks/blob/master/sources/git.go) |
| TruffleHog | 3.100.1 | Uses go-git v5 and the CLI; risk; untested | [pkg/sources/git/git.go](https://github.com/trufflesecurity/trufflehog/blob/main/pkg/sources/git/git.go) |
| zizmor | 1.33.1 (2026-11-22) | Reports 64-character pins as unpinned (#2608); fix merged 2026-12-06, unreleased | [PR #2609](https://github.com/zizmorcore/zizmor/pull/2609) |
| actionlint | 1.7.12 | No Git library; reads workflow files | [go.mod](https://github.com/rhysd/actionlint/blob/main/go.mod) |
| cargo-deny | 0.22.3 | Git CLI only for the advisory database, with `GIT_DIR` cleared | [src/git.rs](https://github.com/EmbarkStudios/cargo-deny/blob/main/src/git.rs) |
| DCO GitHub App | `main` (no release since v1.0.0, 2022) | API only; SHA opaque; no issue found | [lib/dco.js](https://github.com/dcoapp/app/blob/main/lib/dco.js) |
| `dco-check` (workflow) | 0.6.0 | Git CLI; untested | [dco_check.py](https://github.com/christophebedard/dco-check/blob/master/dco_check/dco_check.py) |
| CLA-Assistant (hosted) | 2.13.2 (2026-10-13) | API; SHA opaque; signatures off-repository | [README](https://github.com/cla-assistant/cla-assistant/blob/main/README.md) |
| `contributor-assistant/github-action` | 2.6.1 (archived) | Archived; signatures as JSON in a repository | [README](https://github.com/contributor-assistant/github-action/blob/master/README.md) |
| Own workflow (`git log`, `interpret-trailers`) | Git 2.56.1 on the runners | Git CLI only; to be built and verified | [pretty-formats](https://git-scm.com/docs/pretty-formats), [git-interpret-trailers](https://git-scm.com/docs/git-interpret-trailers) |

What follows for O-63 and O-71:

- **CI checkout:** use `actions/checkout` v7.0.1 pinned by SHA, and confirm it in one test workflow in M0a. No workaround is needed.
- **Contributor tooling:** CONTRIBUTING can name the known gaps. VS Code needs 1.150 or later. GitHub Desktop, EGit and tools built on libgit2 1.x are not supported.
- **DCO and CLA checks:** the DCO App, a workflow of our own, or the existing signature-PR roster keep every signature in GitHub or the repository. CLA-Assistant needs a privacy-gate decision and a row in the data-flow inventory.

## Findings

### 1. Git

- **Introduction:**
  - **2.29.0** (tagged 2020-10-19) shipped the final leg of the SHA-256 transition and noted that SHA-1 and SHA-256 repositories do not yet interoperate.
  - The same release marked SHA-256 as experimental in the documentation ([RelNotes 2.29.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.29.0.adoc), checked 2026-12-08).
  - GitHub's changelog says the support has been available "since Git 2.30 (December 2020)" ([GitHub Changelog, 2026-12-03](https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/), checked 2026-12-08). 2.30.0 was tagged 2020-12-27.
  - The two sources differ by one release: 2.29.0 introduced the format, and 2.30 is GitHub's stated minimum.
- **Experimental status:**
  - **2.42.0** (2023-08-21) toned down the warning that SHA-256 repositories are an experimental curiosity. Git no longer plans breaking changes to them ([RelNotes 2.42.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.42.0.adoc), checked 2026-12-08).
  - The current `git init` manual, last changed in 2.54.0 and unchanged up to 2.56.1, does not call SHA-256 experimental. It notes that there is no interoperability between SHA-256 and SHA-1 repositories at present, and expects only compatible changes in future ([git-init](https://git-scm.com/docs/git-init), 2.54.0–2.56.1, checked 2026-12-08).
- **Interoperability work:**
  - Git 2.45.0 (2024-04-29) started work on repositories that use both algorithms ([RelNotes 2.45.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.45.0.adoc)).
  - Git 2.52.0 (2025-11-17) lists "the beginning of SHA1-SHA256 interoperability work". It documents `extensions.compatObjectFormat` as an incomplete feature not meant for end users ([RelNotes 2.52.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.52.0.adoc)).
  - The configuration manual says the extension "currently exists only to allow development and testing" ([config/extensions.adoc](https://github.com/git/git/blob/master/Documentation/config/extensions.adoc), master, checked 2026-12-08).
  - The design document still describes push and fetch to SHA-1 servers as planned steps ([hash-function-transition](https://git-scm.com/docs/hash-function-transition), last updated 2.55.0, checked 2026-12-08).
- **Current release:**
  - **2.56.1**, tagged 2026-10-26 ([git-scm.com](https://git-scm.com/); tag in [git/git](https://github.com/git/git/tags)).
  - **2.98.0-rc1** was tagged 2026-12-07. Its draft notes call 2.98 "the antepenultimate release" before Git 3.0, and add `git ls-remote --show-object-format` to show the object format learned from a remote ([RelNotes 2.98.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.98.0.adoc), checked 2026-12-08).
- **Git 3.0:**
  - The default hash for new repositories will become `sha256`. The stated condition is that the ecosystem (libraries, applications, forges) is ready.
  - Git has no plan to deprecate SHA-1.
  - There is "no planned release date" for Git 3.0 ([BreakingChanges](https://git-scm.com/docs/BreakingChanges), last updated 2.55.0, checked 2026-12-08).
- **Environment and cloning:**
  - `GIT_DEFAULT_HASH` sets the default for new repositories. It is ignored when cloning, because clone always uses the remote's format ([git.adoc](https://github.com/git/git/blob/master/Documentation/git.adoc), master, checked 2026-12-08).
  - Since 2.41.0 (2023-06-01), `git clone` of an *empty* repository also takes the remote's hash algorithm ([RelNotes 2.41.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.41.0.adoc)).

### 2. GitHub

- **Status and creation:**
  - The changelog entry "SHA-256 Git repositories are now in public preview" is dated **2026-12-03**. It covers github.com and GitHub Enterprise Cloud with data residency.
  - The algorithm is chosen at creation, in the web interface or the API, and cannot be changed afterwards.
  - The entry asks for Git 2.30 or later, asks users to confirm that other implementations such as libgit2 support SHA-256, and warns that tools must handle 64- and 40-character IDs ([GitHub Changelog](https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/), checked 2026-12-08).
  - The feedback discussion was opened on 2026-12-01 ([community discussion #214481](https://github.com/orgs/community/discussions/214481), checked 2026-12-08).
- **Documented limitations** ([About repositories, "About SHA-256 repositories"](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories#about-sha-256-repositories), checked 2026-12-08):
  - public preview, subject to change;
  - a SHA-1 repository cannot be converted in place;
  - Git cannot push or fetch between repositories of different formats;
  - clones and forks keep the format of the original;
  - tools must handle both ID lengths, including the all-zero ID in `push` webhook payloads;
  - Git 2.30 or later is needed, and Git 2.41 or later to clone an empty SHA-256 repository;
  - GitHub CLI and GitHub Desktop have no option to *create* SHA-256 repositories;
  - do not infer the format from the ID length.

  The pages read do not mention Codespaces, Dependabot, code scanning, secret scanning, Pages, the web editor or LFS ([Creating a new repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository) also lacks them).
- **API:**
  - `GET /repos/{owner}/{repo}/hash-algorithm` returns `hash_algorithm` as `sha1` or `sha256`.
  - `POST /orgs/{org}/repos` and `POST /user/repos` take a `hash_algorithm` parameter, marked as preview ([REST: repositories](https://docs.github.com/en/rest/repos/repos#get-the-hash-algorithm-for-a-repository), checked 2026-12-08).
  - The repository object itself has no hash field. The keys of `GET /repos/Spurwerk-HQ/Spurwerk` contain neither `hash_algorithm` nor `object_format` (REST API, checked 2026-12-08).
- **Spurwerk-HQ/Spurwerk confirmed** (read-only, 2026-12-08):
  - `gh api repos/Spurwerk-HQ/Spurwerk/hash-algorithm` returns `{"hash_algorithm":"sha256"}`.
  - `git rev-parse --show-object-format` in the local clone prints `sha256` (Git 2.56.1.windows.2).
  - REST `commits` returns 64-character `sha`, `tree.sha` and parent SHAs.
  - GraphQL `defaultBranchRef.target.oid` is 64 characters, and `abbreviatedOid` is 7.
  - The GraphQL `Repository` type has no field with "hash", "format" or "sha" in its name.
- **Web merges:** the merge commits that GitHub's web-flow created when PRs #3 and #78 were merged carry valid, verified GPG signatures in this SHA-256 repository (REST API, 2026-12-08).
- **Web sign-off setting:** `web_commit_signoff_required` is `false` on the repository. The setting adds a sign-off only to commits made in the web interface, never to pushed commits ([Managing the commit signoff policy](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-the-commit-signoff-policy-for-your-repository), checked 2026-12-08).

### 3. `actions/checkout` and a plain `git clone`

- **Inputs:** `action.yml` on `main` has no object-format input ([action.yml](https://github.com/actions/checkout/blob/main/action.yml), checked 2026-12-08).
- **Automatic detection since v6.0.3:**
  - The CHANGELOG lists, under **v6.0.3**:
    - "Fix checkout init for SHA-256 repositories" ([PR #2439](https://github.com/actions/checkout/pull/2439), merged 2026-06-01);
    - "expand merge commit SHA regex and add SHA-256 test cases" ([PR #2414](https://github.com/actions/checkout/pull/2414), merged 2026-05-04).
  - v7.0.0 and v7.0.1 do not mention it again ([CHANGELOG](https://github.com/actions/checkout/blob/main/CHANGELOG.md), checked 2026-12-08).
  - PR #2439 states the old failure: plain `git init` created a SHA-1 repository and the fetch failed, unless the workflow set `GIT_DEFAULT_HASH=sha256`.
  - The fix determines the format before `git init`. It reads the format from a commit SHA it already has (64 hex characters mean SHA-256, 40 mean SHA-1). Otherwise it calls `GET /repos/{owner}/{repo}/hash-algorithm`, then runs `git init --object-format=sha256`.
  - If detection fails, checkout falls back to plain `git init` ([src/github-api-helper.ts](https://github.com/actions/checkout/blob/main/src/github-api-helper.ts), [src/git-source-provider.ts](https://github.com/actions/checkout/blob/main/src/git-source-provider.ts), [src/git-command-manager.ts](https://github.com/actions/checkout/blob/main/src/git-command-manager.ts)).
  - The merge-commit check accepts 40- or 64-character SHAs ([src/ref-helper.ts](https://github.com/actions/checkout/blob/main/src/ref-helper.ts)).
- **Release lines:**
  - The bundled `dist/index.js` of tags v6.0.3, v6.1.0 and v7.0.1 contains the `hash-algorithm` call. v5.1.0 and v4.4.0, all released 2026-07-20, do not (checked 2026-12-08).
  - The v7.0.1 tag points at commit `3d3c42e5aac5ba805825da76410c181273ba90b1` (REST `git/refs/tags/v7.0.1`, 2026-12-08), the value to pin by SHA.
- **Issue tracker:**
  - The long-standing issue "actions/checkout fails on git repos that use SHA256" ([#1843](https://github.com/actions/checkout/issues/1843)) is still open.
  - Its comments of 2026-09-21 and 2026-12-06 confirm that v6.0.3 and later work without extra environment variables. The 2026-12-06 failure report concerns `actions/checkout@v4`.
  - An older PR adding an `objectFormat` input ([#1945](https://github.com/actions/checkout/pull/1945)) is still open, and auto-detection made it unnecessary.
- **Plain `git clone`:** works with any Git 2.29 or later for a non-empty repository, and 2.41 or later for an empty one, because clone ignores `GIT_DEFAULT_HASH` and takes the remote's format (section 1).
- **Git on GitHub-hosted runners** (runner-images READMEs, checked 2026-12-08):

  | Runner image | Labels | Image version | Git |
  |---|---|---|---|
  | Ubuntu 26.04 | `ubuntu-latest`, `ubuntu-26.04` | 20261129.15.1 | 2.56.1 |
  | Ubuntu 26.04 Arm64 | `ubuntu-26.04-arm` | 20261129.201.1 | 2.56.1 |
  | Ubuntu 24.04 | `ubuntu-24.04` | 20261129.29.1 | 2.56.1 |
  | Ubuntu 24.04 Arm64 | `ubuntu-24.04-arm` | 20261129.199.1 | 2.56.1 |
  | Windows Server 2025 | `windows-latest`, `windows-2025` | 20261129.326.1 | 2.56.1.windows.1 |
  | Windows Server 2022 | `windows-2022` | 20261129.381.1 | 2.56.1.windows.1 |
  | Windows 11 Arm64 (VS 2026) | `windows-11-arm` | 20261127.230.1 | 2.56.1.windows.1 |
  | Windows 11 Arm64 (older readme) | | 20261006.188.1 | 2.56.0.windows.2 |
  | macOS 26 Arm64 | `macos-latest`, `macos-26` | 20261130.0538.1 | 2.56.1 |
  | macOS 15 Arm64 | `macos-15` | 20261130.0572.1 | 2.56.1 |

  Sources: [README](https://github.com/actions/runner-images/blob/main/README.md), [Ubuntu2604](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Readme.md), [Windows2025-VS2026](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md), [Windows11-VS2026-Arm64](https://github.com/actions/runner-images/blob/main/images/windows/Windows11-VS2026-Arm64-Readme.md), [macos-26-arm64](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md).

  Every platform of the desktop variant (04 §12) therefore has a Git that handles SHA-256 repositories.

### 4. Editors, IDEs, Git GUIs and libraries

- **VS Code:**
  - The issue "Git - support for SHA256 repository" ([#227281](https://github.com/microsoft/vscode/issues/227281)) reported two defects:
    - every commit appears as a separate branch in the graph;
    - "Copy Commit ID" copies only 40 characters.
  - It was closed on 2026-12-04 with milestone **1.150.0**, after [PR #351929](https://github.com/microsoft/vscode/pull/351929) ("keep full SHA-256 object IDs when parsing git output") was merged on 2026-12-04.
  - The latest stable release is **1.149.0** (2026-12-02) ([releases](https://github.com/microsoft/vscode/releases), checked 2026-12-08), so stable VS Code still has the defects.
- **JetBrains IDEs (git4idea):**
  - `git4idea` has a `GitObjectFormat` enum with SHA-1 (40 hex) and SHA-256 (64 hex). It was added in July 2026 under IJPL-245165 ([GitObjectFormat.kt](https://github.com/JetBrains/intellij-community/blob/master/plugins/git4idea/backend/src/repo/GitObjectFormat.kt) and its commit history, checked 2026-12-08).
  - YouTrack, read through its public REST API on 2026-12-08:
    - IJPL-249434, "Creating a patch with a binary file uses SHA1 in SHA256 repo": Fixed, 2026-12-01.
    - IJPL-253313, CLion "does not fully handle SHA256 Git repositories": a duplicate of IJPL-245714, "Go to hash doesn't work for SHA-256 repo", which is not publicly readable. A JetBrains comment promised the fix for 2026.3.
    - IJPL-245709 (push from a SHA-256 to a SHA-1 remote) is open, but does not apply to a SHA-256 remote.
  - The latest IntelliJ IDEA is **2026.3.1**, build 263.8311.190, 2026-12-03 ([JetBrains releases API](https://data.services.jetbrains.com/products/releases?code=IIU&latest=true&type=release), checked 2026-12-08).
  - No JetBrains documentation page states SHA-256 support.
- **Visual Studio:** not reached; see "Not reached or uncertain".
- **GitHub Desktop:**
  - GitHub's documentation says it cannot create SHA-256 repositories.
  - The latest release is **3.7.2** (2026-12-04), with 3.7.3-beta2 on 2026-12-07 ([releases](https://github.com/desktop/desktop/releases)).
  - The draft [PR #23313](https://github.com/desktop/desktop/pull/23313), opened 2026-12-07, adds a hash-algorithm choice and "updates affected empty-tree and object-ID handling for SHA-256 repositories". So the current release also has gaps with existing SHA-256 repositories.
  - The Git it bundles through dugite-native is at **2.56.1** ([dugite-native releases](https://github.com/desktop/dugite-native/releases), 2026-11-10).
- **Eclipse EGit / JGit:**
  - JGit **8.0.0** (release tag `v8.0.0.202612020050-r`) contains a new `ObjectFormat` enum, `@since 8.0`.
  - Its commit message says many places assume SHA-1 constants, and that the move to SHA-256 will be done incrementally ([ObjectFormat.java](https://github.com/eclipse-jgit/jgit/blob/master/org.eclipse.jgit/src/org/eclipse/jgit/lib/ObjectFormat.java), commit of 2026-11-20, checked 2026-12-08).
  - No source states that JGit 8.0 opens SHA-256 repositories. EGit builds on JGit.
- **libgit2:**
  - The latest stable release is **1.9.7** (2026-08-13). There, SHA-256 needs the CMake option `EXPERIMENTAL_SHA256`, which is "for R&D/testing" and `OFF` by default ([CMakeLists.txt at v1.9.7](https://github.com/libgit2/libgit2/blob/v1.9.7/CMakeLists.txt)).
  - The changelog of v1.9.0 calls it the final 1.x release, and says v2.0 will move SHA-256 to "supported" with API and ABI changes ([docs/changelog.md](https://github.com/libgit2/libgit2/blob/main/docs/changelog.md)).
  - **v2.0.0-rc.1** (2026-10-14) removes the `EXPERIMENTAL_SHA256` option from CMakeLists ([CMakeLists.txt at v2.0.0-rc.1](https://github.com/libgit2/libgit2/blob/v2.0.0-rc.1/CMakeLists.txt)). Its README still calls SHA-256 experimental. Final 2.0 is not released (checked 2026-12-08).
  - The Rust binding has [git2 0.22.0-rc.1](https://crates.io/crates/git2/0.22.0-rc.1) for the 2.0 line ([cargo #14942](https://github.com/rust-lang/cargo/issues/14942), comment of 2026-12-05).
- **gitoxide (`gix`):**
  - The latest release is **0.91.0** (2026-11-22).
  - SHA-256 is a Cargo feature (`sha256`), not enabled by default ([gix/Cargo.toml](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/Cargo.toml)).
  - A build without it rejects `extensions.objectFormat = sha256` with "Object format is not enabled in this build", and every build rejects `extensions.compatObjectFormat` ([extensions.rs](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/src/config/tree/sections/extensions.rs), [incubate.rs](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/src/config/cache/incubate.rs)).
  - 0.89.0 (2026-10-08) removed an outdated note saying SHA-256 is not fully supported ([gix CHANGELOG](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/CHANGELOG.md)).
  - The crate-status page still lists "Git 3.0 compatibility (SHA-256, reftable)" as open ([crate-status.md](https://github.com/GitoxideLabs/gitoxide/blob/main/crate-status.md), checked 2026-12-08).
- **go-git:**
  - **5.19.4** (2026-12-02) marks the `object-format` capability as unsupported. Its SHA-256 support covers only `init` and `commit`, built with the tag `sha256`, and `pull` is unsupported ([COMPATIBILITY.md at v5.19.4](https://github.com/go-git/go-git/blob/v5.19.4/COMPATIBILITY.md)).
  - On `main` (6.0.0-beta.2, 2026-12-02) `object-format` is supported ([COMPATIBILITY.md](https://github.com/go-git/go-git/blob/main/COMPATIBILITY.md), checked 2026-12-08).
- **Other reports** in [discussion #214481](https://github.com/orgs/community/discussions/214481):
  - Microsoft.Build.Tasks.Git: "Unsupported repository extension 'objectformat'";
  - Prow `clonerefs`: `git init` followed by `git fetch` gives "mismatched algorithms".

  Neither tool is part of Spurwerk's tool set. The Prow failure is the same `init`-then-fetch pattern that `actions/checkout` fixed.

### 5. Signed commits and tags

- **Format:**
  - In a SHA-256 repository, Git signs commits in the `gpgsig-sha256` header.
  - Tags carry the signature for their own algorithm in the body. The header (`gpgsig` or `gpgsig-sha256`) holds the signature for the other algorithm ([hash-function-transition.adoc, "Signed Commits", "Signed Tags"](https://github.com/git/git/blob/master/Documentation/technical/hash-function-transition.adoc), master, checked 2026-12-08).
  - Git 2.53.0 fixed `git replay`, which had kept the `gpgsig-sha256` header ([RelNotes 2.53.0](https://github.com/git/git/blob/master/Documentation/RelNotes/2.53.0.adoc)).
- **Observed in this repository** (2026-12-08):
  - `HEAD` of the local clone has 64-character `tree` and `parent` lines and a `gpgsig-sha256` header (`git cat-file -p HEAD`, header names only).
  - REST `commits` lists the last 8 commits on `main` with `verification.verified: true` and `reason: valid`. Their PGP signatures were made both by the owner and by GitHub's web-flow.
  - **GitHub therefore verifies GPG-signed commits in a SHA-256 repository.**
- **Not tested:**
  - Signed tags: the repository has no tags yet (`GET /repos/.../tags` returns 0).
  - SSH and S/MIME signatures.
  - GitHub's page on commit signature verification lists GPG, SSH and S/MIME for commits and tags. It does not mention SHA-256 or `gpgsig-sha256` ([About commit signature verification](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification), checked 2026-12-08).

### 6. Tools of the planned tool set

- **cargo (`cargo package` / `cargo publish`):**
  - In cargo for Rust **1.100** (latest Rust 1.100.1, 2026-11-27, [rust-lang/rust releases](https://github.com/rust-lang/rust/releases)), the VCS check discovers the repository with `gix::discover`.
  - When that fails, cargo returns "no (git) VCS found" as a warning shown only in verbose mode, and packages without `.cargo_vcs_info.json` or the dirty check ([src/ops/cargo_package/vcs.rs at rust-1.100.0](https://github.com/rust-lang/cargo/blob/rust-1.100.0/src/ops/cargo_package/vcs.rs)).
  - Cargo builds gix 0.85 with only the `sha1` feature ([Cargo.toml at rust-1.100.0](https://github.com/rust-lang/cargo/blob/rust-1.100.0/Cargo.toml)). gix 0.85 rejects a `sha256` object format in such a build, and its key documentation says SHA-256 is "prepared but not fully implemented yet" ([extensions.rs at gix/v0.85.0](https://github.com/GitoxideLabs/gitoxide/blob/gix/v0.85.0/gix/src/config/tree/sections/extensions.rs)).
  - **Inferred, not run:** in this repository, `cargo package` would silently omit `.cargo_vcs_info.json` and skip the dirty check.
  - The JSON field is named `sha1` in any case.
  - Cargo's own tracking issue covers Git *dependencies* (libgit2 waits for libgit2 2.0; gitoxide is work in progress) ([#14942](https://github.com/rust-lang/cargo/issues/14942), [draft PR #16939](https://github.com/rust-lang/cargo/pull/16939), `-Zgit=sha256`). Git dependencies are banned here anyway.
  - This matters only once something is published to crates.io (ADR-0016 rule 8).
- **cargo-cyclonedx 0.5.10** (2026-11-10) depends on `cargo_metadata` and `cargo-lock` and has no Git library ([cargo-cyclonedx/Cargo.toml](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/Cargo.toml)). Its Git handling builds PURLs for Git-sourced dependencies only ([purl.rs](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/src/purl.rs)), and those are banned by policy. **It does not read the repository's Git data.**
- **Sigstore Cosign 3.1.6** (2026-11-25; 2.6.6 on 2026-12-03) signs files and does not read Git data ([releases](https://github.com/sigstore/cosign/releases)).
  - With keyless signing in GitHub Actions, Fulcio 1.10.2 copies the OIDC claims `sha`, `workflow_sha` and `job_workflow_sha` into the certificate as strings.
  - `principal.go` checks only that they are present, not their length ([pkg/identity/github/principal.go](https://github.com/sigstore/fulcio/blob/main/pkg/identity/github/principal.go), checked 2026-12-08).
  - A 64-character `GITHUB_SHA` is therefore expected to pass. This was not tested end to end.
- **Reproducible builds (O-51):** no method is chosen yet. A step that derives `SOURCE_DATE_EPOCH` or a version from Git through the `git` executable works on the runners above. A build-information crate that reads Git through libgit2 1.x or a SHA-1-only gix would inherit the limits in section 4 (inference).
- **GitHub secret scanning:**
  - not mentioned in GitHub's SHA-256 documentation;
  - currently disabled on the repository (`security_and_analysis.secret_scanning.status: disabled`, REST, 2026-12-08);
  - not verifiable here.
- **gitleaks 8.30.1** (2026-03-21) runs `git log -p -U0` and `git diff` through the CLI. It parses the output with `go-gitdiff`, which takes the commit ID as the text after `commit ` without a fixed length ([sources/git.go](https://github.com/gitleaks/gitleaks/blob/master/sources/git.go), [go-gitdiff patch_header.go](https://github.com/gitleaks/go-gitdiff/blob/master/gitdiff/patch_header.go)). No SHA-256 issue was found. Not tested.
- **TruffleHog 3.100.1** (2026-11-23) clones with the Git CLI, but opens repositories and resolves hashes with go-git v5 ([pkg/sources/git/git.go](https://github.com/trufflesecurity/trufflehog/blob/main/pkg/sources/git/git.go)). go-git v5 has no SHA-256 support for that use (section 4). **Risk; not tested**, and no issue was found.
- **zizmor 1.33.1** (2026-11-22) reads workflow files. It reports a 64-character pin from a SHA-256 repository as unpinned ([issue #2608](https://github.com/zizmorcore/zizmor/issues/2608), 2026-12-03).
  - The fix, "Git SHA-2 support" ([PR #2609](https://github.com/zizmorcore/zizmor/pull/2609)), was merged on 2026-12-06, after 1.33.1. It accepts 40- or 64-digit IDs and requests `object-format=sha256` from SHA-256 remotes ([git/types.rs](https://github.com/zizmorcore/zizmor/blob/main/crates/zizmor/src/git/types.rs)).
  - This matters only for `uses:` references into SHA-256 repositories, such as a satellite using a reusable workflow of the main repository. Actions in SHA-1 repositories are unaffected.
- **actionlint 1.7.12** (2026-03-30) has no Git library in `go.mod` and reads workflow files only ([go.mod](https://github.com/rhysd/actionlint/blob/main/go.mod)).
- **cargo-deny 0.22.3** (2026-12-03) uses the `git` executable only to clone and fetch the advisory database. It clears `GIT_DIR`, `GIT_WORK_TREE` and related variables first ([src/git.rs](https://github.com/EmbarkStudios/cargo-deny/blob/main/src/git.rs)). **It does not read the repository's own Git data.**

### 7. DCO and CLA checks

- **DCO GitHub App** ([dcoapp/app](https://github.com/dcoapp/app), ISC, active; last push 2026-12-06; only release v1.0.0 of 2022):
  - **How it works:** a Probot app. It fetches the commits of a pull request, or of a merge-group range, through the GitHub API, checks `Signed-off-by:` against author and committer, and reports a `DCO` check run ([index.js](https://github.com/dcoapp/app/blob/main/index.js), [lib/dco.js](https://github.com/dcoapp/app/blob/main/lib/dco.js)).
  - **No SHA length assumption:** SHAs are opaque strings, and the remediation-commit regexes capture the SHA as `(.*)`. Only display text shortens a SHA to 7 characters.
  - **Permissions** of the hosted app `dco` (owner: organisation `dcoapp`): checks write; contents, metadata, pull requests, merge queues and organisation members read. Its events are `check_run`, `merge_group`, `pull_request`, `pull_request_review`, `pull_request_review_comment` and `push` (`GET /apps/dco`, 2026-12-08; [docs/administration.md](https://github.com/dcoapp/app/blob/main/docs/administration.md)).
  - **Storage:** it stores no signatures. The configuration lives in `.github/dco.yml`.
  - **SHA-256 reports:** no SHA-256 issue was found. Installing it changes the repository settings, which needs @greluc's yes (O-71).
- **DCO workflow tools,** for example [`dco-check`](https://github.com/christophebedard/dco-check) 0.6.0 (Apache-2.0, last push 2026-11-21):
  - it runs `git merge-base` and `git log` through the CLI and reads the full SHA from the first output line, with no fixed length in [dco_check.py](https://github.com/christophebedard/dco-check/blob/master/dco_check/dco_check.py);
  - it needs a checkout with enough history;
  - it was not tested.
- **A workflow of our own:**
  - `git log --format=…%(trailers:key=Signed-off-by,valueonly)` ([pretty-formats](https://git-scm.com/docs/pretty-formats)) or `git interpret-trailers --parse` ([git-interpret-trailers](https://git-scm.com/docs/git-interpret-trailers)) over the pull request's commit range, after `actions/checkout` v7.0.1 with `fetch-depth: 0`.
  - It uses only the `git` executable, which supports SHA-256, and stores nothing outside the repository.
  - It would be a new workflow to maintain (no-tech-debt rule) and does not exist yet.
- **CLA-Assistant, hosted service** ([cla-assistant/cla-assistant](https://github.com/cla-assistant/cla-assistant), Apache-2.0, v2.13.2 of 2026-10-13):
  - **Provider and setup:** SAP provides it as a free hosted offering at cla-assistant.io. The CLA text must be stored as a GitHub Gist.
  - **Contributors:** they sign through the web service. Custom fields, such as e-mail, can be collected.
  - **Storage:** since 2021-08-27 all data has been stored in a Cosmos DB (MongoDB-compatible) on Microsoft Azure in Europe ([README](https://github.com/cla-assistant/cla-assistant/blob/main/README.md), checked 2026-12-08).
  - **Permissions** of the GitHub App `cla-assistant`: emails read, gists write, pull requests write, statuses write, merge queues and metadata read. Its events are `pull_request` and `merge_group` (`GET /apps/cla-assistant`, 2026-12-08).
  - **SHA handling:** it sets the `license/cla` commit status on the pull request's head SHA taken from the API, as an opaque string ([src/server/src/services/status.js](https://github.com/cla-assistant/cla-assistant/blob/main/src/server/src/services/status.js)). No SHA-256 issue was found.
  - **Privacy gate:** signatures, contributors' GitHub identities and any custom fields would leave GitHub for a third-party database. That is a new destination and data category for the privacy gate and 04 §9.3.
- **`contributor-assistant/github-action`** (the "lite" CLA-Assistant):
  - The repository is **archived and read-only**, last pushed 2026-03-23. Its README says it is no longer maintained, and the latest release is v2.6.1 of 2024-09-26 ([README](https://github.com/contributor-assistant/github-action/blob/master/README.md)).
  - It stored signatures as a JSON file in the same or a remote repository: GitHub login, user ID, PR number, comment ID and text, timestamps and repository ID ([src/interfaces.ts](https://github.com/contributor-assistant/github-action/blob/master/src/interfaces.ts)).
  - It used the contents API with SHAs as opaque strings ([src/persistence/persistence.ts](https://github.com/contributor-assistant/github-action/blob/master/src/persistence/persistence.ts)).
  - As an archived dependency it conflicts with the rule against tech debt.
- **The current primary path in `CLA.md`** (a signature PR against `docs/cla-signatures.md`) involves no tool. A workflow of our own could check each pull request's commit author against the roster with `git log`. That keeps all data in the repository.

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| ADR-0016 Context, "SHA-256 repositories" | `actions/checkout` (v7.0.1, its `action.yml`) has no input for the object format | True, but since v6.0.3 the action detects the format itself, from a 64-character commit SHA or the `hash-algorithm` endpoint, and runs `git init --object-format=sha256`. v7.0.1 contains this ([CHANGELOG](https://github.com/actions/checkout/blob/main/CHANGELOG.md), [PR #2439](https://github.com/actions/checkout/pull/2439)) | Add a dated note: `Corrected 2026-12-08: actions/checkout detects the SHA-256 format automatically since v6.0.3; v7.0.1 includes it` |
| ADR-0016 Consequences, "SHA-256 has a price" | `actions/checkout` offers no object-format input, so CI needs a verified way to check out the repository (O-63) | No input is needed. M0a only confirms the behaviour in one test workflow | Reword as a status line or in a superseding note, since ADR-0016 is Proposed and still editable: "CI uses `actions/checkout` v6.0.3 or later, which detects SHA-256; O-63 confirms it" |
| 04 §12, SHA-256 bullet | `actions/checkout` v7.0.1 has no object-format input, so the checkout step … is verified in M0a | As above | Replace with: "`actions/checkout` detects the object format itself since v6.0.3; M0a confirms it and verifies the other tools (O-63)" |
| `docs/open-points.md` O-63 | Candidates for the checkout: a plain `git clone` step, or `GIT_DEFAULT_HASH` if `actions/checkout` honours it | `GIT_DEFAULT_HASH` was the workaround *before* v6.0.3 (PR #2439). A plain clone ignores `GIT_DEFAULT_HASH` and always takes the remote's format ([git.adoc](https://github.com/git/git/blob/master/Documentation/git.adoc)). v6.0.3 and later need neither | Name `actions/checkout` v6.0.3 or later (v7.0.1) as the primary candidate and a plain `git clone` as the fallback; drop `GIT_DEFAULT_HASH` |
| ADR-0016 rule 9; `CONTRIBUTING.md` "Pull requests" | Contributors need Git 2.30 or later | GitHub: Git 2.30 or later to work with SHA-256 repositories, and **2.41 or later to clone an empty one** ([About repositories](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories#about-sha-256-repositories)) | Keep 2.30 for the main repository, which is not empty. Note 2.41 for a satellite cloned before its first push (rule 5) |
| CONTRIBUTING.md "Pull requests" | "use editors and Git tools that support SHA-256 repositories" (no list) | Known gaps on 2026-12-08: GitHub Desktop 3.7.2, VS Code up to 1.149, EGit/JGit 8.0, tools built on libgit2 1.x or go-git v5 (section 4) | Optionally name the known gaps, or point to a runbook list that O-63 keeps current |
| `CLA.md` §11, "Alternative: CLA-Assistant" | Maintainers may set up CLA-Assistant so contributors sign with a PR comment | The hosted service keeps signatures in a Cosmos DB on Azure in Europe, needs the CLA as a GitHub Gist, and its App asks for emails read and gists write ([README](https://github.com/cla-assistant/cla-assistant/blob/main/README.md), `GET /apps/cla-assistant`). That is a destination outside 04 §9.3. The lighter GitHub Action is archived | Record in O-71 that this option sends contributor data to a third party (privacy gate and 04 §9.3 if chosen). `CLA.md` changes only as a new version that @greluc publishes |
| O-71 | Options: a GitHub App, the CLA-Assistant service, or a workflow of our own | The DCO App covers only the DCO (API only, no storage). CLA-Assistant covers only the CLA (external storage). `contributor-assistant/github-action` is archived. A workflow of our own can check both with `git log` | Add these facts to O-71 when it is decided |
| 04 §12 / O-46 / O-63 "SBOM and reproducible builds" | Listed among the tools that read or write the Git data | cargo-cyclonedx 0.5.10 and Cosign do not read the repository's Git data. Only a Git-derived timestamp or version would, through the `git` executable | Narrow the O-63 scope: the SBOM and signing tools need no SHA-256 check; only a Git-derived build input does |
| ADR-0016 rule 8 (publication to crates.io) | Nothing about VCS metadata | `cargo package` in cargo 1.100 uses gix built with SHA-1 only and, inferred from the source, would package without `.cargo_vcs_info.json` and skip the dirty check | Note for the future ADR on publishing the development kit; re-check when cargo enables gix's `sha256` feature |


## Not reached or uncertain

- **Visual Studio:**
  - No primary source was found: no Microsoft Learn page and no Developer Community ticket on SHA-256 repositories.
  - Which Git library or bundled Git it uses for which operations was not established.
  - Status unknown.
- **GitHub features beyond the documented limits:**
  - Codespaces, Dependabot, code scanning, secret scanning and push protection, Pages, the web editor and LFS are neither listed as working nor as unsupported on the pages read (checked 2026-12-08).
  - Secret scanning is disabled on the repository, so it could not be observed.
  - The web-flow merges seen in the repository show only that pull-request merges in the web UI work.
- **Signed tags and SSH-signed commits** on GitHub in a SHA-256 repository were not tested, because the repository has no tags. Only GPG-signed commits were observed as verified.
- **`cargo package`:** the behaviour is inferred from cargo's and gix's source, not run. gix may fail in `discover` differently than expected, for example with a hard error instead of "no VCS".
- **TruffleHog and gitleaks** were not run against a SHA-256 repository. The TruffleHog risk is inferred from go-git v5's compatibility table.
- **DCO App, CLA-Assistant, `dco-check`:** the source shows SHAs as opaque strings and no SHA-256 issue is reported, but none was tested against a SHA-256 repository.
- **JetBrains:**
  - IJPL-245714 ("Go to hash doesn't work for SHA-256 repo") is not publicly readable (HTTP 404).
  - Whether the promised 2026.3 fix shipped in 2026.3.1 could not be confirmed.
  - The created and resolved dates of IJPL-253313 differed between two reads of the YouTrack API, both in August 2026.
- **VS Code 1.150.0** was not released by 2026-12-08. The fix is merged on `main`.
- **libgit2 2.0:**
  - Only rc.1 exists.
  - Its README still calls SHA-256 experimental while the CMake option was removed. The final status is uncertain until v2.0 is released.
- **JGit 8.0:** whether it can open a SHA-256 repository at all was not determined from the source.
- **Fulcio and Cosign** were not tested end to end with a 64-character `GITHUB_SHA`.
- **Quotes:** GitHub Docs and changelog pages were read through a summarising fetch tool, so the wording quoted from them should be spot-checked against the pages. The facts were cross-checked where the API allowed it (hash-algorithm endpoint, 64-character IDs).
- **Discussion date:** the community discussion #214481 opened on 2026-12-01, two days before the changelog date. ADR-0016 cites the changelog date, which is correct.

## Sources

All checked 2026-12-08.

| Title | Publisher | Version | URL |
|---|---|---|---|
| SHA-256 Git repositories are now in public preview | GitHub Changelog | 2026-12-03 | https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/ |
| About repositories — About SHA-256 repositories | GitHub Docs | current | https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories#about-sha-256-repositories |
| Creating a new repository | GitHub Docs | current | https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository |
| REST API: Get the hash algorithm for a repository | GitHub Docs | API 2026-03-10 | https://docs.github.com/en/rest/repos/repos#get-the-hash-algorithm-for-a-repository |
| About commit signature verification | GitHub Docs | current | https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification |
| Managing the commit signoff policy for your repository | GitHub Docs | current | https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-the-commit-signoff-policy-for-your-repository |
| Community discussion #214481 (SHA-256 repositories) | GitHub Community | 2026-12-01 to 2026-12-07 | https://github.com/orgs/community/discussions/214481 |
| Spurwerk-HQ/Spurwerk repository metadata, hash-algorithm, commits, GraphQL | GitHub REST/GraphQL API (read-only) | 2026-12-08 | https://api.github.com/repos/Spurwerk-HQ/Spurwerk/hash-algorithm |
| git-init manual | Git project | last updated 2.54.0, current 2.56.1 | https://git-scm.com/docs/git-init |
| BreakingChanges | Git project | last updated 2.55.0 | https://git-scm.com/docs/BreakingChanges |
| hash-function-transition | Git project | last updated 2.55.0 | https://git-scm.com/docs/hash-function-transition |
| Release notes 2.29.0, 2.30.0, 2.41.0, 2.42.0, 2.45.0, 2.52.0, 2.53.0, 2.54.0, 2.56.0, 2.98.0 (draft) | Git project (git/git) | master | https://github.com/git/git/tree/master/Documentation/RelNotes |
| git.adoc (`GIT_DEFAULT_HASH`), config/extensions.adoc, pretty-formats, git-interpret-trailers | Git project (git/git) | master | https://github.com/git/git/tree/master/Documentation |
| Git home page (latest release) | git-scm.com | 2.56.1 (2026-10-26) | https://git-scm.com/ |
| actions/checkout CHANGELOG, action.yml, src/, PRs #2414, #2439, #1945, issue #1843 | GitHub (actions/checkout) | v7.0.1 / main | https://github.com/actions/checkout |
| actions/runner-images README and image readmes | GitHub (actions/runner-images) | images 2026-10-06 to 2026-11-30 | https://github.com/actions/runner-images |
| VS Code issue #227281, PR #351929, releases | Microsoft (microsoft/vscode) | 1.149.0; milestone 1.150.0 | https://github.com/microsoft/vscode/issues/227281 |
| intellij-community git4idea GitObjectFormat.kt | JetBrains | master, July 2026 | https://github.com/JetBrains/intellij-community/blob/master/plugins/git4idea/backend/src/repo/GitObjectFormat.kt |
| YouTrack IJPL-249434, IJPL-253313, IJPL-245709 | JetBrains YouTrack (public REST API) | 2026-12-08 | https://youtrack.jetbrains.com/issue/IJPL-253313 |
| IntelliJ IDEA latest release | JetBrains data services | 2026.3.1 | https://data.services.jetbrains.com/products/releases?code=IIU&latest=true&type=release |
| GitHub Desktop releases, PR #23313 | GitHub (desktop/desktop) | 3.7.2 | https://github.com/desktop/desktop/pull/23313 |
| dugite-native releases | GitHub (desktop/dugite-native) | v2.56.1 | https://github.com/desktop/dugite-native/releases |
| JGit ObjectFormat.java and tags | Eclipse JGit | 8.0.0.202612020050-r | https://github.com/eclipse-jgit/jgit/blob/master/org.eclipse.jgit/src/org/eclipse/jgit/lib/ObjectFormat.java |
| libgit2 changelog, CMakeLists (v1.9.7, v2.0.0-rc.1), README, releases | libgit2 | 1.9.7; 2.0.0-rc.1 | https://github.com/libgit2/libgit2 |
| gitoxide gix Cargo.toml, extensions.rs, incubate.rs, CHANGELOG, crate-status.md | GitoxideLabs | gix 0.91.0; gix/v0.85.0 | https://github.com/GitoxideLabs/gitoxide |
| go-git COMPATIBILITY.md | go-git | v5.19.4; main (6.0.0-beta.2) | https://github.com/go-git/go-git/blob/main/COMPATIBILITY.md |
| cargo src/ops/cargo_package/vcs.rs, Cargo.toml; issue #14942; PR #16939 | Rust project (rust-lang/cargo) | rust-1.100.0 branch; master | https://github.com/rust-lang/cargo |
| Rust releases | Rust project (rust-lang/rust) | 1.100.1 | https://github.com/rust-lang/rust/releases |
| cargo-cyclonedx Cargo.toml, purl.rs | CycloneDX | 0.5.10 | https://github.com/CycloneDX/cyclonedx-rust-cargo |
| Cosign releases; Fulcio principal.go | Sigstore | Cosign 3.1.6 / 2.6.6; Fulcio 1.10.2 | https://github.com/sigstore/fulcio/blob/main/pkg/identity/github/principal.go |
| gitleaks sources/git.go; go-gitdiff patch_header.go | gitleaks | 8.30.1 | https://github.com/gitleaks/gitleaks |
| TruffleHog pkg/sources/git/git.go | Truffle Security | 3.100.1 | https://github.com/trufflesecurity/trufflehog |
| zizmor issue #2608, PR #2609, git/types.rs | zizmorcore | 1.33.1; main | https://github.com/zizmorcore/zizmor/pull/2609 |
| actionlint go.mod | rhysd/actionlint | 1.7.12 | https://github.com/rhysd/actionlint |
| cargo-deny src/git.rs, Cargo.toml | Embark Studios | 0.22.3 | https://github.com/EmbarkStudios/cargo-deny |
| DCO app README, index.js, lib/dco.js, docs/administration.md; `GET /apps/dco` | dcoapp | main (2026-12) | https://github.com/dcoapp/app |
| dco-check dco_check.py | christophebedard/dco-check | 0.6.0 | https://github.com/christophebedard/dco-check |
| CLA-Assistant README, services/status.js; `GET /apps/cla-assistant` | SAP / cla-assistant | 2.13.2 | https://github.com/cla-assistant/cla-assistant |
| contributor-assistant/github-action README, src/ | contributor-assistant | 2.6.1 (archived) | https://github.com/contributor-assistant/github-action |
