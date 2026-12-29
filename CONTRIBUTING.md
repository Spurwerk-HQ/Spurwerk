# Contributing to Spurwerk

Thank you for your interest. Spurwerk is in early development: the plan under
[`docs/`](docs/README.md) is written, its first milestone is being built, and contributions to the
documents are as welcome as code.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Project documentation map](#project-documentation-map)
- [Reporting bugs, asking questions and suggesting features](#reporting-bugs-asking-questions-and-suggesting-features)
- [Reporting a security vulnerability](#reporting-a-security-vulnerability)
- [Third-party tools and data](#third-party-tools-and-data)
- [Translations](#translations)
- [Themes](#themes)
- [Packages and extensions](#packages-and-extensions)
- [Pull requests](#pull-requests)
- [Contributor License Agreement (CLA)](#contributor-license-agreement-cla)
- [Developer Certificate of Origin (DCO)](#developer-certificate-of-origin-dco)
- [Commit messages](#commit-messages)
- [Style guides](#style-guides)
- [Licence](#licence)

## Code of Conduct

This project follows the [Contributor Covenant 3.0](CODE_OF_CONDUCT.md). Report unacceptable
behaviour to [lucas.greuloch@gmail.com](mailto:lucas.greuloch@gmail.com).

## Project documentation map

| Document | What it holds |
|---|---|
| [`docs/README.md`](docs/README.md) | What belongs where under `docs/` |
| [`docs/plan/`](docs/plan/) | Initial plan, review, tool survey, requirements, architecture, roadmap, licence analysis, modularity and extensibility, the extension system |
| `docs/design/` (from M0) | The research of UI and UX practice and accessibility standards, and the design system |
| [`docs/adr/`](docs/adr/README.md) | Architecture decision records |
| [`docs/open-points.md`](docs/open-points.md) | Open owner decisions and verifications |
| [`GLOSSARY.md`](GLOSSARY.md) | The glossary |
| [`AGENTS.md`](AGENTS.md) | The binding working rules, for coding agents and humans alike |
| [Development and review](docs/development.md) | Maintainability, approval of best practices, editors, CI, tests and PR updates |

## Reporting bugs, asking questions and suggesting features

Open an issue in the GitHub repository
[`Spurwerk-HQ/Spurwerk`](https://github.com/Spurwerk-HQ/Spurwerk/issues) with the form that fits:
a bug report, a feature request, a problem in the documentation or a question. A feature request
names the problem, the people it helps, and, where it comes from another tool, which tool and how
it behaves there.

## Reporting a security vulnerability

Do not report a vulnerability in public. The [security policy](SECURITY.md) says how to report it
privately and what it covers.

## Third-party tools and data

- Code from another project may be copied or ported only if its licence can be combined with
  GPL-3.0-or-later code and the source has a row in the register of cleared sources
  ([06](docs/plan/06-licence-analysis.md) §7); submit it as third-party material under § 6 of the
  [CLA](CLA.md), keep its authors' copyright notices and the SPDX identifier its licence requires
  (ADR-0004 rule 8), and name its origin in the commit message.
  Code and data under GPL-2.0-only (JMRI) never enter the repository (ADR-0004).
- Do not commit data files of other tools (track parameter files, decoder definitions, signal
  systems). The app imports such data from the user's own installation or from a download the user
  starts at the original source. The project never ships such data, and a package of it enters the
  project's package index only under ADR-0020 rule 2 (O-23, O-60). Catalogue contributions name the
  source and the date checked for every value: the product, its packaging or its instructions, or
  your own measurement; never a manufacturer's tables, catalogue or website copied as a whole, never
  pictures, drawings or texts, and no prices (ADR-0028). From M2 the repository `Spurwerk-Articles`
  takes them as pull requests, one data set each, and wrong or missing values also through a form;
  its source register says which other sources count (ADR-0055).
- Describe the behaviour of commercial tools only from their public documentation. Do not decompile
  them; an undocumented file format is reverse-engineered only after the legal review (O-21) and an
  accepted ADR, and not before 1.0 (one exception: ADR-0060, ADR-0062). Do not commit, quote or
  retell a protocol specification whose terms restrict reproduction (Z21, BiDiB, ECoS, Märklin); code cites
  it by section (ADR-0021 rule 1).
- Do not commit layouts, photos or decoder backups of other people without their permission.

## Translations

Every UI language of Spurwerk is a **language pack**: a folder named by its language tag (for
example `fr-FR` or `de-AT`) with [Fluent](https://projectfluent.org/) text files and a short
manifest `language.toml`. The app loads packs at run time, so a new language needs no programming,
no build and no new release ([ADR-0006](docs/adr/0006-ui-languages-as-fluent-language-packs.md),
[04 §7.6](docs/plan/04-architecture.md)). The user
guide shows every step in the chapter [Add a language](docs/user/src/translations.md); the format is
in [`docs/spec/language-pack/`](docs/spec/language-pack/1/README.md).

**Adding a language for yourself**

1. Choose *File > Themes and languages*, then *Language template*. The app writes a folder with the
   English source texts (`en-GB`), each with a comment that says where it appears and what its
   variables mean, and a manifest `language.toml` to fill in.
2. Translate the `.ftl` files with any text editor. Keep each message ID and its variables
   (`{ $count }`); use Fluent's selectors for plurals, gender and cases of your language. Fill in
   the manifest: names, fallback language, licence (`GPL-3.0-or-later` for a pack you share),
   decimal separator, digit grouping, date format, and a font if Noto Sans lacks your script.
3. Choose *Install* in the same dialog, and there your `language.toml` or a ZIP file with the folder.
   Before anything is installed, the app lists syntax errors, missing and obsolete messages and
   changed variables, with file and line. It warns about right-to-left text, which the app cannot lay
   out correctly yet (O-28).
4. Choose the language in the settings. Untranslated messages appear in the fallback language, so a
   partial pack is usable from the start. *Read again* takes over changes to the installed files
   without a restart.
A regional variant needs only the messages that differ: a `de-AT` pack with `de-DE` as its
fallback, or a pack that corrects a few terms of a bundled language.

**Contributing a language to the project**

- Open an issue first, so two people do not translate the same language at once.
- Sign the [CLA](#contributor-license-agreement-cla) once, and sign off every commit
  ([DCO](#developer-certificate-of-origin-dco)). For text that is not your own, § 6 of the CLA
  applies.
- Submit the pack as a pull request that adds its folder as `crates/l10n/languages/<tag>/`. It
  becomes part of the project under `GPL-3.0-or-later`. A translation of the project's texts is a
  derivative work, so a pack you share with others carries the same licence. Making the app carry the
  language takes a change in `crates/l10n/src/bundled.rs`; a maintainer adds it if you do not program.
- A bundled language is checked by `cargo xtask check` like `en-GB` and `de-DE`; its maintainers
  keep it up to date with new texts, which otherwise appear in its fallback language.
- Corrections to `en-GB` and `de-DE` are welcome in the same way. A change of meaning in `en-GB`
  gets a new message ID, so no language keeps showing an outdated translation.

## Themes

A **theme pack** contains one `profile.theme.toml` in Flieder schema 2 and its
companion files. The four portable palettes share an ID. The optional Spurwerk
section defines a base, a default mode and personal settings for the workbench,
plan canvas, control panel and 3D view. System follows the operating system,
falling back to Dark. You can also choose Light, either high-contrast palette
or Dimmed at run time ([ADR-0074](docs/adr/0074-portable-theme-profiles.md),
[04 §7.7](docs/plan/04-architecture.md)). The user guide shows every step in the
chapter [Create a theme](docs/user/src/themes.md); the format is in
[`docs/spec/theme-pack/`](docs/spec/theme-pack/2/README.md). There is no theme editor yet; a
theme begins with the template.

**Creating a theme for yourself**

1. Choose *File > Themes and languages*, then *Theme template*. The app writes a folder with every
   token name and a comment that says where it is used, without values, and the profile metadata in
   `profile.theme.toml`.
2. Set only the tokens you want to change; everything else comes from the base theme you name, so
   a theme that changes one colour is complete. A theme may cover only some areas, for example only
   the control panel.
3. Choose *Install* in the same dialog, and there your `profile.theme.toml` or a ZIP file with the folder.
   Before anything is installed, the app lists syntax errors, unknown and obsolete tokens and contrast
   below WCAG 2.2 level AA, with file and line.
4. Choose the theme in the settings and look at the result in the *Gallery*, which opens from the same
   dialog and shows every control, state and mark on the plan. *Read again* takes over changes to the
   installed files. For the safety tokens
   (emergency stop, track power, short circuit, occupied, signal at danger, error findings) whose
   contrast is too low, the app uses the value of the nearest theme up the inheritance chain that
   passes, at the latest the bundled default theme. The emergency-stop and track-power symbols
   cannot be replaced.
The exported template is licensed `MIT OR Apache-2.0`, so a theme you build from it carries the
licence you state in its manifest. If you copy values from a bundled theme instead, yours carries its
licence, `GPL-3.0-or-later`.
Fonts and icons in a theme need a licence that allows redistribution.

**Contributing a theme to the project**

- Open an issue first: a further bundled theme needs @greluc's approval (O-35), and every bundled
  theme is maintained with every new token.
- Sign the [CLA](#contributor-license-agreement-cla) once, and sign off every commit
  ([DCO](#developer-certificate-of-origin-dco)).
- Submit the pack as a pull request that adds its folder as `crates/theme/themes/<id>/`. It becomes
  part of the project under `GPL-3.0-or-later`.
- A bundled theme follows the design system, meets WCAG 2.2 level AA for every text and component
  (a high-contrast theme level AAA for text), and keeps its state colours distinguishable for the
  common forms of colour-vision deficiency; `cargo xtask check` verifies the contrast.

## Packages and extensions

Spurwerk can be extended in several ways ([07](docs/plan/07-modularity-and-extensibility.md),
[08](docs/plan/08-extension-system.md), ADR-0007 to ADR-0009). Until the app exists this section
describes the plan.

- **A built-in component** (a hardware backend, importer, exporter, check rule, assistant): a
  crate that implements its extension point, passes that extension point's contract suite and is
  added to the composition in `app`. It touches no other implementation. Open an issue first, as
  for every larger change.
- **A package of data** (track library, structures, vehicle types, signal system, rule table, own
  decoder definitions, Project template, language pack, theme pack): no programming needed. Data
  from other tools does not go into a package the app builds; the project's package index lists a
  package of it only under ADR-0020 rule 2, JMRI's only with an ADR of its own (O-23, O-60). A
  package needs a licence; the project's own data, such as the open article database, is published
  under the ODbL (R-LIB-9).
- **An extension in code**, what other tools call a plug-in or add-on, can extend every activity:
  new tools, checks, importers and exporters, electrical and simulation models, own data on any
  object, new object kinds, panels, rules and services for other extensions. It is written in any
  language that compiles for the sandbox and runs there with the capabilities the user grants.
  The first extensions (checks, importers, exporters, assistants, lists, facets and user scripts)
  come with release 1.0, with a development kit and the guide "Writing an extension"; further
  kinds follow after it. An
  extension you give to others carries a licence compatible with `GPL-3.0-or-later`; the
  development kit and the bindings it generates are `GPL-3.0-or-later` (O-31).
- **A companion program** is a separate program in any language that connects to a running
  Spurwerk through the integration API with the capabilities the user grants (ADR-0009, after 1.0,
  O-33). Its licence is your choice; the specification of the integration API is
  `MIT OR Apache-2.0`.

## Pull requests

- Open an issue first for anything larger than a typo, so the change can be agreed before work
  starts.
- The repository uses SHA-256 object IDs (ADR-0016 rule 9): clone it with Git 2.30 or later, and use
  editors and Git tools that support SHA-256 repositories. Known not to work on 2026-12-09: GitHub
  Desktop, Eclipse EGit and JGit, tools built on libgit2 1.x or go-git v5, and VS Code before 1.150.
- A change to a format or interface in [`docs/spec/`](docs/README.md) changes its specification,
  schema version, migration and tests together; a released version is never changed (ADR-0016).
  Everything in `docs/spec/` is licensed `MIT OR Apache-2.0` (ADR-0004 rule 12).
- Keep a pull request small and about one thing. A change to a requirement or an accepted ADR needs
  the maintainer's approval before it is merged.
- Follow [Development and review](docs/development.md). Keep modules focused and independently
  testable. Introduce no technical debt. Agree new practices with the maintainer before adoption.
- Commit regularly in small, self-contained steps. Include tests and documentation with the
  feature or fix. Keep each commit buildable, reviewable and independently reversible.
- Fill in the PR template. Keep the description and checklist aligned with the actual diff
  throughout review, including after each push. Update the scope, reason, issue, requirement
  and decision IDs, risks, remaining work and check results. Identify checks still pending.
- A user-visible change adds a fragment under [`changelog.d/`](changelog.d/README.md).
- Pull requests are merged with a merge commit or a rebase, never squashed.

## Contributor License Agreement (CLA)

Every contributor signs the project's [Individual CLA](CLA.md) once before the first contribution
is merged, by adding a row to the roster [`docs/cla-signatures.md`](docs/cla-signatures.md) as
§ 11 of the CLA describes. A check in CI compares the commit address of every commit in a pull
request with the roster. The CLA covers every repository of the organisation `Spurwerk-HQ`, and
the check accepts signatures of version 1.1 or later. A part made with an artificial-intelligence
tool is reviewed by you before you submit it, and its commit names the tool in a
`Co-Authored-By:` line (CLA § 4).

## Developer Certificate of Origin (DCO)

Every commit carries a `Signed-off-by:` trailer matching the commit author, certifying the
[Developer Certificate of Origin 1.1](https://developercertificate.org/). Create it with
`git commit -s`; never type it by hand. A check in CI verifies the trailer on every commit of a
pull request, merge commits included; `cargo xtask contributions origin/main..HEAD` runs the same
check, and the comparison with the CLA roster, before you push.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):
`<type>(<scope>): <summary>`.

- Types: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `build`, `ci`, `style`, `chore`.
- Scope: a crate, a document area (`plan`, `adr`) or `deps`.
- Summary: imperative mood, lower-case start, no full stop. `!` after the type or scope marks a
  breaking change.
- The body explains why, and names the requirement IDs.

## Style guides

### Language

Everything in the repository is written in British English with -ise. User-interface texts live
in Fluent catalogues: `en-GB` is the source with a translator comment per message, `de-DE` is kept
complete, and further languages are language packs ([Translations](#translations)).

### Rust

- The [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html), without the
  rules marked `[chrome]`, plus the project rules in [`AGENTS.md`](AGENTS.md) ("Rust
  conventions"). `rustfmt` formats; Clippy with the workspace lints of
  [04 §12](docs/plan/04-architecture.md) must pass without a warning.
- No `unwrap`, `expect` or `panic!` outside tests; errors are typed enums.
- Tests run against the virtual layout. A hardware test runs only when `SPWK_HARDWARE_TEST` names a
  hardware-test file, a test on real user layouts only when `SPWK_REAL_LAYOUTS` names a folder of
  them; otherwise both are skipped visibly, and neither runs in CI.
- Every `.rs` file starts with the SPDX licence header of ADR-0004 rule 8.

### User interface

Every part of the UI follows the design system in `docs/design/`, written before the UI is built
([ADR-0012](docs/adr/0012-ui-from-researched-standards-and-one-design-system.md)); a change that
needs a new component or pattern proposes the design-system change first.

Follow the [Flieder UI integration rules](docs/design/shared-components.md) even when only
Spurwerk needs the change. Check the existing API. Implement, test and document new or changed
widgets, variants, UX patterns, themes, Fluent and accessibility helpers in Flieder UI before
using them here. Include the reviewed release and its tests in the pull request. If no approved
release provides the behaviour, prepare the integration and leave the feature pending. Local
copies, patches and overrides cannot stand in for the library.

Every element is usable with the keyboard alone and readable by a screen reader, takes its look
from design tokens and never shows a state by colour alone. The emergency-stop control and its
path are never touched by unrelated changes (ADR-0011). The logo, app icon and other assets in
`branding/` are part of the design system and licensed under CC BY-SA 4.0, not under the GPL
(ADR-0022 rule 1).

### Comments

Documentation comments, and where they help, short technical comments that describe the current
state of the code. No history, no commented-out code, no `TODO`: open work is an issue.

### Documents

Every document under `docs/` carries its `Doc type` line below the title. Diagrams are Mermaid or
plain-text trees.

## Licence

By contributing, you agree that your contributions are licensed under the project licence,
[`GPL-3.0-or-later`](LICENSE.md) (ADR-0004), and the [CLA](CLA.md).
