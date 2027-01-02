# Development and review

> **Doc type:** Living reference — binding. Last reviewed: 2027-01-02.

[Documentation](README.md) · [Contributing](../CONTRIBUTING.md) · [Agent instructions](../AGENTS.md)

## Maintainability and technical debt

Keep each change easy to understand, test and replace. Give each rule one owner. Split
components when they acquire unrelated reasons to change. Keep implementation details behind
narrow interfaces and dependencies pointing one way. Prefer a small change to the responsible
module over a new layer without a concrete use.

Review the diff for duplicated rules, hidden coupling, dead code, ignored errors and workarounds.
Introduce no technical debt. If the change needs a refactoring, include it or land a complete,
tested preparatory change first. If that is outside the agreed scope, raise the decision before
proceeding. Report unrelated existing debt separately and propose a follow-up to the owner.

## Reviewing best practices

Before first use and when relevant versions, guidance or workflows change, research current
best practices for the affected languages, development environments and tools. At M0 review the
whole tool inventory, including editors, build and test tooling, CI, packaging and releases.
Cover documentation and configuration formats, the guide's template, CSS and JavaScript,
and generated Lua where applicable. Respect the existing scope of ADR-0019 and ADR-0027.
Check the tree and plan to distinguish tools in use from candidates.

1. Read the upstream documentation, specifications and release notes. Record the source,
   applicable version or edition, date checked and any missing evidence.
2. Compare with existing requirements and decisions. Present each new recommendation to
   @greluc with its repository scope, benefit, cost, risks and proposed verification.
3. Wait for explicit approval of that practice and scope before changing rules, defaults,
   dependencies or automation. Silence and approval in another repository grant no consent.
   Keep the existing rules in force. Record accepted guidance in the relevant documentation
   and update the applicable checks together. Preserve separate approval gates.

## Development environments and CI

The owner approved these practices on 17 December 2026, the day on which the linked upstream
guidance was checked, and the SHA setting, coverage and the build cache on 2 January 2027. Apply
build checks when the workspace and CI are introduced.

- **Rust and Cargo.** When the pinned compiler is newer than the declared
  [minimum Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html),
  run a separate CI build on that minimum for changes to Rust code, the toolchain,
  manifests or dependencies. Use the same committed lock file and `--locked`. A failure
  requires investigation before merging. Changes to the minimum need owner approval.
- **Editors and IDEs.** Keep editor choice open. Match the [project toolchain](https://rust-lang.github.io/rustup/overrides.html)
  and CI Cargo options for the active target and features, including locked resolution.
  Review unfamiliar checkouts before allowing automatic tasks, build scripts or procedural
  macros to execute. Use the editor's [workspace trust controls](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)
  where available.
- **GitHub Actions.** Set `persist-credentials: false` for [checkout](https://github.com/actions/checkout)
  in verification jobs. Keep privileged jobs separate from untrusted builds. Never execute
  unreviewed PR code, scripts or artefacts in a privileged context, including
  [pull_request_target and workflow_run](https://docs.github.com/en/actions/reference/security/secure-use).
  The repository's settings refuse an Action without a full commit SHA, also one that another
  Action calls. A build cache is saved only by a run on `main` and never reaches a release build.
- **Coverage.** `cargo llvm-cov -p <crate>` shows which lines of a crate of layers 0 to 2 its
  own tests do not reach, as the [security review](runbook/security-review.md) asks for parsers. It is run by hand
  (`cargo install --locked cargo-llvm-cov` and `rustup component add llvm-tools`). There is no
  threshold, and no report goes to a service.
- **PowerShell 7.** In multi-step checks and release scripts inspect
  [`$LASTEXITCODE`](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_error_handling?view=powershell-7.6)
  immediately after each native process. Handle expected non-zero results explicitly.
  Stop on any unexpected failure before running dependent steps or publishing.
- **Build variants.** Build and test `full`, `headless` and `minimal` in
  [separate Cargo invocations](https://doc.rust-lang.org/cargo/reference/resolver.html#features).
  A combined workspace build can hide missing feature declarations.
- **Localisation.** Exercise [Fluent selectors](https://projectfluent.org/fluent/guide/selectors.html)
  in `en-GB` and `de-DE`. Test plurals, decimal separators, units, dates and money where
  applicable. Switch languages and check that all stored values remain identical.
- **Markdown and YAML.** On relevant changes check internal links and
  [section anchors](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#section-links),
  including links to moved or renamed targets. Parse any issue forms and check their fields,
  IDs, labels and options against [GitHub's form schema](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-githubs-form-schema).
  Run these checks locally and in CI once available. Keep automated link checks offline.
- **Forced colours.** Test the Spurwerk user guide with the operating system's
  [forced colours](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/forced-colors)
  enabled. Navigate by keyboard. Confirm focus, controls, status and errors remain visible
  without custom colours or shadows.
- **Desktop rendering.** If the project selects egui and wgpu, add automated
  [image comparisons](https://docs.rs/egui_kittest/latest/egui_kittest/#snapshot-testing)
  for a few critical views alongside the accessibility-tree tests. Fix the renderer, fonts
  and display scale. Inspect every changed reference image before accepting it. The example
  tool is subject to the normal dependency review.

## Shared UI and repository checks

The [integration rules](design/shared-components.md) implement
[ADR-0071](adr/0071-flieder-ui.md). Review every UI change against the Flieder UI API,
including a fix or variant for Spurwerk alone. Record the component or helper, its public
contract, tests and documentation, and the reviewed release used by Spurwerk. A missing
capability must be implemented and tested in Flieder UI first. Until a compatible release
passes review, identify the gap and limit the local change to preparation.

Reject local widget implementations, copies and overrides that bypass Flieder UI. Check
the composition with product data, translations and system adapters in Spurwerk. Keep the
existing approval requirements for dependencies, releases, privacy and safety.

| Area | Shared practice | Spurwerk evidence |
|---|---|---|
| Agent instructions | Start at [AGENTS.md](../AGENTS.md). Read the applicable design and decision records before editing. | [CLAUDE.md](../CLAUDE.md) imports the same rules. Real hardware, external writes and privacy have their own approval boundaries. |
| Documentation | Keep the component contract, tests and usage together. | The [documentation map](README.md), [glossary](../GLOSSARY.md), [decisions](adr/README.md) and [open points](open-points.md) remain local. Record new interactions in the design system first. |
| Rust | Follow the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) with the exclusions in AGENTS.md. Use a pinned stable toolchain and a locked dependency graph. | Edition 2024, the workspace lints and the scoped exception of [04 §12](plan/04-architecture.md) apply. Check the minimum version separately when the pin is newer. |
| UI | Verify all four common modes, keyboard operation, names and focus. | Also verify Dimmed, platform colours, pack inheritance, the canvas alternative and the reserved controls. Retain the local screen-reader checks under ADR-0012. |
| Languages | Load the product's own FTL files through the shared Fluent runtime. Check shared labels, selectors and per-message fallback. | Keep `l10n` usable without egui. Exercise custom number conventions and pack limits in the host. |
| Verification workflows | Use minimal permissions and pin Actions by full commit SHA. Keep privileged jobs separate. | [M0b](plan/05-roadmap.md) provides for `cargo xtask check`, separate `full`, `minimal` and `headless` builds and DCO and CLA checks with SHA-256 Git objects. |
| Adoption | Record the tested version, checks run, gaps and changes for callers. | Follow [Contributing](../CONTRIBUTING.md) and the [review of new practices](#reviewing-best-practices). Keep the current implementation until the replacement passes local checks. |

## Commits and pull requests

Commit small, complete changes regularly, as soon as a coherent unit passes its checks.
Each commit delivers one self-contained feature, fix, refactoring or documentation change.
Keep its tests and documentation together. A reviewer should be able to understand, verify
and revert that commit on its own. Leave the project buildable at each step. Split large
features into usable increments and keep unrelated clean-up separate.

Keep the [PR description](https://docs.github.com/en/pull-requests/concepts/helping-others-review-your-changes)
current throughout review. Reconcile it with the actual diff against the target branch on
each material change, after each push and when checks finish. Include review fixes. Refresh
the reason, scope, linked requirements and decisions, risks, remaining work and test evidence.
Remove obsolete claims. Distinguish pending results from successful checks.

Before an authorised edit, read the live description again and preserve other contributors'
updates. For CLI edits use [`gh pr edit --body-file`](https://cli.github.com/manual/gh_pr_edit).
If publication is outside the authorised scope, prepare the revised text locally and report
the pending update. A commit or review grants no permission to push.
