# ADR-0016 — One main repository; satellite repositories only for a separate lifecycle

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-09 by @greluc; its rule 5 superseded in one point by
  [ADR-0054](0054-catalogue-as-json-data-sets-per-manufacturer.md): the repository of the article
  database comes in M1a
- **Date:** 2026-12-08
- **Deciders:** @greluc
- **Related:** R-DOC-3 · R-LIB-9 · R-SEC-11 · R-EXT-13 · O-2 · O-12 · O-27 · O-29 · O-44 · O-56 ·
  O-61 · O-62 · O-63 · ADR-0004 · ADR-0005 · ADR-0007 · ADR-0008 · ADR-0010 · ADR-0012 ·
  ADR-0013 · ADR-0014 · ADR-0017 · [04](../plan/04-architecture.md) §6, §6.1, §9.3, §12

## Context

On 2026-12-08, before the first repository was created, @greluc asked how code and documents
should be split across the repositories of the organisation `Spurwerk-HQ`:

- one repository for everything;
- the specifications of formats and APIs in a repository of their own with a GitHub Pages site,
  so that a format is fixed there and changes only on purpose;
- parts of the tool in repositories of their own, such as an app, a server, a specification and
  a design-system repository.

Later that day @greluc created the repository `Spurwerk-HQ/Spurwerk`, public and empty, with
SHA-256 as its hash algorithm.

On 2026-12-09 @greluc created private repositories in the organisation, also with SHA-256, in which
he plans his own layouts and self-built devices. They are written in German and follow rules of
their own; nothing in the main repository rests on them.

Rules of this project that bear on the choice:

- Code and documents move together in the same commit (`AGENTS.md`). A change of a persisted
  format brings its schema version, migration and tests; a change of an extension point brings
  every implementation and its contract suite.
- The server variant is the `headless` build of the same code (ADR-0014 rule 4). Design-token
  values live only in the `theme` crate, and the design system changes before its `ui-kit`
  component (ADR-0010, ADR-0012).
- Dependencies come only from crates.io, never from Git. The supply-chain tool set is minimal
  (O-12), and a secret needs @greluc's yes.
- Version 1.0 of `CLA.md` names one repository, at the address that O-2 replaced (O-56).
- The opt-in update check asks the GitHub Releases API of the repository (04 §9.3 D3), so its
  name is part of every released app.
- The open article database is published under the ODbL, which the FSF lists as incompatible with
  the GPL; its releases are kept as separate data files ([06](../plan/06-licence-analysis.md) §4,
  R-LIB-9, O-27).

Checked at the sources on 2026-12-08:

- **Cargo:** crates.io refuses packages with dependencies given only by Git or only by path; a
  path dependency must also name a version published on crates.io as a separate crate. A publish
  is permanent: a version can be yanked, never deleted, and crate names are first come, first
  served. Corrected 2026-12-08: the Cargo book calls a publish "generally permanent"; a version
  can never be overwritten and its code cannot be deleted, but the crates.io usage policy lets an
  owner delete a whole crate published less than 72 hours ago, or one with a single owner, fewer
  than 1,000 downloads in each month since it was published and no dependent crate. crates.io has
  no way to reserve a name without publishing a crate (O-67).
- **GitHub Pages:** at most one site per repository, served at `https://<owner>.github.io/<repository>`;
  an organisation site needs a repository named `<owner>.github.io`. A site may be at most 1 GB,
  with a soft bandwidth limit of 100 GB a month; publishing with a custom GitHub Actions workflow
  is exempt from the soft build limit.
- **GitHub repositories:**
  - Files over 100 MiB are blocked. GitHub recommends keeping a repository below 1 GB, and
    strongly recommends staying below 5 GB.
  - The organisation profile and the default community health files live in a public repository
    named `.github`. A repository's own file takes precedence, and a default licence file is not
    possible.
  - When a workflow needs permissions that the automatic `GITHUB_TOKEN` lacks, GitHub's
    documentation points to a GitHub App installation token or a personal access token stored as
    a secret.
  - GitHub's plans page promises public repositories of a Free organisation "a full feature set";
    the pages read do not list rulesets, the merge queue or Pages for Free organisations one by
    one. Corrected 2026-12-08: GitHub's feature pages do list them. Repository rulesets and Pages
    are available in public repositories of Free organisations, and the merge queue in every
    public repository an organisation owns; rulesets for a whole organisation need GitHub Team or
    Enterprise (O-61).
- **Flathub:** an app ID under `io.github.` has at least four components and maps to a repository
  URL that must be reachable: `io.github.Spurwerk_HQ.Spurwerk` maps to
  `https://github.com/Spurwerk-HQ/Spurwerk`. For a repository of an organisation, an admin of the
  organisation verifies the app. Corrected 2026-12-08: Flathub wants the domain part in lower case
  with `-` turned into `_`, so the example is `io.github.spurwerk_hq.Spurwerk`; Flathub's linter
  maps it to `https://github.com/spurwerk-hq/spurwerk`, which resolves (O-44).
- **SHA-256 repositories:**
  - GitHub offers them in public preview since 2026-12-03 (GitHub Changelog). A repository's hash
    algorithm cannot be changed after it is created.
  - GitHub asks for Git 2.30 or later, and 2.41 or later to clone an empty SHA-256 repository, and
    to confirm that other implementations, such as libgit2, support SHA-256. Object IDs have 64
    hexadecimal characters.
  - The manual of `git init` (Git 2.54.0) states that SHA-256 and SHA-1 repositories do not
    interoperate at present.
  - `actions/checkout` (release v7.0.1, its `action.yml`) has no input for the object format.
    Corrected 2026-12-08: it needs none, because it detects a SHA-256 repository itself since
    v6.0.3 (its changelog, O-63).
  - The remote `Spurwerk-HQ/Spurwerk` advertises `object-format=sha256` (`git ls-remote`, Git
    2.56.1).

## Decision

1. **One main repository.**
   - `Spurwerk-HQ/Spurwerk` holds the program and everything that changes with it: the Cargo
     workspace of both variants; `docs/` with the plan, the ADRs, the specifications of rule 2, the
     design system and the user guide; the runbooks, the packaging, CI and the release pipeline.
   - The app, the server variant, the specifications, the design system and single crates or
     layers get no repositories of their own.
2. **Specifications in `docs/spec/`.**
   - Every format and interface that programs or people outside the project read or write has a
     folder `docs/spec/<name>/`. It holds the specification text, a JSON Schema per version where
     the format is JSON, and examples.
   - This covers the Project format, the package envelope and its kinds, language packs and theme
     packs, our own interchange formats (R-DOC-3), and later the integration API and the extension
     interface.
   - The specification of a version is written before that version is first released. The format
     register (04 §6.1) links to it.
3. **Format guard in CI,** from the first persisted format in M0b:
   - A version contained in a release tag, from `v1.0.0` on, is frozen: CI fails when its
     specification or schema changes. A change adds a new version with its migration and
     tests. Before 1.0.0 a version may change in place, because pre-releases share no data
     (O-70).
   - Every written file validates against its schema (ADR-0013 rule 6). A test compares the
     schema generated from the code with the checked-in schema, so a format cannot change
     unnoticed.
   - A change of a format changes its specification, schema version, migration and tests in one
     commit, carries a `changelog.d/` fragment and is marked in its pull request. `CODEOWNERS`
     names @greluc for `docs/spec/`.
4. **Publication.**
   - A GitHub Actions workflow publishes the specifications and schemas of every release on the
     GitHub Pages site of the main repository, under versioned paths.
   - The site is served at the project's own domain, `https://spurwerk.org/`, and the `$id` of
     every schema starts with `https://spurwerk.org/schemas/` (ADR-0017, O-61).
     Specifications and schemas are licensed `MIT OR Apache-2.0` (O-62, ADR-0004 rule 12).
5. **Satellite repositories only for a separate lifecycle.**
   - A part gets a repository of its own only when it has its own licence, its own contributors or
     its own release cycle. It must talk to the program only through a versioned format, never
     through Rust code.
   - Foreseen, each decided when its trigger comes:
     - the open article database under the ODbL, with O-27 in M2;
     - the package index for data packages and extensions, with O-29 in M8b (O-30, decided
       2026-12-08);
     - an asset repository, only if fonts, models or sounds would push the main repository
       towards 1 GB;
     - a website as the organisation's Pages site, only when there is something to show.
   - A satellite uses released schemas and validators of the main repository, never its source,
     and publishes no crates. @greluc creates every repository.
6. **Names.**
   - A satellite takes the name of the main repository with a topic in kebab case,
     `Spurwerk-<topic>`, such as `Spurwerk-articles`. GitHub's fixed names `.github` and
     `<owner>.github.io` are the exceptions.
   - The public `.github` repository holds the organisation profile and the default community
     health files for satellites; the main repository keeps its own files.
7. **Contributions to a satellite.** Before a satellite accepts its first contribution:
   - the CLA covers it; version 1.1 covers every repository of the organisation (O-56);
   - its licence follows ADR-0004;
   - its README and agent instructions bind the hard rules of `AGENTS.md`.
8. **crates.io.** Nothing is published to crates.io without an ADR. A crate that must be
   published, such as the development kit of R-EXT-13, is published from the main repository
   together with the crates it depends on.
9. **SHA-256.**
   - Every repository of the organisation uses the SHA-256 object format; @greluc chose it for the
     main repository, where it cannot be changed.
   - Contributors need Git 2.30 or later; cloning an empty repository, such as a new satellite,
     needs Git 2.41 or later.
   - Before CI is built in M0b, every tool that reads or writes the Git data is verified against
     SHA-256 (O-63): editors and Git clients, the checkout in CI, the release pipeline with signed
     tags, the SBOM and reproducible builds, and the DCO and CLA checks.
10. **Private working repositories.**
    - The organisation may hold private repositories in which @greluc plans his own layouts and
      devices. They are not part of the product and not satellites: rules 5 to 7 do not bind them,
      and their language, names and rules, those for agents included, are their own. They use
      SHA-256 like every repository of the organisation (rule 9).
    - They accept no contributions from others while they are private.
    - The main repository neither links to them nor names them, and nothing in it rests on them.
      What it needs from them, such as the equipment of the hardware tests, is written into the main
      repository under its own rules.
    - Before one of them becomes public or accepts a contribution, it becomes a satellite under
      rules 5 to 7: in English, with a name under rule 6, its licence under ADR-0004 and agent
      instructions that bind the hard rules of `AGENTS.md`.

## Consequences

- **Atomic changes.**
  - A format, its specification, its migration and its tests change in one commit and one review.
  - So does a port with every implementation, and the emergency-stop path across `hal`, the
    backends and `app`.
  - The architecture test sees the whole dependency graph.
- **No publishing overhead.** One workspace with one `Cargo.lock` and no crate on crates.io. One
  CI, one release pipeline, one issue tracker and one CLA.
- **Formats are guarded more strictly than a second repository would guard them.** The CI blocks
  a silent change, and the specification cannot drift from the code that writes the files.
- **One stable name.** The update check and the release feed name one repository that does not
  move; the application identifier and the schema addresses use the project's own domain
  (ADR-0017).
- **Costs of one repository.**
  - It grows, and CI needs path filters and tests of the affected crates to stay fast.
  - Write access covers everything.
  - A required review by `CODEOWNERS` only takes effect once there is more than one maintainer.
  - The format guard and the schema comparison are work in M0b.
- **Costs of satellites.** Each needs its own CI and settings, and its data is checked against a
  pinned schema version; CLA 1.1 already covers it.
- **SHA-256 has a price.**
  - GitHub's support is a public preview and may change.
  - Tools built on a Git library instead of the `git` program, such as libgit2, JGit, go-git and
    GitHub Desktop, lack SHA-256 support or offer it only as an option, so each is checked before
    it is used (O-63). Corrected 2026-12-08: this consequence said that `actions/checkout` offers
    no object-format input and CI needs a verified way to check out; it detects the format
    itself since v6.0.3.
  - Contributors with an old Git or a tool without SHA-256 support cannot work on the repository.
- **Outsiders read the specifications on the Pages site,** not in the repository tree.
- **Private working repositories stay outside the product.** Their own rules may differ from those
  of the main repository, and a fact from them reaches the main repository only when it is written
  there.

## Alternatives considered

- **The specifications in a repository of their own** (`Spurwerk-spec`) — rejected:
  - Every format change needs two pull requests in a fixed order, which breaks the rule that code
    and documents change together.
  - The app would pin the specification through a Git submodule, copied schemas or a crate on
    crates.io, each with its own drift or overhead.
  - The specification's CI needs the app's code, so it needs a cross-repository token, which is a
    secret.
  - Specification and implementation can drift apart.
- **A repository per product part** (app, server, specification, design system) — rejected:
  - A server repository contradicts the one code base of ADR-0014.
  - A design-system repository contradicts ADR-0010 and ADR-0012, where token values live only in
    `theme` and the design system changes with its components.
  - The parts need a version matrix and coordinated releases.
- **A repository per crate or layer** — rejected:
  - Every shared crate goes to crates.io, permanently.
  - Changes across layers lose their single commit.
  - The architecture test loses the whole graph.
- **A mirror repository for the specifications, filled from the main repository** — rejected: it
  needs a cross-repository token, and the Pages site of the main repository serves the same
  readers.
- **Git submodules or subtrees for shared parts** — rejected: extra steps for every contributor
  and every CI job, with no gain over one repository.
- **Private working repositories as satellites from the start** — rejected: renaming them and
  writing them in English brings nothing while nobody else reads them.
- **Private working repositories outside the organisation**, in @greluc's personal account — not
  chosen: @greluc keeps them next to the product they serve.
- **SHA-1 as the object format** — not chosen: @greluc created the repository with SHA-256, which
  cannot be changed afterwards.
